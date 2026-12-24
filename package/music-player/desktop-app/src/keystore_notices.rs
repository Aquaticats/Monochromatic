//! Window binding for the broken-keystore notices and the system unlock prompt.
//!
//! What:
//! `wire` starts one launch's notice state on the UI thread,
//! `observe_event` and `refresh` feed the shared decider from engine and actor updates,
//! `tick` re-evaluates its delayed notices,
//! `unlock_pressed` and the decider's one permission start the platform's prompt on a worker thread,
//! and `project` pushes the decided notices into the existing feedback overlay and Settings page.
//! Why:
//! the shared decider runs on the window thread so its notices and ask-once rule see events in one order,
//! while the blocking system prompt runs off that thread;
//! the app holds no second copy of when a notice shows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! wire(app, engine); observeEvent(app, event); refresh(app); tick(app);
//! ```

/// Imports the cell and borrow-cell types the UI thread's notice state lives in.
/// What:
///     `Cell` holds a copyable value,
/// `RefCell` checks borrows at run time.
/// Why:
///     the notice state changes only on the event-loop thread,
///     so no lock is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain module-level let variables; one thread runs them.
/// ```
use std::cell::{
    Cell,
    RefCell,
};
/// Imports the monotonic clock and duration types.
/// What:
///     `Instant` is a point on the monotonic clock,
/// `Duration` a span of time.
/// Why:
///     the shared decider takes elapsed durations while the app measures them from launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // performance.now() differences
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Imports the thread builder for the prompt worker.
/// What:
///     `std::thread` starts the one worker that lets the system prompt the person.
/// Why:
///     the prompt blocks until the person answers,
///     which must not block the window thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // start a worker: spawn(() => promptUnlock());
/// ```
use std::thread;
/// Imports the shared keystore notice event type.
/// What:
///     `KeystoreNoticeEvent` is `truepeak_core`'s vocabulary for every fact the decider reads.
/// Why:
///     updates from the engine,
/// cache actor and folder walk all carry this one event type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreNoticeEvent } from "truepeak-core";
/// ```
use truepeak_core::KeystoreNoticeEvent;
/// Imports the keystore answer type used to test whether a prompt opened the store.
/// What:
///     `KeystoreAnswer` is the four-way answer,
/// with `Opened` carrying the secret.
/// Why:
///     only an opened secret needs the cache actor retried after the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeystoreAnswer } from "truepeak-core";
/// ```
use truepeak_core::KeystoreAnswer;
/// Imports the command that asks the engine to retry the cache actor's keystore unlock.
use music_player::command::Command;
/// Imports the cloneable command sender of the engine.
/// What:
///     `CommandSender` queues a command and wakes the engine worker.
/// Why:
///     the prompt result may arrive after the window was created,
/// and the retry command must wake the engine.
use music_player::engine::CommandSender;
/// Imports the platform prompt call and its result.
/// What:
///     `prompt_unlock` asks the OS keystore to show its own unlock prompt;
///     `KeystorePromptResult` is its answered-or-dismissed result.
/// Why:
///     the notice's Unlock button and the decider's one permission both call this one system prompt.
use music_player::peakcache::keystore::{
    KeystorePromptResult,
    prompt_unlock,
};
/// Imports the component handle that upgrades the weak window.
use slint::ComponentHandle;
/// Imports the window component the notices are projected into.
use crate::AppWindow;
/// Imports the pure wrapper,
/// row classifier and wording helpers of this feature.
use crate::keystore_notices_model::{
    AppKeystoreNotices,
    screen_rows,
    settings_notice_text as settings_notice_line,
};
/// Imports the screen state whose rows are classified.
use crate::ui_screen::read_screen;

/// What:
/// `NoticeState` is the UI thread's copy of the shared decider,
/// its clock origin and its prompt state.
/// Why:
/// one value keeps the launch's decider and prompt guard together on the event-loop thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoticeState = { ui: AppKeystoreNotices; started: Instant; promptInFlight: boolean; retrySender: CommandSender | null };
/// ```
struct NoticeState {
    /// The wrapper that owns the shared decider and the screen-row state.
    ui: AppKeystoreNotices,
    /// The monotonic moment this launch's notice clock started.
    started: Instant,
    /// Whether a system unlock prompt is already waiting on the person.
    prompt_in_flight: bool,
    /// Whether the person asked for the unlock that waits,
    /// so that its failure is answered in the window.
    asked_by_person: bool,
    /// Sender that asks the engine to retry the cache actor after a prompt opened the store.
    retry_sender: Option<CommandSender>,
}

/// What:
/// `PromptMode` says whether starting a prompt really calls the OS or only counts the request in a test.
/// Why:
/// window tests must never open a real keyring dialog on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PromptMode = "production" | "record-only";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PromptMode {
    /// Call the platform keystore prompt on a worker thread.
    Production,
    /// Count the request and do nothing,
    /// for tests on this host.
    RecordOnly,
}

thread_local! {
    /// What:
    /// the UI thread's one notice state,
    /// created with a fresh launch state.
    /// Why:
    /// the decider and prompt guard change only on this thread,
    /// so the cell is leaked once and borrowed directly without a closure.
    static NOTICE: &'static RefCell<NoticeState> = Box::leak(Box::new(RefCell::new(NoticeState {
        ui: AppKeystoreNotices::new(),
        started: Instant::now(),
        prompt_in_flight: false,
        asked_by_person: false,
        retry_sender: None,
    })));
    /// What:
    /// the weak window the notice projection and the track-picked shortcut reach.
    /// Why:
    /// keyboard and menu actions sometimes have no window handle in scope,
    /// and a track pick must clear the last-track line immediately.
    static ACTIVE_WINDOW: &'static RefCell<Option<slint::Weak<AppWindow>>> =
        Box::leak(Box::new(RefCell::new(None)));
    /// What:
    /// an optional test clock that replaces `Instant::elapsed`.
    /// Why:
    /// the tests drive the shared decider's two-second boundaries without sleeping.
    static TEST_CLOCK: &'static Cell<Option<Duration>> = Box::leak(Box::new(Cell::new(None)));
    /// What:
    /// whether prompts are real or only counted by this test thread.
    /// Why:
    /// a window test must not show a real keyring dialog on the workstation.
    static PROMPT_MODE: &'static Cell<PromptMode> =
        Box::leak(Box::new(Cell::new(PromptMode::Production)));
    /// What:
    /// how many prompts this test thread asked for.
    /// Why:
    /// the ask-once tests read this counter.
    static PROMPT_REQUESTS: &'static Cell<u32> = Box::leak(Box::new(Cell::new(0)));
}

/// Return this thread's one notice state cell.
/// What:
///     `notice_cell` clones the leaked thread-local reference.
/// Why:
///     callers borrow the state directly without passing a closure to `LocalKey::with`.
fn notice_cell() -> &'static RefCell<NoticeState> {
    return NOTICE.with(Clone::clone);
}

/// Return this thread's attached-window cell.
/// What:
///     `active_window_cell` clones the leaked thread-local reference.
/// Why:
///     the track-picked path needs the weak window without a closure.
fn active_window_cell() -> &'static RefCell<Option<slint::Weak<AppWindow>>> {
    return ACTIVE_WINDOW.with(Clone::clone);
}

/// Return this thread's optional test clock cell.
/// What:
///     `test_clock_cell` clones the leaked thread-local reference.
/// Why:
///     tests set and read it without a closure.
fn test_clock_cell() -> &'static Cell<Option<Duration>> {
    return TEST_CLOCK.with(Clone::clone);
}

/// Return this thread's prompt-mode cell.
/// What:
///     `prompt_mode_cell` clones the leaked thread-local reference.
/// Why:
///     the prompt path reads the mode without a closure.
fn prompt_mode_cell() -> &'static Cell<PromptMode> {
    return PROMPT_MODE.with(Clone::clone);
}

/// Return this thread's prompt-request counter cell.
/// What:
///     `prompt_requests_cell` clones the leaked thread-local reference.
/// Why:
///     the record-only prompt path increments it without a closure.
fn prompt_requests_cell() -> &'static Cell<u32> {
    return PROMPT_REQUESTS.with(Clone::clone);
}

/// What:
/// `now` gives elapsed time since this launch's notice clock started,
/// or the test clock's value.
/// Why:
/// every decider call takes the same clock the tests can move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = (): Duration => testClock ?? started.elapsed();
/// ```
fn now() -> Duration {
    if let Some(elapsed) = test_clock_cell().get() {
        return elapsed;
    }
    return notice_cell().borrow().started.elapsed();
}

/// What:
/// `attach_window` remembers `app` as the window later notice projections reach.
/// Why:
/// the track-picked call sits in a shared row activation path that carries no window handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attachWindow = (app: AppWindow): void => { activeWindow = new WeakRef(app); };
/// ```
pub(crate) fn attach_window(app: &AppWindow) {
    *active_window_cell().borrow_mut() = Some(app.as_weak());
    // The Unlock of the keyring's line in Settings. `move ||` keeps the weak handle for later presses.
    let weak = app.as_weak();
    app.on_settings_unlock_keyring(move || {
        if let Some(window) = weak.upgrade() {
            unlock_pressed(&window);
        }
    });
}

/// What:
/// `wire` starts a fresh launch state and stores the engine sender for the post-prompt retry.
/// Why:
/// production calls this once after the window and engine exist,
/// before the launch sends its restore or open command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wire = (app: AppWindow, engine: Engine): void => {
///   notice = { ui: new AppKeystoreNotices(), started: now(), promptInFlight: false, retrySender: engine.sender() };
///   attachWindow(app);
/// };
/// ```
pub(crate) fn wire(
    app: &AppWindow,
    engine: &music_player::engine::Engine,
) {
    *notice_cell().borrow_mut() = NoticeState {
        ui: AppKeystoreNotices::new(),
        started: Instant::now(),
        prompt_in_flight: false,
        asked_by_person: false,
        retry_sender: Some(engine.sender()),
    };
    attach_window(app);
}

/// What:
/// `reset_for_test` returns this thread's notice state to a fresh launch with no test clock or prompt override.
/// Why:
/// each window test starts from the same clean state and can move its own clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resetForTest = (): void => {
///   notice = fresh(); testClock = null; promptMode = "production"; promptRequests = 0; activeWindow = null;
/// };
/// ```
#[cfg(test)]
pub(crate) fn reset_for_test() {
    *notice_cell().borrow_mut() = NoticeState {
        ui: AppKeystoreNotices::new(),
        started: Instant::now(),
        prompt_in_flight: false,
        asked_by_person: false,
        retry_sender: None,
    };
    *active_window_cell().borrow_mut() = None;
    test_clock_cell().set(None);
    prompt_mode_cell().set(PromptMode::Production);
    prompt_requests_cell().set(0);
}

/// What:
/// `set_test_clock` puts the test clock at `elapsed` for this thread.
/// Why:
/// tests drive the decider's two-second boundary with durations they choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setTestClock = (elapsed: Duration): void => { testClock = elapsed; };
/// ```
#[cfg(test)]
pub(crate) fn set_test_clock(elapsed: Duration) {
    test_clock_cell().set(Some(elapsed));
}

/// What:
/// `set_prompt_record_only` makes prompt requests be counted instead of opened.
/// Why:
/// window tests must not open a real system keyring prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setPromptRecordOnly = (): void => { promptMode = "record-only"; };
/// ```
#[cfg(test)]
pub(crate) fn set_prompt_record_only() {
    prompt_mode_cell().set(PromptMode::RecordOnly);
}

/// What:
/// `prompt_requests` gives how many prompts this test thread asked for.
/// Why:
/// the ask-once and Unlock tests read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const promptRequests = (): number => promptRequestsCount;
/// ```
#[cfg(test)]
pub(crate) fn prompt_requests() -> u32 {
    return prompt_requests_cell().get();
}

/// What:
/// `step` advances the decider to `at` with an optional event,
/// classifies the current screen rows,
/// and answers the old decision,
/// new decision and whether the system ask was granted.
/// Why:
/// every event,
/// timer tick and row change takes the same path,
/// so the app observes each change exactly once and never duplicates the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = (at: Duration, event: KeystoreNoticeEvent | null) => { /* observe event, rows change, decide */ };
/// ```
fn step(
    at: Duration,
    event: Option<KeystoreNoticeEvent>,
) -> (truepeak_core::KeystoreNoticeDecision, truepeak_core::KeystoreNoticeDecision, bool) {
    let rows: truepeak_core::KeystoreScreenRows = {
        let screen = read_screen();
        let notice = notice_cell().borrow();
        // Rows of a folder that needs no keyring wait for nothing the decider words,
        // and reporting them as measured also ends "Measuring again".
        if notice.ui.levels_need_keyring() {
            screen_rows(&screen, notice.ui.store_open())
        } else {
            truepeak_core::KeystoreScreenRows::Measured
        }
    };
    let mut notice = notice_cell().borrow_mut();
    let old = notice.ui.decision();
    let mut may_ask = false;
    if let Some(incoming_event) = event {
        let decision = notice.ui.observe(incoming_event, at);
        may_ask = may_ask || decision.may_ask_unlock;
    }
    if rows != notice.ui.rows() {
        notice.ui.set_rows(rows);
        let decision = notice.ui.observe(KeystoreNoticeEvent::RowsChanged(rows), at);
        may_ask = may_ask || decision.may_ask_unlock;
    }
    let decision = notice.ui.decide(at);
    may_ask = may_ask || decision.may_ask_unlock;
    return (old, decision, may_ask);
}

/// What:
/// `apply` projects a changed decision and starts the one automatic system ask under test's control.
/// Why:
/// the event,
/// refresh and tick paths share this one response to a decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const apply = (window: &AppWindow, old: Decision, next: Decision, mayAsk: boolean): void => {
///   if (old !== next) project(window);
///   if (mayAsk) startPrompt(window);
/// };
/// ```
fn apply(
    window: &AppWindow,
    old: truepeak_core::KeystoreNoticeDecision,
    next: truepeak_core::KeystoreNoticeDecision,
    may_ask: bool,
) {
    if old != next {
        project(window);
    }
    // The states and events go to the notifier even when the decision did not change: the store may have opened.
    // A closed store holds the waiting state only for a folder that needs it.
    let holds_nothing_back = {
        let notice = notice_cell().borrow();
        notice.ui.store_open() || !notice.ui.levels_need_keyring()
    };
    crate::ui_system_notices::keystore_decision(window, old, next, holds_nothing_back);
    if may_ask {
        start_prompt(window);
    }
}

/// What:
/// `observe_event` feeds one fact at the current clock time and updates the window.
/// Why:
/// engine updates,
/// cache-actor events,
/// the launch restore and the folder walk all end here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observeEvent = (window: AppWindow, event: KeystoreNoticeEvent): void => {
///   const at = now();
///   const [old, next, mayAsk] = step(at, event);
///   apply(window, old, next, mayAsk);
/// };
/// ```
pub(crate) fn observe_event(
    window: &AppWindow,
    event: KeystoreNoticeEvent,
) {
    let at: Duration = now();
    let (old, next, may_ask) = step(at, Some(event));
    apply(window, old, next, may_ask);
}

/// What:
/// `observe_event_at` is `observe_event` with the clock value supplied by a test.
/// Why:
/// the tests drive each notice with a clock they move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observeEventAt = (window: AppWindow, event: KeystoreNoticeEvent, at: Duration): void => {
///   const [old, next, mayAsk] = step(at, event);
///   apply(window, old, next, mayAsk);
/// };
/// ```
#[cfg(test)]
pub(crate) fn observe_event_at(
    window: &AppWindow,
    event: KeystoreNoticeEvent,
    at: Duration,
) {
    let (old, next, may_ask) = step(at, Some(event));
    apply(window, old, next, may_ask);
}

/// What:
/// `refresh` reclassifies the on-screen rows and lets the delayed notices evaluate at the current time.
/// Why:
/// every projection and every timer tick calls this so the notices follow the screen and time without an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refresh = (window: AppWindow): void => {
///   const at = now();
///   const [old, next, mayAsk] = step(at, null);
///   apply(window, old, next, mayAsk);
/// };
/// ```
pub(crate) fn refresh(window: &AppWindow) {
    let at: Duration = now();
    let (old, next, may_ask) = step(at, None);
    apply(window, old, next, may_ask);
}

/// What:
/// `refresh_at` is `refresh` with the clock value supplied by a test.
/// Why:
/// window tests move the clock to the notice boundary and then refresh once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refreshAt = (window: AppWindow, at: Duration): void => {
///   const [old, next, mayAsk] = step(at, null);
///   apply(window, old, next, mayAsk);
/// };
/// ```
#[cfg(test)]
pub(crate) fn refresh_at(
    window: &AppWindow,
    at: Duration,
) {
    let (old, next, may_ask) = step(at, None);
    apply(window, old, next, may_ask);
}

/// What:
/// `tick` lets the delayed notices evaluate at the current time,
/// called by the overlay's repeating timer.
/// Why:
/// a waiting or measuring notice must appear at its two-second boundary even when no update arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tick = (window: AppWindow): void => refresh(window);
/// ```
pub(crate) fn tick(window: &AppWindow) {
    refresh(window);
}

/// What:
/// `launch_folder_reopened` tells the decider the saved folder reopened at launch.
/// Why:
/// the last-track line's shown-when names the launch's reopened folder,
/// which differs from any later folder open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const launchFolderReopened = (window: AppWindow): void => observeEvent(window, { kind: "launchFolderReopened" });
/// ```
pub(crate) fn launch_folder_reopened(window: &AppWindow) {
    observe_event(window, KeystoreNoticeEvent::LaunchFolderReopened);
}

/// What:
/// `set_levels_need_keyring` takes the controller's word on whether the open folder's levels
/// go through the private cache,
/// and brings both keyring notices in line with it.
/// Why:
/// a folder that holds its levels itself needs no keyring,
/// whatever the keyring answered for another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setLevelsNeedKeyring = (window: AppWindow, needed: boolean): void => { ... };
/// ```
pub(crate) fn set_levels_need_keyring(
    window: &AppWindow,
    needed: bool,
) {
    let old = {
        let mut notice = notice_cell().borrow_mut();
        if notice.ui.levels_need_keyring() == needed {
            return;
        }
        let shown = notice.ui.decision();
        notice.ui.set_levels_need_keyring(needed);
        shown
    };
    let (_, next, may_ask) = step(now(), None);
    apply(window, old, next, may_ask);
}

/// What:
/// `another_folder_opened` drops what the decider timed for the folder that was open.
/// Why:
/// "Measuring again" is about the folder whose rows were being measured when the cache started anew,
/// so it must not come for the next folder.
/// Reporting measured rows is the decider's own way of dropping it,
/// and the next step reports the screen's rows again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anotherFolderOpened = (window: AppWindow): void => observeEvent(window, { kind: "rowsChanged", rows: "measured" });
/// ```
pub(crate) fn another_folder_opened(window: &AppWindow) {
    notice_cell()
        .borrow_mut()
        .ui
        .set_rows(truepeak_core::KeystoreScreenRows::Measured);
    observe_event(
        window,
        KeystoreNoticeEvent::RowsChanged(truepeak_core::KeystoreScreenRows::Measured),
    );
}

/// What:
/// `note_track_picked` tells the decider the person picked a track and clears the last-track line.
/// Why:
/// the pick comes from a shared row-activation path that has no window handle,
/// so the projection reaches the attached window if one exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteTrackPicked = (): void => {
///   const at = now();
///   const [old, next, mayAsk] = step(at, { kind: "trackPicked" });
///   const window = activeWindow?.deref();
///   if (window) apply(window, old, next, mayAsk);
/// };
/// ```
pub(crate) fn note_track_picked() {
    let at: Duration = now();
    let (old, next, may_ask) = step(at, Some(KeystoreNoticeEvent::TrackPicked));
    let window: Option<AppWindow> = active_window_cell()
        .borrow()
        .as_ref()
        .and_then(slint::Weak::upgrade);
    if let Some(active) = window {
        apply(&active, old, next, may_ask);
    }
}

/// What:
/// `settings_notice_text` gives the Settings-only no-keystore line,
/// or empty when it does not show.
/// Why:
/// the Settings page has its own line for that notice and never puts it in the overlay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingsNotice = (): string => settingsNoticeText(decision);
/// ```
pub(crate) fn settings_notice_text() -> String {
    let decision = notice_cell().borrow().ui.decision();
    return settings_notice_line(decision);
}

/// What:
/// `project` redraws the overlay cards and the Settings line from the current decision.
/// Why:
/// both surfaces read the same decision,
/// so a notice appears and goes in both together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const project = (window: AppWindow): void => {
///   uiOverlays.project(window);
///   uiSettings.projectPages(window);
/// };
/// ```
pub(crate) fn project(window: &AppWindow) {
    crate::ui_overlays::project(window);
    crate::ui_settings::project_pages(window);
}

/// What:
/// `unlock_pressed` lets the system ask the person after the notice's Unlock button was pressed.
/// Why:
/// the button is always allowed to ask,
/// even after the automatic ask was used or dismissed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unlockPressed = (window: AppWindow): void => startPrompt(window);
/// ```
pub(crate) fn unlock_pressed(window: &AppWindow) {
    notice_cell().borrow_mut().asked_by_person = true;
    start_prompt(window);
}

/// What:
/// `start_prompt` starts one system unlock request unless one is already waiting,
/// or counts it instead in a test thread.
/// Why:
/// the decider's permission and the Unlock button both need the same off-UI-thread prompt,
/// and only one prompt should wait on the person at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startPrompt = (window: AppWindow): void => {
///   if (promptMode === "record-only") { promptRequests++; return; }
///   if (promptInFlight) return;
///   promptInFlight = true;
///   spawnWorker(() => {
///     const outcome = promptUnlock();
///     postToUiThread(() => promptFinished(window, outcome));
///   });
/// };
/// ```
fn start_prompt(window: &AppWindow) {
    if prompt_mode_cell().get() == PromptMode::RecordOnly {
        let count = prompt_requests_cell().get();
        prompt_requests_cell().set(count.saturating_add(1));
        return;
    }
    let already_running = {
        let mut notice = notice_cell().borrow_mut();
        if notice.prompt_in_flight {
            true
        } else {
            notice.prompt_in_flight = true;
            false
        }
    };
    if already_running {
        return;
    }
    let weak: slint::Weak<AppWindow> = window.as_weak();
    let spawned = thread::Builder::new()
        .name("keystore-unlock-prompt".to_string())
        .spawn(move || {
            let outcome: KeystorePromptResult = prompt_unlock();
            let _ = slint::invoke_from_event_loop(move || match weak.upgrade() {
                Some(found_window) => prompt_finished(&found_window, outcome),
                None => {
                    notice_cell().borrow_mut().prompt_in_flight = false;
                }
            });
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "could not start the keystore unlock prompt worker");
        notice_cell().borrow_mut().prompt_in_flight = false;
    }
}

/// What:
/// `unlock_failure_text` words an unlock that did not open the keyring,
/// or `None` when it did.
///     `Option<String>` is a text or nothing.
/// Why:
/// a lost secret is no failure of the unlock:
/// the keyring opened and the measuring starts again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unlockFailureText = (outcome: KeystorePromptResult): string | undefined => ...;
/// ```
fn unlock_failure_text(outcome: KeystorePromptResult) -> Option<String> {
    let word = crate::keystore_notices_model::keystore_word();
    // `match` picks by the kind of outcome.
    return match outcome {
        // `Some` is the present case; `|` means either pattern.
        KeystorePromptResult::Dismissed
        | KeystorePromptResult::Answered(KeystoreAnswer::NeedsYou) => {
            Some(format!("Your {word} is still locked"))
        }
        KeystorePromptResult::Answered(KeystoreAnswer::Unreachable) => {
            Some(format!("Your {word} isn't answering"))
        }
        // `None` is the absent case.
        KeystorePromptResult::Answered(KeystoreAnswer::Opened(_) | KeystoreAnswer::Lost) => None,
    };
}

/// What:
/// `prompt_finished` clears the prompt guard and feeds its result back to the decider.
/// Why:
/// a completed prompt yields a keystore answer;
/// a dismissed one forbids another automatic ask this launch;
/// an opened secret also asks the engine to retry the cache actor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const promptFinished = (window: AppWindow, outcome: KeystorePromptResult): void => {
///   promptInFlight = false;
///   if (outcome.kind === "dismissed") { observeEvent(window, { kind: "promptDismissed" }); return; }
///   observeEvent(window, { kind: "keystoreAnswered", answer: outcome.answer });
///   if (outcome.answer.kind === "opened") retrySender?.send({ kind: "retryKeystoreUnlock" });
/// };
/// ```
pub(crate) fn prompt_finished(
    window: &AppWindow,
    outcome: KeystorePromptResult,
) {
    let asked_by_person = {
        // `let mut` borrows the state to change it; the borrow ends with this block.
        let mut notice = notice_cell().borrow_mut();
        notice.prompt_in_flight = false;
        // What:     `std::mem::take` returns the flag and leaves `false`.
        // Why:      One request is answered once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asked = this.askedByPerson; this.askedByPerson = false;
        // ```
        std::mem::take(&mut notice.asked_by_person)
    };
    // What the person just asked for and did not get is answered in the window (D148).
    if asked_by_person && let Some(text) = unlock_failure_text(outcome) {
        crate::ui_overlays::show_notice(window, &text);
    }
    match outcome {
        KeystorePromptResult::Dismissed => {
            observe_event(window, KeystoreNoticeEvent::PromptDismissed);
        }
        KeystorePromptResult::Answered(answer) => {
            let opened = matches!(answer, KeystoreAnswer::Opened(_));
            observe_event(window, KeystoreNoticeEvent::KeystoreAnswered(answer));
            if opened {
                let sender = notice_cell().borrow().retry_sender.clone();
                if let Some(retry_sender) = sender {
                    retry_sender.send(Command::RetryKeystoreUnlock);
                }
            }
        }
    }
}

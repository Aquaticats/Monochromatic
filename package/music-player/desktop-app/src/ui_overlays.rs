//! Window binding for the feedback messages and the first-run pane.
//!
//! What:
//! `wire` registers the feedback dismiss and action callbacks and the first-run button,
//! and starts the expiry timer;
//! `show_error` and `show_undo` add messages from other modules.
//! Why:
//! the feedback queue is a pure value (`feedback.rs`);
//! this module owns the one copy and its timer.

/// Imports the cell type that holds the overlay state on the window thread.
use std::cell::RefCell;
/// Imports the path type that names a trashed file.
use std::path::PathBuf;
/// Imports the shared ownership type that shares the engine with the callbacks.
use std::rc::Rc;
/// Imports the duration and instant types that time the message expiry.
use std::time::{
    Duration,
    Instant,
};

/// Imports the engine that receives the commands.
use music_player::engine::Engine;
/// Imports the feedback kinds,
/// messages and queue that the overlays show.
use music_player::feedback::{
    FeedbackKind,
    FeedbackMessage,
    FeedbackQueue,
};
/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// Imports the file error type.
use crate::ui_files::FileActionError;
/// Imports the pure models of the overlays.
use crate::ui_overlays_model::{
    Hold,
    first_run_view,
    visible_time_ms,
};
/// Imports the one model that carries the overlay's rows to the window.
use crate::ui_overlays_rows::{
    feedback_items,
    publish_feedback_rows,
};
/// Imports the model builder and the state reader of the screen.
use crate::ui_screen::{
    read_state,
};
/// Imports the window the overlay is drawn in.
use crate::AppWindow;

/// What:
/// `OverlayState` is the feedback queue,
/// its id counter and the Undo targets it can still restore.
/// Why:
/// one copy on the UI thread keeps message ids unique and lets Undo find its file.
struct OverlayState {
    /// The visible feedback messages.
    queue: FeedbackQueue,
    /// Counter that makes every message id unique.
    next_id: u64,
    /// Undo messages and the path each one restores.
    undo_targets: Vec<(String, PathBuf)>,
}

thread_local! {
    /// What:
    /// the UI thread's feedback state.
    /// Why:
    /// messages are added and expired only on the event-loop thread.
    static OVERLAYS: &'static RefCell<OverlayState> = Box::leak(Box::new(RefCell::new(OverlayState {
        queue: FeedbackQueue::EMPTY,
        next_id: 0,
        undo_targets: Vec::new(),
    })));
    /// What:
    /// the repeating timer that expires feedback messages;
    /// kept alive for the window's lifetime.
    static EXPIRY_TIMER: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
    /// What:
    /// the moment the feedback clock started.
    /// Why:
    /// `FeedbackQueue` takes millisecond timestamps,
    /// so every call uses this origin.
    static CLOCK_START: Instant = Instant::now();
}

/// What:
/// `overlays` returns this thread's overlay state cell.
/// Why:
/// the cell is leaked once per thread,
/// so it outlives every borrow,
/// so each function borrows it directly instead of passing a closure to `LocalKey::with`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overlays = (): Cell<OverlayState> => OVERLAYS;
/// ```
fn overlays() -> &'static RefCell<OverlayState> {
    return OVERLAYS.with(Clone::clone);
}

/// What:
/// `now_ms` gives the feedback clock in milliseconds since the first feedback call.
/// Why:
/// the queue compares timestamps,
/// so the origin only has to be stable.
fn now_ms() -> i64 {
    return i64::try_from(CLOCK_START.with(Instant::elapsed).as_millis()).unwrap_or(i64::MAX);
}

/// What:
/// `add_message` shows one message for the time its text and `hold` call for,
/// and returns its id,
/// or logs the refusal and returns None when the queue rejects its text.
/// Why:
/// every feedback path goes through this,
/// so ids and timestamps stay consistent;
/// a long message or one with an action stays longer than the fixed 4 s the queue would give it.
fn add_message(
    kind: FeedbackKind,
    text: &str,
    hold: Hold,
    action_label: Option<&str>,
    undo_path: Option<PathBuf>,
) -> Option<String> {
    let mut state = overlays().borrow_mut();
    state.next_id += 1;
    let prefix = match kind {
        FeedbackKind::Undo => "undo",
        FeedbackKind::Notice => "notice",
        FeedbackKind::Error => "error",
    };
    let id = format!("{prefix}-{}", state.next_id);
    let message = match FeedbackMessage::new(&id, text, kind, action_label) {
        Ok(message) => message,
        Err(error) => {
            // The text is not logged: it can name a file. The id, kind and length explain the refusal.
            tracing::warn!(
                id = %id,
                ?kind,
                text_length = text.len(),
                %error,
                "feedback message rejected"
            );
            return None;
        }
    };
    let duration_ms = visible_time_ms(text, hold);
    state.queue = match state.queue.show_for(message, now_ms(), duration_ms) {
        Ok(queue) => queue,
        Err(error) => {
            tracing::warn!(%error, duration_ms, "feedback duration rejected");
            return None;
        }
    };
    if let Some(path) = undo_path {
        state.undo_targets.push((id.clone(), path));
    }
    // The text is not logged: it can name a file. The id and kind show that a message appeared.
    tracing::info!(id = %id, kind = ?kind, duration_ms, "feedback message shown in the window");
    return Some(id);
}

/// What:
/// `first_message_expires_in_ms` gives how long the oldest visible message still has to stay,
/// or None with no message.
/// Why:
/// the window tests check how long each kind of message is meant to stay without waiting for it to expire.
#[cfg(test)]
pub(crate) fn first_message_expires_in_ms() -> Option<i64> {
    let expiry = overlays().borrow().queue.next_expiry_ms()?;
    return Some(expiry - now_ms());
}

/// What:
/// `show_error` shows an error message with the failure text.
/// Why:
/// a failed file action must be reported instead of looking successful.
pub(crate) fn show_error(
    window: &AppWindow,
    text: &str,
) {
    add_message(FeedbackKind::Error, text, Hold::Brief, None, None);
    project(window);
}

/// What:
/// `show_file_error` shows the text of a file action failure.
/// Why:
/// the error variants already name the detail in plain words.
pub(crate) fn show_file_error(
    window: &AppWindow,
    error: &FileActionError,
) {
    // The message cuts a long name or detail in the middle, so the whole of it is kept here.
    tracing::warn!(?error, "a file action failed");
    show_error(window, &error.to_string());
}

/// What:
/// `show_undo` shows the message that restores `path` from the trash,
/// with an Undo action.
/// Why:
/// D8 offers Undo for Move to trash;
/// the target path is kept so Undo can find the trashed copy.
pub(crate) fn show_undo(
    window: &AppWindow,
    text: &str,
    path: PathBuf,
) {
    add_message(
        FeedbackKind::Undo,
        text,
        Hold::Long,
        Some("Undo"),
        Some(path),
    );
    project(window);
}

/// What:
/// `offered_undo` names the message on the screen whose `Undo` can run,
/// or `None` when there is none.
/// Why:
/// D163 binds the Undo chord only while that message is there,
/// so the keyboard reads the same queue and targets the button reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offeredUndo = (): string | null => queue.visible().find(m => undoTargets.has(m.id))?.id ?? null;
/// ```
pub(crate) fn offered_undo() -> Option<String> {
    let state = overlays().borrow();
    for message in state.queue.visible() {
        for target in state.undo_targets.iter() {
            if target.0 == message.id() {
                return Some(message.id().to_string());
            }
        }
    }
    return None;
}

/// What:
/// `show_notice` shows a plain message with no action.
/// Why:
/// a keyboard action such as Copy filename reports its result as a message;
/// this is a plain brief message,
/// named for what it is used for.
pub(crate) fn show_notice(
    window: &AppWindow,
    text: &str,
) {
    add_message(FeedbackKind::Notice, text, Hold::Brief, None, None);
    project(window);
}

/// What:
/// `dismiss` removes the message with `id` and its Undo target.
/// Why:
/// a dismissed or acted-on message must not stay visible or restorable.
fn dismiss(id: &str) {
    let mut state = overlays().borrow_mut();
    state.queue = state.queue.dismiss(id);
    let mut kept_targets: Vec<(String, PathBuf)> = Vec::new();
    for target in state.undo_targets.drain(..) {
        if target.0 != id {
            kept_targets.push(target);
        }
    }
    state.undo_targets = kept_targets;
}

/// What:
/// `take_undo_target` removes and returns the path that the Undo message `id` restores.
/// Why:
/// an Undo can run once,
/// so the target leaves the list when it is taken.
fn take_undo_target(id: &str) -> Option<PathBuf> {
    let mut state = overlays().borrow_mut();
    let mut found: Option<usize> = None;
    for (at, target) in state.undo_targets.iter().enumerate() {
        if target.0 == id {
            found = Some(at);
            break;
        }
    }
    let position = found?;
    return Some(state.undo_targets.remove(position).1);
}

/// What:
/// `set_pill_in_use` stops or restarts the visible time of the message `id`.
/// Why:
/// the overlay reports the pointer over the pill or keyboard focus inside it,
/// and D8's 2026-12-04 amendment keeps the pill while the user is on it
/// and gives it the whole visible time again once both have left.
fn set_pill_in_use(
    id: &str,
    in_use: bool,
) {
    let mut state = overlays().borrow_mut();
    state.queue = if in_use {
        state.queue.hold(id)
    } else {
        state.queue.release(id, now_ms())
    };
}

/// What:
/// `expire` drops messages whose time has run out,
/// and reprojects when any were removed.
/// Why:
/// the timer calls this periodically,
/// so messages leave without a user action;
/// a message the user is on is kept by the queue itself.
fn expire(window: &AppWindow) {
    let changed = {
        let mut state = overlays().borrow_mut();
        let before = state.queue.visible().len();
        state.queue = state.queue.expire(now_ms());
        let remaining = state.queue.visible();
        let mut ids: Vec<String> = Vec::with_capacity(remaining.len());
        for message in &remaining {
            ids.push(message.id().to_string());
        }
        let mut kept_targets: Vec<(String, PathBuf)> = Vec::new();
        for target in state.undo_targets.drain(..) {
            if ids.contains(&target.0) {
                kept_targets.push(target);
            }
        }
        state.undo_targets = kept_targets;
        before != remaining.len()
    };
    if changed {
        project(window);
    }
}

/// What:
/// `project` pushes the feedback rows and the first-run pane to the window.
/// Why:
/// both sit above the track area,
/// so they are projected from the same state read.
pub(crate) fn project(window: &AppWindow) {
    let mut items = feedback_items(&overlays().borrow().queue);
    // What the system's question about notifications is for leads the messages while it waits (D170).
    if let Some(reason) = crate::ui_notification_reason::item() {
        items.insert(0, reason);
    }
    publish_feedback_rows(window, items);
    let first_run = read_state(first_run_view);
    window.set_first_run_state(if first_run.is_some() { 1 } else { 0 });
    if let Some(view) = first_run {
        window.set_first_run_title(view.title.as_str().into());
        window.set_first_run_body(view.body.as_str().into());
        window.set_first_run_primary_label(view.primary_label.as_str().into());
    }
}

/// What:
/// `remember_pill_in_use` forwards the window's pill hold report to the overlay state.
/// Why:
/// the pill's timer stops while the pointer is on it and restarts when the pointer leaves;
/// the callback captures no state,
/// so it is a named function instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberPillInUse = (id: string, inUse: boolean) => setPillInUse(id, inUse);
/// ```
fn remember_pill_in_use(
    id: slint::SharedString,
    in_use: bool,
) {
    set_pill_in_use(id.as_str(), in_use);
}

/// What:
/// `wire_pill_hold` registers the overlay's report that the user is on the pill.
/// Why:
/// the report stops and restarts the pill's visible time,
/// and it is wired on its own so a window test can register it without an engine.
pub(crate) fn wire_pill_hold(app: &AppWindow) {
    app.on_feedback_pill_in_use(remember_pill_in_use);
}

/// What:
/// `wire_messages` registers what a message's controls and its holding ask for.
/// Why:
/// none of it needs the engine,
/// so a window test registers what the application does.
pub(crate) fn wire_messages(app: &AppWindow) {
    let dismiss_weak = app.as_weak();
    app.on_feedback_dismiss(move |id| {
        if let Some(window) = dismiss_weak.upgrade() {
            dismiss(id.as_str());
            if id.as_str() == crate::ui_notification_reason::REASON_ID {
                crate::ui_notification_reason::take_away(&window);
            }
            project(&window);
        }
    });
    let action_weak = app.as_weak();
    app.on_feedback_action(move |id| {
        if let Some(window) = action_weak.upgrade() {
            run_feedback_action(&window, id.as_str());
        }
    });
    wire_pill_hold(app);
}

/// What:
/// `wire` registers the feedback,
/// first-run and expiry behaviour on the window.
/// Why:
/// the first-run button opens the folder dialog (D10 wording),
/// and Undo restores from the trash.
pub(crate) fn wire(
    app: &AppWindow,
    engine: &Rc<Engine>,
) {
    wire_messages(app);
    let primary_sender = engine.sender();
    app.on_first_run_primary(move || {
        crate::ui_wire::open_folder_dialog(primary_sender.clone());
    });
    start_expiry_timer(app);
}

/// What:
/// `run_feedback_action` runs the action of the message `id`;
/// only Undo has one.
/// Why:
/// Undo asks for the trashed file back on the trash thread;
/// a failed restore is reported as its own error when the answer comes.
pub(crate) fn run_feedback_action(
    window: &AppWindow,
    id: &str,
) {
    let Some(path) = take_undo_target(id) else {
        dismiss(id);
        project(window);
        return;
    };
    dismiss(id);
    project(window);
    crate::ui_trash::ask_to_put_back(window, &path);
}

/// What:
/// `start_expiry_timer` runs `expire` every quarter second for the window's lifetime.
/// Why:
/// a repeating timer is simpler than scheduling one timer per message,
/// and the queue is small.
fn start_expiry_timer(app: &AppWindow) {
    let timer = slint::Timer::default();
    let tick_weak = app.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(250),
        move || {
            if let Some(window) = tick_weak.upgrade() {
                crate::keystore_notices::tick(&window);
                crate::ui_notification_reason::expire(&window, Instant::now());
                expire(&window);
            }
        },
    );
    EXPIRY_TIMER.set(Some(timer));
}

/// Unit tests of `ui_overlays`,
/// in the sidecar file `ui_overlays_tests.rs`.
/// Role of the module:
/// window binding for the feedback messages and the first-run pane.
#[cfg(test)]
#[path = "ui_overlays_tests.rs"]
mod tests;

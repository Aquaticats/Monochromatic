//! What:
//!     Starts the Slint pop-up window for one question and runs its event loop
//!     until one answer exists.
//! Why:
//!     This is the Windows-only glue between the pure state machine and the compiled Slint windows,
//!     timers and Win32 placement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runPopup(question: Question): Answer
//! ```

/// Import the duration type for the countdown and placement timers.
/// What:
///     `std::time::Duration` is a span of time;
/// one second drives the countdown
///     and ten milliseconds waits for Slint to create a window.
/// Why:
///     Slint timers take this type for their interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Duration } from 'node:timers';
/// ```
use std::time::Duration;

/// Import `Rc` for sharing one application record with every callback.
/// What:
///     `std::rc::Rc` is a single-threaded reference-counted pointer.
/// Why:
///     Slint callbacks and timers each need a handle to the same shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a ref-counted shared object
/// ```
use std::rc::Rc;

/// Import Slint's backend selector,
/// component-handle trait,
/// timer and timer mode.
/// What:
///     `BackendSelector` installs the winit backend with the never-active window hook,
/// `ComponentHandle` shows and hides components,
/// and `Timer`/`TimerMode` run the one-second countdown.
/// Why:
///     The pop-up must never become active and must count down thirty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BackendSelector, ComponentHandle, Timer, TimerMode } from 'slint';
/// ```
use slint::{
    BackendSelector,
    ComponentHandle,
    Timer,
    TimerMode,
};

/// Import the winit window attributes extension trait.
/// What:
///     `WindowAttributesExtWindows::with_skip_taskbar` keeps the window out of the taskbar,
/// and `with_active(false)` asks winit to show it without activation.
/// Why:
///     Both settings must be in the attributes before Slint creates any window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowAttributesExtWindows } from 'slint/winit_030/winit/platform/windows';
/// ```
use slint::winit_030::winit::platform::windows::WindowAttributesExtWindows;

/// Import the answer type this function returns.
/// What:
///     `crate::answer::Answer` is the plain answer value printed by main.
/// Why:
///     The answer slot holds this type until the event loop ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer } from './answer';
/// ```
use crate::answer::Answer;

/// Import the window start-up error type.
/// What:
///     `crate::app_error::AppError` is the one error type for window failures.
/// Why:
///     Main converts it into the distinct window-failed exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppError } from './app_error';
/// ```
use crate::app_error::AppError;

/// Import the parsed question type.
/// What:
///     `crate::question::Question` is the one question the service sent.
/// Why:
///     The state machine and window properties are built from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from './question';
/// ```
use crate::question::Question;

/// Import the window start-up and event-loop failure sentences from rule core.
/// What:
///     `wfwc_rule_core::pop_up_text` holds the window start-up and event-loop failure sentences.
/// Why:
///     `run` and `finish_shared` return or print these shared sentences when Slint fails to start,
///     create shows or runs the window,
///     so a start-up failure names the step that failed in the owner's wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// Import the pure state machine.
/// What:
///     `crate::prompt_state::PromptState` holds the selected scope,
/// time,
///     countdown and open list.
/// Why:
///     The window is created around one initial state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptState } from './prompt_state';
/// ```
use crate::prompt_state::PromptState;

/// Import the display text builders used in the window title.
/// What:
///     `crate::display_text` holds `clean_display_text` and `message_sentence`,
///     which turn the question's name and connection into the words a person reads.
/// Why:
///     The title carries the question's words so a test can read what the window shows
///     through Windows' own list of windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clean_display_text, message_sentence } from './display_text';
/// ```
use crate::display_text::{
    clean_display_text,
    message_sentence,
};

/// Import the shared screen margin for the main placement retry.
/// What:
///     `crate::layout::SCREEN_MARGIN` is the logical gap from work-area edges.
/// Why:
///     The after-creation placement uses the same gap as the initial position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCREEN_MARGIN } from './layout';
/// ```
use crate::layout::SCREEN_MARGIN;

/// Import the Windows dark-mode reader.
/// What:
///     `crate::system_theme::system_dark_mode` reads Windows' app-theme setting.
/// Why:
///     The first painted frame uses the current light or dark colors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { system_dark_mode } from './system_theme';
/// ```
use crate::system_theme::system_dark_mode;

/// Import the Win32 placement entry points used for the main window.
/// What:
///     `crate::window_placement` gives the initial corner,
/// DPI scale and the after-creation style-and-position call.
/// Why:
///     The main window must sit in the bottom-right corner and never activate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { become_dpi_aware, initial_main_position, place_main_window, system_scale_factor } from './window_placement';
/// ```
use crate::window_placement::{
    become_dpi_aware,
    initial_main_position,
    place_main_window,
    system_scale_factor,
};

/// What:
///     `mod slint_generated` contains the Rust bindings compiled from `ui/pop-up.slint`.
/// Why:
///     Slint generates implicit returns and shadowed bindings that the crate's lint policy denies,
///     so the generated code is isolated in this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // generated component module
/// ```
#[allow(
    clippy::implicit_return,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]
mod slint_generated {
    // What: Include the generated component code at this point in the crate.
    // Why: The compiled markup defines `PopUp`, `ChoiceList` and `Theme` here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // include generated components
    // ```
    slint::include_modules!();
}

/// What:
///     `pub(crate) use slint_generated::{ChoiceList, PopUp}` re-exports the two window component types.
/// Why:
///     The shared record,
///     list and property modules name these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ChoiceList, PopUp } from './slint_generated';
/// ```
pub(crate) use slint_generated::{
    ChoiceList,
    PopUp,
};

/// What:
///     `#[path = "shared.rs"] pub(crate) mod shared;` declares the shared application record.
/// Why:
///     Callbacks and windows read the same state and answer slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as shared from './shared';
/// ```
#[path = "shared.rs"]
pub(crate) mod shared;

/// What:
///     `#[path = "app_props.rs"] pub(crate) mod props;` declares the property publisher.
/// Why:
///     The window properties are filled from cleaned strings and state labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as props from './app_props';
/// ```
#[path = "app_props.rs"]
pub(crate) mod props;

/// What:
///     `#[path = "app_list.rs"] pub(crate) mod list;` declares the choice list window manager.
/// Why:
///     The two choice lists are separate never-active windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as list from './app_list';
/// ```
#[path = "app_list.rs"]
pub(crate) mod list;

/// What:
///     `#[path = "app_callbacks.rs"] pub(crate) mod callbacks;` declares the click,
///     close and timer callbacks.
/// Why:
///     Every input and countdown path changes the shared state through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as callbacks from './app_callbacks';
/// ```
#[path = "app_callbacks.rs"]
pub(crate) mod callbacks;

/// What:
///     `const PLACEMENT_RETRY_MS: u64` is the short timer wait before retrying the
///     main window's Win32 style and exact placement.
/// Why:
///     Slint creates the window on the next event-loop turn;
///     ten milliseconds is enough for that turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEMENT_RETRY_MS = 10;
/// ```
const PLACEMENT_RETRY_MS: u64 = 10;

/// What:
///     `const PLACEMENT_RETRY_LIMIT: u32` bounds the main placement retries so a missing window cannot retry forever.
/// Why:
///     Three seconds of retries gives a busy machine time to create the window,
///     and a window that never appears then ends with an error instead of a countdown answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEMENT_RETRY_LIMIT = 300;
/// ```
const PLACEMENT_RETRY_LIMIT: u32 = 300;

/// What:
///     `const READINESS_TICK_MS: u64` is how often the action buttons' ready look is refreshed.
/// Why:
///     The quiet appearance must light up soon after the settle and rest times pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READINESS_TICK_MS = 50;
/// ```
const READINESS_TICK_MS: u64 = 50;

/// What:
///     `fn run_popup(question: Question) -> Result<Answer, AppError>` shows the
///     pop-up for one question and returns the one answer that finished it.
/// Why:
///     Main only needs the answer or a start-up error;
///     the event loop and window details stay here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPopup(question: Question): Answer
/// ```
pub(crate) fn run_popup(question: Question) -> Result<Answer, AppError> {
    // TEMP PHASES: record elapsed microseconds at each start step, printed after the loop ends.
    let phase_started = std::time::Instant::now();
    let mut phases: Vec<(&'static str, u128)> = Vec::new();
    // What: Tell Windows this process works in real physical pixels.
    // Why: The corner position and scale factor must be exact at 100, 150 and
    //      200 percent scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // becomeDpiAware();
    // ```
    become_dpi_aware();
    // What: Read the primary display's scale factor.
    // Why: The initial position before window creation multiplies by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scale = systemScaleFactor();
    // ```
    let scale = system_scale_factor();
    // What: Select the winit backend with a window hook that never activates.
    // Why: The hook runs for both the main window and the choice list windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // BackendSelector.new()
    //   .withWinitWindowAttributesHook(a => a.withActive(false).withSkipTaskbar(true))
    //   .select();
    // ```
    let selector = BackendSelector::new().with_winit_window_attributes_hook(|attributes| {
        // What: Return attributes marked inactive and hidden from the taskbar.
        // Why: Winit then shows every window with SW_SHOWNOACTIVATE and no taskbar
        //      button.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return attributes.withActive(false).withSkipTaskbar(true);
        // ```
        return attributes.with_active(false).with_skip_taskbar(true);
    });
    // What: Install the backend and turn a failure into our error type.
    // Why: Without a backend no window can open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // selector.select().mapErr(e => new AppError(e));
    // ```
    if let Err(error) = selector.select() {
        // What: Report why the Slint backend could not start.
        // Why: Main exits with the window-failed code and no answer line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new AppError(`cannot start the Slint backend: ${error}`);
        // ```
        let detail = error.to_string();
        let reason = pop_up_text::slint_backend_start_error(&detail);
        // What: Return the wrapped start-up failure.
        // Why: The caller prints the sentence to standard error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(reason);
        // ```
        return Err(AppError::new(&reason));
    }
    phases.push(("backend", phase_started.elapsed().as_micros()));
    // What: Build the unique window titles from this process number.
    // Why: Win32 placement finds each window by a title no other instance shares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = process.pid;
    // const popupTitle = `wfwc ${pid}`;
    // const listTitle = `wfwc choice ${pid}`;
    // ```
    let process_number = std::process::id();
    // What: Name the main window uniquely for this process.
    // Why: FindWindowW matches the exact title when styling and placing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const popupTitle = `wfwc ${processNumber}`;
    // ```
    let popup_title = format!(
        "wfwc {process_number} | {} | {}",
        clean_display_text(&question.name),
        message_sentence(&question.connection),
    );
    // What: Name the choice list window uniquely for this process.
    // Why: Both windows need different handles for separate placement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listTitle = `wfwc choice ${processNumber}`;
    // ```
    let list_title = format!("wfwc choice {process_number}");
    // What: Create the compiled pop-up component.
    // Why: Slint builds the window from the markup when the component is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const popup = PopUp.new();
    // ```
    let popup = match PopUp::new() {
        // What: Keep the created component.
        // Why: Properties and callbacks attach to it next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Ok(value) => value,
        // What: Report why the pop-up component could not be created.
        // Why: No window means no answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(error) => return Err(new AppError(`cannot create the pop-up: ${error}`));
        // ```
        Err(error) => {
            // What: Format the component creation failure.
            // Why: The service log needs the platform reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reason = `cannot create the pop-up: ${error}`;
            // ```
            let detail = error.to_string();
            let reason = pop_up_text::pop_up_create_error(&detail);
            // What: Return the pop-up creation failure as an `AppError`.
            // Why: Main exits without printing an answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err(new AppError(reason));
            // ```
            return Err(AppError::new(&reason));
        }
    };
    // What: Set the main window's unique title before showing it.
    // Why: Placement searches by this exact title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // popup.windowTitle = popupTitle;
    // ```
    phases.push(("component", phase_started.elapsed().as_micros()));
    popup.set_window_title(popup_title.clone().into());
    // What: Create the initial prompt state from the question.
    // Why: Every default choice and the countdown live in the state machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prompt = new PromptState(question);
    // ```
    let prompt = PromptState::new(question);
    // What: Read Windows' current light or dark app setting.
    // Why: The windows must start with the colors matching Windows' mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dark = systemDarkMode();
    // ```
    let dark = system_dark_mode();
    phases.push(("theme", phase_started.elapsed().as_micros()));
    // What: Build the shared record used by all callbacks.
    // Why: Callbacks, list windows and the timer need one shared state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = new Shared(popup, popupTitle, listTitle, prompt);
    // ```
    let shared = Rc::new(shared::Shared::new(
        &popup,
        popup_title,
        list_title,
        prompt,
        dark,
    ));
    // What: Fill every display property from the cleaned question and defaults.
    // Why: The first painted frame must already show all words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishInitial(shared);
    // ```
    phases.push(("shared", phase_started.elapsed().as_micros()));
    props::publish_initial(&shared);
    // What: Apply the initial light or dark setting to the window.
    // Why: The markup reads this flag before the first paint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishTheme(shared);
    // ```
    props::publish_theme(&shared);
    phases.push(("props", phase_started.elapsed().as_micros()));
    // What: Attach the click and close callbacks to the window.
    // Why: Input must reach the state machine as soon as the window appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // attach(shared);
    // ```
    callbacks::attach(&shared);
    phases.push(("callbacks", phase_started.elapsed().as_micros()));
    // What: Compute the bottom-right corner before Slint creates the window.
    // Why: Winit applies a stored position at creation, so there is no flash at
    //      another corner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corner = initialMainPosition(scale);
    // ```
    let corner = initial_main_position(scale);
    // What: Store the corner position on the window when it was computed.
    // Why: The first frame then appears above the taskbar in the corner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (corner) popup.window().setPosition(corner.x, corner.y);
    // ```
    if let Some((x, y)) = corner {
        // What: Give Slint the physical corner position.
        // Why: The window is created at this spot on the primary screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // popup.window().setPosition(x, y);
        // ```
        popup
            .window()
            .set_position(slint::PhysicalPosition::new(x, y));
    }
    // What: Show the main window without activating it.
    // Why: The pop-up must appear on screen while the foreground stays wherever
    //      the person was typing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // popup.show();
    // ```
    phases.push(("position", phase_started.elapsed().as_micros()));
    if let Err(error) = popup.show() {
        // What: Format the show failure.
        // Why: The caller reports a window-failed exit code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = `cannot show the pop-up: ${error}`;
        // ```
        let detail = error.to_string();
        let reason = pop_up_text::pop_up_show_error(&detail);
        // What: Return the window show failure as an `AppError`.
        // Why: No answer line is printed when the window never shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(new AppError(reason));
        // ```
        return Err(AppError::new(&reason));
    }
    // What: Apply the theme again after the window is shown.
    // Why: The first painted frame must already use the dark or light colors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishTheme(shared);
    // ```
    phases.push(("shown", phase_started.elapsed().as_micros()));
    props::publish_theme(&shared);
    // What: Convert the logical screen margin to physical pixels.
    // Why: The after-creation placement works in physical screen pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marginPx = Math.round(12 * scale);
    // ```
    let margin_px = (SCREEN_MARGIN as f32 * scale).round() as i32;
    // What: Schedule the style and exact placement for after window creation.
    // Why: The Win32 handle exists only on the next event-loop turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scheduleMainPlacement(shared, marginPx, 0);
    // ```
    schedule_main_placement(Rc::clone(&shared), margin_px, 0);
    // What: Create the one-second countdown timer.
    // Why: The Block button counts down thirty seconds while shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const countdown = new Timer();
    // ```
    let countdown = Timer::default();
    // What: Share the record with the countdown callback.
    // Why: Each tick advances the same state machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tickShared = shared;
    // ```
    let tick_shared = Rc::clone(&shared);
    // What: Start a repeating one-second timer for the countdown.
    // Why: Thirty ticks finish the answer with Block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // countdown.start(TimerMode.Repeated, 1000, () => handleTick(tickShared));
    // ```
    countdown.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        // What: Advance the countdown by one second.
        // Why: The state machine updates the Block label and may answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // handleTick(tickShared);
        // ```
        callbacks::handle_tick(&tick_shared);
    });
    // What: Create a fast timer for the quiet action readiness appearance.
    // Why: The buttons become ready within a moment after the one-second settle and pointer rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readiness = new Timer();
    // ```
    let readiness = Timer::default();
    // What: Share the record with the readiness callback.
    // Why: The publisher reads the same shown time and pointer rests as the click check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readinessShared = shared;
    // ```
    let readiness_shared = Rc::clone(&shared);
    // What: Start the repeating readiness timer.
    // Why: The person sees each button become ready without hovering again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readiness.start(TimerMode.Repeated, READINESS_TICK_MS, () => publishReadiness(readinessShared));
    // ```
    readiness.start(
        TimerMode::Repeated,
        Duration::from_millis(READINESS_TICK_MS),
        move || {
            // What: Refresh both action buttons' ready properties.
            // Why: The click guard and the quiet look use the same decision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // publishReadiness(readinessShared);
            // ```
            props::publish_readiness(&readiness_shared);
        },
    );
    // What: Run the Slint event loop until a callback records the answer and
    //       stops it.
    // Why: All clicks, ticks and window close requests arrive here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runEventLoopUntilQuit();
    // ```
    phases.push(("before_loop", phase_started.elapsed().as_micros()));
    if let Err(error) = slint::run_event_loop_until_quit() {
        // What: Format the event-loop failure.
        // Why: A broken event loop cannot produce an answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = `the event loop failed: ${error}`;
        // ```
        let detail = error.to_string();
        let reason = pop_up_text::event_loop_failed(&detail);
        // What: Return the event-loop failure as an `AppError`.
        // Why: Main exits with the window-failed code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(new AppError(reason));
        // ```
        return Err(AppError::new(&reason));
    }
    // What: Check whether the window failed to appear before the loop ended.
    // Why: A window that was never seen must end with an error, not a countdown answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failure = shared.startupFailure();
    // ```
    phases.push(("loop_end", phase_started.elapsed().as_micros()));
    eprintln!("PHASES {phases:?}");
    if let Some(message) = shared.startup_failure() {
        // What: Return the stored start-up failure.
        // Why: The caller prints it and exits with the window-failed code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(new AppError(message));
        // ```
        return Err(AppError::new(&message));
    }
    // What: Copy the recorded answer out of the shared slot.
    // Why: The loop ends only after a callback stores one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = shared.answer.value;
    // ```
    let recorded = shared.answer.borrow().clone();
    // What: Return the answer or the missing-answer error.
    // Why: Main must know whether an answer exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer ?? throw new Error('the window closed without an answer');
    // ```
    match recorded {
        // What: Return the one recorded answer.
        // Why: The service reads it from standard output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(answer) => Ok(answer)
        // ```
        Some(answer) => return Ok(answer),
        // What: Return an error when no path recorded an answer.
        // Why: No answer exists to print, so the exit code must report that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => Err(new AppError('the window closed without an answer'))
        // ```
        None => return Err(AppError::new(pop_up_text::window_closed_without_answer())),
    }
}

/// What:
///     `fn schedule_main_placement(shared, margin_px, attempt)` waits one short
///     event-loop turn and applies the main window's style and exact corner.
/// Why:
///     Slint creates the window after show() returns,
///     so Win32 styling must wait
///     for the handle to exist while the pre-set position prevents a flash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleMainPlacement(shared: Shared, marginPx: number, attempt: number): void
/// ```
fn schedule_main_placement(
    shared: Rc<shared::Shared>,
    margin_px: i32,
    attempt: u32,
) {
    // What: Wait one short turn before looking for the window.
    // Why: Slint creates the window in its next about-to-wait pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Timer.singleShot(10, () => { ... });
    // ```
    Timer::single_shot(Duration::from_millis(PLACEMENT_RETRY_MS), move || {
        // What: Apply the no-activate style and exact bottom-right corner.
        // Why: The handle now exists or will on a later turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const placed = placeMainWindow(shared.popupTitle, marginPx);
        // ```
        let placed = place_main_window(&shared.popup_title, margin_px);
        // What: Store the placed rectangle and stop when placement succeeded.
        // Why: The list windows anchor to this rectangle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (placed) { shared.mainRect.value = placed; return; }
        // ```
        if let Some(rect) = placed {
            // What: Record the physical rectangle for list anchoring.
            // Why: The choice lists compute their anchor from it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // shared.mainRect.value = rect;
            // ```
            *shared.main_rect.borrow_mut() = Some(rect);
            // What: Mark the moment the placed window is on screen.
            // Why: The one-second settle and readiness look measure from here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // shared.markShown();
            // ```
            shared.mark_shown();
            // What: Publish the initial not-ready look.
            // Why: Both buttons start dimmed until settled and rested.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // publishReadiness(shared);
            // ```
            props::publish_readiness(&shared);
            // What: Stop retrying after success.
            // Why: The window is styled and placed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What: Retry while attempts remain.
        // Why: Slint may create the window one turn later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (attempt < PLACEMENT_RETRY_LIMIT) { scheduleMainPlacement(shared, marginPx, attempt + 1); return; }
        // ```
        if attempt < PLACEMENT_RETRY_LIMIT {
            // What: Schedule the next short attempt.
            // Why: The handle may exist by then.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // scheduleMainPlacement(shared, marginPx, attempt + 1);
            // ```
            schedule_main_placement(shared, margin_px, attempt + 1);
            // What: End this attempt after scheduling the next.
            // Why: Each timer callback runs once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // What: Record that the window never appeared and stop the event loop.
        // Why: The program must exit with an error instead of answering from a countdown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shared.recordStartupFailure('the pop-up window did not appear');
        // slint.quitEventLoop();
        // ```
        shared.record_startup_failure(pop_up_text::pop_up_window_missing());
        // What: Stop the event loop so the error can be returned.
        // Why: No countdown answer may be produced for a window nobody saw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slint.quitEventLoop();
        // ```
        if let Err(error) = slint::quit_event_loop() {
            // What: Report a failure to stop the event loop.
            // Why: The program still exits with the stored start-up error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(error);
            // ```
            let detail = error.to_string();
            let line = pop_up_text::stderr_line(&pop_up_text::event_loop_stop_error(&detail));
            eprintln!("{line}");
        }
    });
}

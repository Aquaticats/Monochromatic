//! Taking the closed window off the screen before the app waits for anything

/// What:
///     `fn quit_the_event_loop()` asks the running loop to end.
///     `if let Err(error) = ..` runs when the call failed.
/// Why:
///     The loop is run for one turn,
///     and this is queued in it to end it.
/// In TS you'd write (pseudocode):
/// ```ts
/// function quitTheEventLoop(): void
/// ```
fn quit_the_event_loop() {
    if let Err(error) = slint::quit_event_loop() {
        tracing::warn!(%error, "the event loop could not be ended again");
    }
}

/// What:
///     `pub(super) fn let_the_window_go()` runs the window system's event loop until a quit that is posted to it at
///     once.
///     `pub(super)` lets the file that declares this one call it;
///     `if let Err(error) = ..` runs when a call failed.
///     `slint::invoke_from_event_loop` queues a function for the loop.
/// Why:
///     Slint destroys a window in its event loop,
///     and the run of the app hides the window after that loop has ended.
///     A second turn of the loop destroys it and waits until the window system has that,
///     so the window is gone while the app still waits for a music folder.
///     Measured on the imitated distant share:
///     the window stayed about 0.56 seconds without this turn.
/// In TS you'd write (pseudocode):
/// ```ts
/// async function letTheWindowGo(): Promise<void> {
///   setImmediate(quitEventLoop);
///   await runEventLoopUntilQuit();
/// }
/// ```
pub(super) fn let_the_window_go() {
    let posted = slint::invoke_from_event_loop(quit_the_event_loop);
    if let Err(error) = posted {
        tracing::warn!(%error, "the window stays until the process ends: nothing could be queued for the event loop");
        return;
    }
    // `run_event_loop_until_quit` stays in the loop although no window is shown.
    if let Err(error) = slint::run_event_loop_until_quit() {
        tracing::warn!(%error, "the window stays until the process ends: the event loop could not run again");
    }
}

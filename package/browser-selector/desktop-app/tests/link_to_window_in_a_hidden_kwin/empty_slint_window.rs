//! One turn of the control:
//! the smallest Slint window,
//! run by `slint-viewer` in the same hidden KWin session,
//! measured by the processor time its process used until KWin took its first frame.

/// The hidden KWin session.
/// What:
///     `PickerSession` of the file beside this one.
/// Why:
///     The control runs in the same session as the links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PickerSession } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::PickerSession;
/// Waiting for a window.
/// What:
///     `wait_for`,
/// `window_in_log`,
/// `written_since`,
/// `last_of` and `MESSAGES_SHOWN` of the same file.
/// Why:
///     The control's first frame is read from the messages it writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitFor, windowInLog } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::{
    MESSAGES_SHOWN,
    last_of,
    wait_for,
    window_in_log,
    written_since,
};
/// A process's threads.
/// What:
///     `threads_of` of the hidden KWin session's crate.
/// Why:
///     The control's processor time is the sum of its threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { threadsOf } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::scheduler_times::threads_of;
/// One program the test may time.
/// What:
///     `TimedProgram` of the nested session's crate.
/// Why:
///     The smallest Slint window is described that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimedProgram } from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test::TimedProgram;
/// How a process writes its errors.
/// What:
///     `Stdio` says where a started program's output goes.
/// Why:
///     The control's `WAYLAND_DEBUG` lines are read from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `stdio` option of `spawn`.
/// ```
use std::process::Stdio;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The control's processor time is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     Starts the smallest Slint window as the control for turn `turn`,
///     waits until KWin took its first frame,
///     reads the processor time of all its threads,
///     and ends it.
///     `&PickerSession` lends the session to read;
///     `&TimedProgram` lends the program to start;
///     `usize` is the whole number used to give each turn its own log.
/// Why:
///     The control is a window of the same toolkit that does nothing else,
///     so a link held to a multiple of it pays only for what the picker adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfAnEmptySlintWindow(session: PickerSession, program: TimedProgram, turn: number): Duration;
/// ```
pub fn processor_time_of_an_empty_slint_window(
    session: &PickerSession,
    program: &TimedProgram,
    turn: usize,
) -> Duration {
    // What:     `.join(format!("..."))` makes a log file of this turn inside the session's test folder.
    // Why:      Every turn has its own messages, so an earlier window is not mistaken for this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = join(session.kwin.testFolder(), `empty-slint-window-${turn}.log`);
    // ```
    let log = session
        .kwin
        .test_folder()
        .join(format!("empty-slint-window-{turn}.log"));
    // `File::create` makes the log; `.expect` stops the test with the words when it cannot.
    let errors = std::fs::File::create(&log).expect("make the empty Slint window's log");
    // What:     `session.command(...)` describes a program in the session's environment;
    //           `.args(&program.arguments)` passes the Slint file; `.stdout(Stdio::null())` drops standard output;
    //           `.stderr(errors)` writes `WAYLAND_DEBUG` lines to the log.
    // Why:      The control gets the same display, bus and throwaway folders as the picker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = session.command(program.path);
    // command.args(program.arguments);
    // command.stdout = 'ignore';
    // command.stderr = errors;
    // ```
    let mut command = session.command(
        program
            .path
            .to_str()
            .expect("the control's program name is readable text"),
    );
    command
        .args(&program.arguments)
        .stdout(Stdio::null())
        .stderr(errors);
    // What:     `.spawn()` starts the program and answers its `Child`.
    // Why:      Its threads are read after KWin took its first frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(command);
    // ```
    let mut child = command.spawn().expect("start the empty Slint window");
    // What:     `wait_for` asks the closure every millisecond until it answers true.
    //           `window_in_log(&log, 0)` reads the window from the log's start; `.and_then(|w| w.first_frame_shown)`
    //           takes the moment KWin answered the frame callback.
    // Why:      That moment is when the empty window is shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitFor('the empty Slint window', session.kwin, () => windowInLog(log)?.firstFrameShown !== undefined);
    // ```
    wait_for("the empty Slint window to be shown", &session.kwin, || {
        let shown = window_in_log(&log, 0)
            .and_then(|window| return window.first_frame_shown)
            .is_some();
        if shown {
            return true;
        }
        let ended = child
            .try_wait()
            .expect("ask whether the empty Slint window ended");
        assert!(
            ended.is_none(),
            "the empty Slint window ended ({ended:?}) before its window was shown; its messages end:\n{}",
            last_of(&written_since(&log, 0), MESSAGES_SHOWN)
        );
        return false;
    });
    // What:     `threads_of(child.id())` reads all the control's threads; `.iter().map(|t| t.ran).sum()` adds what
    //           each ran on a processor. `child.id()` is its process number.
    // Why:      Processor time is what the control did itself, not time a busy machine made it wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = threadsOf(child.id()).reduce((total, thread) => total + thread.ran, 0);
    // ```
    let ran: Duration = threads_of(child.id())
        .iter()
        .map(|thread| return thread.ran)
        .sum();
    // `.kill()` ends the process at once and `.wait()` collects it.
    child.kill().expect("end the empty Slint window");
    child.wait().expect("collect the empty Slint window");
    return ran;
}

/// What:
///     Whether the control window was drawn on a graphics card,
///     which its messages tell by the dmabuf buffers it made,
///     rather than with Mesa's software renderer the bound was measured with.
/// Why:
///     A control on a graphics card costs far less than one drawn in software,
///     so the ratio against it says nothing about the picker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlDrawsOnAGraphicsCard(session: PickerSession, program: TimedProgram, turn: number): boolean;
/// ```
pub fn control_draws_on_a_graphics_card(
    session: &PickerSession,
    program: &TimedProgram,
    turn: usize,
) -> bool {
    // What:     `processor_time_of_an_empty_slint_window(...)` starts one control turn, waits for its first frame
    //           and ends its process. The returned time is not kept.
    // Why:      That turn writes the messages this check reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // processorTimeOfAnEmptySlintWindow(session, program, turn);
    // ```
    processor_time_of_an_empty_slint_window(session, program, turn);
    // What:     `.join(format!(...))` names the log file the turn wrote.
    // Why:      The messages say which buffer protocol the control drew into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = join(session.kwin.testFolder(), `empty-slint-window-${turn}.log`);
    // ```
    let log = session
        .kwin
        .test_folder()
        .join(format!("empty-slint-window-{turn}.log"));
    // What:     `std::fs::read_to_string(&log)` reads the log; `.unwrap_or_default()` gives empty text when it
    //           cannot.
    // Why:      A log that cannot be read names no graphics card, leaving the ordinary judgement to fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const messages: string = tryReadFile(log) ?? '';
    // ```
    let messages: String = std::fs::read_to_string(&log).unwrap_or_default();
    // What:     `.contains("zwp_linux_buffer_params_v1")` asks whether Mesa made a shared graphics buffer for it.
    // Why:      A graphics card's renderer sends that protocol here, while Mesa's software renderer sends wl_shm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return messages.includes('zwp_linux_buffer_params_v1');
    // ```
    return messages.contains("zwp_linux_buffer_params_v1");
}

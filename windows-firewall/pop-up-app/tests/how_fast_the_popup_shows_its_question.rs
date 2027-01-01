//! What:
//!     How many processor cycles the built `wfwc-popup` uses from its start until
//!     its window is visible with the question's words and an answer given to it is taken,
//!     as a multiple of what an empty Slint window of the same size,
//!     frame settings and renderer uses.
//! Why:
//!     A person sees this window while a program waits for its answer.
//!     The pop-up and the empty window take turns in one run,
//!     both are read through Windows' own list of windows and the pop-up's answer line,
//!     and the shared comparison judges the ratio and the control's spread.
//!     Processor cycles are compared and not time on the clock,
//!     because a busy computer can make either program wait without changing what each used,
//!     and `GetProcessTimes` counts a short program in whole 15.625 ms ticks (doc/troubleshooting/windows-getprocesstimes-counts-short-programs-in-ticks.md).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.platform !== 'win32') process.exit(0);
//! ```
#![cfg(windows)]

use monochromatic_empty_home as _;

/// Import the file-like methods for the program's pipes.
/// What:
///     `Read` fills a string from a pipe and `Write` puts bytes into the question pipe.
///     Its sibling `BufRead` reads line by line.
/// Why:
///     The test writes the question and reads both output streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, readFileSync } from 'node:fs';
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the way to read a child process's Win32 handle.
/// What:
///     `AsRawHandle` is a trait giving the raw handle value of an owned Win32 handle.
/// Why:
///     `QueryProcessCycleTime` takes the running child's process handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.processHandle.raw
/// ```
use std::os::windows::io::AsRawHandle;

/// Import the record of a started program.
/// What:
///     `Child` is a program that already runs and can be waited for.
///     Its sibling `Output` holds what a finished program wrote.
/// Why:
///     Its handle stays open until the turn has read the child's processor cycles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// Import the builder that starts another program.
/// What:
///     `Command` collects a program,
///     its words and its streams,
///     and then starts it.
/// Why:
///     Every turn starts one of the two built programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the record of a finished program's status.
/// What:
///     `ExitStatus` says whether a program ended well or with which code.
/// Why:
///     A program that failed at once would look fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode
/// ```
use std::process::ExitStatus;

/// Import the choice of what a program's stream is connected to.
/// What:
///     `Stdio::piped()` connects a stream to the test through a pipe;
///     its siblings are `inherit()` and `null()`.
/// Why:
///     The test writes the question and reads the answer and the standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio: 'pipe'` option of `spawn`.
/// ```
use std::process::Stdio;

/// Import the span of time and the clock that never goes back.
/// What:
///     `Duration` is an amount of time and `Instant` is a moment on a clock that never goes back.
///     `Instant`'s sibling `SystemTime` moves when the clock changes.
/// Why:
///     The shared comparison takes one duration per turn,
///     and the test polls for a window under a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: milliseconds and `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the whole comparison of a program against an empty one.
/// What:
///     `compare_two_programs` takes turns of a subject against two control arms,
///     prints every counted turn in its report,
///     and judges the ratio and the control's spread.
///     It is from the repository's own crate for comparing programs by turns,
///     `package/speed-comparison-in-turns/core-rust`.
/// Why:
///     The pop-up and the empty window take turns in one run,
///     and the shared crate owns the turn order and the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;

/// Import how many rounds the shared comparison takes.
/// What:
///     `Rounds` says how many warm-up rounds come first,
///     how many counted rounds come before the first verdict,
///     and how many counted rounds are taken at most.
/// Why:
///     One uncounted round puts both programs in the file cache before the counted ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rounds } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds;

/// Import which side of the shared comparison a turn is for.
/// What:
///     `Side` is the subject or the control of `TimeASide`.
/// Why:
///     A turn asks for it and starts the matching program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Side } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;

/// Import the interface the shared comparison takes turns through.
/// What:
///     `TimeASide` is a trait:
///     a value with one method that times one turn of a side.
/// Why:
///     This file implements it by starting and timing each program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimeASide } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
///     the most times the subject may take of the control,
///     and the most the control's two arms may differ.
/// Why:
///     The pop-up's bound comes from this test's measurements on GitHub's Windows runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds;

/// Import which turn stands for an arm.
/// What:
///     `Figure` is the fastest counted turn or the middle one.
/// Why:
///     The fastest turn is nearest to what the program itself takes,
///     because a busy computer only adds time to a turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Figure } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;

/// Import the verdict values the shared comparison returns.
/// What:
///     `Verdict` says whether the subject stayed within its bound,
///     took more than allowed,
///     or the run said nothing because the control differed from itself.
/// Why:
///     The test fails on a subject over its bound and on a run that learned nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Verdict } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Verdict;

/// Import the sentences the window shows.
/// What:
///     `wfwc_rule_core` is the library of this project that holds every sentence a person reads,
///     and `pop_up_text` is its module for the pop-up.
/// Why:
///     The test builds the title it expects from the same sentence function the window uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popUpText from 'wfwc-rule-core/pop-up-text';
/// ```
use wfwc_rule_core::pop_up_text;

/// Import the Windows handle and message parameter types.
/// What:
///     `HWND` is a window handle and `LPARAM` is the long parameter Windows passes to a window callback.
/// Why:
///     The window search hands its record through `LPARAM` and closes the found `HWND`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HWND, LPARAM } from 'win32-api';
/// ```
use windows_sys::Win32::Foundation::{
    HWND,
    LPARAM,
};

/// Import the Windows call that reads the processor cycles a process used.
/// What:
///     `QueryProcessCycleTime` asks Windows for the number of processor clock cycles a process has used.
/// Why:
///     This is how Windows reports the processor work a running program did,
///     and it tells an empty window's start from the pop-up's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // QueryProcessCycleTime from kernel32.
/// ```
use windows_sys::Win32::System::WindowsProgramming::QueryProcessCycleTime;

/// Import the window calls the test uses.
/// What:
///     `EnumWindows` lists top-level windows,
///     `GetWindowThreadProcessId` reads a window's owner,
///     `GetWindowTextW` reads its title,
///     `IsWindowVisible` says whether it is visible,
///     and `PostMessageW` with `WM_CLOSE` asks the window to close.
/// Why:
///     The test sees the visible window and gives it its answer without a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EnumWindows, GetWindowThreadProcessId, GetWindowTextW, IsWindowVisible, PostMessageW, WM_CLOSE } from 'win32-api';
/// ```
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows,
    GetWindowTextW,
    GetWindowThreadProcessId,
    IsWindowVisible,
    PostMessageW,
    WM_CLOSE,
};

/// What:
///     The program name in the one question the test sends.
///     `&str` is borrowed text built into the program;
///     its sibling `String` owns text that can change.
/// Why:
///     The name is part of the question the window's title must carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUESTION_NAME = 'updater.exe';
/// ```
const QUESTION_NAME: &str = "updater.exe";

/// What:
///     The address in the one question the test sends.
/// Why:
///     The window's message sentence names this address,
///     so the title proves the window carries the question's connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUESTION_ADDRESS = '203.0.113.7';
/// ```
const QUESTION_ADDRESS: &str = "203.0.113.7";

/// What:
///     The port in the one question the test sends.
///     `u16` is the unsigned 16-bit whole number (siblings:
///     `u32`,
///     `u8`).
/// Why:
///     The question's port is a 16-bit value and the message sentence names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUESTION_PORT = 443;
/// ```
const QUESTION_PORT: u16 = 443;

/// What:
///     How often the test looks for the visible window while a turn runs.
/// Why:
///     A time is only as fine as the looks are close;
///     one millisecond matches the repository's compositor window tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_EVERY = 1;
/// ```
const POLL_EVERY: Duration = Duration::from_millis(1);

/// What:
///     How long a turn waits for its window to become visible.
/// Why:
///     The README records launches up to 1390 ms after a reboot;
///     ten seconds is far above that and still bounds a hanging program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READY_TIMEOUT = 10_000;
/// ```
const READY_TIMEOUT: Duration = Duration::from_secs(10);

/// What:
///     How long a turn waits for its closed program to exit.
/// Why:
///     The window answers closing and exits at once;
///     five seconds bounds a program that hangs after closing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXIT_TIMEOUT = 5_000;
/// ```
const EXIT_TIMEOUT: Duration = Duration::from_secs(5);

/// What:
///     One round of all arms thrown away first,
///     while both programs get into the file cache.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `u64`,
///     `i32`).
/// Why:
///     A cold first start of each program must not count in the times,
///     and one round takes one turn of every arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
///     Counted rounds before the first verdict.
/// Why:
///     Five turns of the subject against ten of the control give the fastest turn of each side,
///     and one disturbed turn does not set it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;

/// What:
///     Counted rounds at most,
///     when the first verdict is not within the bound.
/// Why:
///     A busy moment on a shared runner costs more rounds and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the control's two arms may differ before the run says nothing.
///     `f64` is the number with a fraction (siblings:
///     `f32`,
///     with half the digits,
///     and the whole-number types).
/// Why:
///     Measured 2026-12-26 on GitHub's `windows-latest` runner (run 51880750825),
///     five measurements in one run:
///     the control's two arms differed by 1.001 to 1.044.
///     One and a half times the highest spread is 1.566,
///     and a quarter is above the highest spread and below any slowdown a person notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_THE_EMPTY_WINDOW = 1.25;
/// ```
const MOST_SPREAD_OF_THE_EMPTY_WINDOW: f64 = 1.25;

/// What:
///     Most processor cycles the pop-up may use until its question can be answered,
///     as a multiple of what the empty Slint window uses.
/// Why:
///     Measured 2026-12-26 on GitHub's `windows-latest` runner (run 51880750825),
///     five measurements in one run:
///     ratios 1.768,
///     1.777,
///     1.838,
///     1.786 and 1.851.
///     One and a half times the highest 1.851 is 2.7765,
///     rounded up to a tenth is 2.8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_OF_AN_EMPTY_WINDOW = 2.8;
/// ```
const MOST_TIMES_OF_AN_EMPTY_WINDOW: f64 = 2.8;

/// What:
///     The number of measurements one run takes.
/// Why:
///     Five measurements in one GitHub run give the highest ratio and the spread the bound is set from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENTS = 5;
/// ```
const MEASUREMENTS: usize = 5;

/// What:
///     `fn question_line() -> String` builds the one JSON line the service sends,
///     with a trailing line ending.
/// Why:
///     The window reads exactly one question line from standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionLine(): string
/// ```
fn question_line() -> String {
    // What: Fill the fixed JSON shape with the question's name, port and address.
    // Why: Every member is checked by the window's parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `{"name":"${NAME}","path":"C:\\\\Tools\\\\updater.exe","signer":null,"connection":{"protocol":"tcp","port":${PORT},"address":"${ADDRESS}"}}\n`;
    // ```
    let mut line = format!(
        "{{\"name\":\"{QUESTION_NAME}\",\"path\":\"C:\\\\Tools\\\\updater.exe\",\"signer\":null,\"connection\":{{\"protocol\":\"tcp\",\"port\":{QUESTION_PORT},\"address\":\"{QUESTION_ADDRESS}\"}}}}",
    );
    // What: Append the line ending the service's writer appends.
    // Why: `read_line` ends the question at the newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // line += '\n'; return line;
    // ```
    line.push('\n');
    return line;
}

/// What:
///     `fn expected_popup_title(process_number: u32) -> String` builds the title
///     the pop-up must show for this process.
///     `u32` is the unsigned 32-bit whole number (siblings:
///     `u64`,
///     `usize`).
/// Why:
///     The title carries the question's name and sentence through Windows' own window text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedPopupTitle(pid: number): string
/// ```
fn expected_popup_title(process_number: u32) -> String {
    // What: Join the process number, program name and message sentence.
    // Why: The same three values form the title the built window sets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `wfwc ${pid} | ${QUESTION_NAME} | ${messageSentence(QUESTION_ADDRESS, QUESTION_PORT, false)}`;
    // ```
    return format!(
        "wfwc {process_number} | {QUESTION_NAME} | {}",
        pop_up_text::message_sentence(QUESTION_ADDRESS, QUESTION_PORT, false),
    );
}

/// What:
///     One search of Windows' top-level windows for a process's visible window with a wanted title.
/// Why:
///     `EnumWindows` passes its callback one record of what to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WindowSearch = { processNumber: number; wantedTitle: string; found: { window: number; title: string } | null };
/// ```
struct WindowSearch {
    /// The process whose window is looked for.
    process_number: u32,
    /// The exact title the window must have.
    wanted_title: String,
    /// The found window handle and title,
    /// when one matched.
    found: Option<(HWND, String)>,
}

/// What:
///     `unsafe extern "system" fn visit_window(window, place) -> i32` checks one top-level window
///     and records it when it belongs to the searched process,
///     is visible and has the wanted title.
///     `extern "system"` is Windows' calling convention for the callback.
/// Why:
///     `EnumWindows` stops when the callback returns zero and continues on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visit(hwnd: number, place: number): number
/// ```
unsafe extern "system" fn visit_window(
    window: HWND,
    place: LPARAM,
) -> i32 {
    // What: Turn the callback parameter back into a borrowed search record.
    // Why: Windows passes back the pointer the test gave `EnumWindows`.
    // Gotcha: The pointer is only valid during this `EnumWindows` call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const search = place as WindowSearch;
    // ```
    let search = unsafe { &mut *(place as *mut WindowSearch) };
    // What: Read which process owns this window.
    // Why: Only the child the test started has the wanted title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let owner = 0; GetWindowThreadProcessId(hwnd, owner);
    // ```
    let mut owner: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(window, &mut owner);
    }
    if owner != search.process_number {
        // What: Continue the enumeration for another process's window.
        // Why: A window of another process is not the child's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return 1;
    }
    if unsafe { IsWindowVisible(window) } == 0 {
        // What: Continue past a hidden window.
        // Why: Only a visible window shows the question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return 1;
    }
    // What: Reserve a UTF-16 buffer as long as the wanted title plus its terminator.
    // Why: `GetWindowTextW` writes the title and a zero terminator into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint16Array([...search.wantedTitle].length + 1);
    // ```
    let mut buffer: Vec<u16> = vec![0; search.wanted_title.encode_utf16().count() + 1];
    // What: Read the window's title text.
    // Why: The title carries the question's words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = GetWindowTextW(hwnd, buffer, buffer.length);
    // ```
    let count = unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    if count <= 0 {
        // What: Continue past a window without readable text.
        // Why: A window with no title cannot be the pop-up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return 1;
    }
    // What: Decode the UTF-16 title Windows wrote.
    // Why: A Rust string compares with the expected title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const title = String.fromCharCode(...buffer.slice(0, count));
    // ```
    let title = String::from_utf16_lossy(&buffer[..count as usize]);
    if title != search.wanted_title {
        // What: Continue past a window with another title.
        // Why: The exact title proves this is the expected window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return 1;
    }
    // What: Record the matching window and its title.
    // Why: The test closes this handle and prints the title it saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // search.found = { window: hwnd, title }; return 0;
    // ```
    search.found = Some((window, title));
    return 0;
}

/// What:
///     `fn find_visible_window(process_number, wanted_title, deadline)` lists Windows' top-level
///     windows until the process's visible window with that title appears or the deadline passes.
/// Why:
///     Windows' own list of windows and their text is how the test sees the window without a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findVisibleWindow(pid: number, title: string, deadline: number): { window: number; title: string } | undefined
/// ```
fn find_visible_window(
    process_number: u32,
    wanted_title: &str,
    deadline: Instant,
) -> Option<(HWND, String)> {
    loop {
        // What: Prepare the search record for one enumeration.
        // Why: The callback writes the found window into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const search = { processNumber: pid, wantedTitle: title, found: null };
        // ```
        let mut search = WindowSearch {
            process_number,
            wanted_title: wanted_title.to_string(),
            found: None,
        };
        // What: Ask Windows for every top-level window and let the callback fill the record.
        // Why: Only Windows' own list knows every visible window of another process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // EnumWindows(visit, search);
        // ```
        unsafe {
            EnumWindows(
                Some(visit_window),
                (&mut search as *mut WindowSearch) as LPARAM,
            );
        }
        if let Some(found) = search.found {
            // What: Return the matching window and its title.
            // Why: The turn can now read cycles and give the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return found;
            // ```
            return Some(found);
        }
        if Instant::now() >= deadline {
            // What: Give up when the deadline passed.
            // Why: A missing window must not wait forever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What: Wait briefly before looking again.
        // Why: Polling gives the window creation thread time to run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sleep(1);
        // ```
        std::thread::sleep(POLL_EVERY);
    }
}

/// What:
///     `struct ChildGuard` owns the child and kills it when it is dropped still running.
/// Why:
///     A failed assertion must not leave a window open on the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChildGuard { constructor(child: ChildProcess) {} }
/// ```
struct ChildGuard {
    /// The child this turn started.
    child: Child,
}

/// What:
///     `impl Drop for ChildGuard` ends a still-running child.
/// Why:
///     Unwinding after a failure must not leave the window program behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ChildGuard.prototype[Symbol.dispose] = function () { if (this.child.exitCode === null) this.child.kill(); };
/// ```
impl Drop for ChildGuard {
    /// What:
    ///     `fn drop(&mut self)` kills and waits for the child when it has not exited.
    /// Why:
    ///     The test process owns the child and must clean up its window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dispose(): void
    /// ```
    fn drop(&mut self) {
        // What: Ask whether the child has already exited.
        // Why: Killing an exited or reaped child is unnecessary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stillRunning = this.child.try_wait() === null;
        // ```
        if let Ok(None) = self.child.try_wait() {
            // What: Kill the running child.
            // Why: No window may stay open after a failed turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.child.kill();
            // ```
            let _ = self.child.kill();
            // What: Wait for the killed child to be reaped.
            // Why: The process must be gone before the next turn starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.child.wait();
            // ```
            let _ = self.child.wait();
        }
    }
}

/// What:
///     `fn read_outputs(child) -> (String, String)` reads the child's standard output and error
///     after it ended,
///     as lossy UTF-8 text.
/// Why:
///     The answer and any failure text must be kept before assertions run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOutputs(child: ChildProcess): [string, string]
/// ```
fn read_outputs(child: &mut Child) -> (String, String) {
    // What: Hold the standard output text.
    // Why: The subject prints its answer line there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stdout = '';
    // ```
    let mut stdout = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        // What: Read every byte of standard output.
        // Why: The answer line is the proof an answer was taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdout = readFileSync(pipe, 'utf8');
        // ```
        pipe.read_to_string(&mut stdout)
            .expect("read the program's standard output");
    }
    // What: Hold the standard error text.
    // Why: A window failure prints its reason there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stderr = '';
    // ```
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        // What: Read every byte of standard error.
        // Why: A failed start is reported there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stderr = readFileSync(pipe, 'utf8');
        // ```
        pipe.read_to_string(&mut stderr)
            .expect("read the program's standard error");
    }
    return (stdout, stderr);
}

/// What:
///     `fn wait_for_exit(child, timeout) -> Option<ExitStatus>` waits for the child to end
///     or returns nothing when the timeout passes.
/// Why:
///     A program that hangs after closing must not hold the test forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForExit(child: ChildProcess, timeout: number): ExitCode | undefined
/// ```
fn wait_for_exit(
    child: &mut Child,
    timeout: Duration,
) -> Option<ExitStatus> {
    // What: Remember the moment after which the wait ends.
    // Why: Each poll compares the current clock with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + timeout;
    // ```
    let deadline = Instant::now() + timeout;
    loop {
        // What: Ask whether the child has ended without block-waiting.
        // Why: `try_wait` reaps an ended child and answers its status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.try_wait();
        // ```
        let status = child
            .try_wait()
            .expect("ask whether the closed program ended");
        if let Some(finished) = status {
            // What: Return the exit status.
            // Why: The caller checks that the program succeeded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return finished;
            // ```
            return Some(finished);
        }
        if Instant::now() >= deadline {
            // What: Report that the child did not end in time.
            // Why: The caller kills it and names the failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What: Pause one poll interval.
        // Why: Polling avoids a busy loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sleep(1);
        // ```
        std::thread::sleep(POLL_EVERY);
    }
}

/// What:
///     `fn cycles_of_running_process(child) -> Duration` reads the processor cycles the child has used so far
///     and stores them as a `Duration` with one cycle in one nanosecond.
/// Why:
///     `QueryProcessCycleTime` includes user and kernel work at a finer grain than Windows' 15.625 ms ticks,
///     and the shared comparison reads only ratios and spreads of durations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cyclesOfRunningProcess(child: ChildProcess): number
/// ```
fn cycles_of_running_process(child: &Child) -> Duration {
    // What: Start a zero 64-bit cycle count (siblings:
    // `u32`,
    // `i32`).
    // Why: `QueryProcessCycleTime` writes the count through a pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cycles = 0;
    // ```
    let mut cycles: u64 = 0;
    // What: Ask Windows for the running child's processor cycles.
    // Why: The child stays alive until the test has read this count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queryProcessCycleTime(child.processHandle, cycles);
    // ```
    let read = unsafe { QueryProcessCycleTime(child.as_raw_handle(), &mut cycles) };
    assert!(
        read != 0,
        "read the processor cycles of the running window program"
    );
    // What: Return the cycle count scaled one cycle to one nanosecond.
    // Why: Ratios and spreads of durations equal those of the cycle counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cycles;
    // ```
    return Duration::from_nanos(cycles);
}

/// What:
///     `fn time_a_turn(side) -> (Duration, String)` starts the program of `side`,
///     waits for its visible window with the expected title,
///     reads its processor cycles,
///     closes the window through Windows and checks that the program took the answer,
///     and returns the cycle duration and a line describing what it saw.
/// Why:
///     One turn of either side counts the same way:
///     from process start until the window is visible with its title,
///     with the answer than taken and the program ended cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeATurn(side: 'subject' | 'control'): [number, string]
/// ```
fn time_a_turn(side: Side) -> (Duration, String) {
    // What: Choose the built program of this side.
    // Why: The subject is the pop-up and the control is the empty window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = side === 'subject' ? builtPopup : builtEmptyWindow;
    // ```
    let program = if side == Side::Subject {
        env!("CARGO_BIN_EXE_wfwc-popup")
    } else {
        env!("CARGO_BIN_EXE_wfwc-popup-empty-window")
    };
    // What: Describe the command to start the chosen program with three pipes.
    // Why: The test writes the question and reads the answer and stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(program).stdin('pipe').stdout('pipe').stderr('pipe');
    // ```
    let mut command = Command::new(program);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // What: Read the clock just before the program starts.
    // Why: The saw line reports the wall time to the visible window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began = Instant::now();
    // What: Start the program.
    // Why: Its process handle stays open for the cycle count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.spawn();
    // ```
    let child = command
        .spawn()
        .expect("start the window program whose speed is timed");
    // What: Guard the child so a failed assertion ends it.
    // Why: No window may be left running on the runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using running = new ChildGuard(child);
    // ```
    let mut running = ChildGuard {
        child,
    };
    // What: Read the process number now that the program runs.
    // Why: The window title carries this number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let process_number = running.child.id();
    if side == Side::Subject {
        // What: Take the standard input pipe.
        // Why: The pop-up reads its question from standard input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdin = child.stdin;
        // ```
        let mut question_pipe = running
            .child
            .stdin
            .take()
            .expect("a pipe to standard input");
        // What: Write the one question line and close the pipe.
        // Why: The program reads one line and starts showing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdin.end(questionLine());
        // ```
        question_pipe
            .write_all(question_line().as_bytes())
            .expect("write the question to the pop-up's standard input");
    } else {
        // What: Close standard input for the control.
        // Why: It reads nothing and needs no open input pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.stdin?.end();
        // ```
        let _ = running.child.stdin.take();
    }
    // What: Build the exact title the visible window must have.
    // Why: The title proves the window shows the question's words,
    //      and the process number keeps other windows out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wantedTitle = side === 'subject' ? expectedPopupTitle(pid) : `wfwc-empty ${pid}`;
    // ```
    let wanted_title = if side == Side::Subject {
        expected_popup_title(process_number)
    } else {
        format!("wfwc-empty {process_number}")
    };
    // What: Look for the visible window until the deadline.
    // Why: The time stops at the first visible window carrying the wanted title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = findVisibleWindow(pid, wantedTitle, deadline);
    // ```
    let found = find_visible_window(process_number, &wanted_title, began + READY_TIMEOUT);
    let (window, seen_title) = match found {
        // What: Keep the window handle and the title Windows reported.
        // Why: The handle is closed and the title is printed as what the test saw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(value) => value
        // ```
        Some(value) => value,
        // What: End the program and report what it wrote when no window appeared.
        // Why: A failed turn names the program and its standard error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => { kill(child); throw new Error(`${program}: no window: ${stderr}`); }
        // ```
        None => {
            // What: Kill the program that showed no window.
            // Why: It is not reaped until wait returns.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.kill();
            // ```
            let _ = running.child.kill();
            // What: Wait for the killed program to end.
            // Why: No child may remain after a failed turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.wait();
            // ```
            let _ = running.child.wait();
            // What: Read both output streams for the failure message.
            // Why: Standard error says why the window did not start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [stdout, stderr] = readOutputs(child);
            // ```
            let (stdout, stderr) = read_outputs(&mut running.child);
            panic!(
                "no visible window titled {wanted_title:?} within {READY_TIMEOUT:?}: stdout {stdout:?}, stderr {stderr:?}",
            );
        }
    };
    // What: Note how long the wall clock took to the visible window.
    // Why: The saw line reports it beside the title.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wallMilliseconds = performance.now() - began;
    // ```
    let wall_milliseconds = began.elapsed().as_secs_f64() * 1000.0;
    // What: Read the processor cycles the running program has used.
    // Why: This is the turn's figure handed to the shared comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cycles = cyclesOfRunningProcess(child);
    // ```
    let cycles = cycles_of_running_process(&running.child);
    // What: Ask the window to close.
    // Why: Closing answers Block as the countdown's end and ends both programs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // postMessage(window, WM_CLOSE, 0, 0);
    // ```
    let posted = unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
    assert!(posted != 0, "ask the window to close");
    // What: Wait for the program to exit after closing.
    // Why: The answer line is written only when it exits successfully.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitForExit(child, EXIT_TIMEOUT);
    // ```
    let status = wait_for_exit(&mut running.child, EXIT_TIMEOUT);
    let finished = match status {
        // What: Keep the exit status.
        // Why: A failed program would look fast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: End the hanging program and report its output.
        // Why: A program that does not exit after closing is a failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => { kill(child); throw new Error(...); }
        // ```
        None => {
            // What: Kill the program that did not exit.
            // Why: It must not stay running after its window closed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.kill();
            // ```
            let _ = running.child.kill();
            // What: Wait for the killed program to be reaped.
            // Why: Its pipes are then at their end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.wait();
            // ```
            let _ = running.child.wait();
            // What: Read both output streams for the failure message.
            // Why: The failure names what the program wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [stdout, stderr] = readOutputs(child);
            // ```
            let (stdout, stderr) = read_outputs(&mut running.child);
            panic!(
                "{program} did not end within {EXIT_TIMEOUT:?} after closing: stdout {stdout:?}, stderr {stderr:?}",
            );
        }
    };
    // What: Read both output streams now that the child ended.
    // Why: The answer line and any error text are complete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [stdout, stderr] = readOutputs(child);
    // ```
    let (stdout, stderr) = read_outputs(&mut running.child);
    // What: Require a successful exit.
    // Why: A program that failed would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!finished.success) throw new Error(`${program} exited ${finished}: ${stderr}`);
    // ```
    assert!(
        finished.success(),
        "{program} ended with {finished}: stdout {stdout:?}, stderr {stderr:?}",
    );
    // What: Build the line describing what the test saw.
    // Why: The log keeps the window's own text and the answer it took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saw = `SAW | window "${seenTitle}" visible after ${wallMilliseconds.toFixed(1)} ms`;
    // ```
    let mut saw_line = format!(
        "SAW | {} | window {seen_title:?} visible after {wall_milliseconds:.1} ms",
        if side == Side::Subject {
            "popup"
        } else {
            "empty-window"
        },
    );
    if side == Side::Subject {
        // What: Keep the answer line the pop-up wrote.
        // Why: It proves the window took the closing answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answerLine = stdout.trim();
        // ```
        let answer_line = stdout.trim();
        // What: Parse the answer line as JSON.
        // Why: Each field is checked under its documented name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = JSON.parse(answerLine);
        // ```
        let answer: serde_json::Value =
            serde_json::from_str(answer_line).expect("parse the pop-up's answer line");
        // What: Check the answer is closing's Block answer with the default choices.
        // Why: This is the answer the README promises for closing the window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(answer.decision).toBe('block'); // and duration, scope.kind, answered_by
        // ```
        assert_eq!(answer["decision"].as_str(), Some("block"), "{answer_line}");
        assert_eq!(
            answer["duration"].as_str(),
            Some("until-restart"),
            "{answer_line}",
        );
        assert_eq!(
            answer["scope"]["kind"].as_str(),
            Some("program"),
            "{answer_line}",
        );
        assert_eq!(
            answer["answered_by"].as_str(),
            Some("countdown"),
            "{answer_line}",
        );
        // What: Add the answer line and stderr to the saw line.
        // Why: The log shows both what the window showed and what it answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // saw += ` | answer ${answerLine} | stderr ${JSON.stringify(stderr)}`;
        // ```
        saw_line.push_str(&format!(" | answer {answer_line}"));
        // What: Require the pop-up to print nothing on standard error.
        // Why: Errors are the only thing it writes there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stderr).toBe('');
        // ```
        assert_eq!(stderr, "", "the pop-up wrote on standard error");
    } else {
        // What: Require the control to print nothing on either stream.
        // Why: An empty window has no question or answer to write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stdout).toBe(''); expect(stderr).toBe('');
        // ```
        assert_eq!(stdout, "", "the empty window wrote on standard output");
        assert_eq!(stderr, "", "the empty window wrote on standard error");
        // What: Note that closing ended the empty window cleanly.
        // Why: The log shows its answer path as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // saw += ' | closed';
        // ```
        saw_line.push_str(" | closed");
    }
    return (cycles, saw_line);
}

/// What:
///     The two sides that take turns:
///     the built `wfwc-popup` and the built empty Slint window.
/// Why:
///     Both come from this package,
///     so Cargo builds them with one toolchain,
///     one profile and one Slint renderer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupAndAnEmptyWindow = Record<string, never>;
/// ```
struct PopupAndAnEmptyWindow {
    /// Whether the first subject turn's line has been printed.
    printed_subject: bool,
    /// Whether the first control turn's line has been printed.
    printed_control: bool,
}

/// What:
///     `impl TimeASide for PopupAndAnEmptyWindow` gives the comparison the method it asks for.
/// Why:
///     A subject turn starts the pop-up with its question,
///     and a control turn starts the empty window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PopupAndAnEmptyWindow implements TimeASide { time(side: 'subject' | 'control'): number }
/// ```
impl TimeASide for PopupAndAnEmptyWindow {
    /// What:
    ///     Times one turn of the side and prints what it saw once per side.
    /// Why:
    ///     The shared comparison calls this for each arm in its turn order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): number
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What: Run one turn and get its cycle count and saw line.
        // Why: The saw line carries the window title and the answer taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cycles, saw] = timeATurn(side);
        // ```
        let (cycles, saw_line) = time_a_turn(side);
        if (side == Side::Subject) && (!self.printed_subject) {
            // What: Print the first subject turn's saw line.
            // Why: A reader of the log sees the question's title and the answer taken.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.log(saw); this.printedSubject = true;
            // ```
            println!("{saw_line}");
            self.printed_subject = true;
        }
        if (side == Side::Control) && (!self.printed_control) {
            // What: Print the first control turn's saw line.
            // Why: A reader of the log sees the empty window's title and close.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.log(saw); this.printedControl = true;
            // ```
            println!("{saw_line}");
            self.printed_control = true;
        }
        return cycles;
    }
}

/// What:
///     `#[test]` registers the function as a test case.
/// Why:
///     The test fails when the pop-up takes more than its bound of the empty window's processor cycles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the pop-up answers within times of an empty Slint window', () => { ... });
/// ```
#[test]
fn the_pop_up_shows_its_question_about_as_soon_as_an_empty_slint_window() {
    // What: Take five measurements in one run.
    // Why: The bound is set from five measurements on GitHub's Windows runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let measurement = 0; measurement < MEASUREMENTS; measurement += 1) { ... }
    // ```
    for measurement in 0..MEASUREMENTS {
        // What: Make the value the comparison asks for turns.
        // Why: Every measurement starts its own comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programs = new PopupAndAnEmptyWindow();
        // ```
        let mut programs = PopupAndAnEmptyWindow {
            printed_subject: false,
            printed_control: false,
        };
        // What: Compare the pop-up against the empty window.
        // Why: Its report carries every counted turn, the ratio and the control's spread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const judged = compareTwoPrograms(programs, rounds, bounds);
        // ```
        let judged = compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: WARM_UP_ROUNDS,
                at_least: COUNTED_ROUNDS,
                at_most: COUNTED_ROUNDS_AT_MOST,
            },
            Bounds {
                figure: Figure::NearFastest,
                most_times: MOST_TIMES_OF_AN_EMPTY_WINDOW,
                most_control_spread: MOST_SPREAD_OF_THE_EMPTY_WINDOW,
            },
        );
        // What: Name the report this measurement prints.
        // Why: Each line names the program, what was measured and the unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const what = 'SPEED wfwc-popup | question window against an empty Slint window | processor cycles';
        // ```
        let what =
            "SPEED wfwc-popup | question window against an empty Slint window | processor cycles";
        // What: Print this measurement's line.
        // Why: The run's log keeps the numbers the bound is set from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(`MEASUREMENT ${measurement + 1} | ${judged.line(what)}`);
        // ```
        let line = judged.line(what);
        println!("MEASUREMENT {} | {line}", measurement + 1);
        // What: Stop the test when the run learned nothing.
        // Why: A control that differs from itself must not read as either verdict.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (judged.verdict === Verdict.SaysNothing) throw new Error(line);
        // ```
        assert!(
            judged.verdict != Verdict::SaysNothing,
            "MEASUREMENT {} | {what}: this run says nothing about it, because the control differs from itself or a turn took no time; run it again\n{line}",
            measurement + 1,
        );
        // What: Stop the test when the pop-up took more than its bound.
        // Why: The test fails red when a start step costs more than the bound allows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (judged.verdict !== Verdict.Within) throw new Error(line);
        // ```
        assert!(
            judged.verdict == Verdict::Within,
            "MEASUREMENT {} | {what}: it takes {:.2} times what the control takes, which is over its bound\n{line}",
            measurement + 1,
            judged.ratio,
        );
    }
}

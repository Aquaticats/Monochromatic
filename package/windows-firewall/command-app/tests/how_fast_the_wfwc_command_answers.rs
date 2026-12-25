//! What:
//!     How much processor time one `wfwc --help` answer takes on Windows,
//!     as a multiple of what an empty Rust program takes.
//! Why:
//!     A person types `wfwc` at a terminal and waits for its first answer.
//!     `--help` is an answer of that command which needs no service,
//!     no rights and changes no firewall rule,
//!     and it pays the program start,
//!     the command tree and the help rendering that every typed line pays before a command acts.
//!     Processor time is compared and not time on the clock,
//!     because a busy computer can make either program wait without changing what each used.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.platform !== 'win32') process.exit(0);
//! ```
#![cfg(windows)]

/// Import the whole comparison of a program against an empty one.
/// What:
///     `compare_two_programs` takes turns of a subject against two control arms,
///     prints every counted turn in its report,
///     and judges the ratio and the control's spread.
///     It is from the repository's own crate for comparing programs by turns,
///     `package/speed-comparison-in-turns/core-rust`.
/// Why:
///     The command and the empty program take turns in one run,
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
///     The command's bound comes from this test's measurements on GitHub's Windows runner.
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

/// Import the untyped pointer type the Win32 handle conversion takes.
/// What:
///     `c_void` is the C pointer's target type with no value behind it.
/// Why:
///     `HANDLE` wraps a raw `*mut c_void` in the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native pointer type.
/// ```
use std::ffi::c_void;

/// Import the way to read a child process's Win32 handle.
/// What:
///     `AsRawHandle` is a trait giving the raw handle value of an owned Win32 handle.
/// Why:
///     `QueryProcessCycleTime` takes the child's process handle after the child ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.processHandle.raw
/// ```
use std::os::windows::io::AsRawHandle;

/// Import the Windows-only settings of a process start.
/// What:
///     `CommandExt` is a trait adding `creation_flags` to `Command`.
/// Why:
///     Both programs are started without a visible console window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `windowsHide` option of `spawnSync`.
/// ```
use std::os::windows::process::CommandExt;

/// Import the record of a started program.
/// What:
///     `Child` is a program that already runs and can be waited for.
///     Its sibling `Output` holds what a finished program wrote.
/// Why:
///     Its handle stays open after `wait` until the value is dropped,
///     which is when the processor time is read.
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
///     Every turn starts one of the two programs with its own settings.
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
///     `Stdio::null()` connects a stream to nothing;
///     its siblings are `piped()` and `inherit()`.
/// Why:
///     Nobody answers the timed programs and their output is not read,
///     so neither stream pays for a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `stdio: 'ignore'` option of `spawn`.
/// ```
use std::process::Stdio;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time in Rust's standard library.
/// Why:
///     The shared comparison takes one per turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the Windows handle type.
/// What:
///     `HANDLE` is a reference to an operating-system object as a raw pointer.
/// Why:
///     `QueryProcessCycleTime` takes the process handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HANDLE } from 'win32-api';
/// ```
use windows::Win32::Foundation::HANDLE;

/// Import the Windows flag that starts a program without a console window.
/// What:
///     `CREATE_NO_WINDOW` is the process-creation flag for a console program with no visible window.
/// Why:
///     Both programs are started without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CREATE_NO_WINDOW from Win32 process creation.
/// ```
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// Import the Windows call that reads the processor cycles a process used.
/// What:
///     `QueryProcessCycleTime` asks Windows for the number of processor clock cycles a process has used.
///     Windows counts these cycles much more finely than the tick-sized processor times of `GetProcessTimes`,
///     which read zero or one 15.625 ms tick for a short program.
/// Why:
///     This is how Windows reports the processor work a finished program did,
///     and it tells an empty program's start from the command's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // QueryProcessCycleTime from kernel32.
/// ```
use windows::Win32::System::WindowsProgramming::QueryProcessCycleTime;

/// What:
///     The word that asks `wfwc` for its help answer.
///     `&str` is borrowed text built into the program;
///     its sibling `String` owns text that can change.
/// Why:
///     The help answer needs no service,
///     no administrator's permission and changes no firewall rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELP_WORD = '--help';
/// ```
const HELP_WORD: &str = "--help";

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
///     Placeholder before the five measurements on GitHub's Windows runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_THE_EMPTY_PROGRAM = 1000;
/// ```
const MOST_SPREAD_OF_THE_EMPTY_PROGRAM: f64 = 1000.0;

/// What:
///     Most processor time a help answer may take,
///     as a multiple of what the empty Rust program takes.
/// Why:
///     Placeholder before the five measurements on GitHub's Windows runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_OF_AN_EMPTY_PROGRAM = 1000;
/// ```
const MOST_TIMES_OF_AN_EMPTY_PROGRAM: f64 = 1000.0;

/// What:
///     The number of measurements the temporary run takes.
/// Why:
///     Five measurements come from one GitHub run,
///     as the brief asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASUREMENTS = 5;
/// ```
const MEASUREMENTS: usize = 5;

/// What:
///     `processor_time_of_a_turn` starts one program with these words,
///     waits for it to end,
///     and answers the processor cycles Windows reports for it.
///     `&str` lends a program or word;
///     `&[&str]` lends a list of words.
/// Why:
///     The command and the empty program are started exactly alike,
///     and the cycles are read from the child's own handle after it ended.
///     No program is left running because `wait` reaps it before the turn answers.
///     The shared comparison takes a `Duration`;
///     putting one cycle in one nanosecond scales both sides alike,
///     so the ratio is the ratio of processor cycles and the report's milliseconds are millionths of the cycle count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfATurn(program: string, words: string[]): number
/// ```
fn processor_time_of_a_turn(
    program: &str,
    words: &[&str],
) -> Duration {
    // What:     `Command::new(program)` begins the description of the program to start.
    // Why:      The test starts this build and not a `wfwc` that is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(program);
    // ```
    let mut command: Command = Command::new(program);
    // What:     `.args(words)` adds its words; `.stdin`, `.stdout` and `.stderr` connect its streams to nothing.
    // Why:      Neither program waits for input and neither output is read while timing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(words).stdin(null).stdout(null).stderr(null);
    // ```
    command
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What:     `creation_flags` passes Windows a number whose bits are settings.
    //           `CREATE_NO_WINDOW` is the bit for a console nobody sees,
    //           and `.0` takes the number out of the type that wraps it.
    // Why:      Both programs then start in the same way as a background console program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.options.windowsHide = true;
    // ```
    command.creation_flags(CREATE_NO_WINDOW.0);
    // What:     `.spawn()` starts the program and answers a handle to it.
    //           `.expect(...)` takes the handle out of its `Result` or ends the test with that message.
    // Why:      The test needs the running child's handle to read its processor time after it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(...);
    // ```
    let mut child: Child = command
        .spawn()
        .expect("start the program whose processor time is timed");
    // What:     `.wait()` waits for the program to end and reaps it.
    // Why:      No child is left behind, and its final processor time is available on its still-open handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await waitForExit(child);
    // ```
    let status: ExitStatus = child
        .wait()
        .expect("wait for the program whose processor time is timed");
    // What:     `assert!` ends the test when the condition is false and shows the text after it.
    // Why:      A program that failed at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!status.success) throw new Error(`${program} ended with ${status}`);
    // ```
    assert!(status.success(), "{program} ended with {status}");
    // What:     `HANDLE(child.as_raw_handle() as *mut c_void)` wraps the child's raw handle number
    //           in the type `QueryProcessCycleTime` takes without taking ownership of the handle.
    // Why:      The standard library keeps the handle open until `child` is dropped after this turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = child.processHandle;
    // ```
    let process: HANDLE = HANDLE(child.as_raw_handle() as *mut c_void);
    // What:     `let mut cycles: u64 = 0;` starts a zero processor cycle count, `u64` being the unsigned 64-bit number
    //           (siblings: `u32`, `i32`) that holds a cycle count, and `mut` lets the call write into it.
    // Why:      `QueryProcessCycleTime` writes the cycle count through a pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cycles = 0;
    // ```
    let mut cycles: u64 = 0;
    // What:     `QueryProcessCycleTime(process, &mut cycles)` asks Windows for the cycles the ended program used.
    //           `unsafe` marks the call that writes through the pointer;
    //           `.expect(...)` ends the test when Windows refuses.
    // Why:      Windows counts both kernel and user work in these processor cycles at a finer grain than its 15.625 ms ticks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queryProcessCycleTime(handle, cycles);
    // ```
    unsafe { QueryProcessCycleTime(process, &mut cycles) }
        .expect("read the processor cycles of the ended program");
    // What:     `Duration::from_nanos(cycles)` stores the cycle count in the shared comparison's duration value,
    //           one cycle in one nanosecond, and the tail expression returns it.
    // Why:      The comparison reads only ratios and spreads, which are the same in cycles and in scaled durations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cycles;
    // ```
    return Duration::from_nanos(cycles);
}

/// What:
///     The two sides that take turns:
///     the built `wfwc` command and the built empty Rust program.
/// Why:
///     Both come from this package,
///     so Cargo builds them with one toolchain and one profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandAndAnEmptyProgram = Record<string, never>;
/// ```
struct CommandAndAnEmptyProgram;

/// What:
///     `impl TimeASide for CommandAndAnEmptyProgram` gives the comparison the method it asks for.
/// Why:
///     A subject turn starts the command with `--help`,
///     and a control turn starts the empty program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommandAndAnEmptyProgram implements TimeASide { time(side: 'subject' | 'control'): number }
/// ```
impl TimeASide for CommandAndAnEmptyProgram {
    /// What:
    ///     Times one turn of the side:
    ///     `--help` for the subject,
    ///     no word for the empty program.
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
        // What:     `side == Side::Subject` asks whether this turn is the program under test.
        // Why:      The subject starts the command with its help word and the control starts the empty program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... }
        // ```
        if side == Side::Subject {
            // What:     `env!("CARGO_BIN_EXE_wfwc")` pastes in the path of the built command while this test is built,
            //           and `&[HELP_WORD]` lends a list with the help word.
            // Why:      The test times this build and not a `wfwc` that is installed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return processorTimeOfATurn(builtWfwc, ['--help']);
            // ```
            return processor_time_of_a_turn(env!("CARGO_BIN_EXE_wfwc"), &[HELP_WORD]);
        }
        // What:     `env!("CARGO_BIN_EXE_wfwc-empty-program")` pastes in the path of the built empty program,
        //           and `&[]` lends an empty word list.
        // Why:      The control is that program starting and ending with nothing in between.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return processorTimeOfATurn(builtEmptyProgram, []);
        // ```
        return processor_time_of_a_turn(env!("CARGO_BIN_EXE_wfwc-empty-program"), &[]);
    }
}

/// What:
///     `#[test]` registers the function as a test case.
/// Why:
///     The test fails when a help answer takes more than its bound of the empty program's processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a help answer costs little beside an empty Rust program', () => { ... });
/// ```
#[test]
fn a_help_answer_costs_little_beside_an_empty_rust_program() {
    // What:     `for measurement in 0..MEASUREMENTS` takes five measurements in one run.
    // Why:      The bound is set from five measurements on GitHub's Windows runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let measurement = 0; measurement < MEASUREMENTS; measurement += 1) { ... }
    // ```
    for measurement in 0..MEASUREMENTS {
        // What:     `CommandAndAnEmptyProgram` makes the value the comparison asks for turns.
        //           `mut` lets the comparison time through it.
        // Why:      Every measurement starts its own comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programs = new CommandAndAnEmptyProgram();
        // ```
        let mut programs: CommandAndAnEmptyProgram = CommandAndAnEmptyProgram;
        // What:     `compare_two_programs` runs the subject once and the control twice each round,
        //           takes more rounds while the verdict is not `Within`,
        //           and answers the judgement.
        // Why:      Its report carries every counted turn, the ratio and the control's spread.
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
                figure: Figure::Fastest,
                most_times: MOST_TIMES_OF_AN_EMPTY_PROGRAM,
                most_control_spread: MOST_SPREAD_OF_THE_EMPTY_PROGRAM,
            },
        );
        // What:     `println!` writes one line naming the measurement and the judgement's report.
        // Why:      The run's log keeps the numbers the final bound is set from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(`MEASUREMENT ${measurement + 1} | ${judged.line(...)}`);
        // ```
        println!(
            "MEASUREMENT {} | {}",
            measurement + 1,
            judged.line("SPEED wfwc | --help against an empty Rust program | processor time")
        );
    }
}

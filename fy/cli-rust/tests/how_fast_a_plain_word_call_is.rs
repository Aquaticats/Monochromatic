//! What:
//!     Times one plain-word call of a fixture function against a program that does nothing,
//!     in turns of processor time.
//! Why:
//!     A call is what a person runs at the shell,
//!     and it compiles and starts a generated program;
//!     the ratio against `true` says how much processor time that costs.
//!
//!     `#![cfg(target_os = "linux")]` builds this file only for Linux.
//!     `wait4` is the Linux call that reads a program's processor time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.platform !== 'linux') process.exit(0);
//! ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The speed test needs a disposable crate with a lockfile and the path of the built tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` runs a subject and a control that the shared crate
///     `package/speed-comparison-in-turns/core-rust` turns against each other,
/// and judges the ratio.
/// Why:
///     A busy computer slows both sides,
/// so the ratio says what the program costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
/// the most times allowed and how far the control may differ from itself,
///     `Figure` picks the fastest or the middle turn.
/// Why:
///     The limits of this test are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the way to start another program.
/// What:
///     `Command` describes a program,
/// its arguments and variables and where its streams go;
///     `Stdio` says what each stream is,
/// here nothing.
/// Why:
///     Both sides of the comparison are programs that are started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import a span of time.
/// What:
///     `Duration` is an amount of time with its unit in the type;
/// its sibling `Instant` is a moment on a clock.
/// Why:
///     The comparison asks a turn for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the shared fixture builder,
/// tool runner and binary path.
/// What:
///     `BIN` is the path of the built `rust-cli-fy` program,
///     `SUCCESS_STATUS` is exit code 0,
///     `clear_inherited_target_directory` removes inherited Cargo target variables from a started program,
///     `make_standalone_crate` writes a disposable crate with a lockfile,
///     and `run_tool` runs the built tool once and reads its output.
/// Why:
///     The speed test uses the same disposable crates and process helper as the other suites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BIN, SUCCESS_STATUS, clearInheritedTargetDirectory, makeStandaloneCrate, runTool } from './support/mod.ts';
/// ```
use support::{
    BIN,
    SUCCESS_STATUS,
    clear_inherited_target_directory,
    make_standalone_crate,
    run_tool,
};

/// What:
///     The program that does nothing,
///     which the subject is compared with.
/// Why:
///     A start that does no work is the baseline every turn is measured against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUE_PROGRAM = '/usr/bin/true';
/// ```
const TRUE_PROGRAM: &str = "/usr/bin/true";

/// What:
///     The one function the fixture crate's library declares.
/// Why:
///     The call prints its answer,
///     which proves the generated program ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_SOURCE = 'pub fn answer() -> u32 { 42 }\n';
/// ```
const FIXTURE_SOURCE: &str = "pub fn answer() -> u32 { 42 }\n";

/// What:
///     What the called function prints.
/// Why:
///     The answer proves the call did its work before it is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_ANSWER = '42\n';
/// ```
const EXPECTED_ANSWER: &str = "42\n";

/// What:
///     Rounds of each side thrown away first,
///     while the generated program is built into the fixture's target folder.
/// Why:
///     The first call builds the generated program;
///     later calls reuse the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
///     Counted rounds of each side before the first verdict.
/// Why:
///     Five calls settle the fastest one;
///     `usize` counts them,
///     its siblings being `u32` and `u64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;

/// What:
///     Counted rounds of each side before a failing verdict.
/// Why:
///     One busy moment of the computer costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the two arms of `true` may differ before the run says nothing.
/// Why:
///     A turn near the fastest is compared,
///     which a busy moment barely moves.
///     Measured 2026-12-25 (rented Google Cloud machine,
///     4 processors,
///     with nothing else to do):
///     the two arms differed by 0.6 to 6.6 percent over five runs.
///     A quarter is about four times the most of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_TRUE = 1.25;
/// ```
const MOST_SPREAD_OF_TRUE: f64 = 1.25;

/// What:
///     Most processor time one call may take,
///     as a multiple of what `true` takes.
/// Why:
///     One and a half times the highest ratio measured on unchanged code,
///     rounded up to a hundredth.
///     Measured 2026-12-25 (rented Google Cloud machine,
///     4 processors,
///     with nothing else to do):
///     ratios 117.647 to 126.626 over five runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_DOING_NOTHING = 189.94;
/// ```
const MOST_TIMES_DOING_NOTHING: f64 = 189.94;

/// What:
///     Starts one program with both streams thrown away,
///     waits for it to end
///     and answers the processor time it and its waited-for children used.
/// Why:
///     `rust-cli-fy` starts Cargo,
///     which starts rustc,
///     and `wait4` counts the whole tree's processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfATurn(command: Command): number
/// ```
fn processor_time_of_a_turn(command: &mut Command) -> Duration {
    // What:     `.stdout(Stdio::null())` and `.stderr(Stdio::null())` throw both streams away,
    //           and `.spawn()` starts the program and answers a handle to it.
    // Why:      The answer is not read here; the status says whether it worked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.stdio('ignore').spawn();
    // ```
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the program");
    // What:     `i32::try_from(child.id())` narrows the process number to the signed 32-bit number `wait4` takes;
    //           `i32` is signed, its siblings being the unsigned `u32` and the wider `i64`.
    // Why:      `wait4` takes the number as a C integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
    // What:     `status` receives the exit status and `usage` the resource usage;
    //           `unsafe { std::mem::zeroed() }` fills the C record with zero bytes before the call.
    // Why:      `wait4` writes both through pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = new Int32Array(1); const usage = {};
    // ```
    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // What:     `libc::wait4(pid, &mut status, 0, &mut usage)` waits for the process to end,
    //           reaps it and fills in its resource usage; `unsafe` marks the call writing through both pointers.
    // Why:      One call both waits and reports the processor time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = wait4(pid, status, 0, usage);
    // ```
    let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    // `assert_eq!` stops the test unless `wait4` answered the very process number it waited on.
    assert_eq!(
        waited,
        pid,
        "wait4 failed: {}",
        std::io::Error::last_os_error()
    );
    // What:     `libc::WIFEXITED(status)` asks whether the program ended normally and
    //           `libc::WEXITSTATUS(status)` reads its exit code, which must be zero.
    // Why:      A program that failed at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!exitedWithZero(status)) throw new Error(`ended with ${status}`);
    // ```
    let succeeded = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
    // `assert!` ends the test when the program did not succeed.
    assert!(succeeded, "the program ended with status {status}");
    // What:     `child.wait()` tells the standard library the program was reaped; `wait4` already reaped it.
    // Why:      A spawned child dropped unwaited is the `zombie_processes` lint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _ = child.wait();
    // What:     `ru_utime` and `ru_stime` are the user and kernel processor time as seconds and microseconds;
    //           the casts read them as the unsigned 64-bit `u64` of `Duration`, its narrower sibling being `u32`.
    // Why:      The comparison takes a `Duration`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = usage.ru_utime.tv_sec + usage.ru_stime.tv_sec;
    // ```
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    // The microseconds of both halves, added.
    let microseconds = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    // What:     `u32::try_from(microseconds * 1_000)` turns the sum into nanoseconds,
    //           `u32` being the unsigned 32-bit whole number `Duration` takes for nanoseconds.
    // Why:      `Duration` counts small parts in nanoseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanoseconds = microseconds * 1000;
    // ```
    let nanoseconds: u32 =
        u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
    // What:     `Duration::new(seconds, nanoseconds)` builds the span; the tail expression returns it.
    // Why:      It is the turn's time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1e9 + nanoseconds;
    // ```
    return Duration::new(seconds, nanoseconds);
}

/// What:
///     The two sides that take turns:
///     one plain-word call and `true`.
/// Why:
///     A turn of either side needs the fixture folder and the manifest path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACallAndTrue = { folder: string; manifest: string };
/// ```
struct ACallAndTrue {
    /// The fixture crate's folder,
    /// the working folder of the call.
    folder: std::path::PathBuf,
    /// The path of the fixture crate's manifest,
    /// passed to the tool.
    manifest: String,
}

/// What:
///     `impl TimeASide for ACallAndTrue` gives the comparison the method it asks for.
/// Why:
///     The subject calls the fixture function and the control does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ACallAndTrue { time(side: 'subject' | 'control'): number }
/// ```
impl TimeASide for ACallAndTrue {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `side == Side::Subject` asks whether this turn is the program under test.
        // Why:      The two sides are different programs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... }
        // ```
        if side == Side::Subject {
            // What:     `Command::new(BIN)` names the built tool, and the calls set the working folder, the arguments
            //           and the offline variable; `clear_inherited_target_directory` drops inherited target variables.
            // Why:      The fixture crate keeps its generated program under its own target folder,
            //           and the test runs offline as the other suites do.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const command = new Command(BIN, [this.manifest, 'answer'], { cwd: this.folder });
            // command.env.CARGO_NET_OFFLINE = 'true'; delete command.env.CARGO_TARGET_DIR;
            // ```
            let mut command = Command::new(BIN);
            // The working folder, the two arguments and the offline variable.
            command
                .current_dir(&self.folder)
                .args([self.manifest.as_str(), "answer"])
                .env("CARGO_NET_OFFLINE", "true");
            // `clear_inherited_target_directory` takes a borrowed command to change it.
            clear_inherited_target_directory(&mut command);
            // What:     `processor_time_of_a_turn(&mut command)` starts the call and answers its processor time.
            // Why:      It is the subject's turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return processorTimeOfATurn(command);
            // ```
            return processor_time_of_a_turn(&mut command);
        }
        // What:     `Command::new(TRUE_PROGRAM)` describes the control program, which takes no arguments.
        // Why:      It pays a start and no work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command('/usr/bin/true');
        // ```
        let mut command = Command::new(TRUE_PROGRAM);
        // The control's processor time.
        return processor_time_of_a_turn(&mut command);
    }
}

/// What:
///     `#[test]` registers this function as a test;
///     it fails when one plain-word call takes more processor time than the bound allows beside `true`.
/// Why:
///     A slower call is a slower answer for the person at the shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one plain-word call costs little beside a program that does nothing', () => {});
/// ```
#[test]
fn one_plain_word_call_costs_little_beside_a_program_that_does_nothing() {
    // What:     `make_standalone_crate` writes a disposable crate with its own `[workspace]` and lockfile.
    // Why:      The tool refuses a crate without a lockfile and an ancestor workspace could absorb it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = makeStandaloneCrate('speed', 'fixture-speed', undefined, FIXTURE_SOURCE);
    // ```
    let fixture = make_standalone_crate("speed", "fixture-speed", None, FIXTURE_SOURCE);
    // What:     `fixture.path().join("Cargo.toml")` is the manifest path inside the fixture folder;
    //           `.to_str()` reads it as UTF-8 text and `.expect(...)` stops the test when it is not.
    // Why:      The tool takes its crate argument as a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifest = join(fixture.path, 'Cargo.toml');
    // ```
    let manifest = fixture
        .path()
        .join("Cargo.toml")
        .to_str()
        .expect("the fixture path is UTF-8")
        .to_string();
    // What:     `run_tool` runs the built tool once with the manifest and function name and keeps its output.
    // Why:      A test must prove the call does its work before timing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const once = runTool(fixture.path, [manifest, 'answer']);
    // ```
    let once = run_tool(fixture.path(), &[manifest.as_str(), "answer"]);
    // `assert_eq!` stops the test with the tool's message unless the call ended with status 0.
    assert_eq!(
        once.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&once.stderr)
    );
    // What:     `String::from_utf8` reads the printed answer as UTF-8 text and `.expect(...)` stops the test when it is not.
    // Why:      The printed answer proves the generated program ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(new TextDecoder().decode(once.stdout), EXPECTED_ANSWER);
    // ```
    let printed = String::from_utf8(once.stdout).expect("the answer is UTF-8");
    // `assert_eq!` ends the test when the call printed anything else.
    assert_eq!(printed, EXPECTED_ANSWER);
    // What:     `ACallAndTrue { ... }` fills the record; `.to_path_buf()` copies the borrowed folder into an owned path.
    // Why:      The comparison asks the record for turns until the test ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = { folder: fixture.path, manifest };
    // ```
    let mut programs = ACallAndTrue {
        folder: fixture.path().to_path_buf(),
        manifest,
    };
    // What:     `compare_two_programs` takes the turns and answers a judgement;
    //           `.expect_within` prints its numbers and stops the test unless within the bound.
    // Why:      Every run leaves the ratio it was judged on in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(programs, rounds, bounds).expectWithin('a plain-word call against true');
    // ```
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DOING_NOTHING,
            most_control_spread: MOST_SPREAD_OF_TRUE,
        },
    )
    .expect_within("speed: a plain-word call against true, processor time");
}

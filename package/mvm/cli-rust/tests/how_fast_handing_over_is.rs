//! What:
//!     Times a call this program hands over to Node against today's TypeScript program run directly,
//!     in turns on the clock,
//!     and holds the wrapper to a small multiple of the control.
//! Why:
//!     Handing over must add as little time as it can to every `mvm` call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-handing-over-is.test.ts: alternate the built wrapper and node cli.ts scan-a-branch --bogus.
//! ```

// What:     `#![cfg(unix)]` builds this test binary only for Unix systems.
// Why:      the wrapper it times exists on Unix alone.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') process.exit(0);
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The control command needs the checkout's TypeScript file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the command builder that starts one program.
/// What:
///     `Command` describes a program and its arguments and starts it.
///     Its sibling `Child` is the handle a running process returns.
/// Why:
///     Each side of the comparison is one real run of the same call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the clock span types.
/// What:
///     `Duration` is a span of time and `Instant` is a moment on the clock.
///     Their sibling is a bare number whose unit the reader must remember.
/// Why:
///     The test times one turn and compares the two programs' turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` runs a subject and a control that the shared crate
///     `package/speed-comparison-in-turns/core-rust` turns against each other,
/// and judges the ratio.
///     Its sibling `judge` would need the turns collected by hand.
/// Why:
///     A busy computer slows both sides,
/// so the ratio says what the wrapper costs.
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
/// the most times allowed and how far the control may differ from itself;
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

/// The built `mvm` binary Cargo gives this test.
/// What:
///     `env!("CARGO_BIN_EXE_mvm")` is Cargo's path for this crate's binary target.
///     Its sibling `option_env!` would let it be absent.
/// Why:
///     The subject is the wrapper program people run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.CARGO_BIN_EXE_mvm;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_mvm");

/// The line today's TypeScript program prints when its strict branch-scan parser refuses `--bogus`.
/// What:
///     This text proves the message was produced rather than a stand-in's empty answer.
///     Its sibling is the whole one-line refusal,
/// which names the option and the program.
/// Why:
///     A turn that failed or printed nothing would look fast and must not pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSAL_TEXT = "mvm: Unknown option '--bogus'";
/// ```
const REFUSAL_TEXT: &str = "mvm: Unknown option '--bogus'";

/// The arguments each side runs.
/// What:
///     `scan-a-branch --bogus` is refused by the branch scan's own parser and exits two.
///     Its sibling `--version` is refused by this program itself now,
/// so it would not time the handing over.
/// Why:
///     The call must be one this program still hands to Node and that does no work there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARGUMENTS = ['scan-a-branch', '--bogus'];
/// ```
const ARGUMENTS: &[&str] = &["scan-a-branch", "--bogus"];

/// The status today's TypeScript program ends a branch-scan refusal with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_OF_A_REFUSED_CALL = 2;
/// ```
const STATUS_OF_A_REFUSED_CALL: i32 = 2;

/// The warm-up rounds thrown away before counting.
/// What:
///     `1` round lets the file cache warm both programs.
///     Its sibling `0` would count a cold first turn.
/// Why:
///     The first start reads files no earlier turn read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// The counted rounds before the first verdict.
/// What:
///     `20` rounds give at least twenty pairs of turns as the task asks.
///     Its sibling `5` is fewer samples and a noisier ratio.
/// Why:
///     The ratio and its spread are judged from those pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 20;
/// ```
const COUNTED_ROUNDS: usize = 20;

/// The counted rounds at most before a failing verdict.
/// What:
///     `30` rounds let a borderline run collect more samples.
///     Its sibling `20` would stop at the first verdict.
/// Why:
///     One busy moment should cost more turns,
/// not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 30;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 30;

/// Most times the wrapper may take what the direct program takes.
/// What:
///     `1.25` allows a quarter more clock time.
///     Its sibling `1.0` would fail on any run-to-run noise.
/// Why:
///     One `exec` of a tiny Rust program over Node's start is well under this;
///     a wrapper that started a second Node or did real work would exceed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_DIRECT = 1.25;
/// ```
const MOST_TIMES_DIRECT: f64 = 1.25;

/// Most the two control arms may differ before the run says nothing.
/// What:
///     `2.0` lets the control differ by up to double on a busy machine.
///     Its sibling `1.25` is tighter and can make a loaded run inconclusive.
/// Why:
///     The shared comparison refuses a verdict when the control itself disagrees too much.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 2.0;
/// ```
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// The two programs that take turns.
/// What:
///     `Programs` holds today's TypeScript file path,
/// which the control runs.
///     Its sibling is a function pair,
/// which the trait cannot carry through the comparison.
/// Why:
///     `TimeASide` gives the shared comparison one `time` method for both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Programs = { scriptPath: string };
/// ```
struct Programs {
    /// Today's TypeScript program's absolute path.
    script_path: PathBuf,
}

/// Time one turn of the named side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// time(side) {
///   const started = performance.now();
///   const result = side === 'subject' ? spawnSync(BIN, ARGUMENTS) : spawnSync('node', [scriptPath, ...ARGUMENTS]);
///   check(result);
///   return performance.now() - started;
/// }
/// ```
impl TimeASide for Programs {
    /// Run the call once through the wrapper or directly and answer the clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     read the clock just before starting the program.
        // Why:      one turn measures from start call to finished output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = performance.now();
        // ```
        let started: Instant = Instant::now();
        // What:     build the command of this side.
        // Why:      the subject runs the wrapper; the control runs Node directly on today's file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = side === 'subject' ? new Command(BIN) : new Command('node');
        // ```
        let mut command: Command = if side == Side::Subject {
            Command::new(BIN)
        } else {
            Command::new("node")
        };
        if side == Side::Control {
            // What:     the control needs today's TypeScript program as Node's script argument.
            // Why:      this is what the wrapper hands over to.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command.arg(self.scriptPath);
            // ```
            command.arg(self.script_path.as_path());
        }
        // What:     give the program the arguments of the timed call.
        // Why:      this is the work the task times.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.args(ARGUMENTS);
        // ```
        command.args(ARGUMENTS);
        // What:     run the program to completion and collect its output and status.
        // Why:      a counted turn must really have reached today's program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = spawnSync(command);
        // ```
        let output = command.output().expect("the timed program must start");
        // What:     read the clock when the program has finished.
        // Why:      the span of this turn is the difference from `started`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const elapsed = performance.now() - started;
        // ```
        let elapsed: Duration = started.elapsed();
        // What:     both stdout and stderr are decoded lossily for the message check.
        // Why:      the refusal line may sit in either stream across versions; its presence proves real work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = output.stdout.toString() + output.stderr.toString();
        // ```
        let text: String = format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice()),
        );
        // What:     the turn must end as a branch-scan refusal does and hold its line.
        // Why:      a fast failure would otherwise look cheaper than the control.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (output.status !== STATUS_OF_A_REFUSED_CALL || !text.includes('mvm: Unknown option')) throw new Error('...');
        // ```
        assert_eq!(
            output.status.code(),
            Some(STATUS_OF_A_REFUSED_CALL),
            "the timed program must refuse the call: {text}"
        );
        assert!(
            text.contains(REFUSAL_TEXT),
            "the timed program must print {REFUSAL_TEXT:?}: {text}"
        );
        // What:     return this turn's span to the shared comparison.
        // Why:      the comparison judges the ratio of the pooled turns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return elapsed;
        // ```
        return elapsed;
    }
}

/// Hand the call over for at most a quarter more time than today's program alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('costs at most 1.25 times node cli.ts scan-a-branch --bogus in turns', () => { ... });
/// ```
#[test]
fn handing_over_costs_at_most_a_quarter_over_running_todays_program_directly() {
    // What:     locate today's TypeScript program from this crate's checkout.
    // Why:      the control must run the very file the wrapper hands over to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = join(import.meta.dirname, '../cli/src/cli.ts');
    // ```
    let script_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/cli.ts");
    // What:     build the two-program runner.
    // Why:      the shared comparison calls its `time` method in turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = new Programs(script);
    // ```
    let mut programs = Programs {
        script_path,
    };
    // What:     compare the wrapper and the direct program for at least twenty counted rounds.
    // Why:      the task asks for at least twenty pairs, and a borderline run may take more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged = compareTwoPrograms(programs, { warmUp: 1, atLeast: 20, atMost: 30 }, bounds);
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
            most_times: MOST_TIMES_DIRECT,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    // What:     print the numbers and fail unless the wrapper is within its bound.
    // Why:      the test states the ratio and rejects a slower hand-over or a run that learned nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // judged.expectWithin('mvm handing over scan-a-branch --bogus');
    // ```
    judged.expect_within("mvm handing over scan-a-branch --bogus");
}

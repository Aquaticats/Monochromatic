//! What:
//! Real programs compared:
//! one that is the control's program passes,
//! and one that does a known part more is refused.
//! Why:
//! The scripted cases show the arithmetic;
//! only real programs show that a comparison on a shared computer tells the two apart.
//!
//! The programs wait and do not compute,
//! so the tests load no processor.

// What:     `#![cfg(unix)]` with a leading `!` keeps this whole file out of Windows' tests.
// Why:      `sleep` is a program of Unix systems.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') return;
// ```
#![cfg(unix)]

use monochromatic_empty_home as _;

/// Import the runner of programs.
/// What:
///     `Command` starts a program,
///     as `spawn` of `node:child_process` does.
/// Why:
///     Every turn is one program run to its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time.
/// Why:
///     Each turn answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the moment of a clock.
/// What:
///     `Instant` is a moment of a clock that never goes back.
/// Why:
///     A turn is the span from the start to the end of a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::Instant;

/// Import the comparison of two programs.
/// What:
///     `compare_two_programs` with its `Rounds`,
/// `Side` and `TimeASide`.
/// Why:
///     The cases are used as a caller uses the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms, type Rounds, type Side, type TimeASide } from '../src/comparing_two_programs.ts';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds;
/// Import which program takes a turn (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;
/// Import the interface a caller implements (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;
/// Import the comparison itself (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;
/// Import what a subject is held to (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds;
/// Import the figure that stands for an arm (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;
/// Import the three verdicts (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::Verdict;

/// How long the control waits,
/// in seconds,
/// as `sleep` reads it.
const CONTROL_WAIT: &str = "0.040";

/// The known part the slower program waits more:
/// half as long again.
const SLOWER_BY: &str = "0.020";

/// Most the subject may take,
/// as a multiple of the control.
/// The same program takes 1.00 times,
/// the slower one about 1.5 times.
const MOST_TIMES: f64 = 1.2;

/// Most the control may differ from itself.
const MOST_CONTROL_SPREAD: f64 = 1.1;

/// Rounds of each comparison.
const ROUNDS: Rounds = Rounds {
    warm_up: 1,
    at_least: 5,
    at_most: 15,
};

/// The control waits once;
/// the subject waits for each of its arguments in turn.
/// `&'static [&'static str]` is a borrowed list of borrowed texts that live as long as the program runs,
/// as literals do,
/// so the record needs no copy of them.
struct Waiting {
    /// What the subject waits for,
    /// one after another.
    subject: &'static [&'static str],
}

/// Waits are programs that take turns.
impl TimeASide for Waiting {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        let waits: &[&str] = if side == Side::Subject {
            self.subject
        } else {
            &[CONTROL_WAIT]
        };
        let started: Instant = Instant::now();
        // What:     `sleep` adds up its arguments; `.args` hands it the list, `.status()` runs it to its end,
        //           `.expect` stops the test when it cannot be started.
        // Why:      One program for every side: only how long it waits differs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { status } = spawnSync('sleep', waits);
        // ```
        let status = Command::new("sleep")
            .args(waits)
            .status()
            .expect("start sleep");
        assert!(status.success(), "sleep ended with {status}");
        // `.elapsed()` is the span since the moment.
        return started.elapsed();
    }
}

/// Compares a subject that waits for `subject` with the control.
fn compared(subject: &'static [&'static str]) -> (Verdict, String) {
    let mut programs: Waiting = Waiting {
        subject,
    };
    let judged = compare_two_programs(
        &mut programs,
        ROUNDS,
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    let line: String = judged.line("sleep");
    println!("{line}");
    return (judged.verdict, line);
}

/// The same program passes.
#[test]
fn the_same_program_is_within_its_bound() {
    let (verdict, line) = compared(&[CONTROL_WAIT]);
    assert_eq!(verdict, Verdict::Within, "{line}");
}

/// A program that does a known part more is refused.
#[test]
fn a_program_that_waits_a_half_more_is_over_its_bound() {
    let (verdict, line) = compared(&[CONTROL_WAIT, SLOWER_BY]);
    assert_eq!(verdict, Verdict::Over, "{line}");
}

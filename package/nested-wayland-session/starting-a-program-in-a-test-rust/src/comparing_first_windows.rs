//! Takes turns timing the first window of two programs,
//! and judges how many times the one took the other.
//!
//! An absolute time says nothing on a shared runner,
//! so the program under test is timed in turns with the smallest window of its toolkit,
//! in the same compositor,
//! as `expectWithinTimesOfControl` of the TypeScript test harness compares two sides:
//! the fastest turn of each counts,
//! because what a busy computer adds to a turn is only ever time;
//! which side goes first alternates;
//! and a comparison over its bound takes more turns before it fails,
//! so that one busy moment costs turns and not a false failure.

/// Import the compositor that programs are timed in.
/// What:
///     `CompositorForTimedStarts` starts a program and answers how long its window took;
///     `TimedProgram` is a program with its arguments and variables.
/// Why:
///     Both sides are timed in one compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompositorForTimedStarts, TimedProgram } from './how_soon_the_first_window_shows.ts';
/// ```
use crate::how_soon_the_first_window_shows::CompositorForTimedStarts;

/// The program type,
/// imported like the compositor.
/// What:
///     `TimedProgram` is a program with its arguments and variables.
/// Why:
///     The assertion below takes two of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimedProgram } from './how_soon_the_first_window_shows.ts';
/// ```
use crate::how_soon_the_first_window_shows::TimedProgram;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time.
/// Why:
///     Each turn gives one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     Counted turns each side takes before the first verdict.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `i64`).
/// Why:
///     The fastest of five is near what the start itself costs,
///     and each turn costs a window's start on a runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS = 5;
/// ```
pub const TURNS: usize = 5;

/// Counted turns each side takes at most:
/// a comparison still over its bound goes on to here.
pub const TURNS_AT_MOST: usize = 15;

/// What:
///     Which side of the comparison a turn is for.
///     An `enum` is one of a fixed set of values;
///     `#[derive(Clone, Copy)]` lets a value be copied by assignment.
/// Why:
///     The caller times whichever side it is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Side = 'subject' | 'control';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The program under test.
    Subject,
    /// The smallest window of its toolkit.
    Control,
}

/// What:
///     What the turns of both sides came to.
///     `#[derive(Debug)]` lets it be printed;
///     `f64` is a 64-bit fraction,
///     as a TS `number` is.
/// Why:
///     A run that passes writes these,
///     so a bound can be set again from the logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Comparison = { subject: number[]; control: number[]; ratio: number };
/// ```
#[derive(Debug)]
pub struct Comparison {
    /// Every counted turn of the program under test,
    /// in order.
    pub subject: Vec<Duration>,
    /// Every counted turn of the control,
    /// in order.
    pub control: Vec<Duration>,
    /// The fastest subject turn divided by the fastest control turn.
    pub ratio: f64,
}

/// What:
///     Takes turns of both sides and compares their fastest.
///     `impl FnMut(Side) -> Duration` is any function that takes a side,
///     may change what it holds,
///     and answers a time.
///     One turn of each side is taken first and not counted.
/// Why:
///     The first start of a program fills font and code caches that later starts read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareInTurns(turn: (side: Side) => number, mostTimes: number): Comparison
/// ```
pub fn compare_in_turns(
    mut turn: impl FnMut(Side) -> Duration,
    most_times: f64,
) -> Comparison {
    // The turns that warm the caches, which are not counted.
    turn(Side::Subject);
    turn(Side::Control);
    // What:     `Vec::new()` is an empty list; `mut` lets it grow.
    // Why:      Each counted turn is added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subject: number[] = [];
    // ```
    let mut subject: Vec<Duration> = Vec::new();
    // The control's counted turns.
    let mut control: Vec<Duration> = Vec::new();
    // What:     The loop goes on while there are too few turns, or the bound is passed and turns are left.
    //           `||` stops at its first true side, so the ratio is read only once there are turns.
    //           `&subject` lends the list.
    // Why:      A passing comparison stops early; a failing one gets more turns first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (subject.length < TURNS || (subject.length < TURNS_AT_MOST && ratioOfFastest() > mostTimes)) { ... }
    // ```
    while subject.len() < TURNS
        || (subject.len() < TURNS_AT_MOST && ratio_of_fastest(&subject, &control) > most_times)
    {
        // What:     `%` is the remainder of a division, as in TS.
        // Why:      Each side goes first in every other round, so neither always runs after the other.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (subject.length % 2 === 0) { ... }
        // ```
        if subject.len() % 2 == 0 {
            // What:     `.push(x)` appends to a list.
            // Why:      The turn is counted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // subject.push(turn('subject'));
            // ```
            subject.push(turn(Side::Subject));
            control.push(turn(Side::Control));
        } else {
            control.push(turn(Side::Control));
            subject.push(turn(Side::Subject));
        }
    }
    // What:     `Comparison { ... }` makes the value, and without a `;` it is what the function answers.
    //           `ratio_of_fastest` is read before the lists move into it.
    // Why:      Hand back the turns and their ratio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ratio: ratioOfFastest(), subject, control };
    // ```
    return Comparison {
        ratio: ratio_of_fastest(&subject, &control),
        subject,
        control,
    };
}

/// What:
///     One line that says what was measured:
///     the fastest turns,
///     their ratio and every turn.
///     `&Comparison` lends the value;
///     `String` is owned text (sibling:
///     `&str`,
///     borrowed).
/// Why:
///     A passing run leaves its numbers in the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportLine(what: string, comparison: Comparison): string
/// ```
pub fn report_line(
    what: &str,
    comparison: &Comparison,
) -> String {
    // What:     `format!` builds text from a pattern; `{:.1}` writes a number with one decimal,
    //           `{:?}` the inner form of a list.
    // Why:      The words say which program and against what.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `FIRST WINDOW | ${what} | ...`;
    // ```
    return format!(
        "FIRST WINDOW | {what} | fastest {:.1} ms against {:.1} ms | ratio {:.2} | {} turns | ms {:?} against {:?}",
        milliseconds(fastest(&comparison.subject)),
        milliseconds(fastest(&comparison.control)),
        comparison.ratio,
        comparison.subject.len(),
        whole_milliseconds(&comparison.subject),
        whole_milliseconds(&comparison.control),
    );
}

/// What:
///     Times `subject` in turns with `control` in `compositor`,
///     prints what was measured,
///     and fails the test when the subject's fastest first window took more than `most_times` the control's.
/// Why:
///     The assertion every window program's speed test makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function expectFirstWindowWithinTimesOf(what, compositor, subject, control, mostTimes): Promise<void>
/// ```
pub fn expect_first_window_within_times_of(
    what: &str,
    compositor: &mut CompositorForTimedStarts,
    subject: &TimedProgram,
    control: &TimedProgram,
    most_times: f64,
) {
    // What:     `|side| ...` is a closure, an arrow function, which borrows the compositor and both programs.
    //           `match` picks by the side.
    // Why:      `compare_in_turns` asks for one turn at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const comparison = compareInTurns((side) => compositor.timeToFirstWindow(side === 'subject' ? subject : control), mostTimes);
    // ```
    let comparison: Comparison = compare_in_turns(
        |side| match side {
            Side::Subject => return compositor.time_to_first_window(subject),
            Side::Control => return compositor.time_to_first_window(control),
        },
        most_times,
    );
    // What:     `println!` writes a line, which the test runner shows for a failed test and with `--no-capture`.
    // Why:      The numbers stand in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(reportLine(what, comparison));
    // ```
    println!("{}", report_line(what, &comparison));
    // What:     `assert!` stops the test with the message when the condition is false.
    // Why:      This is the test's verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(comparison.ratio <= mostTimes, `...`);
    // ```
    assert!(
        comparison.ratio <= most_times,
        "{what}: its first window took {:.2} times the control's, and {most_times} is allowed\n{}",
        comparison.ratio,
        report_line(what, &comparison)
    );
}

/// The fastest turn of a side,
/// or nothing at all for a side with none,
/// which no caller has.
fn fastest(turns: &[Duration]) -> Duration {
    // What:     `.iter().min()` finds the smallest item, answering nothing for an empty list;
    //           `.copied()` turns the borrowed item into a value; `.unwrap_or_default()` gives zero for nothing.
    // Why:      The fastest turn is the one nearest to what the start itself costs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(...turns);
    // ```
    return turns.iter().min().copied().unwrap_or_default();
}

/// The fastest subject turn divided by the fastest control turn.
fn ratio_of_fastest(
    subject: &[Duration],
    control: &[Duration],
) -> f64 {
    // What:     `.as_secs_f64()` is the time in seconds as a fraction.
    // Why:      A ratio of two spans.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(...subject) / Math.min(...control);
    // ```
    return fastest(subject).as_secs_f64() / fastest(control).as_secs_f64();
}

/// A time in milliseconds,
/// with its fraction.
fn milliseconds(span: Duration) -> f64 {
    return span.as_secs_f64() * 1000.0;
}

/// Every turn of a side in whole milliseconds.
fn whole_milliseconds(turns: &[Duration]) -> Vec<u128> {
    // What:     `.map(f)` changes each item; `Duration::as_millis` is the whole milliseconds as `u128`,
    //           a whole number of 128 bits; `.collect()` gathers the results into a list.
    // Why:      The line stays short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return turns.map((turn) => Math.trunc(turn));
    // ```
    return turns.iter().map(Duration::as_millis).collect();
}

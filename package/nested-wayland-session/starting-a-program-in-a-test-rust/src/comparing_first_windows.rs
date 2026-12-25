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
///     The turns of a comparison while they are taken:
///     the caller asks which side is next,
///     takes that turn,
///     and records what it took,
///     until no side is next.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `i64`).
/// Why:
///     The caller takes each turn in its own loop,
///     so a turn can use whatever the caller holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TurnsSoFar { nextSide(): Side | undefined; record(side: Side, took: number): void; comparison(): Comparison }
/// ```
pub struct TurnsSoFar {
    /// Most the fastest subject turn may take,
    /// as a multiple of the fastest control turn.
    most_times: f64,
    /// Turns recorded,
    /// the two that warm caches among them.
    recorded: usize,
    /// The counted turns of the program under test.
    subject: Vec<Duration>,
    /// The counted turns of the control.
    control: Vec<Duration>,
}

/// What:
///     `impl` adds functions to the type,
///     as methods of a class.
/// Why:
///     Which side is next follows from the turns recorded so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The methods of class TurnsSoFar.
/// ```
impl TurnsSoFar {
    /// What:
    ///     No turns yet,
    ///     with the bound the comparison is held to.
    ///     `Self` is the type being built.
    /// Why:
    ///     A comparison over its bound takes more turns,
    ///     so the bound is known from the start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(mostTimes: number)
    /// ```
    pub fn new(most_times: f64) -> Self {
        // What:     `Vec::new()` is an empty list; a field written alone takes the local or parameter of its name.
        // Why:      Each counted turn is added later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { mostTimes, recorded: 0, subject: [], control: [] };
        // ```
        return Self {
            most_times,
            recorded: 0,
            subject: Vec::new(),
            control: Vec::new(),
        };
    }

    /// What:
    ///     The side whose turn is next,
    ///     or nothing when the comparison is over.
    ///     `Option<Side>` is a side or nothing (`Some(side)` or `None`);
    ///     `&self` lends the turns to read.
    /// Why:
    ///     One turn of each side warms caches first and is not counted;
    ///     after those each round takes one turn
    ///     of each side,
    ///     and the side that goes first alternates,
    ///     so neither always runs after the other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextSide(): Side | undefined
    /// ```
    pub fn next_side(&self) -> Option<Side> {
        // What:     `Some(x)` is the "a value is there" form of `Option`.
        // Why:      The two warming turns come first, subject then control.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.recorded === 0) return 'subject';
        // ```
        if self.recorded == 0 {
            return Some(Side::Subject);
        }
        if self.recorded == 1 {
            return Some(Side::Control);
        }
        // What:     `/` divides whole numbers and drops the remainder; `%` is that remainder.
        // Why:      Which round this is, and whether its first turn has been taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const round = Math.floor((this.recorded - 2) / 2);
        // ```
        let round: usize = (self.recorded - 2) / 2;
        // Whether the round's first turn has been taken.
        let second: bool = (self.recorded - 2) % 2 == 1;
        if !second && !self.wants_another_round() {
            // What:     `None` is the "nothing" form of `Option`.
            // Why:      The comparison is over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // The subject goes first in every other round, starting with the first.
        let subject_first: bool = round % 2 == 0;
        if subject_first != second {
            return Some(Side::Subject);
        }
        return Some(Side::Control);
    }

    /// What:
    ///     Records what the turn of `side` took.
    ///     `&mut self` lends the turns to change.
    /// Why:
    ///     The warming turns are only counted as taken.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record(side: Side, took: number): void
    /// ```
    pub fn record(
        &mut self,
        side: Side,
        took: Duration,
    ) {
        // What:     `+=` adds to a number in place. `match` picks by the side; `.push(x)` appends to a list.
        // Why:      Turns after the first two are counted for their side.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.recorded += 1; if (this.recorded > 2) (side === 'subject' ? this.subject : this.control).push(took);
        // ```
        self.recorded += 1;
        if self.recorded <= 2 {
            return;
        }
        match side {
            Side::Subject => self.subject.push(took),
            Side::Control => self.control.push(took),
        }
    }

    /// What:
    ///     What the counted turns came to.
    ///     `self` without `&` takes the turns over,
    ///     and they end here.
    ///     `ratio_of_fastest` reads them before the lists move into the answer.
    /// Why:
    ///     Asked once,
    ///     when no side is next.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// comparison(): Comparison
    /// ```
    pub fn comparison(self) -> Comparison {
        // The ratio of the two fastest turns.
        let ratio: f64 = ratio_of_fastest(&self.subject, &self.control);
        // Without a `;` the value is what the function answers.
        return Comparison {
            subject: self.subject,
            control: self.control,
            ratio,
        };
    }

    /// Whether there are too few counted rounds,
    /// or the bound is passed and rounds are left.
    fn wants_another_round(&self) -> bool {
        // What:     `||` stops at its first true side, so the ratio is read only once there are turns.
        // Why:      A passing comparison stops early; a failing one gets more turns first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return subject.length < TURNS || (subject.length < TURNS_AT_MOST && ratioOfFastest() > mostTimes);
        // ```
        return self.subject.len() < TURNS
            || (self.subject.len() < TURNS_AT_MOST
                && ratio_of_fastest(&self.subject, &self.control) > self.most_times);
    }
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
    // The turns as they are taken.
    let mut turns: TurnsSoFar = TurnsSoFar::new(most_times);
    // What:     `while let Some(side) = ...` repeats while a side is next, naming it `side`.
    // Why:      Each turn is taken here, where the compositor and the programs are at hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let side = turns.nextSide(); side !== undefined; side = turns.nextSide()) { ... }
    // ```
    while let Some(side) = turns.next_side() {
        // What:     `match` as an expression picks the program of the side.
        // Why:      Both are timed the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = side === 'subject' ? subject : control;
        // ```
        let program: &TimedProgram = match side {
            Side::Subject => subject,
            Side::Control => control,
        };
        turns.record(side, compositor.time_to_first_window(program));
    }
    // What the turns came to.
    let comparison: Comparison = turns.comparison();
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

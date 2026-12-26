//! Times the first window of two programs through the shared comparison of turns,
//! and lets that crate judge the ratio:
//! this file only starts programs in the compositor and waits for a listed window.
//!
//! Turns of two programs,
//! the counted turns each side takes,
//! the figure compared,
//! the ratio and the verdict all belong to `package/speed-comparison-in-turns/core-rust`.
//! This file maps the two timed programs onto its sides and states the window tests' own choices:
//! one uncounted warm-up round,
//! five counted rounds before the first verdict,
//! fifteen at most,
//! a turn near the fastest as each arm's figure,
//! and a control spread the four window tests measured.

/// Import the compositor that programs are timed in.
/// What:
///     `CompositorForTimedStarts` starts a program in one headless compositor and answers how long its first window took.
/// Why:
///     Both sides are timed in the same compositor,
/// and only this crate knows how to do that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompositorForTimedStarts } from './how_soon_the_first_window_shows.ts';
/// ```
use crate::how_soon_the_first_window_shows::CompositorForTimedStarts;

/// Import the description of a program that is timed.
/// What:
///     `TimedProgram` is a program with its path,
/// arguments and own variables.
/// Why:
///     The subject and the control are both started from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimedProgram } from './how_soon_the_first_window_shows.ts';
/// ```
use crate::how_soon_the_first_window_shows::TimedProgram;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time in Rust's standard library.
/// Why:
///     The shared comparison asks its caller for one per turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import how many rounds the shared comparison takes.
/// What:
///     `Rounds` says how many warm-up rounds come first,
/// how many counted rounds come before the first verdict,
/// and how many counted rounds are taken at most.
/// Why:
///     The window tests' turn counts are stated with it.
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
///     A turn is asked for by it,
/// and the adapter answers with the matching program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Side } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;

/// Import the interface the shared comparison takes turns through.
/// What:
///     `TimeASide` is a trait:
/// a value with one method that times one turn of a side.
/// Why:
///     This file implements it with the compositor's timing;
/// the shared crate decides when each side takes its turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimeASide } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;

/// Import the whole comparison of two programs.
/// What:
///     `compare_two_programs` takes the warm-up and counted turns of a subject against a control run twice,
/// and judges them.
/// Why:
///     It owns the turn order,
/// the count and the verdict the window tests used to keep here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
/// the most times the subject may take of the control,
/// and the most the control's two arms may differ.
/// Why:
///     The window tests' bound comes from the test and the rest from the window rig.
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
///     The window tests compare turns near the fastest,
/// as they did before the shared crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Figure } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;

/// Import the result the shared comparison answers.
/// What:
///     `Judgement` holds the verdict,
/// the ratio,
/// the control's spread,
/// each side's figure and the report line.
/// Why:
///     This function receives one and asks it to stop the test when it is not within the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Judgement } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Judgement;

/// What:
///     One whole round of all arms thrown away first,
///     while the programs get into the file cache.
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
///     Counted rounds each arm takes before the first verdict.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `u64`,
///     `i32`).
/// Why:
///     Five turns of the subject is near what its start itself costs,
///     and each round costs three window starts on a runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;

/// What:
///     Counted rounds each arm takes at most:
///     a comparison still not within its bound goes on to here.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `u64`,
///     `i32`).
/// Why:
///     One busy moment then costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the control's two arms may differ before the run says nothing,
///     as the slower arm's fastest turn divided by the quicker arm's.
///     `f64` is a whole or fractional number of 64 bits (siblings:
///     `f32`,
///     with half the digits,
///     and the whole-number types).
/// Why:
///     On GitHub's runner the control against itself read 0.99 for the terminal (run 51762229196),
///     0.99 for the file manager and 1.02 for the sticky one (run 51753276083),
///     and 0.97 for the Qt one (run 51753276083):
///     the worst spread those readings give is 1.03,
///     so 1.25 leaves a shared runner room while still catching a control arm that behaves differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 1.25;
/// ```
const MOST_CONTROL_SPREAD: f64 = 1.25;

/// What:
///     The two timed programs behind the shared comparison's sides,
///     lent beside the compositor that starts them.
///     `'a` names how long the borrowed compositor and programs live,
///     and `&'a mut` lets timing change only the compositor.
/// Why:
///     The shared crate asks by `Side` which program to time,
///     while every turn must use the same compositor and programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TimedWindows {
///   // borrows the compositor, the subject and the control
/// }
/// ```
struct TimedWindows<'a> {
    /// The compositor both programs are started in.
    compositor: &'a mut CompositorForTimedStarts,
    /// The program under test.
    subject: &'a TimedProgram,
    /// The program it is compared with.
    control: &'a TimedProgram,
}

/// What:
///     `impl TimeASide for TimedWindows<'_>` gives the adapter the one method the shared comparison calls.
///     `'_` is the lifetime the value's borrowed fields already carry.
/// Why:
///     Only the timing of one turn belongs beside the compositor;
/// the shared crate takes the turns in their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TimedWindows implements TimeASide
/// ```
impl TimeASide for TimedWindows<'_> {
    /// What:
    ///     Starts the program of `side` in the compositor and answers the time to its first window.
    /// Why:
    ///     Every turn of the shared comparison is one timed window,
    /// whichever side it is for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): number
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `match` as an expression picks the program of the side, and `&TimedProgram` is a borrowed
        //           reference to the program the field already holds.
        // Why:      Both sides are timed by the compositor the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = side === 'subject' ? this.subject : this.control;
        // ```
        let program: &TimedProgram = match side {
            Side::Subject => self.subject,
            Side::Control => self.control,
        };
        // What:     `self.compositor` is a mutable borrow of the compositor; `.time_to_first_window(program)` starts the
        //           program and answers its span. `return` hands the span back without a trailing `;`.
        // Why:      One turn of the shared comparison is exactly this measured window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.compositor.timeToFirstWindow(program);
        // ```
        return self.compositor.time_to_first_window(program);
    }
}

/// What:
///     Times `subject` in turns with `control` in `compositor`,
///     prints what the shared crate measured,
///     and stops the test unless the subject's fastest first window is within `most_times` of the control's.
///     `&mut` lends the compositor to time in;
///     `&` lends the programs to read.
/// Why:
///     The assertion every window program's speed test makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function expectFirstWindowWithinTimesOf(
///   what: string,
///   compositor: CompositorForTimedStarts,
///   subject: TimedProgram,
///   control: TimedProgram,
///   mostTimes: number,
/// ): Promise<void>
/// ```
pub fn expect_first_window_within_times_of(
    what: &str,
    compositor: &mut CompositorForTimedStarts,
    subject: &TimedProgram,
    control: &TimedProgram,
    most_times: f64,
) {
    // What:     `TimedWindows { ... }` makes the adapter value; a field written alone takes the local of its name.
    //           `mut` lets the shared comparison time turns through it.
    // Why:      The shared comparison takes the turns through this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = { compositor, subject, control };
    // ```
    let mut programs: TimedWindows<'_> = TimedWindows {
        compositor,
        subject,
        control,
    };
    // What:     `&mut programs` lends the adapter so the comparison can time through it; `Rounds { ... }` and
    //           `Bounds { ... }` make records of the window tests' choices; `.expect_within` judges and asserts.
    // Why:      The turn order, the ratio and the verdict all come from the shared crate;
    // this call only says which programs take turns and which figures they are held to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged = compareTwoPrograms(programs, { warmUp: 1, atLeast: 5, atMost: 15 },
    //   { figure: 'fastest', mostTimes: most_times, mostControlSpread: 1.25 });
    // ```
    let judged: Judgement = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    // What:     `format!` builds the line's opening words, `&` lends the text, and `.expect_within` prints the report
    //           and stops the test when the subject is over its bound or the run says nothing.
    // Why:      The `FIRST WINDOW |` prefix keeps the line findable in a runner's log as before;
    // the shared crate writes the ratio, the spread and every counted turn after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // judged.expectWithin(`FIRST WINDOW | ${what}`);
    // ```
    let report_name: String = format!("FIRST WINDOW | {what}");
    judged.expect_within(&report_name);
}

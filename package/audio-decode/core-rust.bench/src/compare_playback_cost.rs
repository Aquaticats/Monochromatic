//! What:
//!     Compares each playback operation with the previous player on the same input in alternating turns.
//!     Two copies of the old player flank the candidate,
//!     and a slow moment of the computer hits both sides
//!     because every arm runs in rotating order during one turn.
//!     The previous decoder is kept here only as the control the shared player must match or beat.
//! Why:
//!     A first sample on the M1 had one AAC seek batch between 1.30 and 3.64 ms
//!     while the medians of the duplicate controls differed by only 0.9 percent.
//!     The spread inside an arm can matter even when the controls agree,
//!     so a noisy or inconclusive sample keeps every turn and takes extra balanced rounds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function compareTurns(name: string, batch: TakeATurn, failures: string[]): void;
//! ```

/// What:
///     `monochromatic_speed_comparison_in_turns` is this repository's shared turn-taking timing helper.
///     From its `judging_the_turns` module:
///     `Bounds` holds the allowed ratio and control spread,
///     `Figure` chooses which turn represents an arm (here the middle),
///     `Judgement` holds the verdict and report line,
///     `Verdict` is `Within`,
///     `Over` or `SaysNothing`,
///     `WhichArms` names the subject and control arms,
///     and `judge` computes the verdict.
///     From its `taking_turns` module:
///     `TakeATurn` is the trait one batch implements to run one arm once,
///     and `Turns` stores every counted round of every arm.
///     Their sibling is writing a separate timer per codec,
///     which would let codecs disagree on fairness.
/// Why:
///     Every format test must rotate candidate and controls the same way and judge the median against both controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   Bounds, Figure, Judgement, Verdict, WhichArms, judge,
/// } from "../../../speed-comparison-in-turns/core-rust/src/judging_the_turns.ts";
/// import { TakeATurn, Turns } from "../../../speed-comparison-in-turns/core-rust/src/taking_turns.ts";
/// ```
use monochromatic_speed_comparison_in_turns::{
    judging_the_turns::{
        Bounds,
        Figure,
        Judgement,
        Verdict,
        WhichArms,
        judge,
    },
    taking_turns::{
        TakeATurn,
        Turns,
    },
};
/// What:
///     `Duration` is Rust's standard-library span of time,
///     from nanoseconds up.
///     Its sibling `Instant` is a clock reading,
///     not a span.
/// Why:
///     One turn records how long an arm took as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     `CANDIDATE: usize = 1` is the arm number of the shared player under test.
///     `usize` is the index-sized unsigned integer used by the turn helper's arm arrays;
///     its siblings `u32` and `u64` would need casting to index,
///     and signed types cannot be negative here.
///     Two copies of the old player flank it on either side.
/// Why:
///     Placing the candidate between identical controls lets the rotating order balance the clock
///     and lets a single arm's slow moment show up as control spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANDIDATE = 1;
/// ```
pub(super) const CANDIDATE: usize = 1;
/// What:
///     `CONTROLS: [usize; 2] = [0, 2]` holds the two arm numbers that run the previous player.
///     `[usize; 2]` is a fixed-size array;
///     its sibling `Vec<usize>` could grow and allocate,
///     while two control copies are fixed by design.
/// Why:
///     Both controls run the same old program,
///     so disagreement between them tells the judge the run is noisy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROLS = [0, 2] as const;
/// ```
const CONTROLS: [usize; 2] = [0, 2];
/// What:
///     `ARMS: usize = CONTROLS.len() + 1` is the total number of arms:
///     two controls plus the candidate.
/// Why:
///     Deriving it from the control list keeps the rotation and round counts consistent if the controls change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARMS = CONTROLS.length + 1;
/// ```
const ARMS: usize = CONTROLS.len() + 1;
/// One complete set of balanced positions per arm for the ordinary measurement.
const ROUNDS: usize = ARMS * ARMS;
/// What:
///     `WARM_UP: usize = 1` is the number of discarded warm-up rounds before counting turns.
/// Why:
///     The first start fills caches and allocator state,
///     so it must not be judged as the program's cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP = 1;
/// ```
const WARM_UP: usize = 1;

/// What:
///     `middle_half` sorts one arm's repeat timings and returns its lower and upper quartile edges.
///     `mut times: Vec<Duration>` is an owned list the function may reorder;
///     `Vec<Duration>` is the growable list returned by `Turns::of`,
///     and consuming it avoids a copy.
/// Why:
///     One interruption should not on its own force another measurement of a whole track,
///     while a genuine spread between the quartiles should still trigger the extra sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function middleHalf(times: number[]): [number, number] {
///   const sorted = times.toSorted((a, b) => a - b);
///   const last = sorted.length - 1;
///   const edge = Math.trunc(last / 4);
///   return [sorted[edge], sorted[last - edge]];
/// }
/// ```
fn middle_half(mut times: Vec<Duration>) -> (Duration, Duration) {
    // Sort the timings in place, smallest first, so the quartile positions are stable.
    times.sort_unstable();
    // `len() - 1` is the last zero-based index; `edge = last / 4` is a quarter of the way in.
    let last = times.len() - 1;
    let edge = last / 4;
    // What:
    //     `(times[edge], times[last - edge])` constructs a tuple of the lower and upper quartile times.
    //     Indexing a vector with `[]` yields a copy of the `Duration` because `Duration` is copyable.
    // Why:
    //     The two edges are enough to tell whether two middle halves overlap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [sorted[edge], sorted[last - edge]];
    // ```
    return (times[edge], times[last - edge]);
}

/// What:
///     `overlaps` reports whether the candidate's middle half of timings overlaps either control's middle half
///     for one measure.
///     `turns` borrows the recorded rounds,
///     and `measure` names which phase of a turn to read.
/// Why:
///     Either side can move between fast and slow CPU cores.
///     Apply the same rule when the candidate looks faster as when it looks slower,
///     so the sampling choice never depends on which implementation won.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overlaps(turns: Turns, measure: number): boolean {
///   const [fast, slow] = middleHalf(turns.of(CANDIDATE, measure));
///   return CONTROLS.some((arm) => {
///     const [floor, ceiling] = middleHalf(turns.of(arm, measure));
///     return fast <= ceiling && floor <= slow;
///   });
/// }
/// ```
fn overlaps(
    turns: &Turns,
    measure: usize,
) -> bool {
    // What:
    //     `let (fast, slow) = middle_half(turns.of(CANDIDATE, measure));` calls `Turns::of` to get
    //     the candidate's timings for this measure, consumes them in `middle_half`, and destructures the tuple.
    // Why:
    //     The lower and upper candidate edges are needed to compare against each control's edges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [fast, slow] = middleHalf(turns.of(CANDIDATE, measure));
    // ```
    let (fast, slow) = middle_half(turns.of(CANDIDATE, measure));
    // What:
    //     `CONTROLS.iter().any(|arm| { ... })` borrows each control arm number and stops at the first
    //     closure that returns true. The closure syntax `|arm|` is Rust's arrow function;
    //     `*arm` dereferences the borrowed `&usize` to pass the arm number by value.
    // Why:
    //     Overlap with either control copy means the sample needs more turns under the shared rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return CONTROLS.some((arm) => { ... });
    // ```
    return CONTROLS.iter().any(|arm| {
        // Get this control's lower and upper quartile edges for the same measure.
        let (floor, ceiling) = middle_half(turns.of(*arm, measure));
        // What:
        //     `fast <= ceiling && floor <= slow` is true when the two closed intervals share any point.
        //     The explicit `return` makes it the closure's answer.
        // Why:
        //     Any shared range means a slow moment could hit both implementations, so more rounds are taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fast <= ceiling && floor <= slow;
        // ```
        return fast <= ceiling && floor <= slow;
    });
}

/// What:
///     `compare` asks the shared judge for the verdict on one measure of the recorded turns.
///     `turns` borrows every counted round,
///     and `measure` selects the phase to judge.
/// Why:
///     The subject must take at most 1.00 times both controls' median,
///     and an inconclusive result where the controls bracket the candidate must fail or extend rather than pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compare(turns: Turns, measure: number): Judgement {
///   return judge(turns, measure, { subject: [CANDIDATE], control: [...CONTROLS] },
///     { figure: Figure.Middle, mostTimes: 1.0, mostControlSpread: 1.0 });
/// }
/// ```
fn compare(
    turns: &Turns,
    measure: usize,
) -> Judgement {
    // What:
    //     `judge(...)` reads the recorded turns and takes a `WhichArms` record naming the subject and controls,
    //     plus a `Bounds` record fixing the middle figure, the 1.00 speed limit and the 1.00 control-spread limit.
    //     `vec![CANDIDATE]` makes a one-element growable list;
    //     `CONTROLS.to_vec()` copies the fixed control array into a growable list for the helper.
    //     The returned `Judgement` holds the verdict, ratio and report line.
    // Why:
    //     Keeping the 1.00 bound for every file and phase,
    //     including an inconclusive result where the controls bracket the candidate,
    //     is the package's D203 parity rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return judge(turns, measure, {
    //   subject: [CANDIDATE],
    //   control: [...CONTROLS],
    // }, {
    //   figure: Figure.Middle,
    //   mostTimes: 1.0,
    //   mostControlSpread: 1.0,
    // });
    // ```
    return judge(
        turns,
        measure,
        &WhichArms {
            subject: vec![CANDIDATE],
            control: CONTROLS.to_vec(),
        },
        Bounds {
            figure: Figure::Middle,
            most_times: 1.0,
            most_control_spread: 1.0,
        },
    );
}

/// What:
///     `sample` collects the initial balanced rotations once.
///     When any measure's middle halves overlap or its controls make the verdict inconclusive,
///     it finishes a fixed set of three blocks and includes every original observation.
///     `batch` is the caller's turn runner,
///     and `measures` is how many phases each turn records.
/// Why:
///     No early exit on a passing batch and no change to test concurrency:
///     every turn stays in the record,
///     and a noisy run earns more balanced rounds rather than being discarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sample(batch: TakeATurn, measures: number): Turns {
///   const turns = Turns.afterWarmUp(batch, ARMS, WARM_UP);
///   turns.takeRounds(batch, ROUNDS);
///   if (range(measures).some((m) => overlaps(turns, m) || compare(turns, m).verdict === Verdict.SaysNothing)) {
///     turns.takeRounds(batch, ROUNDS * (ARMS - 1));
///     if (range(measures).some((m) => compare(turns, m).verdict === Verdict.SaysNothing)) {
///       turns.takeRounds(batch, ROUNDS * ARMS * (ARMS - 1));
///     }
///   }
///   return turns;
/// }
/// ```
fn sample(
    batch: &mut impl TakeATurn,
    measures: usize,
) -> Turns {
    // What:
    //     `Turns::after_warm_up(batch, ARMS, WARM_UP)` creates the record, runs the warm-up rounds
    //     through the caller's `TakeATurn` implementation and throws their timings away.
    //     `mut turns` makes the record mutable so counted rounds can be appended below.
    // Why:
    //     The first pass fills caches, and the returned record keeps the rotation position after warm-up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let turns = Turns.afterWarmUp(batch, ARMS, WARM_UP);
    // ```
    let mut turns = Turns::after_warm_up(batch, ARMS, WARM_UP);
    // Take the ordinary nine counted rounds and keep them.
    turns.take_rounds(batch, ROUNDS);
    // What:
    //     `(0..measures).any(|measure| { ... })` checks every phase of a turn:
    //     it is true if that phase's middle halves overlap or `compare` returns `Verdict::SaysNothing`.
    //     `Verdict::SaysNothing` is the shared verdict for a control that disagrees with itself too much.
    // Why:
    //     A noisy or inconclusive case must collect more turns before the final verdict is decided.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (range(measures).some((measure) =>
    //   overlaps(turns, measure) || compare(turns, measure).verdict === Verdict.SaysNothing))
    // ```
    if (0..measures).any(|measure| {
        return overlaps(&turns, measure)
            || compare(&turns, measure).verdict == Verdict::SaysNothing;
    }) {
        // Add two more blocks (18 rounds), bringing the ordinary nine up to 27.
        turns.take_rounds(batch, ROUNDS * (ARMS - 1));
        // On the M1 the duplicate MP2 controls still disagreed by 28%
        // after 27 rounds. Extend once at that same scale only if the
        // controls straddle a candidate. Keep all turns and the hard bound.
        if (0..measures).any(|measure| {
            return compare(&turns, measure).verdict == Verdict::SaysNothing;
        }) {
            // Add the final 54 rounds, bringing the total to 81 counted rounds per arm.
            turns.take_rounds(batch, ROUNDS * ARMS * (ARMS - 1));
        }
    }
    return turns;
}

/// What:
///     `compare_phases` times all phases one pass produces but judges each one separately.
///     `labels` gives one report name per phase,
///     `batch` runs one arm of one turn,
///     and `failures` collects the report lines of phases that failed or said nothing.
/// Why:
///     A single open or decode turn can report first sound,
///     whole track,
///     peak and seek measures together,
///     and each phase has its own speed requirement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparePhases(labels: string[], batch: TakeATurn, failures: string[]): void {
///   const turns = sample(batch, labels.length);
///   for (const [index, label] of labels.entries()) {
///     const verdict = compare(turns, index);
///     const report = verdict.line(label);
///     console.error(report);
///     if (verdict.verdict !== Verdict.Within) failures.push(report);
///   }
/// }
/// ```
pub(super) fn compare_phases(
    labels: &[impl AsRef<str>],
    batch: &mut impl TakeATurn,
    failures: &mut Vec<String>,
) {
    // Sample enough turns for every phase label, keeping all turns of the last extension.
    let turns = sample(batch, labels.len());
    // What:
    //     `labels.iter().enumerate()` walks the borrowed labels and pairs each with its zero-based phase index;
    //     `label` is `&impl AsRef<str>`, and `.as_ref()` borrows the underlying `&str` text.
    // Why:
    //     The phase index selects the matching measure from `turns`, and the label prefixes its report line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, label] of labels.entries())
    // ```
    for (index, label) in labels.iter().enumerate() {
        // Judge this one phase independently against the same candidate and controls.
        let verdict = compare(&turns, index);
        // Build the report line, print it to standard error so the test runner keeps it with the log,
        // and remember it when the verdict is anything but `Within`.
        let report = verdict.line(label.as_ref());
        eprintln!("{report}");
        if verdict.verdict != Verdict::Within {
            failures.push(report);
        }
    }
}

/// One operation with no other measurements in the same turn.
/// What:
///     `compare_turns` compares one named operation through the shared phase harness.
///     `name` is the report label,
/// `batch` runs one arm,
/// and `failures` collects failed report lines.
/// Why:
///     Most format tests time one operation per turn,
/// so this wrapper saves them from building a one-element label list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareTurns(name: string, batch: TakeATurn, failures: string[]): void {
///   comparePhases([name], batch, failures);
/// }
/// ```
pub(super) fn compare_turns(
    name: &str,
    batch: &mut impl TakeATurn,
    failures: &mut Vec<String>,
) {
    // `[name]` is a one-element array of borrowed labels passed as the phase list.
    compare_phases(&[name], batch, failures);
}

/// What:
///     `#[cfg(test)] #[path = "compare_playback_cost_tests.rs"] mod tests;`
///     declares the sidecar module whose synthetic clock readings check the sampling and verdict rules.
/// Why:
///     Unit tests stay in sidecars,
///     and this one can reach the private `sample`,
///     `compare` and constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./compare_playback_cost_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "compare_playback_cost_tests.rs"]
mod tests;

//! Compare each operation with the previous player on the same input.
//! A first sample on the M1 had one AAC seek batch between 1.30 and 3.64 ms
//! while the medians of the duplicate controls differed by only 0.9 percent.
//! The spread inside an arm can matter even when the controls agree.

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
use std::time::Duration;

/// Two copies of the old player flank the candidate.
/// Turns rotates their order.
pub(super) const CANDIDATE: usize = 1;
const CONTROLS: [usize; 2] = [0, 2];
const ARMS: usize = CONTROLS.len() + 1;
/// One complete set of balanced positions per arm for the ordinary measurement.
const ROUNDS: usize = ARMS * ARMS;
const WARM_UP: usize = 1;

/// Quartiles of repeated identical work.
/// One interruption should not
/// on its own force another measurement of a whole track.
fn middle_half(mut times: Vec<Duration>) -> (Duration, Duration) {
    times.sort_unstable();
    let last = times.len() - 1;
    let edge = last / 4;
    return (times[edge], times[last - edge]);
}

/// What:
/// Decide the sample count before looking at which implementation won.
/// Why:
/// Either side can move between fast and slow CPU cores.
/// Apply the same
/// rule when the candidate looks faster as when it looks slower.
/// In TypeScript,
/// `return controls.some(old => overlaps(middle(old), middle(candidate)))`.
fn overlaps(
    turns: &Turns,
    measure: usize,
) -> bool {
    let (fast, slow) = middle_half(turns.of(CANDIDATE, measure));
    return CONTROLS.iter().any(|arm| {
        let (floor, ceiling) = middle_half(turns.of(*arm, measure));
        return fast <= ceiling && floor <= slow;
    });
}

/// Keep the 1.00 bound for every file and phase,
/// including an inconclusive
/// result where the controls bracket the candidate.
fn compare(
    turns: &Turns,
    measure: usize,
) -> Judgement {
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

/// Collect the initial rotations once.
/// When observations overlap,
/// finish
/// a fixed set of three blocks,
/// including every original observation.
/// No early exit on a passing batch and no change to test concurrency.
fn sample(
    batch: &mut impl TakeATurn,
    measures: usize,
) -> Turns {
    let mut turns = Turns::after_warm_up(batch, ARMS, WARM_UP);
    turns.take_rounds(batch, ROUNDS);
    if (0..measures).any(|measure| {
        return overlaps(&turns, measure)
            || compare(&turns, measure).verdict == Verdict::SaysNothing;
    }) {
        turns.take_rounds(batch, ROUNDS * (ARMS - 1));
        // On the M1 the duplicate MP2 controls still disagreed by 28%
        // after 27 rounds. Extend once at that same scale only if the
        // controls straddle a candidate. Keep all turns and the hard bound.
        if (0..measures).any(|measure| {
            return compare(&turns, measure).verdict == Verdict::SaysNothing;
        }) {
            turns.take_rounds(batch, ROUNDS * ARMS * (ARMS - 1));
        }
    }
    return turns;
}

/// Time all phases a single pass produces but judge each one separately.
pub(super) fn compare_phases(
    labels: &[impl AsRef<str>],
    batch: &mut impl TakeATurn,
    failures: &mut Vec<String>,
) {
    let turns = sample(batch, labels.len());
    for (index, label) in labels.iter().enumerate() {
        let verdict = compare(&turns, index);
        let report = verdict.line(label.as_ref());
        eprintln!("{report}");
        if verdict.verdict != Verdict::Within {
            failures.push(report);
        }
    }
}

/// One operation with no other measurements in the same turn.
pub(super) fn compare_turns(
    name: &str,
    batch: &mut impl TakeATurn,
    failures: &mut Vec<String>,
) {
    compare_phases(&[name], batch, failures);
}

#[path = "compare_playback_cost_tests.rs"]
mod tests;

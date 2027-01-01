//! Synthetic clock readings exercise the choice of sample count and
//! verify a regression still fails even after the extra rotations.

use super::*;

/// A deterministic paired control with no real waiting or scheduler assumptions.
struct Clock {
    candidate: [u64; ARMS],
    controls: [u64; CONTROLS.len()],
    taken: [usize; ARMS],
}

impl Clock {
    fn new(
        candidate: [u64; ARMS],
        control: u64,
    ) -> Self {
        return Self {
            candidate,
            controls: [control; CONTROLS.len()],
            taken: [0; ARMS],
        };
    }
}

impl TakeATurn for Clock {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let at = self.taken[arm];
        self.taken[arm] += 1;
        let elapsed = if arm == CANDIDATE {
            self.candidate[at % self.candidate.len()]
        } else {
            self.controls[usize::from(arm == CONTROLS[1])]
        };
        return vec![Duration::from_millis(elapsed)];
    }
}

#[test]
fn clear_wins_and_losses_use_the_same_initial_sample_count() {
    let control = 10;
    for (candidate, expected) in [(control / 2, Verdict::Within), (control * 2, Verdict::Over)] {
        let mut clock = Clock::new([candidate; ARMS], control);
        let turns = sample(&mut clock, 1);
        assert_eq!(turns.counted_rounds(), ROUNDS);
        assert_eq!(compare(&turns, 0).verdict, expected);
        assert_eq!(clock.taken, [WARM_UP + ROUNDS; ARMS]);
    }
}

#[test]
fn overlapping_measurements_keep_every_turn_in_both_directions() {
    let control = 10;
    let fast = control / 2;
    let slow = control * 2;
    for (times, expected) in [
        ([fast, slow, fast], Verdict::Within),
        ([slow, fast, slow], Verdict::Over),
    ] {
        let mut clock = Clock::new(times, control);
        let turns = sample(&mut clock, 1);
        let count = ROUNDS * ARMS;
        assert_eq!(turns.counted_rounds(), count);
        assert_eq!(clock.taken, [WARM_UP + count; ARMS]);
        let values = turns.of(CANDIDATE, 0);
        for (index, duration) in values.iter().enumerate() {
            assert_eq!(
                *duration,
                Duration::from_millis(times[(index + WARM_UP) % times.len()])
            );
        }
        assert_eq!(compare(&turns, 0).verdict, expected);
    }
}

#[test]
fn separated_controls_that_bracket_a_candidate_still_fail() {
    let middle = 10;
    let mut clock = Clock::new([middle; ARMS], middle);
    clock.controls = [middle - 1, middle + 1];
    let turns = sample(&mut clock, 1);
    assert_eq!(clock.taken, [WARM_UP + ROUNDS * ARMS * ARMS; ARMS]);
    assert_eq!(compare(&turns, 0).verdict, Verdict::SaysNothing);
}

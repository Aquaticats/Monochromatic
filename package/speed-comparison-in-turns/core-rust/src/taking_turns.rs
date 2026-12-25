//! The order arms take their turns in,
//! and the record of what each counted turn gave.

/// Import the span of time.
/// What:
///     `Duration` is an amount of time,
///     from nanoseconds up,
///     in Rust's standard library.
/// Why:
///     Every turn gives one or more of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     A `trait` is an interface.
///     `&mut self` lends the implementing value and lets the method change it;
///     `usize` is a whole number sized for indexing (siblings:
///     `u32`,
///     `u64`);
///     `Vec<Duration>` is a growable list the caller owns (sibling:
///     `&[Duration]`,
///     a borrowed view).
/// Why:
///     The caller alone knows how to run each of its arms and what to time;
///     one turn may time several things,
///     so it answers a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TakeATurn { takeATurn(arm: number): number[] }
/// ```
pub trait TakeATurn {
    /// Runs arm `arm` once and answers each of its measures.
    /// Every turn of every arm answers the same measures in the same order.
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration>;
}

/// The arms of round `round` in the order they take their turns.
///
/// Rounds come in pairs:
/// the first of a pair starts with the next arm and goes forwards,
/// the second is the first one backwards.
/// So each arm goes first as often as the others,
/// and no arm always runs right after the same one.
pub fn order_of_round(
    arm_count: usize,
    round: usize,
) -> Vec<usize> {
    // What:     `/` of whole numbers drops the rest; `%` is the rest of a division.
    // Why:      The arm that starts moves on once for each pair of rounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = Math.trunc(round / 2) % armCount;
    // ```
    let first: usize = (round / 2) % arm_count;
    // What:     `Vec::new()` is an empty list; `mut` lets it change.
    // Why:      The arms are added one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order: number[] = [];
    // ```
    let mut order: Vec<usize> = Vec::new();
    // What:     `0..arm_count` counts from 0 up to but not including `arm_count`.
    // Why:      Each arm once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let step = 0; step < armCount; step += 1)
    // ```
    for step in 0..arm_count {
        order.push((first + step) % arm_count);
    }
    if round % 2 == 1 {
        order.reverse();
    }
    return order;
}

/// What:
///     A `struct` is a record;
///     `Vec<Vec<Vec<Duration>>>` is a list per arm of a list per counted round of the turn's measures.
/// Why:
///     A verdict reads one measure of one arm across all rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Turns = { arms: number[][][]; taken: number };
/// ```
pub struct Turns {
    /// Each arm's counted turns:
    /// `arms[arm][round][measure]`.
    arms: Vec<Vec<Vec<Duration>>>,
    /// Rounds taken,
    /// the warm-up ones included,
    /// so that the order goes on where it stopped.
    taken: usize,
}

/// What:
///     `impl Turns` holds the methods of `Turns`.
/// Why:
///     Turns are only ever added in rounds,
///     so every arm has the same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Turns { /* methods below */ }
/// ```
impl Turns {
    /// Takes the warm-up rounds of `arm_count` arms and throws their times away:
    /// the first start of a program fills the caches that later starts read.
    pub fn after_warm_up(
        taker: &mut impl TakeATurn,
        arm_count: usize,
        warm_up_rounds: usize,
    ) -> Turns {
        // What:     `assert!` stops the program with the message when the condition is false.
        // Why:      With no arm there is no order of turns at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (armCount === 0) throw new Error('name at least one arm');
        // ```
        assert!(arm_count > 0, "a comparison needs at least one arm");
        // What:     `vec![x; n]` is a list of `n` copies of `x`; `Turns { ... }` makes the record.
        // Why:      Every arm starts with no counted turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turns = { arms: Array.from({ length: armCount }, () => []), taken: 0 };
        // ```
        let mut turns: Turns = Turns {
            arms: vec![Vec::new(); arm_count],
            taken: 0,
        };
        // `_` is a loop value nobody reads.
        for _ in 0..warm_up_rounds {
            for arm in order_of_round(arm_count, turns.taken) {
                taker.take_a_turn(arm);
            }
            turns.taken += 1;
        }
        return turns;
    }

    /// Takes `rounds` more counted rounds.
    pub fn take_rounds(
        &mut self,
        taker: &mut impl TakeATurn,
        rounds: usize,
    ) {
        for _ in 0..rounds {
            // `self.arms.len()` is the number of arms.
            for arm in order_of_round(self.arms.len(), self.taken) {
                let measures: Vec<Duration> = taker.take_a_turn(arm);
                self.arms[arm].push(measures);
            }
            self.taken += 1;
        }
    }

    /// How many counted rounds have been taken.
    pub fn counted_rounds(&self) -> usize {
        // Every arm has one turn for each counted round, so the first one answers.
        return self.arms[0].len();
    }

    /// Measure `measure` of every counted turn of arm `arm`,
    /// in the order the turns were taken.
    pub fn of(
        &self,
        arm: usize,
        measure: usize,
    ) -> Vec<Duration> {
        // What:     `.iter()` walks the list without taking it; `.map(...)` changes each item with the closure
        //           `|turn| ...`, which is an arrow function; `.collect()` gathers the results into a new list.
        // Why:      A verdict wants one number for each round, not the whole turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.arms[arm].map((turn) => turn[measure]);
        // ```
        return self.arms[arm]
            .iter()
            .map(|turn| return turn[measure])
            .collect();
    }
}

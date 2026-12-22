//! What:
//!  Seeded scheduling decisions for concurrent workloads:
//!  worker start offsets,
//!  interleavings of per-actor operation sequences,
//!  and fault offsets inside a window.
//! Why:
//!  The scheduler only decides those three things,
//!  but barrier-ordered and free-running scenarios replay the same decisions from one seed only if
//!  the Rust implementation performs the same draws in the same order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planStartOffsets, interleaveSequences, planFaultOffset, InterleavedStep
//! ```

/// Import the deterministic source whose draws the schedule planners consume.
/// What:
///     `SeededRandom` is the Mulberry32 generator with `integer` and `next`.
/// Why:
///     Every planner advances one shared generator in a fixed order,
/// so its seeded integer draws must match the reference sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random';
/// ```
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};
/// Import the JavaScript safe-integer bound used for array-length coercion.
/// What:
///     `MAX_SAFE_INTEGER` is 2^53 - 1,
/// the upper clamp of JavaScript `ToLength`.
/// Why:
///     `Array.from({ length })` truncates positive counts toward zero and clamps huge positive numbers to that bound,
/// which determines loop counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_SAFE_INTEGER } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::MAX_SAFE_INTEGER;

/// What:
///  One step of an interleaved schedule.
/// Why:
///  A scenario runs the actor's next operation at this position in actor order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InterleavedStep = { actor: number; position: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct InterleavedStep {
    /// What:
    ///  Index of the actor whose operation runs.
    /// Why:
    ///  `usize` (not `u32` or `i64`) indexes the caller's actor slice directly;
    ///  every index comes from a `lengths` slice position and is non-negative.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// actor: number;
    /// ```
    pub actor: usize,
    /// What:
    ///  Zero-based position of the operation within that actor's sequence.
    /// Why:
    ///  The scheduler uses `usize` because it counts already scheduled steps
    ///  for the actor;
    ///  the value is always a non-negative index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// position: number;
    /// ```
    pub position: usize,
}

/// What:
///  Coerce a JavaScript number to an array length the way `Array.from({ length })` does.
/// Why:
///  Captures document that `2.5` produces two entries,
///  `-1` produces none and `NaN` produces none,
///  so the planners must apply JavaScript `ToLength`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toLength(value: number): number {
///   if (Number.isNaN(value) || value <= 0) return 0;
///   if (!Number.isFinite(value)) return Number.MAX_SAFE_INTEGER;
///   return Math.min(Math.trunc(value), Number.MAX_SAFE_INTEGER);
/// }
/// ```
fn javascript_array_length(value: f64) -> usize {
    // What: NaN, negative values and both zero signs coerce to length zero.
    // Why: ECMAScript ToLength clamps the lower end at +0 after converting NaN to +0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(value) || value <= 0) return 0;
    // ```
    if value.is_nan() || value <= 0.0 {
        // What: `0` is the empty array length for a non-positive count.
        // Why: `Array.from({ length: -1 })` yields no elements.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return 0;
    }
    // What: Positive infinity clamps to MAX_SAFE_INTEGER in ToLength.
    // Why: ECMAScript limits every array-like length to 2^53 - 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamped = Math.min(value, Number.MAX_SAFE_INTEGER);
    // ```
    let clamped: f64 = if value.is_infinite() {
        MAX_SAFE_INTEGER
    } else {
        // What: `.trunc()` drops the fractional part toward zero, like ToInteger.
        // Why: A count of `2.5` yields entries for indices zero and one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const truncated = Math.trunc(value);
        // ```
        let truncated: f64 = value.trunc();
        if truncated > MAX_SAFE_INTEGER {
            MAX_SAFE_INTEGER
        } else {
            truncated
        }
    };
    // What: Cast the non-negative safe length to `usize` for Rust iteration.
    // Why: `usize` is the loop count type and saturating casts keep huge finite counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return clamped;
    // ```
    let length: usize = clamped as usize;
    // What: Return the coerced loop count.
    // Why: The planner iterates exactly this many times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return length;
    // ```
    return length;
}

/// What:
///  Plan one bounded start offset in milliseconds per worker.
/// Why:
///  Scenarios spread worker starts over `0..=maxJitterMs`;
///  each worker consumes one inclusive integer draw in index order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Array.from({ length: count }, () => random.integer({ min: 0, max: maxJitterMs }))
/// ```
pub fn plan_start_offsets(
    random: &mut SeededRandom,
    count: f64,
    max_jitter_ms: f64,
) -> Result<Vec<i64>, SeededRandomError> {
    // What: Coerce the requested count with JavaScript array-length rules.
    // Why: Captures pin fractional and negative counts to their truncated or zero lengths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = toLength(count);
    // ```
    let length: usize = javascript_array_length(count);
    // What: Start an empty offset list with room for every worker.
    // Why: The returned slice mirrors the Array.from result in worker order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offsets = [];
    // ```
    let mut offsets: Vec<i64> = Vec::with_capacity(length);
    for _ in 0..length {
        // What: Draw one offset from the inclusive range zero through max jitter.
        // Why: The `?` operator propagates a rejected range without adding an offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = random.integer({ min: 0, max: maxJitterMs });
        // ```
        let offset: i64 = random.integer(0.0, max_jitter_ms)?;
        // What: `.push(offset)` records the drawn offset for this worker index.
        // Why: Offsets stay in worker order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // offsets.push(offset);
        // ```
        offsets.push(offset);
    }
    // What: Return the planned offsets.
    // Why: The caller assigns one to each worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return offsets;
    // ```
    return Ok(offsets);
}

/// What:
///  Merge per-actor operation sequences into one order that keeps each actor's own order.
/// Why:
///  Each step picks an actor with remaining work weighted by remaining count,
///  so every valid interleaving is reachable and each seed replays one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interleaveSequences({ random, lengths }): InterleavedStep[]
/// ```
pub fn interleave_sequences(
    random: &mut SeededRandom,
    lengths: &[f64],
) -> Result<Vec<InterleavedStep>, SeededRandomError> {
    // What: Sum the actor lengths left to right in double arithmetic.
    // Why: The reference's reduce uses `+` in array order, including negative or fractional lengths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = lengths.reduce((sum, length) => sum + length, 0);
    // ```
    let mut total: f64 = 0.0;
    for length in lengths {
        total += *length;
    }
    // What: Coerce the total operation count with JavaScript array-length rules.
    // Why: `Array.from({ length: total })` drives how many steps are scheduled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepCount = toLength(total);
    // ```
    let step_count: usize = javascript_array_length(total);
    // What: Track how many steps each actor has already scheduled.
    // Why: The reference recomputes this count from earlier steps on every round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const used = lengths.map(() => 0);
    // ```
    let mut used: Vec<usize> = vec![0; lengths.len()];
    // What: Collect the scheduled steps in execution order.
    // Why: Every round appends one step using its ticket draw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let steps = [];
    // ```
    let mut steps: Vec<InterleavedStep> = Vec::with_capacity(step_count);
    for _ in 0..step_count {
        // What: The largest ticket number counts all remaining operations minus one.
        // Why: The reference computes `(total - steps.length) - 1` from the original total.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const maxTicket = (total - steps.length) - 1;
        // ```
        let max_ticket: f64 = (total - (steps.len() as f64)) - 1.0;
        // What: Draw one weighted ticket from zero through maxTicket inclusive.
        // Why: This is the only random draw for the round and advances state once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ticket = random.integer({ min: 0, max: maxTicket });
        // ```
        let ticket: i64 = random.integer(0.0, max_ticket)?;
        // What: Walk actors in index order accumulating remaining operation counts.
        // Why: findIndex selects the first actor whose cumulative remaining work exceeds the ticket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let through = 0;
        // let actor = -1;
        // for (let index = 0; index < lengths.length; index += 1) {
        //   const remaining = lengths[index] - (used[index] ?? 0);
        //   through += remaining;
        //   if (ticket < through) { actor = index; break; }
        // }
        // ```
        let mut through: f64 = 0.0;
        let mut chosen_actor: Option<usize> = None;
        for (index, length) in lengths.iter().enumerate() {
            // What: `used[index]` is the count already scheduled for this actor, as a double.
            // Why: Remaining work is the original length minus that used count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const usedCount = used[index] ?? 0;
            // ```
            let used_count: f64 = used[index] as f64;
            // What: Subtract used work from the actor's original length.
            // Why: The weighted ticket range counts only remaining operations.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const remaining = length - usedCount;
            // ```
            let remaining: f64 = *length - used_count;
            // What: Add this actor's remaining work to the cumulative total.
            // Why: Cumulative sums map a ticket number to an actor in index order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // through += remaining;
            // ```
            through += remaining;
            // What: Compare the ticket against cumulative work through this actor.
            // Why: The first actor whose through value exceeds the ticket owns it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ticket < through) { chosenActor = index; break; }
            // ```
            if (ticket as f64) < through {
                // What: `Some(index)` records the present actor index.
                // Why: The loop stops as soon as the owning actor is found.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // chosenActor = index;
                // ```
                chosen_actor = Some(index);
                break;
            }
        }
        // What: Extract the chosen actor or return an error for an unreachable unsatisfied ticket.
        // Why: A valid ticket inside `0..remainingTotal` must match some actor; no silent -1 is representable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (chosenActor === -1) throw new SeededRandomError('no scheduled actor owns the ticket');
        // ```
        let actor: usize = match chosen_actor {
            // What: `Some(found)` unwraps the actor index selected above.
            // Why: A valid ticket must land on one actor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // actor = chosenActor;
            // ```
            Some(found) => found,
            // What: `None` returns an error instead of inventing an actor.
            // Why: The reference cannot reach this branch for a valid ticket, and Rust has no -1 index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new SeededRandomError('no scheduled actor owns the ticket');
            // ```
            None => {
                return Err(SeededRandomError::new(
                    "no scheduled actor owns the ticket",
                ));
            }
        };
        // What: The new step runs this actor's next position, its already-used count.
        // Why: Each actor's steps keep their original zero-based order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const step = { actor, position: used[actor] ?? 0 };
        // ```
        let step: InterleavedStep = InterleavedStep {
            actor,
            position: used[actor],
        };
        // What: `.push(step)` appends the round's step to the schedule.
        // Why: The returned list is the complete execution order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // steps.push(step);
        // ```
        steps.push(step);
        // What: Increase the chosen actor's scheduled count by one.
        // Why: Later rounds see one fewer remaining operation for this actor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // used[actor] += 1;
        // ```
        used[actor] += 1;
    }
    // What: Return the completed schedule.
    // Why: The caller executes the steps in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return steps;
    // ```
    return Ok(steps);
}

/// What:
///  Plan a fault offset inside a millisecond window.
/// Why:
///  Fault-timing scenarios draw one inclusive integer between `minMs` and `maxMs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// random.integer({ min: minMs, max: maxMs })
/// ```
pub fn plan_fault_offset(
    random: &mut SeededRandom,
    min_ms: f64,
    max_ms: f64,
) -> Result<i64, SeededRandomError> {
    // What: Delegate directly to the inclusive integer draw so validation and state order match.
    // Why: The reference implements this planner as exactly one `integer` call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return random.integer({ min: minMs, max: maxMs });
    // ```
    return random.integer(min_ms, max_ms);
}

/// What:
///  Unit tests for the seeded schedule planners and their fixtures.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see seeded_schedule_tests.rs
/// ```
#[cfg(test)]
#[path = "seeded_schedule_tests.rs"]
mod tests;

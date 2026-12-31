//! What:
//!  The measurement is tried on work whose growth is known:
//!  one pass and sorting must pass,
//!  a search of everything seen for every item must fail,
//!  and work too short to time must be refused.
//! Why:
//!  A speed test is worth something only if it can fail.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one-pass-passes-and-every-pair-fails.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// Import the record of one measurement.
/// What:
///     `Growth` is the record `measure_growth` returns.
/// Why:
///     A variable's type is written out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Growth } from './index.ts';
/// ```
use monochromatic_time_growth_with_input_size::Growth;
/// Import the failing form of the measurement.
/// What:
///     `assert_time_grows_linearly` is this package's function that measures and fails the test.
/// Why:
///     It is what other crates' tests call,
///     so it is what must be able to fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from './index.ts';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the measuring form.
/// What:
///     `measure_growth` answers the figures without judging them.
/// Why:
///     One test looks at the sizes it chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { measureGrowth } from './index.ts';
/// ```
use monochromatic_time_growth_with_input_size::measure_growth;
/// Import a set.
/// What:
///     `HashSet` is the standard library's set,
///     like a TS `Set`
///     (its sibling `BTreeSet` keeps the items sorted).
/// Why:
///     The one-pass work remembers what it has seen in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<bigint>()
/// ```
use std::collections::HashSet;
/// Import the function that hides a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used in unknown ways.
/// Why:
///     Without it an optimised build may skip work whose result nobody reads,
///     and the test would time nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a TS test would add the results to a variable it prints.
/// ```
use std::hint::black_box;

/// What:
///     `fn distinct_values(count: usize) -> Vec<u64>` builds `count` different numbers in a mixed-up order.
///     `u64` is a whole number of 64 bits (TS would need `bigint`).
/// Why:
///     Different values make both kinds of work do all of theirs:
///     nothing is found early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function distinctValues(count: number): bigint[]
/// ```
fn distinct_values(count: usize) -> Vec<u64> {
    // The list being built.
    let mut values: Vec<u64> = Vec::new();
    // What:     `0..count as u64` counts from zero up to `count`, excluding it; `as u64` changes the number type.
    //           `.wrapping_mul(x)` multiplies and throws away what does not fit.
    // Why:      Multiplying by an odd number gives every index a different value, out of order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0n; index < BigInt(count); index += 1n) values.push(BigInt.asUintN(64, index * MIX));
    // ```
    for index in 0..count as u64 {
        values.push(index.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    // The finished list.
    return values;
}

/// What:
///     `#[test]` above a function makes the test runner call it.
///     `&mut Vec<u64>` is the loan of the input the measurement hands to the closure;
///     `|values: &mut Vec<u64>| { ... }` is a closure,
///     like a TS arrow function.
/// Why:
///     Looking each value up in a set is one pass,
///     and must pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('passes one pass over the input', () => { assertTimeGrowsLinearly(...) });
/// ```
#[test]
fn one_pass_over_the_input_passes() {
    assert_time_grows_linearly(
        "one pass: each value put into a set",
        20_000,
        distinct_values,
        |values: &mut Vec<u64>| {
            // What:     `HashSet::new()` is an empty set; `for value in values.iter()` walks the list.
            // Why:      One lookup and one insert for each value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const seen = new Set(); for (const value of values) seen.add(value);
            // ```
            let mut seen: HashSet<u64> = HashSet::new();
            for value in values.iter() {
                seen.insert(*value);
            }
            black_box(seen.len());
        },
    );
}

/// What:
///     `#[should_panic(expected = "...")]` says the test is good only when it stops with that text in its message.
/// Why:
///     This is the fault the measurement is for:
///     every item compared with every item before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('fails a search of everything seen', () => { expect(() => ...).toThrow('grew faster than the input') });
/// ```
#[test]
#[should_panic(expected = "time grew faster than the input")]
fn searching_everything_seen_for_every_item_fails() {
    assert_time_grows_linearly(
        "every pair: each value searched for in a list of all seen before",
        500,
        distinct_values,
        |values: &mut Vec<u64>| {
            // What:     `.contains(value)` walks the list until it finds the value; `value` is already a loan.
            // Why:      With all values different it walks the whole list every time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const seen = []; for (const value of values) if (!seen.includes(value)) seen.push(value);
            // ```
            let mut seen: Vec<u64> = Vec::new();
            for value in values.iter() {
                if !seen.contains(value) {
                    seen.push(*value);
                }
            }
            black_box(seen.len());
        },
    );
}

/// What:
///     Sorting takes a little more than one pass for each doubling of the input.
/// Why:
///     Much ordinary code sorts,
///     and the limit must not refuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('passes sorting', () => { ... });
/// ```
#[test]
fn sorting_passes() {
    assert_time_grows_linearly(
        "sorting mixed-up values",
        20_000,
        distinct_values,
        |values: &mut Vec<u64>| {
            // What:     `.clone()` makes a copy the closure owns, so sorting does not change the input.
            //           `.sort_unstable()` sorts in place without keeping equal items in their old order.
            // Why:      Sorting the input itself would hand the next round an already sorted list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const copy = [...values].sort();
            // ```
            let mut copy: Vec<u64> = values.clone();
            copy.sort_unstable();
            black_box(copy);
        },
    );
}

/// What:
///     `()` is the empty value,
///     TS's `undefined`;
///     `|_size|` is a closure that ignores its argument.
/// Why:
///     Work that does nothing would otherwise pass any limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses work too short to time', () => { expect(() => ...).toThrow('too short to time') });
/// ```
#[test]
#[should_panic(expected = "the work is too short to time")]
fn work_too_short_to_time_is_refused() {
    assert_time_grows_linearly("nothing at all", 1, |_size: usize| {}, |_input: &mut ()| {});
}

/// What:
///     The figures of one measurement are looked at directly.
/// Why:
///     The two sizes must be four apart,
///     and the smaller long enough for the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('compares a size with four times that size', () => { ... });
/// ```
#[test]
fn the_larger_size_is_four_times_the_smaller() {
    // What:     `let growth: Growth = ...` keeps the record.
    // Why:      Its fields are checked below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const growth = measureGrowth(...);
    // ```
    let growth: Growth = measure_growth(100_000, distinct_values, |values: &mut Vec<u64>| {
        // What:     `.iter().fold(0, |total, value| ...)` walks the list carrying a running total, like TS `reduce`.
        // Why:      Some work that reads every item.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.reduce((total, value) => total + value, 0n);
        // ```
        black_box(values.iter().fold(0_u64, |total, value| {
            return total.wrapping_add(black_box(*value));
        }));
    });
    // What:     `assert_eq!(a, b)` fails the test unless the two are equal and prints both.
    // Why:      The factor of four is what the limit is computed from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(growth.largerSize).toBe(growth.smallerSize * 4);
    // ```
    assert_eq!(growth.larger_size, growth.smaller_size * 4);
    assert!(growth.smaller_size >= 100_000);
    assert!(growth.smaller_quickest <= growth.smaller_slowest);
    assert!(growth.larger_quickest <= growth.larger_slowest);
}

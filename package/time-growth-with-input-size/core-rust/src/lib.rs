//! What:
//!  Test support that times one function at two input sizes,
//!  the larger four times the smaller,
//!  and fails the test when the time grew much more than the input did.
//! Why:
//!  A function can answer every test correctly while its time grows with the square of its input,
//!  and then only the person with the largest file meets it.
//!  A limit in seconds cannot tell that apart from a busy computer,
//!  so this compares two sizes within one run,
//!  taking turns,
//!  on the processor time of the measuring thread alone.
//!  A series above the bound is measured again,
//!  so one busy series does not fail a sound test;
//!  the test fails only when every series is above it.
//!
//!  A pass says that time grew about as the input did on the one shape the caller built.
//!  It says nothing about another shape,
//!  and nothing about time spent waiting for a disk,
//!  on another thread or in another program,
//!  because none of that is counted.
//!
//!  This one file is the whole library on purpose:
//!  a crate that goes to crates.io cannot name an unpublished crate among its development dependencies,
//!  so the tests of such a crate read this file in with `#[path]`.
//!  Nothing here may therefore name `crate::`,
//!  declare a module,
//!  or hold an item that `assert_time_grows_linearly` does not reach.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export { assertTimeGrowsLinearly, measureGrowth };
//! ```

// What:     `#![cfg(unix)]` is a line about the whole file (the `!` says "this file",
//           not "the next item"): compile it only for Linux, macOS and other Unix systems.
// Why:      The thread's processor clock is read through a library part that Windows does not have.
//           A test that uses this file says `#![cfg(unix)]` too.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: TS has no code that is left out of the build for one operating system.
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the name of a clock.
/// What:
///     `rustix` is a widely used library that calls the operating system's own functions
///     without the caller writing `unsafe` code.
///     `ClockId` is its list of the clocks the system keeps:
///     the time of day,
///     the time since start,
///     the processor time of a process or of a thread.
/// Why:
///     This file asks for the thread's processor time,
///     and the list is how one says which clock.
///     The standard library of Rust has no way to read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: process.threadCpuUsage()
/// ```
use rustix::time::ClockId;
/// Import the shape of a clock reading.
/// What:
///     `Timespec` is a record of two whole numbers:
///     seconds,
///     and nanoseconds within the second.
/// Why:
///     A reading of the clock arrives in this shape,
///     and this file turns it into a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Timespec = { tvSec: bigint; tvNsec: bigint };
/// ```
use rustix::time::Timespec;
/// Import the function that reads a clock.
/// What:
///     `clock_gettime` is the system function of the same name,
///     which returns the reading of one clock.
/// Why:
///     Called before and after the work,
///     its two readings give the processor time the work used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: process.threadCpuUsage()
/// ```
use rustix::time::clock_gettime;
/// Import a length of time.
/// What:
///     `Duration` is the standard library's type for "how long":
///     seconds and nanoseconds,
///     never negative.
///     Its sibling `Instant` is a point in time,
///     which a processor clock reading is not.
/// Why:
///     Times are subtracted,
///     compared and printed,
///     and a plain number would lose its unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///     `pub const` is a value fixed when the program is built that other files may read.
///     `usize` is the whole number type for sizes and counts (not `u32` or `u64`).
///     This one is how many times larger the larger input is than the smaller one.
/// Why:
///     At four times the input,
///     one pass over it takes about four times as long
///     and work done for every pair of items about sixteen times,
///     so a measurement has to be wrong by a factor of two before the answer is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LARGER_PER_SMALLER = 4;
/// ```
pub const LARGER_PER_SMALLER: usize = 4;

/// What:
///     `f64` is the ordinary number with a fraction,
///     the same as a TS `number` (not `f32`,
///     which is shorter).
///     This is the highest growth of time that still passes.
/// Why:
///     Twice the factor of the sizes is the middle,
///     by factors,
///     between what one pass gives (the factor itself,
///     four) and every pair (its square,
///     sixteen).
///     Sorting lands a little above four and passes.
///     What one-pass and pairwise functions measured here is in this crate's `README.md`,
///     under "Measured".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const HIGHEST_PASSING_GROWTH = 2 * LARGER_PER_SMALLER;
/// ```
pub const HIGHEST_PASSING_GROWTH: f64 = (2 * LARGER_PER_SMALLER) as f64;

/// What:
///     `pub(crate)` makes the name visible to the code that compiles this file,
///     including this package's tests,
///     and keeps it out of the crate's public API;
///     `usize` is the whole number type for counts (not `u32` or `u64`).
///     This is how many measurement series the assertion runs at most.
/// Why:
///     A busy computer can push one sound series above the bound,
///     so a series above it is measured again.
///     Work that truly grows with the square lands near sixteen in every series,
///     so a second series confirms the failure,
///     while a green test still stops after the first series.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SERIES = 2;
/// ```
pub(crate) const MOST_SERIES: usize = 2;

/// What:
///     How many pairs of runs,
///     one at each size,
///     are measured and counted.
/// Why:
///     Nine pairs leave seven once the pair that grew least and the pair that grew most are dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 9;
/// ```
const COUNTED_ROUNDS: usize = 9;

/// What:
///     How many runs at the larger size happen before the counted ones,
///     their times thrown away.
/// Why:
///     The first runs also pay for memory the program has not asked the system for yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNCOUNTED_ROUNDS = 2;
/// ```
const UNCOUNTED_ROUNDS: usize = 2;

/// What:
///     How many runs decide whether an input is large enough to time:
///     the quickest of them counts.
/// Why:
///     One slow first run must not make a tiny input look large enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIZING_ROUNDS = 3;
/// ```
const SIZING_ROUNDS: usize = 3;

/// What:
///     `Duration::from_micros(250)` is 250 millionths of a second.
///     `::` reaches a function that belongs to the type itself,
///     like a static method.
/// Why:
///     The smaller input is grown until one run takes this long.
///     The clock counts in billionths of a second,
///     so this is long enough for the odd interruption to matter little,
///     and short enough to keep the inputs inside the processor's nearer memory:
///     with a millisecond,
///     parsing one element with thousands of attributes took up to 7.9 times as long
///     for four times the attributes (2026-12-24,
///     optimised build),
///     and with this up to 5.3 times.
///     The same test then holds in a build with optimisations,
///     which runs many times faster,
///     and in one without.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORTEST_TRUSTED_TIME = 0.25; // milliseconds
/// ```
const SHORTEST_TRUSTED_TIME: Duration = Duration::from_micros(250);

/// What:
///     `u32` is a whole number from zero to about four thousand million,
///     which counting loops over fit in.
///     This is how often the caller's first size may be doubled:
///     nine doublings are five hundred and twelve times the size.
/// Why:
///     A function that gives up early on its input would otherwise be fed ever larger inputs until memory ran out.
///     With six,
///     a path rule and a number rule that read 640,000 characters in one pass
///     stayed under `SHORTEST_TRUSTED_TIME` on a GitHub machine (2026-12-31,
///     run 52912265267,
///     optimised build),
///     so the test failed because the computer was quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_DOUBLINGS = 9;
/// ```
pub(crate) const MOST_DOUBLINGS: u32 = 9;

/// What:
///     `struct Growth { ... }` declares a record type,
///     like a TS object type,
///     and `pub` lets other files name it and read its fields.
///     It holds what one measurement found.
/// Why:
///     A failing test prints all of it,
///     so the reader sees both sizes and how far the runs were apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Growth = {
///   smallerSize: number; largerSize: number;
///   smallerQuickest: number; smallerSlowest: number;
///   largerQuickest: number; largerSlowest: number;
///   ratio: number;
/// };
/// ```
pub struct Growth {
    /// The smaller input's size,
    /// after it was grown to be long enough to time.
    pub smaller_size: usize,
    /// The larger input's size,
    /// four times the smaller.
    pub larger_size: usize,
    /// The quickest counted run at the smaller size.
    pub smaller_quickest: Duration,
    /// The slowest counted run at the smaller size.
    pub smaller_slowest: Duration,
    /// The quickest counted run at the larger size.
    pub larger_quickest: Duration,
    /// The slowest counted run at the larger size.
    pub larger_slowest: Duration,
    /// How many times longer the larger input took:
    /// the middle of the pairs' own ratios.
    pub ratio: f64,
}

/// What:
///     Reads how much processor time the calling thread has used since it started.
///     `-> Duration` is the return type.
/// Why:
///     Time the thread spends waiting for a processor is not added to this clock,
///     so other programs on a busy computer do not count as this function's time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threadProcessorTime(): number
/// ```
fn thread_processor_time() -> Duration {
    // What:     `let now: Timespec` is a variable with its type written out.
    //           `ClockId::ThreadCPUTime` picks, from the list of clocks, the one that counts
    //           this thread's own processor time.
    // Why:      This is the reading itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = process.threadCpuUsage();
    // ```
    let now: Timespec = clock_gettime(ClockId::ThreadCPUTime);
    // What:     `u32::try_from(x)` turns a signed whole number into an unsigned one and returns
    //           either `Ok(value)` or `Err(..)` when it does not fit. `.expect("...")` takes the value
    //           out of `Ok` and stops the program with that message on `Err`.
    //           `.unsigned_abs()` is the same number without a sign.
    // Why:      `Duration` takes unsigned numbers, and a clock that only counts up is never negative.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (now.tvNsec < 0) throw new Error("...");
    // ```
    let nanoseconds: u32 = u32::try_from(now.tv_nsec)
        .expect("a clock reading holds less than a thousand million nanoseconds");
    // What:     `return` hands a value back; `Duration::new(seconds, nanoseconds)` builds one.
    // Why:      The caller subtracts two of these.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000 + nanoseconds / 1e6;
    // ```
    return Duration::new(now.tv_sec.unsigned_abs(), nanoseconds);
}

/// What:
///     Times one call of `run` on `input`.
///     `<Input>` is a placeholder for whatever type the caller's input has,
///     like a TS generic.
///     `&mut Input` lends the input so that `run` may change it,
///     without giving it away.
///     `impl FnMut(&mut Input)` is "any function or closure that takes such a loan".
///     `impl FnMut() -> Duration` is "any function or closure that takes no arguments
///     and answers a length of time" for the clock reading.
/// Why:
///     Only the call is between the two readings:
///     the input is built by the caller beforehand.
///     The clock is passed in so a test can feed scripted times instead of reading the thread's processor clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeOfOneRun<Input>(input: Input, run: (input: Input) => void, readClock: () => number): number
/// ```
fn time_of_one_run<Input>(
    input: &mut Input,
    run: &mut impl FnMut(&mut Input),
    read_clock: &mut impl FnMut() -> Duration,
) -> Duration {
    // The reading before the work.
    let started: Duration = read_clock();
    run(input);
    // What:     `.saturating_sub(x)` subtracts and answers zero instead of failing below zero.
    //           `return` hands the difference back.
    // Why:      `Duration` cannot be negative.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(0, readClock() - started);
    // ```
    return read_clock().saturating_sub(started);
}

/// What:
///     Takes the times of several runs and answers the quickest and the slowest.
///     `&[Duration]` lends a view of a list (its sibling `Vec<Duration>` would give the list away),
///     and `(Duration, Duration)` is a pair,
///     like a TS tuple.
/// Why:
///     The quickest says whether an input is large enough,
///     and both show the spread in a report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quickestAndSlowest(times: readonly number[]): [number, number]
/// ```
fn quickest_and_slowest(times: &[Duration]) -> (Duration, Duration) {
    // What:     `Duration::MAX` and `Duration::ZERO` are the longest and shortest lengths there are.
    //           `mut` says the variable is assigned again later; without it Rust forbids that.
    // Why:      Any real time replaces both on the first turn of the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let quickest = Infinity; let slowest = 0;
    // ```
    let mut quickest: Duration = Duration::MAX;
    let mut slowest: Duration = Duration::ZERO;
    // What:     `for time in times` walks the list; `*time` follows the loan to the value itself.
    // Why:      One pass finds both ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const time of times) { quickest = Math.min(quickest, time); slowest = Math.max(slowest, time); }
    // ```
    for time in times {
        quickest = quickest.min(*time);
        slowest = slowest.max(*time);
    }
    // The pair of both ends.
    return (quickest, slowest);
}

/// What:
///     The average of the ratios after the smallest and the largest are left out.
///     `Vec<f64>` is a growable list that this function now owns (`&[f64]` would only borrow it),
///     so it may sort it.
/// Why:
///     One pair of runs that another program disturbed must not decide the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function meanWithoutTheExtremes(ratios: number[]): number
/// ```
fn mean_without_the_extremes(mut ratios: Vec<f64>) -> f64 {
    // What:     `.sort_by(f64::total_cmp)` sorts the list in place, comparing with the function
    //           `total_cmp`, which puts every fraction number in one order.
    // Why:      Fraction numbers have no built-in order in Rust, because of "not a number".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ratios.sort((a, b) => a - b);
    // ```
    ratios.sort_by(f64::total_cmp);
    // What:     `&ratios[1..ratios.len() - 1]` lends a view of the list without its first and last item.
    // Why:      Those two are the extremes after sorting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = ratios.slice(1, -1);
    // ```
    let kept: &[f64] = &ratios[1..ratios.len() - 1];
    // The running total.
    let mut sum: f64 = 0.0;
    for ratio in kept {
        sum += ratio;
    }
    // What:     `kept.len() as f64` turns the count into a fraction number; Rust never does that by itself.
    // Why:      Dividing a fraction number needs a fraction number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sum / kept.length;
    // ```
    return sum / kept.len() as f64;
}

/// What:
///     Builds inputs of `first_size`,
///     then twice that,
///     and so on,
///     until the quickest run on one takes long enough to time,
///     and returns that size and that input.
///     `impl Fn(usize) -> Input` is "any function from a size to an input".
///     `read_clock` is the same clock-reading function the timed run uses.
/// Why:
///     How fast a computer is,
///     and whether the build is optimised,
///     then do not have to be known by the test.
///     Passing the clock through lets a test script every sizing reading it sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputLongEnoughToTime<Input>(firstSize: number, makeInput: (size: number) => Input, run: (input: Input) => void, readClock: () => number): [number, Input]
/// ```
fn input_long_enough_to_time<Input>(
    first_size: usize,
    make_input: &impl Fn(usize) -> Input,
    run: &mut impl FnMut(&mut Input),
    read_clock: &mut impl FnMut() -> Duration,
) -> (usize, Input) {
    // The size being tried.
    let mut size: usize = first_size;
    // What:     `0..=MOST_DOUBLINGS` counts from zero up to and including the limit;
    //           the name `_doubling` starts with `_` because the number itself is not used.
    // Why:      One turn for the first size and one for each doubling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let doubling = 0; doubling <= MOST_DOUBLINGS; doubling += 1) {
    // ```
    for _doubling in 0..=MOST_DOUBLINGS {
        // What:     `let mut input: Input` is the built input, changeable because `run` may change it.
        // Why:      It is built outside the timed call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = makeInput(size);
        // ```
        let mut input: Input = make_input(size);
        // What:     `Vec::new()` is an empty growable list.
        // Why:      It collects the times of the sizing runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const times: number[] = [];
        // ```
        let mut times: Vec<Duration> = Vec::new();
        for _round in 0..SIZING_ROUNDS {
            // `&mut input` lends the input for one run; `read_clock` is the clock to read.
            times.push(time_of_one_run(&mut input, run, read_clock));
        }
        // What:     `let (quickest, _) = ...` takes a pair apart and drops the second half.
        //           `&times` lends the list.
        // Why:      Only the quickest run decides whether the input is large enough.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [quickest] = quickestAndSlowest(times);
        // ```
        let (quickest, _) = quickest_and_slowest(&times);
        if quickest >= SHORTEST_TRUSTED_TIME {
            // What:     `(size, input)` is a pair; returning it gives the input to the caller.
            // Why:      This input is the smaller of the two that are compared.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [size, input];
            // ```
            return (size, input);
        }
        size *= 2;
    }
    // What:     `panic!("...", x)` stops the test as failed with that message.
    //           `{size}` inside the text is replaced by the variable's value.
    //           The `!` marks a macro, a function the compiler expands where it is written.
    // Why:      A measurement of almost no work would pass anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`too short to time ...`);
    // ```
    panic!(
        "the work is too short to time: it stayed under {SHORTEST_TRUSTED_TIME:?} with the first size {first_size} doubled {MOST_DOUBLINGS} times. Give a larger first size, or look whether the work gives up early on this input."
    );
}

/// What:
///     Times `run` on an input made by `make_input` and on one four times as large,
///     reading the clock through `read_clock`.
///     `make_input` is asked once for each size and `run` gets that same input in every round,
///     so a function that keeps what it computed must be given a fresh state by `run` itself.
/// Why:
///     The two sizes take turns,
///     the smaller first in one round and the larger first in the next,
///     so that a computer getting faster or slower while the test runs touches both alike.
///     The clock is a parameter so a test can supply scripted times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureGrowthWithClock<Input>(firstSize: number, makeInput: (size: number) => Input, run: (input: Input) => void, readClock: () => number): Growth
/// ```
fn measure_growth_with_clock<Input>(
    first_size: usize,
    make_input: impl Fn(usize) -> Input,
    mut run: impl FnMut(&mut Input),
    mut read_clock: impl FnMut() -> Duration,
) -> Growth {
    // What:     `assert!(condition, "message")` stops the test with the message when the condition is false.
    // Why:      A size of zero would stay zero however often it is doubled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstSize <= 0) throw new Error("...");
    // ```
    assert!(first_size > 0, "the first size must be at least one");
    // What:     The pair returned is taken apart into two variables.
    //           `&make_input`, `&mut run` and `&mut read_clock` lend the three functions rather than giving them away.
    // Why:      All three are used again for the larger input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [smallerSize, smaller] = inputLongEnoughToTime(firstSize, makeInput, run, readClock);
    // ```
    let (smaller_size, mut smaller) =
        input_long_enough_to_time(first_size, &make_input, &mut run, &mut read_clock);
    // The larger size and its input.
    let larger_size: usize = smaller_size * LARGER_PER_SMALLER;
    let mut larger: Input = make_input(larger_size);
    for _round in 0..UNCOUNTED_ROUNDS {
        time_of_one_run(&mut larger, &mut run, &mut read_clock);
    }
    // The counted times of each size, and each round's own ratio.
    let mut smaller_times: Vec<Duration> = Vec::new();
    let mut larger_times: Vec<Duration> = Vec::new();
    let mut ratios: Vec<f64> = Vec::new();
    for round in 0..COUNTED_ROUNDS {
        // What:     A variable declared without a value; each branch below assigns it exactly once,
        //           which the compiler checks.
        // Why:      The order of the two runs depends on the round.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let smallerTime: number; let largerTime: number;
        // ```
        let smaller_time: Duration;
        let larger_time: Duration;
        // `%` is the remainder, as in TS: every second round starts with the larger input.
        if round % 2 == 0 {
            smaller_time = time_of_one_run(&mut smaller, &mut run, &mut read_clock);
            larger_time = time_of_one_run(&mut larger, &mut run, &mut read_clock);
        } else {
            larger_time = time_of_one_run(&mut larger, &mut run, &mut read_clock);
            smaller_time = time_of_one_run(&mut smaller, &mut run, &mut read_clock);
        }
        smaller_times.push(smaller_time);
        larger_times.push(larger_time);
        // What:     `.as_secs_f64()` turns a length of time into seconds as a fraction number.
        // Why:      Two lengths of time cannot be divided by each other directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ratios.push(largerTime / smallerTime);
        // ```
        ratios.push(larger_time.as_secs_f64() / smaller_time.as_secs_f64());
    }
    // Both ends of each size's times.
    let (smaller_quickest, smaller_slowest) = quickest_and_slowest(&smaller_times);
    let (larger_quickest, larger_slowest) = quickest_and_slowest(&larger_times);
    // What:     `Growth { a, b: c }` builds the record; a field written alone takes the variable of that name.
    // Why:      The caller judges and prints it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { smallerSize, largerSize, ..., ratio: meanWithoutTheExtremes(ratios) };
    // ```
    return Growth {
        smaller_size,
        larger_size,
        smaller_quickest,
        smaller_slowest,
        larger_quickest,
        larger_slowest,
        ratio: mean_without_the_extremes(ratios),
    };
}

/// What:
///     Times `run` on an input made by `make_input` and on one four times as large,
///     reading this thread's processor clock.
///     `make_input` is asked once for each size and `run` gets that same input in every round,
///     so a function that keeps what it computed must be given a fresh state by `run` itself.
/// Why:
///     This public form always uses the thread's own processor time,
///     so waiting for a processor on a busy computer is not counted;
///     the clock can be replaced only inside this crate's tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function measureGrowth<Input>(firstSize: number, makeInput: (size: number) => Input, run: (input: Input) => void): Growth
/// ```
pub fn measure_growth<Input>(
    first_size: usize,
    make_input: impl Fn(usize) -> Input,
    run: impl FnMut(&mut Input),
) -> Growth {
    return measure_growth_with_clock(first_size, make_input, run, thread_processor_time);
}

/// What:
///     Measures as `measure_growth` does,
///     prints what it found,
///     and fails the calling test when every series grew more than `HIGHEST_PASSING_GROWTH` times.
///     `shape: &str` borrows a piece of text (its sibling `String` owns one) that names the input.
/// Why:
///     This is the one call a test makes.
///     Test runners show what it prints for a failing test,
///     and for a passing one only when asked.
///     A series above the bound is measured again from its larger size,
///     so neither one busy series nor a single step in the time per item fails a sound test;
///     a series within the bound ends the test green,
///     and when every series is above it the failure names every series' ratio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function assertTimeGrowsLinearly<Input>(shape: string, firstSize: number, makeInput: (size: number) => Input, run: (input: Input) => void): void
/// ```
pub fn assert_time_grows_linearly<Input>(
    shape: &str,
    first_size: usize,
    make_input: impl Fn(usize) -> Input,
    run: impl FnMut(&mut Input),
) {
    assert_time_grows_linearly_with_clock(
        shape,
        first_size,
        make_input,
        run,
        None::<fn() -> Duration>,
    );
}

/// What:
///     Runs up to `MOST_SERIES` measurement series,
///     taking clock readings from `scripted_clock` when one is given,
///     and otherwise reading the thread's processor clock through `measure_growth`.
///     `Option<impl FnMut() -> Duration>` is either no clock or a function or closure
///     that takes no arguments and answers a length of time.
/// Why:
///     This is the private entry point for tests with scripted times:
///     no test waits,
///     and none depends on how fast the machine is.
///     The public call reaches the same series loop with no scripted clock,
///     and downstream tests that include this file still see `measure_growth` used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTimeGrowsLinearlyWithClock<Input>(shape: string, firstSize: number, makeInput: (size: number) => Input, run: (input: Input) => void, scriptedClock: (() => number) | undefined): void
/// ```
pub(crate) fn assert_time_grows_linearly_with_clock<Input>(
    shape: &str,
    first_size: usize,
    make_input: impl Fn(usize) -> Input,
    mut run: impl FnMut(&mut Input),
    mut scripted_clock: Option<impl FnMut() -> Duration>,
) {
    assert_over_series(shape, first_size, |size: usize| {
        // What:     `match scripted_clock.as_mut()` picks the Some or None arm of the optional clock.
        //           `Some(read_clock)` binds the borrowed scripted clock.
        // Why:      With no scripted clock the public measurement path runs;
        //           with one the scripted measurement path runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return scriptedClock === undefined
        //   ? measureGrowth(size, makeInput, run)
        //   : measureGrowthWithClock(size, makeInput, run, scriptedClock);
        // ```
        return match scripted_clock.as_mut() {
            None => measure_growth(size, &make_input, &mut run),
            Some(read_clock) => measure_growth_with_clock(size, &make_input, &mut run, read_clock),
        };
    });
}

/// What:
///     Answers the first size of the series after `growth`:
///     the larger size of that series,
///     and at most `first_size` doubled `MOST_DOUBLINGS` times.
///     `.min(...)` keeps the smaller of two numbers.
/// Why:
///     From some size on every run gives its memory back to the system and gets it anew,
///     which adds time for each item once and not again with every further item.
///     A series with one size on either side of that point grows more although the work is one pass.
///     Measured on a GitHub machine on 2026-12-28 (run 52259776608),
///     optimised build,
///     one list decoded:
///     5.6 times from 4,000 to 16,000 pairs,
///     4.2 to 4.3 times with an allocator told to keep its memory,
///     and 4.6 to 4.9 times from 16,000 to 64,000 pairs.
///     On a busy GitHub machine the first of these came to 9.32 and 9.16 (run 52255886533).
///     A series that starts at the larger size has that step behind it,
///     while work for every pair of items grows sixteen times from there too.
///     The upper end keeps a series from asking for a larger first input than the sizing step may ask for anyway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstSizeOfTheNextSeries = (firstSize: number, growth: Growth) => Math.min(growth.largerSize, firstSize * 2 ** MOST_DOUBLINGS);
/// ```
pub(crate) fn first_size_of_the_next_series(
    first_size: usize,
    growth: &Growth,
) -> usize {
    return growth
        .larger_size
        .min(first_size.saturating_mul(1 << MOST_DOUBLINGS));
}

/// What:
///     Runs up to `MOST_SERIES` series by calling `measure_one_series` with the size each starts at,
///     prints each series' report,
///     and fails when every series is over `HIGHEST_PASSING_GROWTH`.
///     `impl FnMut(usize) -> Growth` is any function or closure that measures one series from a first size.
/// Why:
///     Both public forms share this judgment,
///     so the retry and the failure message cannot drift apart
///     while only the clock source differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertOverSeries(shape: string, firstSize: number, measureOneSeries: (size: number) => Growth): void
/// ```
fn assert_over_series(
    shape: &str,
    first_size: usize,
    mut measure_one_series: impl FnMut(usize) -> Growth,
) {
    // The size the next series starts at.
    let mut size: usize = first_size;
    // The reports and ratios of the series that were above the bound, in the order measured.
    let mut over_bound_reports: Vec<String> = Vec::new();
    let mut over_bound_ratios: Vec<f64> = Vec::new();
    // At most `MOST_SERIES` series are measured; a green series returns at once.
    for _series in 0..MOST_SERIES {
        // The measurement of this one series.
        let growth: Growth = measure_one_series(size);
        // What:     `format!("...")` builds an owned text (`String`) from the template;
        //           `{:.2}` prints a number with two decimals and `{:?}` prints a value in its debug form,
        //           which for a length of time is like `1.234ms`.
        // Why:      The same words go to the printout and into the failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const report = `${shape}: time grew ...`;
        // ```
        let report: String = format!(
            "{shape}: time grew {:.2} times while the input grew {LARGER_PER_SMALLER} times. Size {}: {:?} to {:?}. Size {}: {:?} to {:?}.",
            growth.ratio,
            growth.smaller_size,
            growth.smaller_quickest,
            growth.smaller_slowest,
            growth.larger_size,
            growth.larger_quickest,
            growth.larger_slowest,
        );
        // What:     `eprintln!` writes one line to the error stream.
        // Why:      The figures of a passing run can be read with `--success-output immediate`,
        //           and every series is visible in a failing run's output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(report);
        // ```
        eprintln!("{report}");
        if growth.ratio <= HIGHEST_PASSING_GROWTH {
            // What:     `return` ends the function with no value, so the calling test passes.
            // Why:      One series within the bound answers the question green.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return;
        }
        // The next series starts beyond the size at which this one may have met a single step in the time per item.
        size = first_size_of_the_next_series(first_size, &growth);
        // This series was above the bound, so keep its report and ratio for a possible failure.
        over_bound_reports.push(report);
        over_bound_ratios.push(growth.ratio);
    }
    // What:     `.iter().map(...).collect()` turns each ratio into its two-decimal text,
    //           and `.join(", ")` puts the pieces together with a comma and a space.
    // Why:      The failure has to say every series' ratio, not just the first or last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const everyRatio = overBoundRatios.map((ratio) => ratio.toFixed(2)).join(', ');
    // ```
    let ratios: Vec<String> = over_bound_ratios
        .iter()
        .map(|ratio| return format!("{ratio:.2}"))
        .collect();
    let every_ratio: String = ratios.join(", ");
    // What:     `.join(" ")` puts the series reports on one line with a space between them.
    // Why:      The failure keeps every series' full figures beside the ratios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const everyReport = overBoundReports.join(' ');
    // ```
    let every_report: String = over_bound_reports.join(" ");
    // What:     `panic!("...")` stops the test as failed with that message.
    // Why:      Every series was above the bound, so the work really grows too fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`time grew faster ... Every series' ratio: ${everyRatio}. ${everyReport}`);
    // ```
    panic!(
        "time grew faster than the input in every series measured ({MOST_SERIES} series), above the limit of {HIGHEST_PASSING_GROWTH} (one pass lands near {LARGER_PER_SMALLER}, work for every pair of items near {}). Every series' ratio: {every_ratio}. {every_report}",
        LARGER_PER_SMALLER * LARGER_PER_SMALLER,
    );
}

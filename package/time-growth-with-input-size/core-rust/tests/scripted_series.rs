//! What:
//!  The growth assertion reads scripted clock times instead of the processor clock,
//!  which shows which series it measures and what its failure reports.
//! Why:
//!  No test here waits,
//!  and none depends on how fast a machine is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scripted-series.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     The crate-private clock entry point is visible to this test program when the source file is
///     compiled as a module of it,
///     while other crates cannot call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../src/index.ts';
/// ```
#[path = "../src/lib.rs"]
mod time_growth;

/// Import a value whose type is decided while the program runs.
/// What:
///     `std::any::Any` is the built-in trait that lets a caught panic's payload be asked what type it is.
/// Why:
///     The test reads the text of the failure a caught panic carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: unknown
/// ```
use std::any::Any;
/// Import a cell that allows a shared value to change.
/// What:
///     `RefCell<T>` moves Rust's "only one writer at a time" check from while the program is built to while it runs,
///     like a TS object whose fields any closure may change.
/// Why:
///     The input builder,
/// the work and the clock each need to update the same script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a mutable object shared by reference.
/// ```
use std::cell::RefCell;
/// Import the wrapper that lets a test catch a panic from a closure that changes shared state.
/// What:
///     `AssertUnwindSafe` promises the compiler that a closure is safe to run inside `catch_unwind`
///     even when it changes values the compiler would normally treat as unsafe after a panic.
/// Why:
///     The scripted assertion changes its script while it runs,
///     and the failure test needs to read the panic message instead of letting the panic end the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: expect(() => ...).toThrow(...) does not need this marker.
/// ```
use std::panic::AssertUnwindSafe;
/// Import a shared owning pointer.
/// What:
///     `Rc<T>` is a reference-counted pointer that lets several closures own the same script
///     (its sibling `Arc<T>` is safe to share between threads).
/// Why:
///     All closures stay in one test thread,
///     so `Rc` is enough and cheaper than `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object reference shared by closures.
/// ```
use std::rc::Rc;
/// Import a length of time.
/// What:
///     `Duration` is the standard library's type for "how long":
///     seconds and nanoseconds,
///     never negative (its sibling `Instant` is a point in time).
/// Why:
///     The scripted clock answers these readings,
///     as the real clock does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Import the factor between the two input sizes.
/// What:
///     `LARGER_PER_SMALLER` is how many times larger the larger input is than the smaller one.
/// Why:
///     The scripted ratios derive from it,
///     so they name the relation under test instead of bare numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LARGER_PER_SMALLER } from '../src/index.ts';
/// ```
use time_growth::LARGER_PER_SMALLER;
/// Import the cap on how many series the assertion measures.
/// What:
///     `MOST_SERIES` is the most series `assert_time_grows_linearly` runs,
///     one after another.
/// Why:
///     The tests compare the counted series with this cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MOST_SERIES } from '../src/index.ts';
/// ```
use time_growth::MOST_SERIES;
/// Import the clock-taking entry point of the assertion.
/// What:
///     `assert_time_grows_linearly_with_clock` measures series that read times from a supplied clock,
///     a seam private to this package's tests.
/// Why:
///     Scripted times enter there instead of the thread's processor clock,
///     so no test waits and none depends on machine speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearlyWithClock } from '../src/index.ts';
/// ```
use time_growth::assert_time_grows_linearly_with_clock;
/// What:
///     `Growth` is what one series found,
///     `first_size_of_the_next_series` answers where the series after it starts,
///     and `MOST_DOUBLINGS` is how often the sizing step may double a first size.
/// Why:
///     One test asks for the start after a series at the largest first size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Growth, firstSizeOfTheNextSeries, MOST_DOUBLINGS } from '../src/index.ts';
/// ```
use time_growth::{
    Growth,
    MOST_DOUBLINGS,
    first_size_of_the_next_series,
};

/// What:
///     The first size the scripted input builder is asked for.
///     `usize` is the whole number type for sizes (not `u32` or `u64`).
/// Why:
///     The first size must be at least one,
///     and the timer checks whether the current input size equals it to tell the smaller size from the larger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SIZE = 1;
/// ```
const FIRST_SIZE: usize = 1;

/// What:
///     How long one scripted run at the smaller size takes.
/// Why:
///     It is above the shortest time the sizing step trusts,
///     so every scripted series stays at the first size and makes one sizing input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALLER_RUN_TIME = 1000; // milliseconds
/// ```
const SMALLER_RUN_TIME: Duration = Duration::from_secs(1);

/// What:
///     The ratio of a series whose larger run takes four times the smaller run,
///     the value one pass over the input lands near.
/// Why:
///     It is at or below the bound,
///     so a series with this ratio must pass the assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WITHIN_BOUND_RATIO = 4;
/// ```
const WITHIN_BOUND_RATIO: u32 = LARGER_PER_SMALLER as u32;

/// What:
///     The ratio of a series whose larger run takes sixteen times the smaller run,
///     the value work for every pair of items lands near.
/// Why:
///     It is above the bound,
///     so a series with this ratio must be measured again and fail when no series passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_OVER_BOUND_RATIO = 16;
/// ```
const FIRST_OVER_BOUND_RATIO: u32 = LARGER_PER_SMALLER as u32 * LARGER_PER_SMALLER as u32;

/// What:
///     A second ratio above the bound that differs from `FIRST_OVER_BOUND_RATIO`.
/// Why:
///     The failure message has to name each series' ratio,
///     and two different values prove both are reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_OVER_BOUND_RATIO = 32;
/// ```
const SECOND_OVER_BOUND_RATIO: u32 = 2 * FIRST_OVER_BOUND_RATIO;

/// What:
///     How many series are measured when the first series is already within the bound.
/// Why:
///     The assertion must keep taking the same time it took before the retry existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_SERIES = 1;
/// ```
const ONE_SERIES: usize = 1;

/// What:
///     `struct Script` holds the clock's place,
///     the current input size,
///     the series' ratios,
///     and how many series have started.
/// Why:
///     One shared value lets the input builder tell the clock which series and size are running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Script = {
///   now: number;
///   runOpen: boolean;
///   currentSize: number;
///   inputsBuilt: number;
///   smallerSizes: number[];
///   ratios: number[];
/// };
/// ```
struct Script {
    /// The fake clock's current reading.
    now: Duration,
    /// Whether a run has read its starting time and waits for its ending time.
    run_open: bool,
    /// The size of the input the current run was handed.
    current_size: usize,
    /// How many inputs were built,
    /// two for each series.
    inputs_built: usize,
    /// The smaller size of every series that has started,
    /// in order.
    smaller_sizes: Vec<usize>,
    /// The ratio each series must show,
    /// in order.
    ratios: Vec<u32>,
}

/// What:
///     `impl Script` holds the methods of `Script`.
/// Why:
///     The fake clock's reading rule lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Script { /* methods below */ }
/// ```
impl Script {
    /// What:
    ///     Answers the next clock reading,
    ///     starting a run on the first call of a pair and ending it on the second.
    /// Why:
    ///     Each run's length is the larger size's multiplier of `SMALLER_RUN_TIME` when it runs with the larger input,
    ///     or `SMALLER_RUN_TIME` itself at the series' smaller size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextReading(): number {
    ///   if (this.runOpen) {
    ///     this.runOpen = false;
    ///     const ratio = this.ratios[Math.min(this.smallerSizes.length - 1, this.ratios.length - 1)];
    ///     this.now += this.currentSize === this.smallerSizes.at(-1) ? SMALLER_RUN_TIME : SMALLER_RUN_TIME * ratio;
    ///     return this.now;
    ///   }
    ///   this.runOpen = true;
    ///   return this.now;
    /// }
    /// ```
    fn next_reading(&mut self) -> Duration {
        if self.run_open {
            // The run has ended, so answer a reading after its duration.
            self.run_open = false;
            // What:     `self.smaller_sizes.len() - 1` picks the current series' ratio;
            //           `.min(self.ratios.len() - 1)` repeats the last ratio if more series are measured than scripted.
            // Why:      The series count assertion catches a retry beyond the script.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ratio = this.ratios[Math.min(this.smallerSizes.length - 1, this.ratios.length - 1)];
            // ```
            let ratio: u32 = self.ratios[(self.smaller_sizes.len() - 1).min(self.ratios.len() - 1)];
            // The current run's length: the smaller size's base time, or a multiple at the larger size.
            let duration: Duration = if self.smaller_sizes.last() == Some(&self.current_size) {
                SMALLER_RUN_TIME
            } else {
                SMALLER_RUN_TIME * ratio
            };
            self.now += duration;
            return self.now;
        }
        // The run has started, so remember that and answer its starting reading.
        self.run_open = true;
        return self.now;
    }
}

/// What:
///     Reads a panic payload's text message.
/// Why:
///     The all-series-over test checks that the failure names every series' ratio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function panicMessage(payload: unknown): string
/// ```
fn panic_message(payload: Box<dyn Any + Send>) -> String {
    // What:     `if let Some(text) = ...` extracts the present case of an `Option` (a value or nothing).
    //           `.downcast_ref::<String>()` asks whether the payload is a `String` (an owned text).
    // Why:      A failed `assert!` or `panic!` carries its message as a `String`,
    //           and this text is the message the test checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (payload instanceof String) return payload.toString();
    // ```
    if let Some(owned_text) = payload.downcast_ref::<String>() {
        // What:     `.clone()` makes an owned copy of the borrowed text.
        // Why:      The payload is dropped when this function ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ownedText;
        // ```
        return owned_text.clone();
    }
    // Some panics carry a borrowed string literal instead.
    if let Some(borrowed_text) = payload.downcast_ref::<&str>() {
        // What:     `(*borrowed_text).to_string()` follows the borrow to the `&str` and allocates an owned `String`.
        // Why:      This function always answers owned text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(borrowedText);
        // ```
        return (*borrowed_text).to_string();
    }
    // What:     `String::from("...")` makes an owned text from a literal.
    // Why:      Keep a message even for a panic that had no text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'panic without a text message';
    // ```
    return String::from("panic without a text message");
}

/// What:
///     Runs the scripted assertion and answers the smaller size of every series it measured
///     and the failure text when it failed.
/// Why:
///     The scripted test both checks a green result and reads a red failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runScripted(ratios: number[]): [number[], string | undefined]
/// ```
fn run_scripted(ratios: Vec<u32>) -> (Vec<usize>, Option<String>) {
    // What:     `Rc::new(RefCell::new(...))` makes one shared, changeable script value;
    //           `Duration::ZERO` is the shortest length of time.
    // Why:      The input builder, work closure and clock closure all update this script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = { now: 0, runOpen: false, currentSize: FIRST_SIZE, inputsBuilt: 0, smallerSizes: [], ratios };
    // ```
    let script: Rc<RefCell<Script>> = Rc::new(RefCell::new(Script {
        now: Duration::ZERO,
        run_open: false,
        current_size: FIRST_SIZE,
        inputs_built: 0,
        smaller_sizes: Vec::new(),
        ratios,
    }));
    // What:     `Rc::clone(&script)` makes another shared pointer to the same script.
    // Why:      The input builder needs its own handle without taking the original away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inputScript = script;
    // ```
    let input_script: Rc<RefCell<Script>> = Rc::clone(&script);
    // What:     `move |size: usize| { ... }` is a closure that owns what it captures.
    // Why:      A series builds its smaller input and then its larger one,
    //           so every second input marks the start of a series.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const makeInput = (size: number) => { if (script.inputsBuilt % 2 === 0) script.smallerSizes.push(size); script.inputsBuilt += 1; return size; };
    // ```
    let make_input = move |size: usize| {
        // `.borrow_mut()` takes temporary change access to the value inside the cell.
        let mut script_now = input_script.borrow_mut();
        if script_now.inputs_built % 2 == 0 {
            script_now.smaller_sizes.push(size);
        }
        script_now.inputs_built += 1;
        return size;
    };
    // What:     `Rc::clone(&script)` shares the script with the work closure.
    // Why:      The work closure records which input size the clock's ending reading belongs to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runScript = script;
    // ```
    let run_script: Rc<RefCell<Script>> = Rc::clone(&script);
    // What:     `&mut usize` lends the input to the closure;
    //           `*size` follows that borrow to read the number.
    // Why:      The timing assertion expects work that changes its borrowed input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = (size: { value: number }) => { runScript.currentSize = size.value; };
    // ```
    let mut run = move |size: &mut usize| {
        run_script.borrow_mut().current_size = *size;
    };
    // What:     `Rc::clone(&script)` shares the script with the clock closure.
    // Why:      The clock's readings come from the same script the other closures update.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clockScript = script;
    // ```
    let clock_script: Rc<RefCell<Script>> = Rc::clone(&script);
    // What:     `move || return ...` is a closure with no arguments that answers a value.
    // Why:      The assertion takes a clock-reading function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readClock = () => clockScript.nextReading();
    // ```
    let read_clock = move || return clock_script.borrow_mut().next_reading();
    // What:     `catch_unwind` runs a closure and answers `Ok` or the caught panic payload.
    //           `AssertUnwindSafe(...)` wraps the closure that changes the shared script.
    // Why:      The all-series-over test must inspect the failure instead of stopping the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failure: string | undefined;
    // try { assertTimeGrowsLinearlyWithClock(...); } catch (error) { failure = String(error); }
    // ```
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(move || {
        assert_time_grows_linearly_with_clock(
            "scripted",
            FIRST_SIZE,
            make_input,
            &mut run,
            Some(read_clock),
        );
    }));
    // The smaller size of every series that was measured.
    let series: Vec<usize> = script.borrow().smaller_sizes.clone();
    // What:     `if let Err(payload) = outcome` extracts the failed case of a `Result`,
    //           a value that is either `Ok` or `Err`.
    // Why:      A panic answers its message; a clean return answers nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failure !== undefined) return [series, failure];
    // return [series, undefined];
    // ```
    if let Err(payload) = outcome {
        return (series, Some(panic_message(payload)));
    }
    // What:     `None` is the absent case of `Option`.
    // Why:      The assertion returned green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [series, undefined];
    // ```
    return (series, None);
}

/// What:
///     A test whose first series is within the bound measures exactly one series.
/// Why:
///     The retry must not slow down a test that passes at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('measures one series when the first is within the bound', () => { ... });
/// ```
#[test]
fn first_series_within_bound_measures_once() {
    let (series, failure) = run_scripted(vec![WITHIN_BOUND_RATIO]);
    assert!(failure.is_none(), "unexpected failure: {failure:?}");
    assert_eq!(series.len(), ONE_SERIES);
}

/// What:
///     A test whose first series is over the bound and second is within it passes after two series,
///     and the second starts at the larger size of the first.
/// Why:
///     Neither one busy series nor a single step in the time per item may fail a sound test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('measures again and passes when the second series is within the bound', () => { ... });
/// ```
#[test]
fn second_series_within_bound_passes() {
    let (series, failure) = run_scripted(vec![FIRST_OVER_BOUND_RATIO, WITHIN_BOUND_RATIO]);
    assert!(failure.is_none(), "unexpected failure: {failure:?}");
    assert_eq!(series.len(), MOST_SERIES);
    assert_eq!(series, [FIRST_SIZE, FIRST_SIZE * LARGER_PER_SMALLER]);
}

/// What:
///     The next series never starts beyond the largest first size the sizing step may reach on its own.
/// Why:
///     An input builder that is right for every size the sizing step asks for
///     must not be asked for larger ones only because a series was repeated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('starts the next series within the sizes the sizing step may reach', () => { ... });
/// ```
#[test]
fn the_next_series_starts_within_the_sizes_of_the_sizing_step() {
    let largest_first_size: usize = FIRST_SIZE << MOST_DOUBLINGS;
    let growth: Growth = Growth {
        smaller_size: largest_first_size,
        larger_size: largest_first_size * LARGER_PER_SMALLER,
        smaller_quickest: SMALLER_RUN_TIME,
        smaller_slowest: SMALLER_RUN_TIME,
        larger_quickest: SMALLER_RUN_TIME,
        larger_slowest: SMALLER_RUN_TIME,
        ratio: f64::from(FIRST_OVER_BOUND_RATIO),
    };
    assert_eq!(
        first_size_of_the_next_series(FIRST_SIZE, &growth),
        largest_first_size
    );
}

/// What:
///     The first size of the rules a quick computer is tried with.
/// Why:
///     Most tests that call this helper start with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USUAL_FIRST_SIZE = 10_000;
/// ```
const USUAL_FIRST_SIZE: usize = 10_000;

/// What:
///     How many characters the scripted quick computer reads in a billionth of a second.
/// Why:
///     A GitHub machine read a path at more than two and a half (2026-12-31,
///     run 52912265267),
///     and the next one may be quicker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHARACTERS_PER_NANOSECOND = 10;
/// ```
const CHARACTERS_PER_NANOSECOND: usize = 10;

/// What:
///     One pass over the input passes on a computer that reads ten characters in a billionth of a second.
/// Why:
///     A test must not fail because the computer is quick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('measures one pass on a very quick computer', () => { ... });
/// ```
#[test]
fn one_pass_on_a_very_quick_computer_is_long_enough_to_time() {
    let now: RefCell<Duration> = RefCell::new(Duration::ZERO);
    assert_time_grows_linearly_with_clock(
        "one quick pass",
        USUAL_FIRST_SIZE,
        |size: usize| return size,
        |size: &mut usize| {
            let nanoseconds: u32 = u32::try_from(*size / CHARACTERS_PER_NANOSECOND)
                .expect("the sizes of this test are far below the largest u32");
            *now.borrow_mut() += Duration::from_nanos(u64::from(nanoseconds));
        },
        Some(|| return *now.borrow()),
    );
}

/// What:
///     Every series over the bound fails,
///     and the message names each series' ratio.
/// Why:
///     The retry must not hide work that truly grows too fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('fails when every series is over the bound and names every ratio', () => { ... });
/// ```
#[test]
fn every_series_over_bound_fails_naming_every_ratio() {
    let (series, failure) = run_scripted(vec![FIRST_OVER_BOUND_RATIO, SECOND_OVER_BOUND_RATIO]);
    // What:     `.expect("...")` takes the text out of `Some` and stops the test with that message on `None`.
    // Why:      Passing whatever it measured would leave no failure text here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failure === undefined) throw new Error('every series over the bound must fail the test');
    // ```
    let message: String = failure.expect("every series over the bound must fail the test");
    assert_eq!(series.len(), MOST_SERIES);
    // What:     `format!("{:.2}", ...)` builds the two-decimal text the failure prints;
    //           `as f64` turns the whole-number ratio into a fraction number.
    // Why:      The check reads the same form the failure prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstText = FIRST_OVER_BOUND_RATIO.toFixed(2);
    // const secondText = SECOND_OVER_BOUND_RATIO.toFixed(2);
    // ```
    let first_text: String = format!("{:.2}", FIRST_OVER_BOUND_RATIO as f64);
    let second_text: String = format!("{:.2}", SECOND_OVER_BOUND_RATIO as f64);
    // What:     `&first_text` lends the text to `.contains`; `message.contains(...)` checks whether it holds it.
    // Why:      Every series' ratio has to appear in the failure message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!message.includes(firstText)) throw new Error(...);
    // if (!message.includes(secondText)) throw new Error(...);
    // ```
    assert!(
        message.contains(&first_text),
        "message omitted the first series ratio: {message}"
    );
    assert!(
        message.contains(&second_text),
        "message omitted the second series ratio: {message}"
    );
    assert!(
        message.contains("every series"),
        "message did not say every series failed: {message}"
    );
}

/// What:
///     The public measuring form refuses a first size of zero before reading any clock.
/// Why:
///     A size of zero would stay zero however often it is doubled,
///     and this checks the public wrapper this file includes as a module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a zero first size in measureGrowth', () => { ... });
/// ```
#[test]
#[should_panic(expected = "the first size must be at least one")]
fn measure_growth_refuses_a_zero_first_size() {
    time_growth::measure_growth(0, |_size: usize| {}, |_input: &mut ()| {});
}

/// What:
///     The public assertion refuses a first size of zero before reading any clock.
/// Why:
///     A size of zero cannot be measured,
///     and this checks the public wrapper this file includes as a module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a zero first size in assertTimeGrowsLinearly', () => { ... });
/// ```
#[test]
#[should_panic(expected = "the first size must be at least one")]
fn assert_time_grows_linearly_refuses_a_zero_first_size() {
    time_growth::assert_time_grows_linearly(
        "zero size",
        0,
        |_size: usize| {},
        |_input: &mut ()| {},
    );
}

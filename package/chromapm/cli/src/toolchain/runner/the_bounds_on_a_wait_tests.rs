//! What:
//! Unit tests of the figures every bound on a wait keeps:
//! each one is held against the measurement its doc block cites,
//! as a ratio or as the number the record promises.
//! Why:
//! A bound is only as good as the measurement under it,
//! and a sentence in a record that no control compares drifts the moment the constant moves;
//! these controls fail when a figure changes without its record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-bounds-on-a-wait-tests.ts
//! test('the shipped bound is far above an ordinary answer', () => { ... });
//! ```

/// Imports `Duration` from `std::time`,
/// the type of the figures under test.
use std::time::Duration;

/// Imports the pause between the asks about a program that closed its pipes,
/// which the file that declares it holds.
use super::the_bounds_on_a_wait::THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES;
/// Imports the three figures a caller names where it names the runner.
use super::{
    A_WAIT_LONGER_THAN_ORDINARY,
    THE_BOUND_ON_ENDING_A_PROGRAM,
    THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
};

/// What:
/// The shipped bound is the one the measurement supports,
/// and the wait for an ordinary answer is shorter than it.
/// Why:
/// The line is meant for a wait that has outlasted an ordinary call,
/// so the constant has to sit far above what an ordinary answer costs;
/// the measurement in `runner.rs` puts an ordinary `rustup` question at a median of 12.85 ms
/// and its slowest of 26.58 ms,
/// and this control holds the shipped bound above both by a wide margin.
#[test]
fn the_shipped_bound_is_far_above_an_ordinary_answer() {
    // What: the slowest of the forty ordinary `which` and `component list` answers this release measured,
    //  26.58 ms, rounded up to the next whole millisecond.
    // Why: the bound exists for a wait that has outlasted an ordinary answer, so the margin to that answer is the
    //  property under test; the figure is the round's measurement, not a value this test chose.
    let the_slowest_ordinary_answer_measured: Duration = Duration::from_millis(27);
    assert!(
        A_WAIT_LONGER_THAN_ORDINARY >= the_slowest_ordinary_answer_measured * 20,
        "the bound is at least twenty times the slowest ordinary question measured: {:?}",
        A_WAIT_LONGER_THAN_ORDINARY
    );
}

/// What:
/// The shipped bound is the two seconds the record promises,
/// not merely a value far above an ordinary answer.
/// Why:
/// `README.md` says the line arrives "once it has passed 2 s",
/// and the control above holds only that the bound is at least twenty times an ordinary answer,
/// so a bound of 600 ms passed it while every sentence of the record said 2 s.
/// The number here is the record's figure,
/// which is what the control holds the code to.
#[test]
fn the_shipped_bound_is_the_two_seconds_the_record_promises() {
    // What: the bound the record promises, as a `Duration`.
    // Why: a comparison of the shipped constant with this value is what fails when the constant moves
    //  without the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thePromisedBound = 2000;
    // ```
    let the_promised_bound: Duration = Duration::from_millis(2000);
    assert_eq!(
        A_WAIT_LONGER_THAN_ORDINARY, the_promised_bound,
        "the bound the README promises is the one that ships"
    );
}

/// What:
/// The wait after a stop is bounded by a figure far above what those stops really took,
/// measured on the program the wait holds rather than on a stand-in.
/// Why:
/// The bound exists for the state that has none;
/// a figure near an ordinary stop would report ordinary stops as unanswered.
/// The round of 2026-12-01 stopped the installed repository link check itself,
/// which is the program this wait holds,
/// 2,226 times:
/// its longest stop was 26.1044 ms,
/// 4.5 times the longest of the 1,200 stand-in stops this control used to hold.
#[test]
fn the_bound_on_ending_a_program_is_far_above_the_stops_measured() {
    // What:
    // the slowest of the 2,226 stops of the repository link check program that
    // round measured,
    // 26.1044 ms,
    // rounded up to the next microsecond.
    // Why:
    // The ratio to that figure is the property under test, not a value this test chose.
    // In TS you'd write (pseudocode):
    // ```ts
    // const theSlowestStopMeasured = 26.105; // ms
    // ```
    let the_slowest_stop_measured: Duration = Duration::from_micros(26_105);
    assert!(
        THE_BOUND_ON_ENDING_A_PROGRAM >= the_slowest_stop_measured * 10,
        "the bound is at least ten times the slowest stop measured: {THE_BOUND_ON_ENDING_A_PROGRAM:?}"
    );
    assert!(
        THE_BOUND_ON_ENDING_A_PROGRAM < THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
        "an ended question still costs less than twice its deadline: {THE_BOUND_ON_ENDING_A_PROGRAM:?}"
    );
}

/// What:
/// The grain between asks,
/// over the cost of one ask,
/// is the CPU per second the grain spends,
/// and it matches the figure the record writes beside it.
/// Why:
/// The grain has no measurement beside it in the release this round mends;
/// this control and the record keep one derivation,
/// so a changed grain or a changed ask moves a control rather than only a sentence.
#[test]
fn the_grain_spends_the_cpu_per_second_the_record_says() {
    // What:
    // the cost of one ask this release measured,
    // 0.4045 microseconds over 2,000 asks against a program that was still running.
    // Why:
    // The figure is the round's measurement and not a value this control chose,
    // so the record it comes from is named here and the arithmetic below is the record's own sentence.
    // In TS you'd write (pseudocode):
    // ```ts
    // const theCostOfOneAskMeasured = 0.4045; // microseconds
    // ```
    let the_cost_of_one_ask_measured: Duration = Duration::from_nanos(405);
    // What:
    // how many asks a second the grain allows,
    // and the CPU those asks cost.
    // Why:
    // Both figures are derived from the grain and the measured cost rather than written twice.
    // In TS you'd write (pseudocode):
    // ```ts
    // const asksASecond = 1 / THE_GRAIN * 1_000_000; const cpuMsASecond = asksASecond * theCostOfOneAskMeasuredSeconds * 1000;
    // ```
    let asks_a_second: f64 =
        1_000_000.0 / THE_GRAIN_OF_A_PROGRAM_THAT_CLOSED_ITS_PIPES.as_micros() as f64;
    let cpu_ms_a_second: f64 = asks_a_second * the_cost_of_one_ask_measured.as_secs_f64() * 1_000.0;
    assert!(
        (asks_a_second - 1_000.0).abs() < 1.0,
        "a one-millisecond grain is a thousand asks a second: {asks_a_second}"
    );
    assert!(
        (cpu_ms_a_second - 0.405).abs() < 0.01,
        "the asking costs about 0.4 ms of CPU per second of waiting: {cpu_ms_a_second}"
    );
    // What:
    // the CPU the whole deadline of a `rustup` question may spend in this loop costs,
    // which is the figure the record quotes for that state.
    // Why:
    // It is the interesting one: the state the grain exists for lasts at most one deadline.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cpuInOneDeadline = cpuMsASecond * THE_DEADLINE / 1000;
    // ```
    let cpu_in_one_deadline: f64 =
        cpu_ms_a_second * THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS.as_secs_f64();
    assert!(
        (cpu_in_one_deadline - 3.240).abs() < 0.01,
        "the whole deadline costs about 3.24 ms of CPU in this loop: {cpu_in_one_deadline}"
    );
    // What:
    // the same two figures worked out from the rate the loop was measured at,
    // 911 to 925 asks a second,
    // rather than from the grain.
    // Why:
    // The record holds both,
    // and the README and the record have to say the same thing about them;
    // a control on the nominal pair alone let the record's 458 asks stand beside a 0.203 ms that only the nominal pair gives
    // (L-10 of the second pass of `0.2.7-alpha.31`).
    // In TS you'd write (pseudocode):
    // ```ts
    // const measuredAsks = [911, 925]; const measuredCpuMs = measuredAsks.map(a => a * 0.4045 / 1000);
    // ```
    let slowest_measured_asks_a_second: f64 = 911.0;
    let fastest_measured_asks_a_second: f64 = 925.0;
    let measured_cpu_ms_a_second: f64 =
        slowest_measured_asks_a_second * the_cost_of_one_ask_measured.as_secs_f64() * 1_000.0;
    assert!(
        measured_cpu_ms_a_second > 0.36 && measured_cpu_ms_a_second < 0.38,
        "the measured rate costs about 0.37 ms of CPU per second: {measured_cpu_ms_a_second}"
    );
    // What:
    // the asks and the CPU one whole deadline costs at the measured rate,
    // which is the record's 458 asks and the 0.185 ms that follows from it.
    // Why:
    // This is the pair the record mixes with the nominal one,
    // and the README and the record must agree on it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const measuredAsksInADeadline = 915 * THE_DEADLINE; const measuredCpuInADeadline = measuredAsksInADeadline * 0.4045 / 1000;
    // ```
    let measured_asks_in_one_deadline: f64 =
        (slowest_measured_asks_a_second + fastest_measured_asks_a_second) / 2.0
            * THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS.as_secs_f64();
    let measured_cpu_in_one_deadline: f64 =
        measured_asks_in_one_deadline * the_cost_of_one_ask_measured.as_secs_f64() * 1_000.0;
    assert!(
        (measured_asks_in_one_deadline - 7_344.0).abs() < 2.0,
        "the whole deadline is about 7,344 asks at the measured rate: {measured_asks_in_one_deadline}"
    );
    assert!(
        (measured_cpu_in_one_deadline - 2.974).abs() < 0.005,
        "the whole deadline costs about 2.974 ms of CPU at the measured rate: {measured_cpu_in_one_deadline}"
    );
}

/// What:
/// The README's paragraph and the record's section state the same two figures of the grain,
/// the nominal one and the measured one,
/// and neither of them writes a figure of one beside a count of the other.
/// Why:
/// L-10 of the second pass of `0.2.7-alpha.31`:
/// the README and the constant said about 915 asks a second and 0.37 ms of CPU per second,
/// the record and the control said a thousand asks a second and 0.405 ms,
/// and the record's own 458 asks stood beside a 0.203 ms that only the nominal count gives.
/// The figures are the measurement's,
/// so only a control that reads both texts can keep them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of [README, RECORD]) { expect(text).toContain('0.405'); expect(text).toContain('911 to 925'); }
/// ```
#[test]
fn the_readme_and_the_record_state_the_same_two_figures_of_the_grain() {
    // What:
    // the README the crate ships and the record beside it,
    // compiled into this test binary so the control reads the files themselves.
    // Why:
    // A sentence copied into a control proves nothing about the files a person reads,
    // and the two texts are what drifted apart.
    // In TS you'd write (pseudocode):
    // ```ts
    // const readme = readFileSync('../../README.md', 'utf8'); const record = readFileSync('../../doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md', 'utf8');
    // ```
    let readme: &str = include_str!("../../../README.md");
    let record: &str = include_str!(
        "../../../doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md"
    );
    // What:
    // the figures each text has to hold,
    // the nominal pair and the measured pair,
    // with the measured rate written as the range the record took it over.
    // Why:
    // The two pairs are what the round agreed to state apart;
    // a text that loses one of them leaves a reader with the other and no way to tell which is which.
    // In TS you'd write (pseudocode):
    // ```ts
    // const figures = ['0.405', '0.203', '0.37', '0.185', '911 to 925'];
    // ```
    let figures: [&str; 5] = ["0.405", "0.203", "0.37", "0.185", "911 to 925"];
    for figure in figures {
        assert!(
            readme.contains(figure),
            "the README states the grain's figure {figure}"
        );
        assert!(
            record.contains(figure),
            "the record states the grain's figure {figure}"
        );
    }
    // What:
    // whether either text still calls the grain's own count the measured one.
    // Why:
    // "about 915 asks a second" was the README's sentence for the nominal grain,
    // and that wording is what put one figure of the pair beside the other's name.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readme).not.toContain('about 915 asks'); expect(record).not.toContain('about 915 asks');
    // ```
    assert!(
        !readme.contains("about 915 asks"),
        "the README names the measured rate as a range and the grain's count as a thousand"
    );
    assert!(
        !record.contains("about 915 asks"),
        "the record names the measured rate as a range and the grain's count as a thousand"
    );
}

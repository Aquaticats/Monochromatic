//! What:
//!  Times the Linux hand-over on a private bus of the test's own,
//!  and fails when its time grows much faster than the number of files it carries,
//!  or when the `Open` reply waits for the program's callback.
//! Why:
//!  A second start waits for the hand-over before it ends,
//!  and the person who opened files waits for that start.
//!  A callback that takes long must not hold the answer up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hand-over-speed.unit.test.ts
//! ```

/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     Each hand-over carries a list of owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the channel used as the callback's gate.
/// What:
///     `mpsc` is the standard library's queue with one receiving end.
/// Why:
///     The callback signals that it started and waits on purpose until the test drops its
///     sending end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a message queue.
/// ```
use std::sync::mpsc;
/// Imports the length of time and the clock that reads elapsed time.
/// What:
///     `Duration` is a length of time;
///     `Instant` is a point on a clock that only moves forward.
/// Why:
///     One turn answers how long one hand-over took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Imports the test's own private bus and the helpers that hold a name on it.
/// What:
///     `start_bus` starts a `dbus-daemon` on an abstract socket;
///     `holding_of` expects a start that holds the name and hands its holder back.
/// Why:
///     These tests must never touch the session bus of the person running them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdingOf, startBus } from './linux_tests';
/// ```
use super::tests::{
    MANY_SONGS,
    PATIENCE,
    holding_of,
    start_bus,
};
/// Imports the Linux hand-over and its result vocabulary.
/// What:
///     `hand_over_on` runs one hand-over against a bus address the test names;
///     `Started` says whether it handed over,
/// held the name or went on alone.
/// Why:
///     The tests use the same code path the player's second start uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOverOn, Started } from './linux';
/// ```
use super::{
    Started,
    hand_over_on,
};
/// Imports the bound of one bus step.
/// What:
///     `STEP_BOUND` is the longest one connect,
/// name claim or `Open` call may take.
/// Why:
///     Every hand-over in these tests is bounded as the player bounds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STEP_BOUND } from '../lib';
/// ```
use crate::STEP_BOUND;
/// Imports the round counts.
/// What:
///     `Rounds` says how many rounds warm up,
///     how many count before the first verdict and how many at most.
/// Why:
///     A comparison over its bound takes more rounds before it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rounds } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds;
/// Imports which arm takes a turn.
/// What:
///     `Side` is the subject or the control.
/// Why:
///     Each turn is asked for one of the two sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Side } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;
/// Imports what takes a turn.
/// What:
///     `TimeASide` is the interface of anything that runs one side once and answers its time.
/// Why:
///     Each test knows how to run its two sides on the private bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimeASide } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;
/// Imports the comparison of two programs by turns.
/// What:
///     `compare_two_programs` runs a subject and a control in the same run,
///     the control twice in each round,
///     and judges how many times the subject took the control.
/// Why:
///     A time alone says nothing on a computer that other work shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;
/// Imports the bounds and the figure compared.
/// What:
///     `Bounds` holds the figure,
///     how many times the control the subject may take and how far the control's two arms
///     may differ;
///     `Figure` says whether the fastest or the middle turn stands for an arm.
/// Why:
///     Each test's limits are its own and cite their measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Figure } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// What:
///     The application id of the holder in the number-of-files test.
/// Why:
///     It collides with nothing else on the test's private bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_HAND_OVER_GROWTH = "dev.monochromatic.opened-files-speed-growth";
/// ```
const APP_HAND_OVER_GROWTH: &str = "dev.monochromatic.opened-files-speed-growth";

/// What:
///     The application id whose holder has a callback that waits on purpose.
/// Why:
///     The reply test needs one holder that waits in its callback and one that does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_BLOCKED_CALLBACK = "dev.monochromatic.opened-files-speed-blocked";
/// ```
const APP_BLOCKED_CALLBACK: &str = "dev.monochromatic.opened-files-speed-blocked";

/// What:
///     The application id whose holder has a callback that returns at once.
/// Why:
///     It is the control of the reply test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_FAST_CALLBACK = "dev.monochromatic.opened-files-speed-fast";
/// ```
const APP_FAST_CALLBACK: &str = "dev.monochromatic.opened-files-speed-fast";

/// What:
///     How many files the smaller large hand-over carries:
///     a quarter of the number the crate's largest single-message test carries.
/// Why:
///     Four times this many files is the largest message the crate's tests carry,
///     so one linear pass should take about four times as long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUARTER_OF_MANY_SONGS = MANY_SONGS / 4;
/// ```
const QUARTER_OF_MANY_SONGS: usize = MANY_SONGS / 4;

/// What:
///     Most times the full-message hand-over may take the quarter-message one.
/// Why:
///     Four times the files is a linear ratio near four and a pairwise ratio near sixteen,
///     so eight is the same bound `package/time-growth-with-input-size/core-rust/README.md`
///     uses between them;
///     its measured one-pass ratios on unoptimised and optimised crates were 3.31 to 6.26.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_QUARTER_SIZE = 8;
/// ```
const MOST_TIMES_QUARTER_SIZE: f64 = 8.0;

/// What:
///     Most times the hand-over whose callback is blocked may take the one whose callback
///     returns at once.
/// Why:
///     To fill in after the ten green runs on the rented machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_BLOCKED_CALLBACK = 4;
/// ```
const MOST_TIMES_BLOCKED_CALLBACK: f64 = 4.0;

/// What:
///     How far the two control arms may differ before the run says nothing.
/// Why:
///     To fill in after the ten green runs on the rented machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 2;
/// ```
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// What:
///     Rounds of each comparison before the first verdict.
/// Why:
///     One hand-over is a few milliseconds,
///     so three rounds cost little and show a noisy
///     computer before a bound is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS_AT_LEAST = 3;
/// ```
const ROUNDS_AT_LEAST: usize = 3;

/// What:
///     Rounds of each comparison before a failing verdict.
/// Why:
///     A comparison over its bound takes more rounds,
///     so one busy moment costs time and not a
///     false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS_AT_MOST = 5;
/// ```
const ROUNDS_AT_MOST: usize = 5;

/// What:
///     Builds `count` song paths in the shape the large hand-over test uses.
/// Why:
///     Both large hand-overs carry distinct songs in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manySongs = (count: number): string[] =>
///   Array.from({ length: count }, (_, number) => `/music/${String(number).padStart(6, "0")}.flac`);
/// ```
fn many_songs(count: usize) -> Vec<PathBuf> {
    // `0..count` counts from zero up to but not including `count`.
    return (0..count)
        // `number` is the song's number; `{number:06}` pads it with zeros to six digits.
        .map(|number| return PathBuf::from(format!("/music/{number:06}.flac")))
        // `.collect()` gathers the mapped paths into one owned list.
        .collect();
}

/// What:
///     Two hand-overs of different numbers of files on one private bus,
///     taking turns as the comparison asks.
/// Why:
///     The subject carries the many-file list;
///     the control carries the one or quarter list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TwoHandOverSizes implements TimeASide {
///   constructor(readonly address: string, readonly subject: string[], readonly control: string[]) {}
///   time(side: Side): number { ... }
/// }
/// ```
struct TwoHandOverSizes {
    /// The bus address both hands-over use.
    address: String,
    /// The files the subject side carries.
    subject: Vec<PathBuf>,
    /// The files the control side carries.
    control: Vec<PathBuf>,
}

/// One hand-over turn on each side.
impl TimeASide for TwoHandOverSizes {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `match` picks the subject's or the control's list;
        //           `.as_slice()` lends a view of the owned vector.
        // Why:      `hand_over_on` reads a borrowed slice of paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = side === 'subject' ? this.subject : this.control;
        // ```
        let files: &[PathBuf] = match side {
            Side::Subject => self.subject.as_slice(),
            Side::Control => self.control.as_slice(),
        };
        // What:     `Instant::now()` reads the clock before the call;
        //           `.elapsed()` after it answers the length of the call.
        // Why:      The start waits for the reply, which is what a person waits for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startedAt = performance.now();
        // ```
        let started_at: Instant = Instant::now();
        let started = hand_over_on(
            self.address.as_str(),
            APP_HAND_OVER_GROWTH,
            files,
            STEP_BOUND,
        );
        let elapsed: Duration = started_at.elapsed();
        // What:     `matches!(started, Started::HandedOver)` tests that the holder took the files.
        // Why:      A refused or lost hand-over would look quick and prove nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (started !== 'handedOver') throw new Error('the hand-over did not finish');
        // ```
        assert!(
            matches!(started, Started::HandedOver),
            "the hand-over of {} files did not finish; it was {started:?}",
            files.len()
        );
        // `return` hands the measured length back to the comparison.
        return elapsed;
    }
}

/// What:
///     Times a hand-over of the largest call against one of a quarter as many files,
///     and against one file,
///     each by turns in the same run.
/// Why:
///     The time must grow with the number of files no faster than in proportion from one file
///     to as many as one message carries;
///     the quarter-size comparison is the tight check and the one-file comparison is the rule
///     across the whole range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("a hand-over of more files takes at most in proportion to their number", () => { ... });
/// ```
#[test]
fn hand_over_time_grows_at_most_in_proportion_to_the_number_of_files() {
    // What:     The private bus and a holder of the application name on it.
    // Why:      Every hand-over runs against this bus and this holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bus = startBus();
    // const holder = holdingOf(handOverOn(bus.address, APP, [], STEP_BOUND));
    // ```
    let bus = start_bus();
    let holder = holding_of(hand_over_on(
        bus.address.as_str(),
        APP_HAND_OVER_GROWTH,
        &[],
        STEP_BOUND,
    ));
    // What:     The lists of one, a quarter and the full number of songs.
    // Why:      Both comparisons time the same full list against a smaller one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filesOne = manySongs(1);
    // const filesQuarter = manySongs(QUARTER_OF_MANY_SONGS);
    // const filesMany = manySongs(MANY_SONGS);
    // ```
    let files_one: Vec<PathBuf> = many_songs(1);
    let files_quarter: Vec<PathBuf> = many_songs(QUARTER_OF_MANY_SONGS);
    let files_many: Vec<PathBuf> = many_songs(MANY_SONGS);
    // What:     `TwoHandOverSizes { ... }` builds the two sides' inputs out of the lists.
    //           `&mut` lends the comparison value so its measured turns may change it.
    // Why:      `compare_two_programs` asks the value for each turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quarterVersusFull = new TwoHandOverSizes(bus.address, filesMany, filesQuarter);
    // ```
    let mut quarter_versus_full: TwoHandOverSizes = TwoHandOverSizes {
        address: bus.address.clone(),
        subject: files_many.clone(),
        control: files_quarter,
    };
    // What:     `Bounds { figure: Figure::Fastest, ... }` holds the comparison to the measured
    //           limits; `.expect_within` prints every number and stops the test on a verdict over
    //           the bound or one that says nothing.
    // Why:      The verdict and its numbers are in every run's log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(quarterVersusFull, rounds, bounds).expectWithin("speed: full against quarter");
    // ```
    compare_two_programs(
        &mut quarter_versus_full,
        Rounds {
            warm_up: 0,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::Fastest,
            most_times: MOST_TIMES_QUARTER_SIZE,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: a full message of songs against a quarter of one");
    // What:     The same full list against one file;
    //           `MANY_SONGS as f64` is the proportional bound, one file's time per file carried.
    // Why:      This is the rule across the range from one file to the most one message carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneVersusFull = new TwoHandOverSizes(bus.address, filesMany, filesOne);
    // compareTwoPrograms(oneVersusFull, rounds, { ...bounds, mostTimes: MANY_SONGS }).expectWithin("...");
    // ```
    let mut one_versus_full: TwoHandOverSizes = TwoHandOverSizes {
        address: bus.address.clone(),
        subject: files_many,
        control: files_one,
    };
    compare_two_programs(
        &mut one_versus_full,
        Rounds {
            warm_up: 0,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::Fastest,
            most_times: MANY_SONGS as f64,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: a full message of songs against one song");
    // The holder is dropped last so the bus and its connection outlive every turn.
    drop(holder);
}

/// What:
///     Two one-file hand-overs on one private bus whose holders differ only in their callback:
///     the subject's callback waits on purpose,
///     the control's returns at once.
/// Why:
///     The `Open` reply must not wait for the program's callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TwoCallbacks implements TimeASide {
///   constructor(readonly address: string, readonly subjectApp: string, readonly controlApp: string, readonly song: string[]) {}
///   time(side: Side): number { ... }
/// }
/// ```
struct TwoCallbacks {
    /// The bus address both hands-over use.
    address: String,
    /// The application id of the holder whose callback waits.
    subject_app: &'static str,
    /// The application id of the holder whose callback returns at once.
    control_app: &'static str,
    /// The one song both sides hand over.
    song: Vec<PathBuf>,
}

/// One hand-over turn on each side.
impl TimeASide for TwoCallbacks {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // `match` picks the subject's or the control's application id.
        let app: &str = match side {
            Side::Subject => self.subject_app,
            Side::Control => self.control_app,
        };
        // What:     Reads the clock, runs one hand-over and reads the length of the call.
        // Why:      A reply that waited for the callback would be longer than one that did not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startedAt = performance.now();
        // const started = handOverOn(this.address, app, this.song, STEP_BOUND);
        // const elapsed = performance.now() - startedAt;
        // ```
        let started_at: Instant = Instant::now();
        let started = hand_over_on(self.address.as_str(), app, &self.song, STEP_BOUND);
        let elapsed: Duration = started_at.elapsed();
        // `matches!` checks that the holder took the file.
        assert!(
            matches!(started, Started::HandedOver),
            "the hand-over to {app} did not finish; it was {started:?}"
        );
        // `return` hands the measured length back to the comparison.
        return elapsed;
    }
}

/// What:
///     Times a hand-over whose holder's callback waits on purpose,
///     against one whose callback returns at once,
///     by turns in the same run.
/// Why:
///     A callback that takes long must not lengthen the call;
///     the callback waits until the test drops its sending end,
///     and every reply during that
///     wait is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("the Open reply does not wait for the receiver's callback", () => { ... });
/// ```
#[test]
fn the_answer_of_open_does_not_wait_for_a_slow_callback() {
    // What:     The private bus and the holder whose callback waits on purpose.
    // Why:      The callback's gate is open a long time, so a reply that waited for it would
    //           be over the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bus = startBus();
    // const subjectHolder = holdingOf(handOverOn(bus.address, APP_BLOCKED_CALLBACK, [], STEP_BOUND));
    // ```
    let bus = start_bus();
    let subject_holder = holding_of(hand_over_on(
        bus.address.as_str(),
        APP_BLOCKED_CALLBACK,
        &[],
        STEP_BOUND,
    ));
    // What:     `mpsc::channel::<()>()` makes the two gates:
    //           `entered_sender` tells the test the callback started,
    //           `release_receiver` blocks the callback until the test drops `release_sender`.
    //           `mpsc::channel` is the queue constructor; `mpsc::channel()` is the same call.
    // Why:      The wait is the long callback the reply must not wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [enteredSender, enteredReceiver] = channel<void>();
    // const [releaseSender, releaseReceiver] = channel<void>();
    // ```
    let (entered_sender, entered_receiver) = mpsc::channel::<()>();
    let (release_sender, release_receiver) = mpsc::channel::<()>();
    // What:     The callback sends on `entered_sender` and then waits on `release_receiver`;
    //           `move` moves both ends into the closure the holder keeps.
    // Why:      The holder calls this closure on its delivery thread for every open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // subjectHolder.deliverTo(() => { enteredSender.send(); releaseReceiver.recv(); });
    // ```
    subject_holder.deliver_to(move |_opened| {
        // What:     Sends the entered signal; the test reads it with a timeout.
        // Why:      The test waits here until the callback is running and then blocked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // enteredSender.send(undefined);
        // ```
        entered_sender
            .send(())
            .expect("the test reads that the callback started");
        // What:     `release_receiver.recv()` blocks until a value is sent or every sending end
        //           is dropped; dropping the test's end ends this wait.
        // Why:      This is the callback's purposeful wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // releaseReceiver.recv(); // returns when the sender is dropped
        // ```
        let _released = release_receiver.recv();
    });
    // What:     The control holder's callback returns at once.
    // Why:      It is the one-file hand-over without the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controlHolder = holdingOf(handOverOn(bus.address, APP_FAST_CALLBACK, [], STEP_BOUND));
    // controlHolder.deliverTo(() => {});
    // ```
    let control_holder = holding_of(hand_over_on(
        bus.address.as_str(),
        APP_FAST_CALLBACK,
        &[],
        STEP_BOUND,
    ));
    control_holder.deliver_to(|_opened| return ());
    // What:     One hand-over with one song to the blocked holder;
    //           `recv_timeout(PATIENCE)` waits for the callback's entered signal.
    // Why:      The callback must be running and waiting before the replies are timed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const song = ['/music/callback.flac'];
    // assert(handOverOn(bus.address, APP_BLOCKED_CALLBACK, song, STEP_BOUND) === 'handedOver');
    // enteredReceiver.recvTimeout(PATIENCE);
    // ```
    let song: Vec<PathBuf> = vec![PathBuf::from("/music/callback.flac")];
    let started = hand_over_on(
        bus.address.as_str(),
        APP_BLOCKED_CALLBACK,
        &song,
        STEP_BOUND,
    );
    assert!(
        matches!(started, Started::HandedOver),
        "the hand-over that starts the blocked callback did not finish; it was {started:?}"
    );
    entered_receiver
        .recv_timeout(PATIENCE)
        .expect("the callback started and waits on purpose");
    // What:     `TwoCallbacks { ... }` makes the two sides; `compare_two_programs` times them in
    //           turns while the subject's callback stays blocked.
    // Why:      A reply that waited for the callback would take about the callback's wait and fail
    //           the bound;
    //           `.expect_within` prints the numbers and stops the test when the bound is broken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = new TwoCallbacks(bus.address, APP_BLOCKED_CALLBACK, APP_FAST_CALLBACK, song);
    // compareTwoPrograms(programs, rounds, bounds).expectWithin("speed: a blocked callback against a quick one");
    // ```
    let mut programs: TwoCallbacks = TwoCallbacks {
        address: bus.address.clone(),
        subject_app: APP_BLOCKED_CALLBACK,
        control_app: APP_FAST_CALLBACK,
        song,
    };
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 0,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::Fastest,
            most_times: MOST_TIMES_BLOCKED_CALLBACK,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within(
        "speed: an Open whose callback is held open against one whose callback returns at once",
    );
    // What:     Dropping the sending end ends the callback's wait and every later one.
    // Why:      The delivery thread can drain what the turns queued and end with the holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // releaseSender.close();
    // ```
    drop(release_sender);
    // The holders are dropped so their connections end before the private bus is killed.
    drop(control_holder);
    drop(subject_holder);
}

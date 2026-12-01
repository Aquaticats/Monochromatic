//! The tests of the clock a pass weighs ages against.
//! Every control states the two readings a pass made and the record the pass before it left,
//! because no control may set this machine's clock:
//! a step of the wall clock is what the rule is for,
//! and the fixture that builds one is two numbers rather than a changed machine.

use std::fs;
use std::path::PathBuf;

use super::{
    ClockRecord,
    Judgement,
    judge,
    parse_record,
    read_record,
    save_record,
    uptime_seconds,
};
use crate::lean_policy::CLOCK_STEP_TOLERANCE_SECONDS;
use crate::test_scratch::scratch;

/// The clock's own second in this fixture,
/// so an expected sentence and an expected now are the same number.
const WALL: i64 = 1_800_000_000;

/// A day,
/// which is what the state's own sentence is written in.
const DAY: i64 = 86_400;

#[test]
fn a_pass_whose_two_clocks_moved_together_weighs_the_wall_clock_and_says_nothing() {
    // What: the ordinary pass: a minute of ordinary time moved the wall clock and the machine's boot clock by the same second.
    // Why: an ordinary pass must stay quiet, and the one thing that may not change is what an age means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL, uptime: 1000, skew: 0 }, WALL + 60, 1060); assert(answer.now === WALL + 60); assert(answer.lines.length === 0);
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 0,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 60,
        Some(1_060),
    );
    assert_eq!(answer.now, WALL + 60);
    assert_eq!(answer.skew, 0);
    assert_eq!(answer.lines, Vec::<String>::new());
}

#[test]
fn a_wall_clock_set_two_days_forward_weighs_the_clock_the_files_were_written_on() {
    // What: the state itself: between two passes of a minute the wall clock moved two days and the boot clock moved a minute.
    // Why: this is the state the README names, and without the rule every unit of the build folder is two days past its bar at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL, uptime: 1000, skew: 0 }, WALL + 2 * DAY + 60, 1060); assert(answer.now === WALL + 60); assert(answer.skew === 2 * DAY); assert(answer.lines[0].includes('moved forward 2.0 days'));
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 0,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 2 * DAY + 60,
        Some(1_060),
    );
    assert_eq!(
        answer.now,
        WALL + 60,
        "ages are weighed against the clock the files were written on, not the one the machine now reports"
    );
    assert_eq!(answer.skew, 2 * DAY);
    assert_eq!(answer.lines.len(), 1, "{:?}", answer.lines);
    assert!(
        answer.lines[0].contains("moved forward 2.0 days") && answer.lines[0].contains("lean-clock"),
        "the line says how far the clock moved and where the step is kept: {}",
        answer.lines[0]
    );
}

#[test]
fn a_step_found_once_stays_counted_while_the_clock_stays_where_it_was() {
    // What: the pass after the one that found the step: the two clocks agree again, and the step is still the wall clock's.
    // Why: the files the step made look old stay that old until somebody puts the clock back, so a pass that forgot the step would
    // remove them on the next pass instead of keeping them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL + 2 * DAY + 60, uptime: 1060, skew: 2 * DAY }, WALL + 2 * DAY + 120, 1120); assert(answer.now === WALL + 120); assert(answer.skew === 2 * DAY); assert(answer.lines[0].includes('still'));
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL + 2 * DAY + 60,
        uptime: 1_060,
        skew: 2 * DAY,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 2 * DAY + 120,
        Some(1_120),
    );
    assert_eq!(answer.now, WALL + 120);
    assert_eq!(answer.skew, 2 * DAY);
    assert!(
        answer.lines.iter().any(|line| {
            return line.contains("still") && line.contains("lean-clock");
        }),
        "the line says the step is still counted and what a person does about it: {:?}",
        answer.lines
    );
}

#[test]
fn a_wall_clock_put_back_forgets_the_step() {
    // What: a person sets the clock right, so the wall clock moved back against the boot clock by the step it was ahead.
    // Why: the ages the files carry are the clock's own again, and a step counted from before would make every one of them read
    // younger than it is and keep what nothing holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL + 2 * DAY + 60, uptime: 1060, skew: 2 * DAY }, WALL + 120, 1120); assert(answer.now === WALL + 120); assert(answer.skew === 0);
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL + 2 * DAY + 60,
        uptime: 1_060,
        skew: 2 * DAY,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 120,
        Some(1_120),
    );
    assert_eq!(answer.now, WALL + 120);
    assert_eq!(answer.skew, 0);
    assert!(
        answer.lines.iter().any(|line| {
            return line.contains("moved back");
        }),
        "the line says the clock was put back: {:?}",
        answer.lines
    );
}

#[test]
fn a_machine_that_booted_since_the_last_pass_compares_nothing_and_forgets_the_step() {
    // What: the boot clock starts again at a smaller number than the record's, because the machine has booted.
    // Why: two clocks cannot be compared across a boot, and a machine that booted into a wrong clock cannot be told from one that
    // booted into the right one, so the pass trusts the clock it booted with and says it forgot the step it was counting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL, uptime: 100000, skew: 2 * DAY }, WALL + 60, 60); assert(answer.now === WALL + 60); assert(answer.skew === 0); assert(answer.lines[0].includes('booted'));
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 100_000,
        skew: 2 * DAY,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 60,
        Some(60),
    );
    assert_eq!(answer.now, WALL + 60);
    assert_eq!(answer.skew, 0);
    assert!(
        answer.lines.iter().any(|line| {
            return line.contains("booted since the last pass");
        }),
        "the line says why the step was forgotten: {:?}",
        answer.lines
    );
}

#[test]
fn a_first_pass_trusts_the_clock_and_says_nothing() {
    // What: no record, which is a first pass or a record that could not be read.
    // Why: a pass with nothing to compare cannot tell a step, and a line on every fresh install would be noise about a state that
    // has not happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge(undefined, WALL, 1000); assert(answer.now === WALL); assert(answer.skew === 0); assert(answer.lines.length === 0);
    // ```
    let answer: Judgement = judge(
        None,
        WALL,
        Some(1_000),
    );
    assert_eq!(answer.now, WALL);
    assert_eq!(answer.skew, 0);
    assert_eq!(answer.lines, Vec::<String>::new());
}

#[test]
fn a_boot_clock_that_could_not_be_read_keeps_the_step_it_was_counting() {
    // What: `/proc/uptime` could not be read, and the record holds a step.
    // Why: forgetting a step because one file could not be read is the direction that removes, so the step is kept and the next
    // pass compares again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL, uptime: 1000, skew: 2 * DAY }, WALL + 60, undefined); assert(answer.now === WALL + 60 - 2 * DAY); assert(answer.skew === 2 * DAY); assert(answer.lines[0].includes('/proc/uptime'));
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 2 * DAY,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 60,
        None,
    );
    assert_eq!(answer.now, WALL + 60 - 2 * DAY);
    assert_eq!(answer.skew, 2 * DAY);
    assert!(
        answer.lines.iter().any(|line| {
            return line.contains("/proc/uptime");
        }),
        "the line names the file it could not read: {:?}",
        answer.lines
    );
}

#[test]
fn the_move_the_two_clocks_may_differ_by_is_no_step() {
    // What: the boundary the rule rests on, stated as the number it is: a drift of exactly the tolerance is no step.
    // Why: a machine's two clocks never move in exact step, and a rule that read their rounding as a step would keep everything on
    // every pass; a limit is only a limit where the case on its edge is stated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL, uptime: 1000, skew: 0 }, WALL + 60 + CLOCK_STEP_TOLERANCE_SECONDS, 1060); assert(answer.now === WALL + 60 + CLOCK_STEP_TOLERANCE_SECONDS); assert(answer.skew === 0);
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 0,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 60 + CLOCK_STEP_TOLERANCE_SECONDS,
        Some(1_060),
    );
    assert_eq!(answer.skew, 0, "the drift on the boundary is no step");
    let over: Judgement = judge(
        Some(&before),
        WALL + 60 + CLOCK_STEP_TOLERANCE_SECONDS + 1,
        Some(1_060),
    );
    assert_eq!(
        over.skew,
        CLOCK_STEP_TOLERANCE_SECONDS + 1,
        "one second past the drift is a step of the whole move"
    );
}

#[test]
fn a_pass_keeps_the_two_seconds_it_read_and_reads_them_again() {
    // What: the record the pass leaves and the record the next pass reads.
    // Why: the rule rests on the pass before this one, so a record that cannot be read back is a rule that never fires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // saveRecord(dir, { wall: WALL, uptime: 1000, skew: 60 }); assert(readRecord(dir) === { wall: WALL, uptime: 1000, skew: 60 });
    // ```
    let root = scratch();
    let record: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 60,
    };
    save_record(root.path(), &record).expect("the record");
    assert_eq!(read_record(root.path()), Some(record));
}

#[test]
fn a_record_of_another_kind_is_no_record_and_a_first_pass_is_taken() {
    // What: a file of another kind at the record's name.
    // Why: a record the pass could not read is a first pass, so a file a person left there cannot decide what a removal rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(dir, 'lean-clock'), 'something else\n'); assert(readRecord(dir) === undefined);
    // ```
    let root = scratch();
    let path: PathBuf = root.path().join(super::CLOCK_RECORD_FILE_NAME);
    fs::write(&path, "wall 1\nuptime 2\nskew 3\n").expect("a file without the header");
    assert_eq!(read_record(root.path()), None);
    assert_eq!(
        parse_record("wall 1\nuptime 2\nskew 3\n"),
        None,
        "the header is what makes the file this record"
    );
}

#[test]
fn a_wall_clock_put_back_by_less_than_the_step_still_hides_the_rest_of_it() {
    // What: a step of three days is counted, and then the wall clock is put back by an hour against the boot clock.
    // Why: a person setting the clock by hand reaches this,
    // and a rule that forgot the whole step on any move back would weigh every age against a clock that is still two days and
    // twenty-three hours ahead, which is past the shortest bar of the tool (High 3 of the second-pass read of `0.1.5-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL + 3 * DAY, uptime: 1000, skew: 3 * DAY }, WALL + 3 * DAY - 3600 + 60, 1060); assert(answer.skew === 3 * DAY - 3600); assert(answer.now === WALL + 60);
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL + 3 * DAY,
        uptime: 1_000,
        skew: 3 * DAY,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL + 3 * DAY - 3_600 + 60,
        Some(1_060),
    );
    assert_eq!(
        answer.skew,
        3 * DAY - 3_600,
        "the hour the clock was put back is subtracted from the step, and the rest of it is still counted"
    );
    assert_eq!(
        answer.now,
        WALL + 60,
        "every age is weighed against the clock the files were written on, which is the hour of ordinary time past the wall second"
    );
    assert!(
        answer.lines.iter().any(|line| line.contains("moved back")),
        "the line says the clock was put back: {:?}",
        answer.lines
    );
    assert!(
        answer.lines.iter().any(|line| line.contains("still counted")),
        "the line says what is left of the step is still counted: {:?}",
        answer.lines
    );
}

#[test]
fn a_wall_clock_put_back_past_the_whole_step_forgets_it() {
    // What: the same step, and the clock put back by more than the step: three days and a minute.
    // Why: past the whole step there is nothing left to count, and a negative step would weigh every age against a clock in the
    // future and keep what nothing will hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judge({ wall: WALL + 3 * DAY, uptime: 1000, skew: 3 * DAY }, WALL - 60, 1060); assert(answer.skew === 0); assert(answer.now === WALL - 60);
    // ```
    let before: ClockRecord = ClockRecord {
        wall: WALL + 3 * DAY,
        uptime: 1_000,
        skew: 3 * DAY,
    };
    let answer: Judgement = judge(
        Some(&before),
        WALL - 60,
        Some(1_060),
    );
    assert_eq!(answer.skew, 0, "no step is left to count");
    assert_eq!(answer.now, WALL - 60, "every age is weighed against the clock the machine reports");
}

#[test]
fn this_machines_own_boot_clock_is_a_number_of_seconds_that_grows() {
    // What: the reading `/proc/uptime` gives, which is one of the two numbers the rule rests on.
    // Why: the rule is only as good as that reading, and a machine where it cannot be read is a state the rule keeps a step for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = uptimeSeconds(); assert(first !== undefined && first > 0);
    // ```
    let first: Option<i64> = uptime_seconds();
    assert!(
        first.is_some_and(|seconds| {
            return seconds > 0;
        }),
        "this machine reports its own uptime: {first:?}"
    );
}

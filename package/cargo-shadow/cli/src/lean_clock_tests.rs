//! The tests of the clock a pass weighs ages against.
//! Every control states the two readings a pass made and the record the pass before it left,
//! because no control may set this machine's clock:
//! a step of the wall clock is what the rule is for,
//! and the fixture that builds one is two numbers rather than a changed machine.

use std::fs;
use std::path::PathBuf;

use super::{
    ClockReading,
    ClockRecord,
    Judgement,
    judge,
    judge_this_pass,
    parse_record,
    read_record,
    record_text,
    save_record,
    uptime_seconds,
};
use crate::lean_policy::CLOCK_STEP_TOLERANCE_SECONDS;
use rustix::process::Rlimit;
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
    // saveRecord(dir, { wall: WALL, uptime: 1000, skew: 60 }); assert(readRecord(dir) === { kind: 'record', record: { wall: WALL, uptime: 1000, skew: 60 } });
    // ```
    let root = scratch();
    let record: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 60,
    };
    save_record(root.path(), &record).expect("the record");
    assert_eq!(read_record(root.path()), ClockReading::Record(record));
}

/// High 4 of the second-pass read of `0.1.5-alpha.29`:
/// a record that cannot be read was taken for a first pass,
/// so the step a pass had counted was dropped and the pass removed on the wall clock.
/// The mount record's rule for a file it cannot read is the other one:
/// keep everything the file would have qualified.
/// The three arms are the name nothing is at,
/// which is the ordinary first pass,
/// a folder at the name,
/// which is a file that is there and cannot be read,
/// and a file of another kind,
/// which was read whole and is not this record.
#[test]
fn a_clock_record_that_is_there_and_cannot_be_read_keeps_everything_and_is_left_as_it_was() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write, and a pass judges the one it is handed.
    let root = scratch();
    // What: `absent` is the pass's answer with no record at the name.
    // Why: that is a first pass, which trusts the clock and says nothing, and it is the arm the other two may not join.
    let absent: Judgement = judge_this_pass(Some(root.path()), WALL, Some(1_000));
    assert_eq!(absent.now, WALL);
    assert!(!absent.keeps_everything, "a name nothing is at is an ordinary first pass");
    assert_eq!(absent.lines, Vec::<String>::new());
    // What: a folder at the record's name, so the name is there and the read of it fails, after the file the first pass wrote is
    // taken away.
    // Why: a step a pass counted may be inside it, and a pass that read its silence as a first pass would remove what the step made
    // look old.
    let path: PathBuf = root.path().join(super::CLOCK_RECORD_FILE_NAME);
    fs::remove_file(&path).expect("the record the first pass wrote");
    fs::create_dir(&path).expect("a folder at the record's name");
    assert!(
        matches!(read_record(root.path()), ClockReading::Unreadable(_)),
        "a name the read fails at is told apart from a name nothing is at: {:?}",
        read_record(root.path())
    );
    let unreadable: Judgement = judge_this_pass(Some(root.path()), WALL, Some(1_000));
    assert!(
        unreadable.keeps_everything,
        "a record that is there and cannot be read keeps everything the pass would have judged by age"
    );
    assert_eq!(unreadable.skew, 0, "no step is claimed on a reading that could not be made");
    assert_eq!(unreadable.lines.len(), 1, "one line says what could not be read: {:?}", unreadable.lines);
    assert!(
        unreadable.lines[0].contains("lean-clock") && unreadable.lines[0].contains("could not be read"),
        "the line names the file and the state: {}",
        unreadable.lines[0]
    );
    // What: the line's remedy is the one a person can carry out: a record cut short holds nothing to read, so reading it again
    // cannot repair it, and only removing it returns the tool to a state it trusts the clock in.
    // Why: the line this control replaced sent a person to read the file and run the pass again where it can be read, which no pass
    // does for a file that is not this record.
    assert!(
        unreadable.lines[0].contains("check the machine's date")
            && unreadable.lines[0].contains("then remove that file")
            && unreadable.lines[0].contains("trusts the clock the machine reports"),
        "the line says to check the date, remove the file, and what the next pass trusts: {}",
        unreadable.lines[0]
    );
    assert!(
        !unreadable.lines[0].contains("read that file") && !unreadable.lines[0].contains("where it can be read"),
        "the line does not send a person to a repair that cannot happen: {}",
        unreadable.lines[0]
    );
    assert!(path.is_dir(), "the folder the record's name is at is left as it was");
    // What: a file of another kind at the name, read whole and not this record: the row a record cut short by a power loss leaves.
    // Why: the step it may hold is unreadable either way, so the pass keeps everything and leaves the bytes for a person to see.
    fs::remove_dir(&path).expect("the folder goes");
    fs::write(&path, "cargo-shadow lean clock 1\nwall 1\n").expect("a record cut short");
    let cut: Judgement = judge_this_pass(Some(root.path()), WALL, Some(1_000));
    assert!(cut.keeps_everything, "a record that could not be parsed keeps everything too");
    assert_eq!(
        fs::read_to_string(&path).expect("the record"),
        "cargo-shadow lean clock 1\nwall 1\n",
        "the pass does not write over a record it could not read, so the file a person must remove is the one they were told about"
    );
}

#[test]
fn a_record_of_another_kind_is_not_a_record() {
    // What: a file of another kind at the record's name, whose first line is not this version's.
    // Why: a record the pass cannot read keeps everything rather than being read as a first pass, and the header is what makes a
    // file this record, so a file another tool or another version wrote cannot decide what a removal rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(dir, 'lean-clock'), 'wall 1\nuptime 2\nskew 3\n'); assert(readRecord(dir) === undefined);
    // ```
    let root = scratch();
    let path: PathBuf = root.path().join(super::CLOCK_RECORD_FILE_NAME);
    fs::write(&path, "wall 1\nuptime 2\nskew 3\n").expect("a file without the header");
    assert!(
        matches!(read_record(root.path()), ClockReading::Unreadable(_)),
        "a file this version does not read is told apart from a name nothing is at"
    );
    assert_eq!(
        parse_record("wall 1\nuptime 2\nskew 3\n"),
        None,
        "the header is what makes the file this record"
    );
}

/// A line whose tag this version does not know is skipped,
/// not read as a fault:
/// the README said such a record was unreadable,
/// and a pass that finds it reads the clock as the record says.
#[test]
fn a_line_this_version_does_not_know_leaves_the_record_readable() {
    // What: a record of this version's three lines and a fourth one named `watched`, which no version of this tool writes.
    // Why: a later version that adds a line must not make every earlier version withhold every pass, and the rule reads the three
    // lines it needs and skips the rest (`parse_record`'s `_ => continue`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(parseRecord('cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew 3\nwatched 5\n') === { wall: 1, uptime: 2, skew: 3 });
    // ```
    assert_eq!(
        parse_record("cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew 3\nwatched 5\n"),
        Some(ClockRecord {
            wall: 1,
            uptime: 2,
            skew: 3,
        }),
        "a line this version does not know is skipped and the three it reads decide the clock"
    );
    // What: a record whose first line is right and whose `skew` line is missing, which is the shape a write cut short leaves.
    // Why: that file is not this record, and the pass must tell it from the four-line record above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(parseRecord('cargo-shadow lean clock 1\nwall 1\nuptime 2\n') === undefined);
    // ```
    assert_eq!(
        parse_record("cargo-shadow lean clock 1\nwall 1\nuptime 2\n"),
        None,
        "a record with a line missing is not one this version wrote"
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
        answer.lines.iter().any(|line| {
            return line.contains("moved back");
        }),
        "the line says the clock was put back: {:?}",
        answer.lines
    );
    assert!(
        answer.lines.iter().any(|line| {
            return line.contains("still counted");
        }),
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
fn a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record() {
    // What: the record's own text, cut after the first digit of the step it ends on.
    // Why: the last line this writer writes is the step a pass added to the wall clock, and `259200` cut after its `2`
    // reads as a two-second step, which is a shape no reader can tell from a step a pass wrote on purpose: a power loss
    // during a write that a release before this one made leaves exactly this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = recordText({ wall: WALL, uptime: 1000, skew: 259200 }); const cut = whole.replace(/59200\n$/, ''); assert(parseRecord(whole) !== undefined); assert(parseRecord(cut) === undefined);
    // ```
    let whole: String = record_text(&ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 259_200,
    });
    // What: `cut` is that text without the last five digits of its step and without the line feed after them.
    // Why: a write that stopped after the first digit of the number leaves the digits it had written and no feed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = whole.slice(0, -('59200\n'.length))
    // ```
    let cut: &str = whole
        .strip_suffix("59200\n")
        .expect("the step this control writes ends on those digits");
    assert!(
        parse_record(&whole).is_some(),
        "the writer's own text is a record, so the fixture is one: {whole}"
    );
    assert!(
        parse_record(cut).is_none(),
        "a record cut short inside its last line is not one this tool reads as whole, because the step it names is not the step a pass wrote: {cut}"
    );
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

/// What:
/// `mod the_parser_of_the_last_two_releases` is the clock record's reader exactly as `0.1.5-alpha.29` and
/// `0.1.5-alpha.30` have it:
/// `parse_record`,
/// copied from `src/lean_clock.rs`,
/// at the tags `monochromatic-cargo-shadow-v0.1.5-alpha.29` and `monochromatic-cargo-shadow-v0.1.5-alpha.30`.
/// Why:
/// The text of that function is the same at both tags,
/// so one copy answers for both releases.
/// A diff of that file between the two tags changes the doc blocks around the function and adds `ClockReading`,
/// and not one line of the function itself:
///
/// ```text
/// git diff monochromatic-cargo-shadow-v0.1.5-alpha.29 monochromatic-cargo-shadow-v0.1.5-alpha.30 -- src/lean_clock.rs
/// ```
///
/// It is frozen rather than imported,
/// because a test that read the live parser would move with the shape it is here to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace theParserOfTheLastTwoReleases { export const parseRecord = (text: string): ClockRecord | undefined => { ... } }
/// ```
mod the_parser_of_the_last_two_releases {
    // What: `use super::ClockRecord;` imports the value the release's reader answered with.
    // Why: the three fields are the same at both tags, so the frozen copy answers the crate's own type and no line of
    // the reading is spelled twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type ClockRecord = { wall: number; uptime: number; skew: number }
    // ```
    use super::ClockRecord;

    /// What:
    /// `pub(super) fn parse_record(text: &str) -> Option<ClockRecord>` is the record a block of lines holds,
    /// as the two releases read it.
    /// Why:
    /// The control asks these readers about the text this crate's writer wrote,
    /// and about a line a later version might add.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parseRecord = (text: string): ClockRecord | undefined => { const lines = text.split('\n'); if (lines[0] !== 'cargo-shadow lean clock 1') return undefined; const fields = Object.fromEntries(lines.slice(1).map((l) => l.split(' '))); const wall = Number(fields.wall); const uptime = Number(fields.uptime); const skew = Number(fields.skew); return Number.isFinite(wall) && Number.isFinite(uptime) && Number.isFinite(skew) ? { wall, uptime, skew } : undefined; };
    /// ```
    pub(super) fn parse_record(text: &str) -> Option<ClockRecord> {
        let mut lines = text.lines();
        if lines.next() != Some("cargo-shadow lean clock 1") {
            return None;
        }
        let mut wall: Option<i64> = None;
        let mut uptime: Option<i64> = None;
        let mut skew: Option<i64> = None;
        for line in lines {
            let Some((tag, rest)): Option<(&str, &str)> = line.split_once(' ') else {
                continue;
            };
            match tag {
                "wall" => wall = rest.trim().parse::<i64>().ok(),
                "uptime" => uptime = rest.trim().parse::<i64>().ok(),
                "skew" => skew = rest.trim().parse::<i64>().ok(),
                _ => continue,
            }
        }
        return Some(ClockRecord {
            wall: wall?,
            uptime: uptime?,
            skew: skew?,
        });
    }
}

#[test]
fn the_releases_that_are_out_read_every_line_of_the_clock_record_this_writer_writes() {
    // What: the record this writer writes, its four lines, and what the two releases out make of them, then the same
    // text with a line a later version might add.
    // Why: one state directory is shared by the copy a person has installed and the copy a later release installs,
    // so the writer of today is held to the reader of the releases that are out, and a line this branch does not write
    // is a line those readers have to skip rather than read as a fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = recordText({ wall: WALL, uptime: 1000, skew: 259200 }); assert(text.split('\n').slice(0, 4) === ['cargo-shadow lean clock 1', `wall ${WALL}`, 'uptime 1000', 'skew 259200']); const read = theParserOfTheLastTwoReleases.parseRecord(text); assert(read.wall === WALL && read.skew === 259200); const later = theParserOfTheLastTwoReleases.parseRecord(`${text}note ${WALL}\n`); assert(later.wall === WALL);
    // ```
    let record: ClockRecord = ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 259_200,
    };
    let text: String = record_text(&record);
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    assert_eq!(
        lines,
        vec![
            String::from("cargo-shadow lean clock 1"),
            format!("wall {WALL}"),
            String::from("uptime 1000"),
            format!("skew {}", 259_200),
        ],
        "the record is a header and three lines, one for each number the rule reads"
    );
    let read: ClockRecord =
        the_parser_of_the_last_two_releases::parse_record(&text).expect("a record both releases read");
    assert_eq!(
        (read.wall, read.uptime, read.skew),
        (WALL, 1_000, 259_200),
        "the releases read every number this writer wrote"
    );
    let later: ClockRecord = the_parser_of_the_last_two_releases::parse_record(&format!(
        "{text}note {WALL}\n"
    ))
    .expect("a line those readers do not know is skipped, not read as a fault");
    assert_eq!(
        (later.wall, later.uptime, later.skew),
        (WALL, 1_000, 259_200),
        "a line added after this branch reads is no part of what those readers answer"
    );
}

/// What:
/// `fn paragraphs(text: &str) -> Vec<String>` is a document's paragraphs,
/// each with its line breaks and indentation folded into single spaces.
/// Why:
/// The README and the clock page break their lines at semantic boundaries,
/// so a sentence is held by its words and never by the line it happens to start on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paragraphs = (text: string): string[] => text.split(/\n\s*\n/).map((one) => one.split('\n').map((line) => line.trim()).join(' '))
/// ```
fn paragraphs(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                found.push(current.join(" "));
                current.clear();
            }
            continue;
        }
        current.push(line.trim());
    }
    if !current.is_empty() {
        found.push(current.join(" "));
    }
    return found;
}

/// The state a person is led into by the remedy this tool prints,
/// copied from the owner's own words for the first accepted clock state
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// section "One answer of 2026-12-01T09:11:48-05:00":
/// "the first pass on an account,
/// or after the file `lean-clock` was removed by hand").
///
/// Why a control holds the words:
/// the one line a pass prints for a record it cannot read tells a person to check the machine's date and then remove that file,
/// so the pass after following the remedy is this state and no other.
/// A document that states the accepted states without this one states the wrong states.
const THE_STATE_A_PERSON_IS_LED_INTO: &str = "the file `lean-clock` was removed by hand";

/// What the three accepted states can cost,
/// copied whole from the same section of the decision record,
/// where it is the `Gives up:` line of the option the owner chose,
/// so the sentence a document states is the one the yes covered.
const WHAT_THE_THREE_STATES_COST: &str = "a clock set forward by days before the tool's first pass, before a reboot, or on a machine with no state folder can make a pass delete things that look old only because of the step, and no line says so.";

/// What:
/// `fn the_documents_that_state_the_accepted_clock_states_name_the_one_the_remedy_leads_to()` is the control of
/// issue 6846's two gaps in how the clock states are stated.
/// Why:
/// The owner accepted three clock states as stated limits of the bar on 2026-12-01,
/// and the session's own record of that answer names its first state as the first pass on an account
/// or the pass after the file `lean-clock` was removed by hand.
/// The README named "a first pass" and the clock page "a first pass" too,
/// which is not the state the tool's own remedy leads a person into,
/// and the README gave no sentence for what the three can cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the documents that state the accepted clock states name the one the remedy leads to', () => {
///   for (const [name, text] of [['README.md', readme], ['doc/how-a-pass-tells-its-own-clock.md', page]]) {
///     const stating = paragraphs(text).filter((one) => one.includes('stated limits of the bar for turning the cleanup service on'))
///     assert(stating.some((one) => one.includes(THE_STATE_A_PERSON_IS_LED_INTO)))
///   }
///   assert(paragraphs(readme).some((one) => one.includes(WHAT_THE_THREE_STATES_COST)))
/// })
/// ```
#[test]
fn the_documents_that_state_the_accepted_clock_states_name_the_one_the_remedy_leads_to() {
    // What: the two documents that state the three accepted limits, read as they ship.
    let readme: &str = include_str!("../README.md");
    let clock_page: &str = include_str!("../doc/how-a-pass-tells-its-own-clock.md");
    // What: the words both documents use for the passage that states the three limits.
    // Why: the passage is found by what it says and not by where it sits, so a page that grows a section above it still holds.
    let stating_the_limits: &str = "stated limits of the bar for turning the cleanup service on";
    for (name, document) in [
        ("README.md", readme),
        ("doc/how-a-pass-tells-its-own-clock.md", clock_page),
    ] {
        let stating: Vec<String> = paragraphs(document)
            .into_iter()
            .filter(|one| {
                return one.contains(stating_the_limits);
            })
            .collect();
        assert!(
            !stating.is_empty(),
            "{name} states no accepted clock limit in the words this control looks for ({stating_the_limits})"
        );
        assert!(
            stating.iter().any(|one| {
                return one.contains(THE_STATE_A_PERSON_IS_LED_INTO);
            }),
            "{name} states the accepted clock limits without the one the tool's own remedy leads a person into ({THE_STATE_A_PERSON_IS_LED_INTO}): {stating:?}"
        );
    }
    assert!(
        paragraphs(readme).iter().any(|one| {
            return one.contains(WHAT_THE_THREE_STATES_COST);
        }),
        "the README states the three accepted clock limits and gives no sentence of its own for what they can cost, in the owner's words: {WHAT_THE_THREE_STATES_COST}"
    );
}

/// What:
/// `fn a_descriptor_limit_nothing_may_open_past() -> DescriptorLimit` lowers this process's limit on open files to zero,
/// and puts the limit back when the value is dropped.
/// Why:
/// A read that fails because the process is out of descriptors is a failure of the moment and not of the file:
/// the next pass opens the same record and reads it.
/// No other way of making `open` answer that failure exists in a control,
/// and a recorder of the limit that is a value rather than a stored number cannot forget to put it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withNoDescriptorLeft = <T>(work: () => T): T => { const saved = getrlimit(RLIMIT_NOFILE); setrlimit(RLIMIT_NOFILE, 0); try { return work() } finally { setrlimit(RLIMIT_NOFILE, saved) } }
/// ```
struct DescriptorLimit {
    /// The limit this process had before the control took it away.
    saved: Rlimit,
}

/// What:
/// `impl Drop for DescriptorLimit` puts this process's limit on open files back.
/// Why:
/// The test binary starts other work after this control,
/// and a limit of zero would fail every one of those opens.
impl Drop for DescriptorLimit {
    fn drop(&mut self) {
        // What: `rustix::process::setrlimit` asks the kernel for the saved limit and answers an error when it refuses.
        // Why: a limit that could not be put back would leave every later open of this test binary failing, so its failure must
        // not pass silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setrlimit(RLIMIT_NOFILE, this.saved)
        // ```
        rustix::process::setrlimit(rustix::process::Resource::Nofile, self.saved)
            .expect("put this process's limit on open files back");
    }
}

/// What:
/// `fn a_descriptor_limit_nothing_may_open_past() -> DescriptorLimit` is the guard above: it takes the limit away and answers
/// the value that puts it back.
/// Why:
/// A read of one file needs one descriptor, and a limit of zero refuses it whatever else the process holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aDescriptorLimitNothingMayOpenPast = (): DescriptorLimit => { const saved = getrlimit(RLIMIT_NOFILE); setrlimit(RLIMIT_NOFILE, 0); return { saved } }
/// ```
fn a_descriptor_limit_nothing_may_open_past() -> DescriptorLimit {
    // What: `saved` is the limit this process has now, which is what the value puts back.
    // Why: a control may not leave the test binary unable to open a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved = getrlimit(RLIMIT_NOFILE)
    // ```
    let saved: Rlimit = rustix::process::getrlimit(rustix::process::Resource::Nofile);
    // What: `setrlimit` sets both numbers of the limit at once, so the hard maximum is given back unchanged and the working
    // limit is set to zero.
    // Why: only the working limit is this control's to take away, and zero is a number no open can be had past.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setrlimit(RLIMIT_NOFILE, { current: 0, maximum: saved.maximum })
    // ```
    rustix::process::setrlimit(rustix::process::Resource::Nofile, Rlimit {
        current: Some(0),
        maximum: saved.maximum,
    })
    .expect("take this process's limit on open files away");
    // What: the guard is the tail expression, so it is the answer.
    // Why: the caller holds it for as long as the read that has to fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { saved }
    // ```
    return DescriptorLimit {
        saved,
    };
}

/// A record cut short, a record a mode refuses and a name a folder is at are states no later pass reads differently:
/// the file is the same at the next pass,
/// so the line may send a person to remove it.
/// The pass withholds everything in each of them,
/// because a step the file held would otherwise be dropped on the strength of one unreadable file.
#[test]
fn a_record_no_later_pass_reads_is_told_to_be_removed() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `path` is the record's own name inside that folder.
    // Why: each arm of this control puts a different state at the name and reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(root, CLOCK_RECORD_FILE_NAME)
    // ```
    let path: PathBuf = root.path().join(super::CLOCK_RECORD_FILE_NAME);
    // What: `cut` is a record whose write stopped inside its last line, so its text does not end with a line feed.
    // Why: that is the state the parse refuses, and nothing a later pass does changes the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = 'cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew '
    // ```
    let cut: &str = "cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew ";
    fs::write(&path, cut).expect("a record a write stopped inside its last line");
    // What: `unreadable` is the pass's answer for that state.
    // Why: the answer carries the line a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cutAnswer = judgeThisPass(root, WALL, 1000)
    // ```
    let cut_answer: Judgement = judge_this_pass(Some(root.path()), WALL, Some(1_000));
    assert!(
        cut_answer.keeps_everything,
        "a record cut short keeps everything the pass would have judged by age"
    );
    assert_eq!(cut_answer.lines.len(), 1, "{:?}", cut_answer.lines);
    assert!(
        cut_answer.lines[0].contains("then remove that file"),
        "a record no later pass reads is one a person is told to remove: {}",
        cut_answer.lines[0]
    );
    assert_eq!(
        fs::read_to_string(&path).expect("the record"),
        cut,
        "the pass leaves a record it could not read exactly as it was"
    );
    // What: a mode that refuses this user the read, which no later pass changes.
    // Why: the state is a file that is there and cannot be read at all, which the README counts among the three kinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, recordText({ wall: 1, uptime: 2, skew: 3 })); chmodSync(path, 0o000)
    // ```
    fs::write(
        &path,
        record_text(&ClockRecord {
            wall: 1,
            uptime: 2,
            skew: 3,
        }),
    )
    .expect("a whole record");
    // What: `permissions` is the mode of that file, and `set_mode` writes a new one.
    // Why: a file this user may not read is the state a refusal by mode is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o000)
    // ```
    let mut permissions = fs::metadata(&path).expect("the record").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o000);
    fs::set_permissions(&path, permissions).expect("a mode that refuses the read");
    // What: `refused` is the pass's answer for that state.
    // Why: the refusal is a property of the file and not of the moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = judgeThisPass(root, WALL, 1000)
    // ```
    let refused: Judgement = judge_this_pass(Some(root.path()), WALL, Some(1_000));
    assert!(
        refused.keeps_everything,
        "a record a mode refuses keeps everything the pass would have judged by age"
    );
    assert_eq!(refused.lines.len(), 1, "{:?}", refused.lines);
    assert!(
        refused.lines[0].contains("then remove that file"),
        "a record a mode refuses is one a person is told to remove: {}",
        refused.lines[0]
    );
    // What: `restored` is the mode of the file put back, so the folder can be removed when this control ends.
    // Why: a temporary directory whose file may not be read is one a later removal of the folder has to walk into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o600)
    // ```
    let mut restored = fs::metadata(&path).expect("the record").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut restored, 0o600);
    fs::set_permissions(&path, restored).expect("the mode put back");
}

/// A read that failed because the process was out of descriptors is a failure of the moment.
/// The record is the one the next pass would have read,
/// and a line that told a person to remove it would forget a counted step for a fault that repairs itself.
/// The pass still withholds everything,
/// because this pass has no reading to weigh ages by.
#[test]
fn a_read_that_failed_for_a_reason_that_passes_says_a_later_pass_reads_it_again() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `record` is a whole record of this version's shape, which the next pass reads as it stands.
    // Why: the state under test is a good record read during a moment without a descriptor, so the file has to be one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = recordText({ wall: WALL, uptime: 1000, skew: 0 })
    // ```
    let record: String = record_text(&ClockRecord {
        wall: WALL,
        uptime: 1_000,
        skew: 0,
    });
    // What: `path` is the record's own name inside that folder.
    // Why: the control writes the record there and reads it back through the pass's own reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(root, CLOCK_RECORD_FILE_NAME)
    // ```
    let path: PathBuf = root.path().join(super::CLOCK_RECORD_FILE_NAME);
    fs::write(&path, &record).expect("a whole record");
    // What: `under` is the guard that has taken this process's descriptors away, and both answers below are read while it
    // lasts.
    // Why: the reader answers a moment's failure only while the open fails, and the pass's own read is the same open again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const under = aDescriptorLimitNothingMayOpenPast()
    // ```
    let under: DescriptorLimit = a_descriptor_limit_nothing_may_open_past();
    // What: `reading` is what the reader answers while this process may open no file at all.
    // Why: the shape of the answer is the fact the line rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reading = readRecord(root)
    // ```
    let reading: ClockReading = read_record(root.path());
    // What: `answer` is the pass's own answer for that reading, which is where the line a person reads is built.
    // Why: the withhold and the sentence are decided by the pass, and this is the pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = judgeThisPass(root, WALL, 1000)
    // ```
    let answer: Judgement = judge_this_pass(Some(root.path()), WALL, Some(1_000));
    // What: `drop(under)` puts the limit on open files back before any assertion can panic.
    // Why: a panic unwinds through this value's own drop in any case, and dropping it here makes the order plain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(under)
    // ```
    drop(under);
    // What: `why` is the reason the reader gave, which has to be the kernel's own answer about descriptors.
    // Why: the arm this control is for is reached only when the open failed, and the words name it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = reading.kind === 'unreadable' ? reading.why : ''
    // ```
    let why: String = match &reading {
        ClockReading::Unreadable(found) => found.clone(),
        other => panic!("a read with no descriptor left is not a first pass: {other:?}"),
    };
    assert!(
        why.to_lowercase().contains("too many open files"),
        "the reason the reader gave is the kernel's answer about descriptors: {why}"
    );
    assert!(
        answer.keeps_everything,
        "a record this pass could not read keeps everything the pass would have judged by age, for both kinds of failure"
    );
    assert_eq!(answer.lines.len(), 1, "{:?}", answer.lines);
    assert!(
        !answer.lines[0].contains("remove that file"),
        "a record a later pass reads is never one a person is told to remove: {}",
        answer.lines[0]
    );
    assert!(
        answer.lines[0].contains("the next pass reads that file again"),
        "the line says what happened and that the next pass reads the record again: {}",
        answer.lines[0]
    );
    assert!(
        answer.lines[0].contains("weighs no age and removes nothing"),
        "the line says this pass removes nothing: {}",
        answer.lines[0]
    );
    assert_eq!(
        fs::read_to_string(&path).expect("the record"),
        record,
        "the pass leaves the record exactly as it was, so the next pass reads the same bytes"
    );
}

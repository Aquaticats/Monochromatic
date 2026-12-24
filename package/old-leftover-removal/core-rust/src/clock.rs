//! The clock a pass judges ages by,
//! and the one state in which the wall clock is not the clock its files
//! were written on:
//! a wall clock set forward,
//! told from ordinary time by the machine's own boot clock.
//! What a program adds is its record's names (`ClockNames`) and how it writes a file (`SaveRecord`).

/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The record lives in the state directory a program hands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::Path;

/// What:
/// `use crate::clock_record::{ClockReading, read_record, the_line_a_pass_prints};` imports what the record name answers and the line for a record that cannot be read.
/// Why:
/// A pass reads the record before it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClockReading, readRecord, theLineAPassPrints } from './clock-record.ts';
/// ```
use crate::clock_record::{
    ClockReading,
    read_record,
    the_line_a_pass_prints,
};

/// The seconds the wall clock and this machine's own boot clock may move apart without the wall clock having been set.
/// A pass weighs ages against the wall clock less the step the two clocks show,
/// so this is the drift below which there is no step to subtract.
/// Measured on this machine on 2026-12-01,
/// eleven readings a minute apart between 14:38:46-05:00 and 14:48:46-05:00,
/// `date +%s.%N` beside the first field of `/proc/uptime`:
/// over the 600 s the wall clock moved 600.044 s while the boot clock moved 600.05 s,
/// so the two drifted less than the hundredth of a second `/proc/uptime` reports with,
/// which is under 0.01 s in 600 s
/// (`doc/the-drift-of-the-two-clocks-2026-12-01.tsv` holds every reading).
/// The tolerance is 60 s,
/// which is what the two clocks must move apart by before the move is counted as a step.
/// The measurement above spans 600 s,
/// so the tolerance is more than six thousand times the drift that span saw;
/// the span the tolerance is used for is the time between two passes,
/// which is usually hours and may be days,
/// and the drift over a span that long was not measured.
/// At the rate the reading above saw,
/// which is at most 0.01 s in 600 s,
/// the drift would reach the tolerance in about six weeks.
/// The tolerance is also 2880 times smaller than the two days the bar of the state it catches is written in.
pub const CLOCK_STEP_TOLERANCE_SECONDS: i64 = 60;

/// What:
///     `ClockNames` is what differs between the programs that keep the clock rule:
///     the record's file name,
///     its first line,
///     and the things a step keeps from being removed.
///     `&'static str` is text fixed when the program is built (its sibling `String` would be text made while it runs).
/// Why:
///     Each program keeps a record of its own and says what it keeps in its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClockNames = { recordFileName: string; header: string; keptThings: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClockNames {
    /// The record's name under the program's state directory.
    pub record_file_name: &'static str,
    /// The line a record of this program starts with.
    pub header: &'static str,
    /// What the line about a step says is kept,
    /// as "an image or a volume".
    pub kept_things: &'static str,
}

/// What:
///     `SaveRecord` names the type of a function that writes a text under a name in a folder.
///     `fn(..) -> ..` is a function passed as a value.
/// Why:
///     Each program writes its record its own way:
///     `cargo-shadow` through the staging names it also clears up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SaveRecord = (directory: string, fileName: string, text: string) => void;
/// ```
pub type SaveRecord = fn(&Path, &str, &str) -> Result<(), String>;

/// The tag of the line that keeps the wall clock's second.
const WALL_TAG: &str = "wall";

/// The tag of the line that keeps the boot clock's second.
const UPTIME_TAG: &str = "uptime";

/// The tag of the line that keeps the step this tool is counting.
const SKEW_TAG: &str = "skew";

/// What:
/// `pub struct ClockRecord` is what the pass before this one watched:
/// the wall clock's second,
/// the boot clock's second,
/// and the step this tool is already counting.
/// Why:
/// The two clocks tell a step from ordinary time only by their moves,
/// and the step has to outlive the pass that found it,
/// because the files it made look old stay old until the clock is put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClockRecord = { wall: number; uptime: number; skew: number }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClockRecord {
    /// The wall clock's second when the pass read it.
    pub wall: i64,
    /// The machine's own boot clock's second when the pass read it.
    pub uptime: i64,
    /// The seconds the wall clock is ahead of the ages its files were written on.
    pub skew: i64,
}

/// What:
/// `pub struct Judgement` is the clock this pass judges ages by,
/// the step it counts,
/// whether it may weigh an age at all,
/// and the line a person reads about it.
/// Why:
/// Every mechanism of one pass must weigh the same clock,
/// and a pass that kept the step without saying so would read as a pass that found nothing worth removing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Judgement = { now: number; skew: number; keepsEverything: boolean; lines: string[] }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Judgement {
    /// The wall second every age of this pass is weighed against.
    pub now: i64,
    /// The seconds the wall clock is ahead of that second.
    pub skew: i64,
    /// Whether this pass must keep everything it would have judged by age,
    /// because the record of the two clocks is there and could not be read,
    /// so a step it holds cannot be told from ordinary time.
    pub keeps_everything: bool,
    /// What a person is told,
    /// and nothing on a pass the two clocks agree about.
    pub lines: Vec<String>,
}

/// What:
/// `pub fn days(seconds: i64) -> String` writes a span of time in days to one decimal place.
/// Why:
/// A step of the wall clock is read in days,
/// and that is how the README states the bar it defeats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const days = (seconds: number): string => `${(seconds / 86400).toFixed(1)} days`;
/// ```
fn days(seconds: i64) -> String {
    let length: f64 = seconds as f64 / 86400.0;
    return format!("{length:.1} days");
}

/// What:
/// `pub fn judge(previous: Option<&ClockRecord>, wall_now: i64, uptime_now: Option<i64>) -> Judgement` is the clock this pass
/// judges ages by,
/// and the line that says so.
/// Why:
/// This is the whole rule and it is a pure function of what two passes read,
/// so a control states the two readings and needs no clock to be stepped:
/// a test cannot step this machine's clock,
/// and a shipped limit that nobody measured is what this file exists to avoid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judge = (previous, wallNow, uptimeNow) => { if (uptimeNow === undefined) return { now: wallNow - (previous?.skew ?? 0), skew: previous?.skew ?? 0, keepsEverything: false, lines: [cannotRead] }; if (previous === undefined) return { now: wallNow, skew: 0, keepsEverything: false, lines: [] }; if (uptimeNow < previous.uptime) return { now: wallNow, skew: 0, keepsEverything: false, lines: previous.skew === 0 ? [] : [bootedSince] }; const moved = (wallNow - previous.wall) - (uptimeNow - previous.uptime); if (moved > TOLERANCE) return { now: wallNow - previous.skew - moved, skew: previous.skew + moved, keepsEverything: false, lines: [movedForward] }; if (moved < -TOLERANCE) return { now: wallNow - Math.max(0, previous.skew + moved), skew: Math.max(0, previous.skew + moved), keepsEverything: false, lines: [putBack] }; return { now: wallNow - previous.skew, skew: previous.skew, keepsEverything: false, lines: previous.skew === 0 ? [] : [stillAhead] }; };
/// ```
pub fn judge(
    previous: Option<&ClockRecord>,
    wall_now: i64,
    uptime_now: Option<i64>,
    names: &ClockNames,
) -> Judgement {
    let carried: i64 = match previous {
        Some(found) => found.skew,
        None => 0,
    };
    // What: `uptime_now` is nothing when this machine's own boot clock could not be read, and the step the pass already counts is
    // then kept without being judged again.
    // Why: forgetting a step because one file could not be read is the direction that removes, and the record is rewritten only by a
    // pass that could compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (uptimeNow === undefined) return { now: wallNow - carried, skew: carried, lines: [couldNotReadTheBootClock] };
    // ```
    let Some(boot_now): Option<i64> = uptime_now else {
        return Judgement {
            now: wall_now - carried,
            skew: carried,
            keeps_everything: false,
            lines: vec![String::from(
                "the clock: this machine's own boot clock could not be read (/proc/uptime), so whether the wall clock was set forward since the last pass cannot be told, and every age is weighed against the step the last pass found, if any",
            )],
        };
    };
    // What: `previous` is nothing on a first pass, or when no record is at the name.
    // Why: a first pass has nothing to compare with, so it trusts the clock, keeps no step, and says nothing.
    // A record that is there and could not be read is not this arm:
    // that state is answered by `judge_this_pass`, which keeps everything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (previous === undefined) return { now: wallNow, skew: 0, keepsEverything: false, lines: [] };
    // ```
    let Some(before): Option<&ClockRecord> = previous else {
        return Judgement {
            now: wall_now,
            skew: 0,
            keeps_everything: false,
            lines: Vec::new(),
        };
    };
    // What: `boot_now < before.uptime` is a machine that has booted since the last pass: the boot clock starts again at zero.
    // Why: two clocks cannot be compared across a boot, so the pass trusts the clock the machine booted with and stops counting any
    // step, and it says so when it was counting one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bootNow < before.uptime) return { now: wallNow, skew: 0, lines: before.skew === 0 ? [] : [theMachineBootedSince] };
    // ```
    if boot_now < before.uptime {
        let lines: Vec<String> = if before.skew == 0 {
            Vec::new()
        } else {
            vec![format!(
                "the clock: the machine has booted since the last pass, so the {} this tool was counting as the wall clock's step are forgotten and every age is weighed against the clock the machine booted with; if that clock is not right, no pass can tell and every age it reads is that much too old",
                days(before.skew)
            )]
        };
        return Judgement {
            now: wall_now,
            skew: 0,
            keeps_everything: false,
            lines,
        };
    }
    // What: `moved` is how much more the wall clock moved than the machine's own boot clock did, which is the wall clock's own step.
    // Why: the boot clock counts the wall clock's seconds and no step, so ordinary time and a suspended machine both move the two
    // together, and only a clock that was set moves one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moved = (wallNow - before.wall) - (bootNow - before.uptime);
    // ```
    let moved: i64 = (wall_now - before.wall) - (boot_now - before.uptime);
    if moved > CLOCK_STEP_TOLERANCE_SECONDS {
        // What: the wall clock was set forward, so ages are weighed against the clock its files were written on, and the step is
        // kept for the passes after this one.
        // Why: the files the step made look old stay that old until the clock is put back, so a pass that forgot the step would
        // remove them on the next pass instead of this one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { now: wallNow - before.skew - moved, skew: before.skew + moved, lines: [`the wall clock moved forward ${days(moved)} while the boot clock moved less ...`] };
        // ```
        let skew: i64 = before.skew + moved;
        return Judgement {
            now: wall_now - skew,
            skew,
            keeps_everything: false,
            lines: vec![format!(
                "the clock: the wall clock moved forward {} more than this machine's own boot clock did since the last pass, so this pass weighs every age against the clock its files were written on rather than the one the machine now reports: {} that only the step made old is kept, the step stays counted until the clock is put back, and `{}` is the file that says so",
                days(moved),
                names.kept_things,
                names.record_file_name
            )],
        };
    }
    if moved < -CLOCK_STEP_TOLERANCE_SECONDS {
        // What: `left` is what the step still holds after the move back: the step the last pass counted less the move, and never
        // below nothing.
        // Why: a clock put back by less than the step leaves the rest of it real,
        // so ages are still weighed against the earlier clock;
        // a clock put back by the whole step or more leaves no step to count.
        // High 3 of the second-pass read of `0.1.5-alpha.29`: this arm forgot the whole step on any move back, so a clock put back
        // by an hour weighed every age against a clock still three days ahead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = Math.max(0, before.skew + moved);
        // ```
        let left: i64 = std::cmp::max(0, before.skew + moved);
        // What: the step is whole when the move back took all of it, so the pass has the clock its files were written on again.
        // Why: that is the state the rule already answered, and its line says every age is weighed against the clock again.
        if left == 0 {
            return Judgement {
                now: wall_now,
                skew: 0,
                keeps_everything: false,
                lines: vec![format!(
                    "the clock: the wall clock moved back {} against this machine's own boot clock since the last pass, so the clock was put back and every age is weighed against it again",
                    days(-moved)
                )],
            };
        }
        return Judgement {
            now: wall_now - left,
            skew: left,
            keeps_everything: false,
            lines: vec![format!(
                "the clock: the wall clock moved back {} against this machine's own boot clock since the last pass, which is less than the {} this tool was counting as its step, so the clock was put back part of the way and {} of the step is still counted: every age is still weighed against the earlier clock, and `{}` is the file that says so",
                days(-moved),
                days(before.skew),
                days(left),
                names.record_file_name
            )],
        };
    }
    // What: `before.skew` is the step the last pass found, still counted, and the two clocks agree about this pass.
    // Why: the clock is still where the step left it, so its ages are still that much too old.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { now: wallNow - before.skew, skew: before.skew, lines: before.skew === 0 ? [] : [stillAhead] };
    // ```
    let lines: Vec<String> = if before.skew == 0 {
        Vec::new()
    } else {
        vec![format!(
            "the clock: the wall clock is still {} ahead of the clock its files were written on, as the last pass found it, so every age is weighed against the earlier one; a person who has set the clock right removes `{}` from the state directory and the next pass reads the clock again",
            days(before.skew),
            names.record_file_name
        )]
    };
    return Judgement {
        now: wall_now - before.skew,
        skew: before.skew,
        keeps_everything: false,
        lines,
    };
}

/// What:
/// `pub fn uptime_seconds() -> Option<i64>` is this machine's own boot clock in whole seconds,
/// or nothing when it cannot be read.
/// Why:
/// `/proc/uptime` is "the uptime of the system (including time spent in suspend)" (`man 5 proc_uptime`),
/// which is what the wall clock also measures,
/// and it is a file every process may read without privilege.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uptimeSeconds = (): number | undefined => { try { return Math.floor(Number(readFileSync('/proc/uptime', 'utf8').split(' ')[0])); } catch { return undefined; } };
/// ```
pub fn uptime_seconds() -> Option<i64> {
    let text: String = std::fs::read_to_string("/proc/uptime").ok()?;
    let field: &str = text.split_whitespace().next()?;
    let seconds: f64 = field.parse::<f64>().ok()?;
    return Some(seconds as i64);
}

/// What:
/// `pub fn parse_record(text: &str, header: &str) -> Option<ClockRecord>` is the record a block of lines holds,
/// or nothing when the block is not one this version wrote.
/// Why:
/// A file that answers nothing is not a first pass:
/// its caller tells the two apart and keeps everything for this one,
/// because a step the file held would otherwise be dropped.
/// The file is not this record when its first line is another tool's or another version's,
/// or when one of the three lines the rule reads is missing or is not a number,
/// or when its text does not end with a line feed,
/// which is what a write a power loss stopped inside the last line leaves:
/// there the step a pass wrote is cut to the digits the disk had,
/// and those digits are a step no pass ever counted;
/// a line whose tag this version does not know is skipped rather than read as a fault,
/// so a record a later version adds a line to is still this version's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseRecord = (text: string): ClockRecord | undefined => { if (!text.endsWith('\n')) return undefined; const lines = text.split('\n'); if (lines[0] !== HEADER) return undefined; const fields = Object.fromEntries(lines.slice(1).map((l) => l.split(' '))); const wall = Number(fields.wall); const uptime = Number(fields.uptime); const skew = Number(fields.skew); return Number.isFinite(wall) && Number.isFinite(uptime) && Number.isFinite(skew) ? { wall, uptime, skew } : undefined; };
/// ```
pub fn parse_record(
    text: &str,
    header: &str,
) -> Option<ClockRecord> {
    let mut lines = text.lines();
    if !text.ends_with('\n') || lines.next() != Some(header) {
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
            WALL_TAG => wall = rest.trim().parse::<i64>().ok(),
            UPTIME_TAG => uptime = rest.trim().parse::<i64>().ok(),
            SKEW_TAG => skew = rest.trim().parse::<i64>().ok(),
            _ => continue,
        }
    }
    return Some(ClockRecord {
        wall: wall?,
        uptime: uptime?,
        skew: skew?,
    });
}

/// What:
/// `pub fn record_text(record: &ClockRecord, header: &str) -> String` is the record as its lines.
/// Why:
/// The file is three numbers a person can read,
/// as the two records beside it are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (r: ClockRecord): string => [HEADER, `wall ${r.wall}`, `uptime ${r.uptime}`, `skew ${r.skew}`].join('\n') + '\n';
/// ```
pub fn record_text(
    record: &ClockRecord,
    header: &str,
) -> String {
    return format!(
        "{header}\n{WALL_TAG} {}\n{UPTIME_TAG} {}\n{SKEW_TAG} {}\n",
        record.wall, record.uptime, record.skew
    );
}

/// What:
/// `pub fn save_record(directory: &Path, record: &ClockRecord) -> Result<(), String>` writes the record through the staging name
/// every record of this tool is written through.
/// Why:
/// A pass killed while writing leaves either the old record or the new one,
/// so the two clocks can never be compared against half a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saveRecord = (directory: string, record: ClockRecord): void => saveStaged(directory, CLOCK_RECORD_FILE_NAME, recordText(record));
/// ```
pub fn save_record(
    directory: &Path,
    record: &ClockRecord,
    names: &ClockNames,
    save: SaveRecord,
) -> Result<(), String> {
    return save(
        directory,
        names.record_file_name,
        &record_text(record, names.header),
    );
}

/// What:
/// `pub fn judge_this_pass(state: Option<&Path>, wall: i64, boot: Option<i64>) -> Judgement` is `judge` over this tool's own record,
/// and it keeps the moment this pass read the two clocks.
/// Why:
/// The step has to outlive the pass that found it and has to be forgotten when the clock is put back,
/// so the record is the same file the judgement reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgeThisPass = (state, wall, boot) => { const reading = state === undefined ? { kind: 'not-there' } : readRecord(state); if (reading.kind === 'unreadable') return judgeAnUnreadableRecord(state, wall, reading.why); const answer = judge(reading.kind === 'record' ? reading.record : undefined, wall, boot); if (state !== undefined && boot !== undefined) saveRecord(state, { wall, uptime: boot, skew: answer.skew }); return answer; };
/// ```
pub fn judge_this_pass(
    state: Option<&Path>,
    wall: i64,
    boot: Option<i64>,
    names: &ClockNames,
    save: SaveRecord,
) -> Judgement {
    // What: `reading` is what the record's name answered in this pass's own state directory, and "nothing there" when the account has
    // no state directory at all.
    // Why: the record's absence, a record, and a name that cannot be read as the record are three answers, and only the first two are
    // the rule `judge` states.
    let reading: ClockReading = match state {
        Some(directory) => read_record(directory, names),
        None => ClockReading::NotThere,
    };
    // What: `ClockReading::Unreadable` is a file at the record's name that this pass could not read, and it may hold a step this tool
    // was counting.
    // Why: taking it for a first pass drops that step on the strength of one unreadable file and removes on the wall clock, where the
    // mount record's rule for a file it cannot read is to keep everything that file would have qualified (High 4 of the second-pass
    // read of `0.1.5-alpha.29`). Nothing is removed on any age, and the record is left as it was, with the bytes that stopped this
    // pass, so the line's person sees the state itself rather than a record a later pass wrote over it.
    if let ClockReading::Unreadable {
        why,
        whether,
    } = &reading
    {
        // What: `note` is the one line this pass prints, built from the kind of failure the reader answered.
        // Why: the two kinds differ in what a person can do about the file, and only a record no later pass reads is theirs to
        // remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const note = theLineAPassPrints(state, why, whether)
        // ```
        let note: String = the_line_a_pass_prints(state, why, *whether, names);
        return Judgement {
            now: wall,
            skew: 0,
            keeps_everything: true,
            lines: vec![note],
        };
    }
    // What: `previous` is the record's own record when the name holds one, and nothing for a name nothing is at.
    // Why: `judge` is the rule over two passes' readings, and its first-pass arm is the ordinary pass of an account that has none.
    let previous: Option<ClockRecord> = match reading {
        ClockReading::Record(found) => Some(found),
        ClockReading::NotThere
        | ClockReading::Unreadable {
            ..
        } => None,
    };
    let mut answer: Judgement = judge(previous.as_ref(), wall, boot, names);
    let Some(directory): Option<&Path> = state else {
        answer.lines.push(String::from(
            "the clock: neither XDG_STATE_HOME nor HOME names a state directory, so the moment this pass read the wall clock is not kept and a clock set forward from now on cannot be told from ordinary time",
        ));
        return answer;
    };
    // What: `boot` is nothing when the boot clock could not be read, and the record is then left as it was.
    // Why: a record written with no boot second would read as a machine that has booted, and the step it counts would be dropped for
    // a file that could not be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (boot === undefined) return answer;
    // ```
    let Some(boot_now): Option<i64> = boot else {
        return answer;
    };
    let record: ClockRecord = ClockRecord {
        wall,
        uptime: boot_now,
        skew: answer.skew,
    };
    if let Err(error) = save_record(directory, &record, names, save) {
        answer.lines.push(format!(
            "the clock: the moment this pass read the clock could not be kept in {}: {error}, so the next pass compares against an older one",
            directory.join(names.record_file_name).display()
        ));
    }
    return answer;
}

/// What:
/// `pub fn keep_everything_note() -> String` is the clause a mechanism of this pass reports in place of its counts.
/// Why:
/// A mechanism that judged nothing must say so where a reader looks for its line,
/// and the sentence is written once so five mechanisms cannot say it five ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepEverythingNote = (): string => 'nothing is judged and nothing is removed: the record of the two clocks could not be read, so this pass cannot tell whether the wall clock is ahead of the clock these ages were written on';
/// ```
pub fn keep_everything_note() -> String {
    return String::from(
        "nothing is judged and nothing is removed: the record of the two clocks could not be read, so this pass cannot tell whether the wall clock is ahead of the clock these ages were written on",
    );
}

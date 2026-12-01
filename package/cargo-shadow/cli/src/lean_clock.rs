//! What:
//! The clock a pass judges ages by,
//! and the one state in which the wall clock is not the clock its files were written on.
//! Why:
//! Every bar of this tool weighs a file's own time against the wall clock's now,
//! and the shortest bar is two days (`UNIT_AGE_BAR_SECONDS`),
//! so a wall clock stepped two days or more forward puts every unit past its bar at once,
//! and the idle-trees pass's seven days go with it:
//! the pass then removes what a person still builds from
//! (the sentence the README writes about its own shortest bar,
//! Low 7 of the second-pass read of `0.1.5-alpha.26`).
//! The one other clock a process may read without privilege is the machine's own boot clock,
//! which counts the wall clock's seconds and no step of it,
//! so a pass can tell the two apart:
//! it keeps the wall second and the boot second of its last pass,
//! and the difference of the two moves is the wall clock's own step.
//! It judges every age against the wall clock less that step,
//! so nothing is removed on an age the step alone created,
//! and it says in one line what it did.
//! A pass that finds the wall clock put back forgets the step at once,
//! and a pass that cannot compare,
//! because the machine has booted since,
//! forgets it too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ClockRecord = { wall: number; uptime: number; skew: number }
//! export type Judgement = { now: number; skew: number; lines: string[] }
//! export function judge(previous: ClockRecord | undefined, wallNow: number, uptimeNow: number | undefined): Judgement
//! export function passNow(): number
//! export function lines(): string[]
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types the record's directory and name are.
/// Why:
/// The record lives in the directory this tool keeps its own records in,
/// beside the mount record and the access-time record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;
/// What:
/// `use std::sync::OnceLock;` imports the cell one pass's answer to the clock is kept in.
/// Why:
/// Every mechanism of one pass asks the same question,
/// and a pass is one process,
/// so the record is read once and written once rather than once per mechanism.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let answer: Judgement | undefined
/// ```
use std::sync::OnceLock;

/// What:
/// `use crate::lean_policy::CLOCK_STEP_TOLERANCE_SECONDS;` imports the move the two clocks may differ by without a step.
/// Why:
/// A machine's two clocks never move in exact step,
/// and a pass that read their rounding as a step would keep everything on every pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLOCK_STEP_TOLERANCE_SECONDS } from './lean_policy.ts'
/// ```
use crate::lean_policy::CLOCK_STEP_TOLERANCE_SECONDS;

/// The name of the record under this tool's state directory.
pub const CLOCK_RECORD_FILE_NAME: &str = "lean-clock";

/// The line a record of this version starts with.
pub const CLOCK_RECORD_HEADER: &str = "cargo-shadow lean clock 1";

/// The tag of the line that keeps the wall clock's second.
const WALL_TAG: &str = "wall";

/// The tag of the line that keeps the boot clock's second.
const UPTIME_TAG: &str = "uptime";

/// The tag of the line that keeps the step this tool is counting.
const SKEW_TAG: &str = "skew";

/// How many bytes of the record are read:
/// three tags and three numbers fit far inside this,
/// and a file of another kind at the name is not read past it.
const CLOCK_RECORD_BYTES: usize = 4 * 1024;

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
/// and the line a person reads about it.
/// Why:
/// Every mechanism of one pass must weigh the same clock,
/// and a pass that kept the step without saying so would read as a pass that found nothing worth removing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Judgement = { now: number; skew: number; lines: string[] }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Judgement {
    /// The wall second every age of this pass is weighed against.
    pub now: i64,
    /// The seconds the wall clock is ahead of that second.
    pub skew: i64,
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
/// const judge = (previous, wallNow, uptimeNow) => { if (uptimeNow === undefined) return { now: wallNow - (previous?.skew ?? 0), skew: previous?.skew ?? 0, lines: [cannotRead] }; if (previous === undefined) return { now: wallNow, skew: 0, lines: [] }; if (uptimeNow < previous.uptime) return { now: wallNow, skew: 0, lines: previous.skew === 0 ? [] : [bootedSince] }; const moved = (wallNow - previous.wall) - (uptimeNow - previous.uptime); if (moved > TOLERANCE) return { now: wallNow - previous.skew - moved, skew: previous.skew + moved, lines: [movedForward] }; if (moved < -TOLERANCE) return { now: wallNow, skew: 0, lines: [putBack] }; return { now: wallNow - previous.skew, skew: previous.skew, lines: previous.skew === 0 ? [] : [stillAhead] }; };
/// ```
pub fn judge(
    previous: Option<&ClockRecord>,
    wall_now: i64,
    uptime_now: Option<i64>,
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
            lines: vec![String::from(
                "the clock: this machine's own boot clock could not be read (/proc/uptime), so whether the wall clock was set forward since the last pass cannot be told, and every age is weighed against the step the last pass found, if any",
            )],
        };
    };
    // What: `previous` is nothing on a first pass, or when the record is not there or could not be read.
    // Why: a first pass has nothing to compare with, so it trusts the clock, keeps no step, and says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (previous === undefined) return { now: wallNow, skew: 0, lines: [] };
    // ```
    let Some(before): Option<&ClockRecord> = previous else {
        return Judgement {
            now: wall_now,
            skew: 0,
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
            lines: vec![format!(
                "the clock: the wall clock moved forward {} more than this machine's own boot clock did since the last pass, so this pass weighs every age against the clock its files were written on rather than the one the machine now reports: a build unit, a tree or a record that only the step made old is kept, the step stays counted until the clock is put back, and `{}` is the file that says so",
                days(moved),
                CLOCK_RECORD_FILE_NAME
            )],
        };
    }
    if moved < -CLOCK_STEP_TOLERANCE_SECONDS {
        // What: the wall clock was put back, so the step it was ahead by is forgotten.
        // Why: the ages its files carry are the clock's own again, and a step counted from before it would make every one of them
        // read younger than it is and keep what nothing will hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { now: wallNow, skew: 0, lines: [`the wall clock moved back ${days(-moved)} ...`] };
        // ```
        return Judgement {
            now: wall_now,
            skew: 0,
            lines: vec![format!(
                "the clock: the wall clock moved back {} against this machine's own boot clock since the last pass, so the clock was put back and every age is weighed against it again",
                days(-moved)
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
            days(before.skew), CLOCK_RECORD_FILE_NAME
        )]
    };
    return Judgement {
        now: wall_now - before.skew,
        skew: before.skew,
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
/// `pub fn parse_record(text: &str) -> Option<ClockRecord>` is the record a block of lines holds,
/// or nothing when the block is not one this version wrote.
/// Why:
/// A record that cannot be read is treated as a first pass,
/// so a file of another kind at the name cannot decide what a removal rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseRecord = (text: string): ClockRecord | undefined => { const lines = text.split('\n'); if (lines[0] !== HEADER) return undefined; const fields = Object.fromEntries(lines.slice(1).map((l) => l.split(' '))); const wall = Number(fields.wall); const uptime = Number(fields.uptime); const skew = Number(fields.skew); return Number.isFinite(wall) && Number.isFinite(uptime) && Number.isFinite(skew) ? { wall, uptime, skew } : undefined; };
/// ```
pub fn parse_record(text: &str) -> Option<ClockRecord> {
    let mut lines = text.lines();
    if lines.next() != Some(CLOCK_RECORD_HEADER) {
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
/// `fn record_text(record: &ClockRecord) -> String` is the record as its lines.
/// Why:
/// The file is three numbers a person can read,
/// as the two records beside it are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (r: ClockRecord): string => [HEADER, `wall ${r.wall}`, `uptime ${r.uptime}`, `skew ${r.skew}`].join('\n') + '\n';
/// ```
fn record_text(record: &ClockRecord) -> String {
    return format!(
        "{CLOCK_RECORD_HEADER}\n{WALL_TAG} {}\n{UPTIME_TAG} {}\n{SKEW_TAG} {}\n",
        record.wall, record.uptime, record.skew
    );
}

/// What:
/// `pub fn read_record(directory: &Path) -> Option<ClockRecord>` is the record the last pass left in this tool's state directory.
/// Why:
/// The two moves can only be compared with a moment something kept,
/// and a record missing or unreadable is a first pass rather than a machine whose clock is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRecord = (directory: string): ClockRecord | undefined => { try { return parseRecord(readFileSync(join(directory, NAME), 'utf8')); } catch { return undefined; } };
/// ```
pub fn read_record(directory: &Path) -> Option<ClockRecord> {
    let text: String = crate::lean_text::read_unlinked_small_text(
        &directory.join(CLOCK_RECORD_FILE_NAME),
        CLOCK_RECORD_BYTES,
    )
    .ok()?;
    return parse_record(&text);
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
) -> Result<(), String> {
    return crate::lean_progress::save_staged(
        directory,
        CLOCK_RECORD_FILE_NAME,
        &record_text(record),
    );
}

/// What:
/// `static JUDGEMENT: OnceLock<Judgement>` is the one answer this process has to the clock.
/// Why:
/// Every mechanism weighs the same clock,
/// and the record is written once rather than once per mechanism.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let judgement: Judgement | undefined
/// ```
static JUDGEMENT: OnceLock<Judgement> = OnceLock::new();

/// What:
/// `fn judged() -> &'static Judgement` is the answer this thread judges ages by:
/// the one a control on this thread stated,
/// or else the one this process read from the two clocks.
/// Why:
/// The judgement is needed at the first mechanism and the line is printed before it,
/// so one place makes it and every reader of a process gets the same answer;
/// a control cannot step this machine's clock,
/// so it states the answer instead,
/// and the statement is the thread's so that one test's clock never reaches another test's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judged = (): Judgement => stated ?? (judgement ??= judgeThisPass(stateDirectory(), nowSeconds(), uptimeSeconds()));
/// ```
fn judged() -> &'static Judgement {
    // What: `INSTALLED` is the answer a control on this thread stated, and nothing when this thread stated none.
    // Why: a control's answer has to win over the one the process read, and the process's answer must not be the one a control
    //      meant to replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = installed; if (stated !== undefined) return stated;
    // ```
    #[cfg(test)]
    {
        let stated: Option<&'static Judgement> = INSTALLED.with(|slot| {
            return *slot.borrow();
        });
        if let Some(answer) = stated {
            return answer;
        }
    }
    return JUDGEMENT.get_or_init(|| {
        return judge_this_pass(
            crate::lean_progress::state_directory().as_deref(),
            crate::lean_identity::now_seconds(),
            uptime_seconds(),
        );
    });
}

/// What:
/// `fn judge_this_pass(state: Option<&Path>, wall: i64, boot: Option<i64>) -> Judgement` is `judge` over this tool's own record,
/// and it keeps the moment this pass read the two clocks.
/// Why:
/// The step has to outlive the pass that found it and has to be forgotten when the clock is put back,
/// so the record is the same file the judgement reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgeThisPass = (state, wall, boot) => { const previous = state === undefined ? undefined : readRecord(state); const answer = judge(previous, wall, boot); if (state !== undefined && boot !== undefined) saveRecord(state, { wall, uptime: boot, skew: answer.skew }); return answer; };
/// ```
fn judge_this_pass(
    state: Option<&Path>,
    wall: i64,
    boot: Option<i64>,
) -> Judgement {
    let previous: Option<ClockRecord> = match state {
        Some(directory) => read_record(directory),
        None => None,
    };
    let mut answer: Judgement = judge(previous.as_ref(), wall, boot);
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
    if let Err(error) = save_record(directory, &record) {
        answer.lines.push(format!(
            "the clock: the moment this pass read the clock could not be kept in {}: {error}, so the next pass compares against an older one",
            directory.join(CLOCK_RECORD_FILE_NAME).display()
        ));
    }
    return answer;
}

/// What:
/// `pub fn pass_now() -> i64` is the wall-clock second this pass weighs every age against.
/// Why:
/// Every mechanism that removes by age reads the clock here,
/// so one step of the wall clock cannot reach one mechanism and miss another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passNow = (): number => judged().now;
/// ```
pub fn pass_now() -> i64 {
    return judged().now;
}

/// What:
/// `pub fn lines() -> Vec<String>` is what a person is told about the clock,
/// and nothing on a pass the two clocks agree about.
/// Why:
/// A pass that keeps what it would otherwise remove has to say which state it is in and what a person does,
/// and an ordinary pass stays quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = (): string[] => judged().lines;
/// ```
pub fn lines() -> Vec<String> {
    return judged().lines.clone();
}

// What: `INSTALLED` is the answer a control on this thread stated, and nothing when it stated none.
// Why: the two clocks are read from this machine and no test may set them, so a control states what the two readings were and
// reads the same rule every pass reads; the statement is the thread's, so two controls of one process cannot hand each other a
// clock.
//
// In TS you'd write (pseudocode):
// ```ts
// // node has no per-thread storage; a test process holds one answer.
// ```
#[cfg(test)]
thread_local! {
    static INSTALLED: std::cell::RefCell<Option<&'static Judgement>> = const { std::cell::RefCell::new(None) };
}

/// What:
/// `pub fn install(answer: Option<Judgement>)` makes this thread judge ages by `answer`,
/// and `None` gives the thread back the answer the process read from the two clocks.
/// Why:
/// The two clocks are read from this machine,
/// and no test may set them,
/// so a control states what the two readings were and reads the same rule every pass reads;
/// a control that shows both arms of its subject states the clock the machine reports and then the same clock with a step in it.
/// What it does not do:
/// it states the answer for the calling thread alone,
/// so a pass this test runs on another thread (`lean_test_support::within`) reads the process's answer instead;
/// and it leaves the process's answer as it was,
/// so a control that wants a fresh real judgement after `None` cannot have one in a process that has already read the clocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const install = (answer?: Judgement): void => { stated = answer === undefined ? undefined : { ...answer }; }; // this thread only, and the process's own answer stays
/// ```
#[cfg(test)]
pub fn install(answer: Option<Judgement>) {
    // What: `Box::leak` gives the answer the lifetime `judged()` promises its callers, and `Box` is its one owner.
    // Why: `judged()` answers a shared reference that outlives this call, so the answer cannot live on this stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stated = answer === undefined ? undefined : answer; // kept for the rest of the process
    // ```
    let kept: Option<&'static Judgement> = answer.map(|found| {
        return &*Box::leak(Box::new(found));
    });
    INSTALLED.with(|slot| {
        *slot.borrow_mut() = kept;
    });
}

/// The tests of the rule.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_clock_tests.rs"]
mod lean_clock_tests;

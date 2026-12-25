//! What:
//! The clock a pass judges ages by,
//! and the one state in which the wall clock is not the clock its files were written on.
//! Why:
//! Every bar of this tool weighs a file's own time against the wall clock's now,
//! and the shortest bar is one day (`FOLDER_AGE_BAR_SECONDS`) while the unit bar is two days
//! (`UNIT_AGE_BAR_SECONDS`),
//! so a wall clock stepped a day or more forward puts every folder past its bar at once,
//! and the unit bar goes with it:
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
//! A pass that finds the wall clock put back subtracts the move from the step it is counting,
//! so a clock set right forgets the step and a clock set part of the way back keeps what is left of it.
//! A pass that cannot compare,
//! because the machine has booted since,
//! forgets the step too.
//! And a record that is there and cannot be read or parsed,
//! which the mount record answers by keeping every absence open,
//! makes this pass keep everything it would have judged by age,
//! because a step the record holds would otherwise be dropped and the removal would run on the wall clock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ClockRecord = { wall: number; uptime: number; skew: number }
//! export type Judgement = { now: number; skew: number; keepsEverything: boolean; lines: string[] }
//! export type ClockReading = { kind: 'record'; record: ClockRecord } | { kind: 'not-there' } | { kind: 'unreadable'; why: string }
//! export function judge(previous: ClockRecord | undefined, wallNow: number, uptimeNow: number | undefined): Judgement
//! export function passNow(): number
//! export function keepsEverything(): boolean
//! export function keepEverythingNote(): string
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
/// `pub use monochromatic_old_leftover_removal::clock::{ClockRecord, Judgement, keep_everything_note, uptime_seconds};` names the record,
/// the judgement,
/// the note of a pass that keeps everything and the reader of the boot clock.
/// Why:
/// The rule itself lives in the package both cleaning programs use;
/// this file says what `cargo-shadow` calls its record and keeps one answer for its process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ClockRecord, Judgement, keepEverythingNote, uptimeSeconds } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::clock::{
    ClockRecord,
    Judgement,
    keep_everything_note,
    uptime_seconds,
};

/// What:
/// `use monochromatic_old_leftover_removal::clock::{self, ClockNames};` imports the shared clock rule under its module name and the type that names a program's record.
/// Why:
/// The functions here hand it the names of this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clock from 'old-leftover-removal/clock';
/// ```
use monochromatic_old_leftover_removal::clock::{
    self,
    ClockNames,
};

/// The name of the record under this tool's state directory.
pub const CLOCK_RECORD_FILE_NAME: &str = "lean-clock";

/// The line a record of this version starts with.
pub const CLOCK_RECORD_HEADER: &str = "cargo-shadow lean clock 1";

/// The line a step about the clock says it keeps,
/// and the record's names.
pub(crate) const NAMES: ClockNames = ClockNames {
    record_file_name: CLOCK_RECORD_FILE_NAME,
    header: CLOCK_RECORD_HEADER,
    kept_things: "a build unit, a tree or a record",
};

/// What:
///     `judge` is the shared clock rule over two readings,
///     with this program's names.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judge = (previous, wall, uptime) => clock.judge(previous, wall, uptime, NAMES);
/// ```
pub fn judge(
    previous: Option<&ClockRecord>,
    wall_now: i64,
    uptime_now: Option<i64>,
) -> Judgement {
    return clock::judge(previous, wall_now, uptime_now, &NAMES);
}

/// What:
///     `parse_record` reads the record this program writes.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseRecord = (text) => clock.parseRecord(text, CLOCK_RECORD_HEADER);
/// ```
pub fn parse_record(text: &str) -> Option<ClockRecord> {
    return clock::parse_record(text, CLOCK_RECORD_HEADER);
}

/// What:
///     `record_text` is this program's record as its lines;
///     only the controls ask for the text.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (record) => clock.recordText(record, CLOCK_RECORD_HEADER);
/// ```
#[cfg(test)]
fn record_text(record: &ClockRecord) -> String {
    return clock::record_text(record, CLOCK_RECORD_HEADER);
}

/// What:
///     `save_record` writes the record through the staging name every record of this program is written through.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saveRecord = (directory, record) => clock.saveRecord(directory, record, NAMES, saveStaged);
/// ```
#[cfg(test)]
fn save_record(
    directory: &Path,
    record: &ClockRecord,
) -> Result<(), String> {
    return clock::save_record(directory, record, &NAMES, crate::lean_progress::save_staged);
}

/// What:
///     `judge_this_pass` is the rule over this program's record,
///     keeping what this pass read.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgeThisPass = (state, wall, boot) => clock.judgeThisPass(state, wall, boot, NAMES, saveStaged);
/// ```
fn judge_this_pass(
    state: Option<&Path>,
    wall: i64,
    boot: Option<i64>,
) -> Judgement {
    return clock::judge_this_pass(state, wall, boot, &NAMES, crate::lean_progress::save_staged);
}

/// What:
/// `pub use crate::lean_clock_record_reading::{ClockReading, read_record};` is the three answers the record's name gives a pass,
/// and the reader that gives them.
/// Why:
/// The rule that weighs ages against an earlier clock lives in this file,
/// and what the name holds is a subject of its own:
/// it is read there,
/// beside the two kinds of read failure and the line each leaves
/// (`src/lean_clock_record_reading.rs`),
/// and it is named from here because a reader of this rule looks for it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ClockReading, read_record } from './lean_clock_record_reading.ts'
/// ```
pub use crate::lean_clock_record_reading::{
    ClockReading,
    read_record,
};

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
/// `pub fn keeps_everything() -> bool` says whether this pass must keep everything it would have judged by age.
/// Why:
/// A record of the two clocks that is there and cannot be read may hold a step this tool was counting,
/// so no age of this pass can be weighed against the wall clock;
/// every mechanism asks this before it judges anything,
/// and one line in the summary says which file could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepsEverything = (): boolean => judged().keepsEverything;
/// ```
pub fn keeps_everything() -> bool {
    return judged().keeps_everything;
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

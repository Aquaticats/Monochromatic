//! What:
//!  The one field a push record of a moved branch carries while the programs its push must run with are still on their
//!  way,
//!  the rule that keeps a round from claiming such a record before they arrive,
//!  and the sentence a command says about one.
//! Why:
//!  A merge,
//! a cherry-pick,
//! a revert,
//! an applied patch or a pull's merge leaves its push as a record before anything asks whether the commit service can be
//!  reached,
//!  so a command killed in between still leaves the push on disk (`push_record_of_a_moved_branch.rs`).
//!  The programs that push must search and speak with are held in the service's memory alone
//!  (`service_push_programs_held_in_memory`),
//!  and they arrive with the wake that follows the record.
//!  A round that claimed the record in that window ran the push with the service's own list,
//!  and a push whose command chose a transport stopped with the words that say its settings are gone,
//!  although that command was alive and its settings were a moment away (issue 6332).
//!  So the record names the command whose programs it still waits for,
//!  and no round claims it while that command lives and the service holds nothing for it:
//!  a command that lives may still send them,
//!  and a command that is gone never will,
//!  which is the case the record is claimed in as it always was.
//!  The field holds a process identity and no value of any environment,
//!  so the owner's decision of 2026-11-12T11:58:45-05:00,
//!  "Memory only",
//!  stands:
//!  nothing a push searches or speaks through reaches a file.
//!  It is not the `holder` a held push record carries:
//!  a `holder` names the command that will decide a landed commit's post-commit checks
//!  (`held_push_holder_and_verdict.rs`),
//!  and this names the command that still owes a push record the programs it must run with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = withProgramsFrom(item.encode(), thisProcess()); const waits = !provenGone(command) && held(gitDir, id) === undefined;
//! ```

use crate::claim_time::current_boot_id;
use crate::held_push_holder_and_verdict::{
    pid_of,
    proven_gone,
};
use crate::work_item_kinds_and_their_names::WorkKind;
use crate::work_item_record::WorkItem;
use crate::work_item_state_directories_and_claim_names::{
    PENDING,
    entries_oldest_first,
    state_directory,
};
use serde_json::{
    Map,
    Value,
};
use std::path::Path;

/// The record field naming the command whose programs a push record still waits for.
const PROGRAMS_FROM_FIELD: &str = "programsFrom";

/// What:
///  The identity of this process,
///  spelled `<boot id>/<pid>/<birth identity>` as the holder of a held push record is.
/// Why:
///   The record must name the command whose programs are coming,
///  and that command is the one writing the record.
///  A process number alone says nothing once the kernel reuses it,
///  and the boot id keeps a record of an earlier boot from naming a live process,
///  so the parts are the ones every lock of this program records
///  (`held_push_holder_and_verdict.rs`,
///  `this_command`).
///  A reading that fails is no command at all,
///  which the record then leaves unstated rather than naming a text nothing can prove gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thisProcess() // `${bootId}/${process.pid}/${birthIdentity()}`, or ''
/// ```
pub(crate) fn this_process() -> String {
    let Ok(birth) = crate::process_identity::current_birth_identity() else {
        return String::new();
    };
    return format!("{}/{}/{}", current_boot_id(), std::process::id(), birth);
}

/// What:
///  The same record with the command it waits for written into it,
///  or the text as it is when there is no command to name.
/// Why:
///   The field is added to the line the queue writes rather than to the item the line is made from,
///  because only a push record of a moved branch waits for programs,
///  and every other record of the queue is written exactly as it was before this field existed.
///  A text that is not one JSON object gains nothing,
///  so a record nothing could read back is never turned into words this module guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withProgramsFrom(text, 'boot/42/linux:99') // one JSON line, or the text itself when the command is empty
/// ```
pub(crate) fn with_programs_from(
    text: &str,
    command: &str,
) -> String {
    if command.is_empty() {
        return String::from(text);
    }
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return String::from(text);
    };
    let Some(object) = value.as_object() else {
        return String::from(text);
    };
    let mut fields: Map<String, Value> = object.clone();
    fields.insert(
        String::from(PROGRAMS_FROM_FIELD),
        Value::from(command),
    );
    return format!("{}\n", Value::Object(fields));
}

/// What:
///  The command a record names,
///  or nothing when its text names none this release can read.
/// Why:
///   Only a text that names a process is a command:
///  `proven_gone` proves nothing about any other text,
///  so a record carrying one would wait for ever.
///  A record an earlier release wrote,
///  and one whose field this process could not write,
///  names no command and is claimed as it always was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// programsFromIn(text) // 'boot/42/linux:99' | undefined
/// ```
pub(crate) fn programs_from_in(text: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    let command: String = String::from(value.get(PROGRAMS_FROM_FIELD)?.as_str()?);
    // The identity is `<boot>/<pid>/<birth>`, and every part is needed: the boot says whether the process can still run,
    //  the number names it, and the birth tells a reused number from the command.
    let _named: i64 = pid_of(command.as_str())?;
    let mut parts = command.split('/');
    let boot: Option<&str> = parts.next();
    let birth: Option<&str> = parts.nth(1);
    let complete: bool = boot.is_some_and(|part| return !part.is_empty())
        && birth.is_some_and(|part| return !part.is_empty());
    return if complete {
        Some(command)
    } else {
        None
    };
}

/// What:
///  The pending push record `id` read once,
///  with the answer the claim step and the person's words both need from it.
/// Why:
///   The record is read before it is claimed,
///  and the two questions are asked of the same bytes:
///  whether it waits for programs a live command still owes it,
///  and which commit,
///  branch and command those words name.
///  A record this process cannot read answers nothing at all,
///  so nothing it holds can block the queue and the claim step's own failure to read it is what says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readingOf(workDir, id) // { item, command, waits } | undefined
/// ```
pub(crate) fn reading_of(
    work_dir: &Path,
    id: &str,
) -> Option<Reading> {
    let record = state_directory(work_dir, PENDING).join(id);
    let text: String = crate::plain_file::read_plain_text(record.as_path()).ok()?;
    let item: WorkItem = WorkItem::decode(text.as_str()).ok()?;
    let command: String = programs_from_in(text.as_str())?;
    let waits: bool = !proven_gone(command.as_str())
        && crate::service_push_programs_held_in_memory::held(item.git_dir.as_path(), id).is_none();
    return Some(Reading {
        item,
        command,
        waits,
    });
}

/// What:
///  One pending push record as the queue and the person's words read it:
///  the item it states,
///  the command that owes it programs,
///  and whether it waits for them.
/// Why:
///   See `reading_of`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading = { item: WorkItem; command: string; waits: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Reading {
    /// The record the queue wrote.
    pub(crate) item: WorkItem,
    /// The command its programs are coming from,
    /// as `<boot>/<pid>/<birth>`.
    pub(crate) command: String,
    /// Whether a round must leave the record where it is.
    pub(crate) waits: bool,
}

/// What:
///  The pending push records of `work_dir` that wait for the programs of a command that still lives,
///  in the order the queue lists them.
/// Why:
///   A command says so rather than showing the line about a push that has not been made yet:
///  the record waits for the programs of a command that runs,
///  which is the state a person meets when a wake was lost and the service's look found the record first,
///  and the sentence names the process that owes them and what the push does when that command ends.
///  Asking the records themselves is what makes the sentence unable to disagree with the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitingRecords(workDir) // every push record of pending whose programs a live command still owes: Reading[]
/// ```
pub(crate) fn waiting_records(work_dir: &Path) -> Vec<Reading> {
    let mut waiting: Vec<Reading> = Vec::new();
    for (name, _queued) in entries_oldest_first(work_dir, PENDING) {
        if !name.starts_with(format!("{}-", WorkKind::Push.name()).as_str()) {
            continue;
        }
        let Some(reading) = reading_of(work_dir, name.as_str()) else {
            continue;
        };
        if reading.waits {
            waiting.push(reading);
        }
    }
    return waiting;
}

/// What:
///  The sentence a command says about one push record that waits for the programs of a command that still lives.
/// Why:
///   A person who sees a push not made yet must be told why,
///  which process owes the programs,
///  and what the push falls back to when that command ends:
///  the service's own list,
///  or the stop that names the command which pushes when the settings of a chosen transport are gone
///  (`push_without_its_transport.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitingPushLine(reading) // one sentence
/// ```
pub(crate) fn waiting_push_line(reading: &Reading) -> String {
    let from: String = match reading.item.branch_ref.is_empty() {
        true => String::new(),
        false => format!(" of {}", reading.item.branch_ref),
    };
    let process: String = match pid_of(reading.command.as_str()) {
        Some(pid) => pid.to_string(),
        None => String::from("of unknown number"),
    };
    return format!(
        "the push of {commit}{from} waits for the programs of the command that asked for it (process {process}), which still runs and has not \
         handed them over yet; no round of the commit service runs that push with its own list while that command lives, and a push whose \
         command chose GIT_SSH, GIT_SSH_COMMAND or GIT_PROXY_COMMAND stops rather than speaking another transport once that command is gone",
        commit = reading.item.oid,
        from = from,
        process = process
    );
}

/// What:
///  The service's own line about the push records one look left waiting,
///  and when it will look again.
/// Why:
///   A record nothing claimed is a push nobody has run,
///  so the journal says why it waits and which command owes it the programs,
///  in the words a reader of the journal has instead of the person's terminal.
///  Nothing of the programs themselves is said:
///  their names and the process are all that may be written
///  (`service_push_programs_held_in_memory`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theLookLeftThemWaiting(waiting, lookAgainAfter) // one journal line
/// ```
pub(crate) fn the_look_left_them_waiting(
    waiting: &[Reading],
    look_again_after: std::time::Duration,
) -> String {
    let mut named: Vec<String> = Vec::new();
    for reading in waiting {
        let process: String = match pid_of(reading.command.as_str()) {
            Some(pid) => pid.to_string(),
            None => String::from("of unknown number"),
        };
        named.push(format!("{} (process {process})", reading.item.id()));
    }
    return format!(
        "the look left {} {} waiting for the programs of the command that asked for their push, so the push cannot search or speak as \
         that command would until they arrive or that command ends: {}; the look is made again in {}",
        waiting.len(),
        crate::kept_reference_words::counted(waiting.len() as u128, "push record"),
        named.join(", "),
        crate::kept_reference_words::span_words(look_again_after)
    );
}

/// What:
///  The lines a command says about the push records that wait for the programs of a command that still lives:
///  the oldest one named,
///  and how many more wait the same way.
/// Why:
///   One push is named and the rest are counted,
/// as the queued line does,
/// because the person acts on the oldest and a list of them has no end.
///  The line about records no service has looked at is not one of these:
/// a round looks at them and leaves them on purpose,
///  so a command that said no service had looked would be saying something the queue does not show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitingLines(waiting) // [waitingPushLine(oldest)] plus a count of the rest
/// ```
pub(crate) fn waiting_lines(waiting: &[Reading]) -> Vec<String> {
    let Some(oldest) = waiting.first() else {
        return Vec::new();
    };
    let mut lines: Vec<String> = vec![waiting_push_line(oldest)];
    let more: usize = waiting.len() - 1;
    if more > 0 {
        let (subject, possessive): (&str, &str) = if more == 1 {
            ("push is", "its")
        } else {
            ("pushes are", "their")
        };
        lines.push(format!(
            "{more} more {subject} waiting for the programs of the command that asked for {possessive} push the same way"
        ));
    }
    return lines;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "push_record_waiting_for_its_programs_tests.rs"]
mod tests;

//! What:
//!  The one field a push record of a moved branch carries while the programs its push must run with are still on their
//!  way,
//!  the rule that keeps a round from claiming such a record before they arrive,
//!  the memory of the values each push in flight still has,
//!  and the sentence a command says about one.
//! Why:
//!  A merge,
//! a cherry-pick,
//! a revert,
//! an applied patch or a pull's merge leaves its push as a record before anything asks whether the commit service can be
//!  reached,
//!  so a command killed in between still leaves the push on disk (`push_record_of_a_moved_branch.rs`).
//!  The programs that push must search and speak with arrive with the wake that follows the record,
//!  and this module's own list is the one place they are kept:
//!  a landing of one push records them for the push record its commit became,
//!  the round that runs that record takes them,
//!  and they are given up once that record can no longer run.
//!  Nothing of them is written,
//!  by the owner's decision of 2026-11-12T11:58:45-05:00,
//!  "Memory only":
//!  `GIT_SSH`,
//!  `GIT_SSH_COMMAND` and `GIT_PROXY_COMMAND` are whole command lines that can hold a password,
//!  a record of them outlives the command that made it,
//!  and every program of the account can read it.
//!  One entry belongs to one push record and never to a worktree or a branch:
//!  two commands of one worktree may queue pushes a moment apart,
//!  and each push must run with the values of the command that asked for it,
//!  never with those of a later one.
//!  A service that restarted holds none of them,
//!  so its push searches its own list and says so,
//!  or stops
//!  (`push_without_its_transport.rs`).
//!  A round that claimed the record in that window ran the push with the service's own list,
//!  and a push whose command chose a transport stopped with the words that say its settings are gone,
//!  although that command was alive and its settings were a moment away (issue 6332).
//!  So the record names the command whose programs it still waits for,
//!  and no round claims it while that command lives and the service holds nothing for it:
//!  a command that lives may still send them,
//!  and a command that is gone never will,
//!  which is the case the record is claimed in as it always was.
//!  The values are the memory of the service process that will run the push,
//!  so only that process's own look can tell a record it already holds the values of from one they have not reached
//!  (`reading_in_the_service`).
//!  Every other command reads the record too,
//!  to say why the push has not been made,
//!  and its look answers only that the command that asked for the push lives,
//!  because it never saw those values (`reading_in_a_command`):
//!  the sentence it prints states the rule and never the state of the service's memory.
//!  The field holds a process identity and no value of any environment,
//!  so the owner's decision of 2026-11-12T11:58:45-05:00,
//!  "Memory only",
//!  stands:
//!  nothing a push searches or speaks through reaches a file.
//!  It is not the `holder` a held push record carries:
//!  a `holder` names the command that will decide a landed commit's post-commit checks
//!  (`transaction_owner.rs`),
//!  and this names the command that still owes a push record the programs it must run with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = withProgramsFrom(item.encode(), thisProcess()); const waits = !provenGone(command) && held(gitDir, id) === undefined;
//! remember(gitDir, pushRecordId, programs); // the service, before it runs that record
//! programs = held(gitDir, pushRecordId); forget(gitDir, pushRecordId); // once the record can no longer run
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    entries_oldest_first,
    state_directory,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    pid_of,
    proven_gone,
};
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Mutex;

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
///  (`transaction_owner.rs`,
///  `this_command`).
///  A reading that fails is no command at all,
///  which the record then leaves unstated rather than naming a text nothing can prove gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thisProcess() // `${bootId}/${process.pid}/${birthIdentity()}`, or ''
/// ```
pub(crate) fn this_process() -> String {
    let Ok(birth) = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity() else {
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
    fields.insert(String::from(PROGRAMS_FROM_FIELD), Value::from(command));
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
    let boot_complete: bool = match boot {
        Some(part) => !part.is_empty(),
        None => false,
    };
    let birth_complete: bool = match birth {
        Some(part) => !part.is_empty(),
        None => false,
    };
    let complete: bool = boot_complete && birth_complete;
    return if complete { Some(command) } else { None };
}

/// What one held entry is:
/// the worktree whose push record the values belong to,
/// that record's id,
/// and the values.
/// Why:
///   The id is the push record's own,
/// so a value can never be taken by the push of another commit,
/// even on the same branch of the same worktree.
struct Held {
    /// The worktree's own Git directory,
    /// as the request named it.
    git_dir: PathBuf,
    /// The push record's id,
    /// which names its kind,
    /// commit and branch.
    item: String,
    /// The values the command that asked for that push gave.
    programs: PushPrograms,
}

/// Lock kept:
///  the values each queued push record still has,
/// one entry per record.
/// The sections are one lookup,
/// one replacement and one removal of an entry,
/// and nothing is read from or written to the device under the lock,
/// so a landing that queues a push and the round that runs one never wait on storage.
/// The values are a few hundred bytes each and are dropped when their push can no longer run,
/// so the list holds the pushes in flight and nothing else.
static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());

/// What:
///  Holds `programs` for the push record `item` of `git_dir`,
///  in place of any values an earlier landing put there.
/// Why:
///   The landing is the only caller that has the request and the commit it became,
/// so it is where a request's values meet the record that will run them.
/// A record whose id is held again takes the newer values:
/// the same commit landing twice is the same push,
/// and the second landing's command is the one that asked for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// remember(gitDir, item, programs); // void
/// ```
pub fn remember(
    git_dir: &Path,
    item: &str,
    programs: PushPrograms,
) {
    let mut held: std::sync::MutexGuard<'_, Vec<Held>> =
        HELD.lock().expect("the programs of the pushes in flight");
    let entry: Held = Held {
        git_dir: git_dir.to_path_buf(),
        item: String::from(item),
        programs,
    };
    let mut found: Option<&mut Held> = None;
    for existing in held.iter_mut() {
        if existing.git_dir == entry.git_dir && existing.item == entry.item {
            found = Some(existing);
            break;
        }
    }
    match found {
        Some(existing) => *existing = entry,
        None => held.push(entry),
    }
}

/// What:
///  The values the push record `item` of `git_dir` was given,
///  or nothing when no command of this service gave any.
/// Why:
///   Nothing is the answer for a record a service restart made it re-hold,
/// and for one an earlier release queued:
/// the push then either searches the service's own list and says so,
/// or stops because the transport of the command that asked for it is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// held(gitDir, item); // PushPrograms | undefined
/// ```
pub fn held(
    git_dir: &Path,
    item: &str,
) -> Option<PushPrograms> {
    let held: std::sync::MutexGuard<'_, Vec<Held>> =
        HELD.lock().expect("the programs of the pushes in flight");
    for existing in held.iter() {
        if existing.git_dir == git_dir && existing.item == item {
            return Some(existing.programs.clone());
        }
    }
    return None;
}

/// What:
///  Forgets the values of the push record `item` of `git_dir`,
///  because that record can no longer run.
/// Why:
///   A record is settled once:
/// it was pushed,
/// it failed for good,
/// or nothing was left to push.
/// The values outlive nothing else,
/// so a service that keeps running does not keep a credential of a finished push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forget(gitDir, item); // void
/// ```
pub fn forget(
    git_dir: &Path,
    item: &str,
) {
    let mut held: std::sync::MutexGuard<'_, Vec<Held>> =
        HELD.lock().expect("the programs of the pushes in flight");
    let mut at: usize = 0;
    while at < held.len() {
        if held[at].git_dir == git_dir && held[at].item == item {
            let _forgotten = held.remove(at);
        } else {
            at += 1;
        }
    }
}

/// What:
///  Forgets every value of the push records of `git_dir`.
/// Why:
///   A worktree whose Git directory is gone has no push that can run,
/// and a service that is told its repository is gone gives the values up with the records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetEvery(gitDir); // void
/// ```
pub fn forget_every(git_dir: &Path) {
    let mut held: std::sync::MutexGuard<'_, Vec<Held>> =
        HELD.lock().expect("the programs of the pushes in flight");
    let mut at: usize = 0;
    while at < held.len() {
        if held[at].git_dir == git_dir {
            let _forgotten = held.remove(at);
        } else {
            at += 1;
        }
    }
}

/// What:
///  The pending push record `id` read once by a look of the commit service,
///  with the answer that look needs from it.
/// Why:
///   The record is read before it is claimed,
///  and the two questions are asked of the same bytes:
///  whether a look must leave it where it is,
///  and which commit,
///  branch and command those words name.
///  Only the service's own look can ask the first one of the values as well as of the command,
///  because the values a push runs with are held in the memory of the process that will run it
///  (`HELD` above):
///  a record whose values are here is claimed like any other,
///  and one whose values are not is left while the command that owes them lives.
///  A record this process cannot read answers nothing at all,
///  so nothing it holds can block the queue and the claim step's own failure to read it is what says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readingInTheService(workDir, id) // { item, command, waits } | undefined
/// ```
pub(crate) fn reading_in_the_service(
    work_dir: &Path,
    id: &str,
) -> Option<Reading> {
    let (item, command): (WorkItem, String) = record_and_command_of(work_dir, id)?;
    // The values are this process's own memory here, because this reading is only ever the service's look.
    let waits: bool = !proven_gone(command.as_str()) && held(item.git_dir.as_path(), id).is_none();
    return Some(Reading {
        item,
        command,
        waits,
    });
}

/// What:
///  The same record read by a command that is not the service.
/// Why:
///   A command looks at the queue to say why a push has not been made,
///  and it cannot see a single one of the values the push will run with:
///  they live in the memory of the service process,
///  and the list a command reads is that of whatever process calls it,
///  which holds nothing for its whole life (`HELD` above).
///  A command that asked the service's question here would therefore answer that no programs had been handed over for every record,
///  whatever the service holds,
///  and would say so in a sentence a person reads.
///  So this reading answers what the queue shows a command:
///  the record waits while the command that asked for its push lives,
///  and no more than that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readingInACommand(workDir, id) // { item, command, waits } | undefined
/// ```
pub(crate) fn reading_in_a_command(
    work_dir: &Path,
    id: &str,
) -> Option<Reading> {
    let (item, command): (WorkItem, String) = record_and_command_of(work_dir, id)?;
    // What a command can prove is the command's own existence, never what the service holds against the record.
    let waits: bool = !proven_gone(command.as_str());
    return Some(Reading {
        item,
        command,
        waits,
    });
}

/// What:
///  The item one pending push record of `work_dir` states and the command it names,
///  or nothing when the record cannot be read or names no command.
/// Why:
///   Both readings ask the same two questions of the same bytes,
///  so the record is read once here and the one thing they answer differently is what they may ask of the service's memory.
///  A record that cannot be read,
///  and one an earlier release wrote without this field,
///  is no record that waits for programs:
///  `proven_gone` proves nothing about a text that names no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordAndCommandOf(workDir, id) // [item, command] | undefined
/// ```
fn record_and_command_of(
    work_dir: &Path,
    id: &str,
) -> Option<(WorkItem, String)> {
    let record = state_directory(work_dir, PENDING).join(id);
    let text: String = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(record.as_path()).ok()?;
    let item: WorkItem = WorkItem::decode(text.as_str()).ok()?;
    let command: String = programs_from_in(text.as_str())?;
    return Some((item, command));
}

/// What:
///  One pending push record as one reader of the queue reads it:
///  the item it states,
///  the command that owes it programs,
///  and whether that reader proves it waits for them.
/// Why:
///   See `reading_in_the_service` and `reading_in_a_command`,
///  which are the two readers and differ in the one field:
///  the service knows whether it holds the values,
///  and a command knows only that the command that asked for the push lives.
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
    /// Whether the reader proves a look must leave the record where it is:
    /// for the service,
    /// that it holds no values and the command that owes them lives;
    /// for a command,
    /// only that the command lives.
    pub(crate) waits: bool,
}

/// What:
///  The pending push records of `work_dir` that a command reads as waiting for the programs of a command that still lives,
///  in the order the queue lists them.
/// Why:
///   A command says so rather than showing the line about a push that has not been made yet:
///  the record waits for the programs of a command that runs,
///  which is the state a person meets when a wake was lost and the service's look found the record first,
///  and the sentence names the process that owes them and what the push does when that command ends.
///  Asking the records themselves is what makes the sentence unable to disagree with the queue,
///  and each record is read by `reading_in_a_command`,
///  because a command cannot see the values and must not word a record as though it could.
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
        let Some(reading) = reading_in_a_command(work_dir, name.as_str()) else {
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
///  The sentence says what the queue and the service's rule prove and never what the service's memory holds:
///  only the service can see whether the values have arrived,
///  so a command that said they had not would be saying something another process decides (issue 6805).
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
        "the push of {commit}{from} waits for the programs of the command that asked for it (process {process}), which still runs; no round of the \
         commit service runs this push with the service's own list while that command lives, so it runs once those programs have been handed over \
         or once that command ends, and a push whose command chose GIT_SSH, GIT_SSH_COMMAND or GIT_PROXY_COMMAND stops rather than speaking \
         another transport once that command is gone",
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
///  (`HELD` above).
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
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_words::counted(waiting.len() as u128, "push record"),
        named.join(", "),
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_references_kept_for_unlanded_commits::kept_reference_words::span_words(look_again_after)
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

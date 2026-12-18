//! What:
//!  Hand the directories a snapshot's leave-out set aside to the commit service,
//! as one durable work item,
//!  and wake the service,
//! without waiting for anything to be emptied.
//! Why:
//!  The leave-out renames the other checkouts,
//! the caches and the run records out of the new worktree in about a second,
//! but what it set aside is hundreds of thousands of entries,
//! and every `unlink` of them starts a btrfs transaction.
//! A trash emptied inside the add made ten concurrent adds spend more than ten minutes each on
//  2026-11-10,
//! with 2,182 of 2,796 blocked samples inside `unlink` or `rmdir` and the drive 99% busy
//!  (`doc/planning/cli-git-worktree-add-cost-of-its-trash.md`).
//! So the add writes the record,
//! asks for package repair before waking the service for cleanup,
//! and returns.
//! The record lives in the repository's common work directory rather than in the new worktree's,
//! because that is what makes one repository empty its trashes one at a time:
//! a round drains one lane per repository,
//! and the drain of one work directory empties its trashes in sequence (`service_work_drain_pending_claims.rs`),
//! so concurrent adds enqueue beside each other and never delete beside each other.
//! The claim the drain takes is the lease every other kind of work already uses,
//! so no new lock appears for this.
//! A record that outlives the command is the whole point:
//! a killed add or a stopped service leaves the trash named,
//! the next run of the repository's service empties it,
//! and a trash that cannot be emptied is reported
//!  and named by every later command in the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await repairAndHandOver({ context, trash, repair });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::{
    Route,
    route_from_environment,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    FAILED,
    PENDING,
    state_directory,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_wake::wake;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    ANSWER_CEILING,
    HAND_OVER_GREETING_WAIT,
    SHORT_EXTRA_WAIT,
    WITHDRAW_CEILING,
    waiting_notice_after,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    PendingTrash,
    TRASH_PARENT,
    TRASH_REFERENCE,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
};
use std::io::Write;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeTrashHandOver";

/// How the service's address is found for a Git directory;
/// injected so a control never reaches the real service.
pub type Router<'a> = &'a dyn Fn(&Path, &Path) -> Option<Route>;

/// Starts the worktree's service so the hand-over has something to wake,
/// as a commit does before its first message;
/// injected so a control never starts a program.
pub type Starter<'a> = &'a dyn Fn(&ServiceHost) -> Result<(), ClientFailure>;

/// What:
///  How the service is reached:
/// where its address is found,
/// how it is started,
/// and how long its greeting is waited for.
/// Why:
///   A control must be able to hand a trash over with no session bus and no service,
/// which is the state of a machine with no service manager and no service yet,
/// and the wait for a greeting is the one bound this step keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reach = { router: (git: string, gitDir: string) => Route | undefined; starter: (host: ServiceHost) => void; startWait: number };
/// ```
pub struct Reach<'a> {
    /// Finds the service's address for a Git directory.
    pub router: Router<'a>,
    /// Starts the repository's service,
    /// which a repository whose service is not running yet does not have.
    pub starter: Starter<'a>,
    /// The longest wait for the service's greeting.
    pub start_wait: Duration,
}

/// What:
///  Start the service of the host a route names,
/// when the route names one,
/// and answer the failure the start gave.
/// Why:
///   A repository whose service is not running needs it started before it can be woken,
/// and the failure is what the person reads when that cannot be done;
/// naming the step as its own function keeps the state it needs (the starter) a parameter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startedHost = (starter, host) => (host === undefined ? undefined : starter(host));
/// ```
fn started_host(
    starter: Starter<'_>,
    host: Option<&ServiceHost>,
) -> Option<ClientFailure> {
    let setup: &ServiceHost = host?;
    return (starter)(setup).err();
}

/// What:
///  A repair run once the trash hand-over has recorded its job.
/// Why:
///   A repair with state carries it in a named type rather than a closure this crate cannot keep,
///  and a plain closure still implements this trait when it carries nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheRepairAfterHandOver { repair(): void }
/// ```
pub(crate) trait TheRepairAfterHandOver {
    /// Run the repair once.
    fn repair(self);
}

impl<Repair> TheRepairAfterHandOver for Repair
where
    Repair: FnOnce(),
{
    fn repair(self) {
        self();
    }
}

/// What:
///  Do no repair at all.
/// Why:
///  `repair_and_hand_over` takes a named callable rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noRepair(): void {}
/// ```
fn no_repair() {}

/// Hand over a cleanup directly when its caller has no package repairs.
pub fn hand_over_to_the_service(
    context: &GitContext,
    trash: &PendingTrash,
    notices: &mut dyn Write,
) -> Result<(), String> {
    return repair_and_hand_over(context, Some(trash), notices, no_repair);
}

/// What:
///  Record the cleanup job,
///  run the add's package repair and then wake the service for cleanup.
/// Why:
///  Repair can queue a relink and a prewarm.
///  A service woken first for cleanup can start a long deletion before it sees either.
///  Keep the durable record first so an interrupted repair leaves the cleanup recoverable.
///  Another wake can find a pending job before this add sends its own wake.
///  A nonblocking file lock lets the service skip this job while the add prepares its other requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await repairAndHandOverWith(context, trash, notices, serviceReach, repair);
/// ```
pub(crate) fn repair_and_hand_over(
    context: &GitContext,
    trash: Option<&PendingTrash>,
    notices: &mut dyn Write,
    repair: impl TheRepairAfterHandOver,
) -> Result<(), String> {
    return repair_and_hand_over_with(
        context,
        trash,
        notices,
        &Reach {
            router: &route_from_environment,
            starter: &crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper::start_the_server_of,
            start_wait: HAND_OVER_GREETING_WAIT,
        },
        repair,
    );
}

/// What:
///  The record of one trash:
/// the worktree that holds it,
/// the repository's common directory whose service empties it,
/// and what the leave-out made and moved.
/// Why:
///   The record and the wake name the same directory,
/// so the two must not be built in two places;
/// the path goes in as its bytes as well as its text (`path_bytes_in_records.rs`),
/// so a worktree whose path is not text is named like any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trashItem = (trash) => ({ kind: 'trash', repository: trash.destination, gitDir: trash.commonDir, ref: TRASH_REFERENCE, oid: trash.manifest.name, parent: encodeManifest(trash.manifest) });
/// ```
fn trash_item(trash: &PendingTrash) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Trash,
        repository: trash.destination.clone(),
        git_dir: trash.common_dir.clone(),
        branch_ref: String::from(TRASH_REFERENCE),
        oid: trash.manifest.name.clone(),
        parent: trash.manifest.encode(),
        created: now_iso(),
        tries: 0,
        transport: false,
    };
}

/// What:
///  What the queue said when the record of one trash was offered to it.
/// Why:
///   The id of the record is the trash's name,
/// so a queue that already holds that id holds the record of this trash,
/// and the answer decides what the person is told:
/// a record the service gave up on never empties the trash,
/// while one
///  that waits is the promise the trash was recorded for.
/// A command that said "recorded now" for a record it did not write promised an emptying nothing would ever claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recorded = 'written' | 'there' | 'given-up';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Recorded {
    /// A new pending record was written now.
    Written,
    /// The queue already holds the record of this trash,
    /// and the service empties it when it next runs.
    There,
    /// The service gave up on the record of this trash,
    /// and never claims it again.
    GivenUp,
}

/// What:
///  Write this trash as a durable work item now,
/// and answer what the queue said,
/// or the reason it could not be written.
/// Why:
///   The record is what outlives the command,
/// so it is written the moment its trash stands in the published worktree,
///  before the add does anything else:
/// a command killed after that leaves a record a service empties,
/// where a manifest that lived only in the add's memory left a trash nothing would ever empty.
/// Writing it twice is one record:
/// the queue's id is the trash's name,
/// so a second write finds the first,
/// and the answer says whether that first record is one the service still works on or one it gave up on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordTheTrash(trash) // enqueue(workDir(trash.commonDir), trashItem(trash))
/// ```
pub fn record_the_trash(trash: &PendingTrash) -> Result<Recorded, String> {
    return record_item(&trash_item(trash));
}

/// Keep one encoded manifest through the request and its diagnostic.
/// A known job can be pending or already settled.
fn record_item(item: &WorkItem) -> Result<Recorded, String> {
    let work = work_directory(&item.git_dir);
    return match enqueue(&work, item)? {
        Enqueued::Added => Ok(Recorded::Written),
        Enqueued::Known if record_path(item, FAILED).exists() => Ok(Recorded::GivenUp),
        Enqueued::Known => Ok(Recorded::There),
    };
}

/// Every state uses the id of the same work item.
fn record_path(
    item: &WorkItem,
    state: &str,
) -> PathBuf {
    let work = work_directory(&item.git_dir);
    return state_directory(&work, state).join(item.id());
}

/// A control can hand over an existing trash without running package repair.
pub fn hand_over_with(
    context: &GitContext,
    trash: &PendingTrash,
    notices: &mut dyn Write,
    reach: &Reach<'_>,
) -> Result<(), String> {
    return repair_and_hand_over_with(context, Some(trash), notices, reach, no_repair);
}

/// What:
///  Keep an open handle on this job until its add has finished preparing package work.
/// Why:
///  Another command can wake the repository during repair.
///  The service skips a locked cleanup without taking a lease or spending a retry.
///  Closing this handle or ending the process leaves the ordinary pending record claimable.
///  A service that has taken the record already keeps it.
///  Filesystems without advisory locks keep the same record and wake order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = tryHold(pendingRecord);
/// try { repair(); } finally { held?.close(); }
/// ```
fn hold_pending_cleanup(item: &WorkItem) -> Option<std::fs::File> {
    let path: PathBuf = record_path(item, PENDING);
    let file = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file(path.as_path()).ok()?;
    file.try_lock().ok()?;
    return Some(file);
}

/// What:
///  Keep both parts of the hand-over in the same timer,
///  excluding the repair in between.
/// Why:
///  A repair still runs when nothing was set aside or the record could not be written.
///  The callback takes its inputs from the add and runs exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = trash ? recordTheTrash(trash) : undefined;
/// repair();
/// if (trash) return wakeForTrash(saved);
/// ```
fn repair_and_hand_over_with(
    context: &GitContext,
    trash: Option<&PendingTrash>,
    notices: &mut dyn Write,
    reach: &Reach<'_>,
    repair: impl TheRepairAfterHandOver,
) -> Result<(), String> {
    let Some(pending) = trash else {
        repair.repair();
        return Ok(());
    };
    // Save even a refusal until after repair so it cannot suppress the other jobs.
    let recording: bool = begin_step("handOverTrash");
    let item: WorkItem = trash_item(pending);
    let recorded: Result<Recorded, String> = record_item(&item);
    let held = match recorded {
        Ok(Recorded::Written | Recorded::There) => hold_pending_cleanup(&item),
        Ok(Recorded::GivenUp) | Err(_) => None,
    };
    end_step(recording);
    repair.repair();
    // Release before any wake. A service responding immediately can now take the item.
    drop(held);
    let waking: bool = begin_step("handOverTrash");
    let told: Result<(), String> =
        wake_for_trash(context, pending, notices, reach, &item, recorded);
    end_step(waking);
    return told;
}

/// Report a failed recording or wake the service with the hand-over's greeting bound.
/// Even a failed wake leaves the durable record for the next command.
fn wake_for_trash(
    context: &GitContext,
    trash: &PendingTrash,
    notices: &mut dyn Write,
    reach: &Reach<'_>,
    item: &WorkItem,
    recorded: Result<Recorded, String>,
) -> Result<(), String> {
    match recorded {
        Ok(Recorded::Written | Recorded::There) => {}
        // A record the service gave up on is never claimed again, so waking the service for it would promise an emptying
        //  that cannot come; the answer says what stands there and who removes it.
        Ok(Recorded::GivenUp) => {
            let failed: PathBuf = record_path(item, FAILED);
            debug(
                TAG,
                format!("the service gave up on the record {}", failed.display()).as_str(),
            );
            return Err(stays_words(
                trash,
                "the commit service gave up on the record of its trash and never claims it again",
                Next::GivenUp(failed.as_path()),
            ));
        }
        Err(reason) => {
            debug(
                TAG,
                format!("the work item could not be written: {reason}").as_str(),
            );
            return Err(stays_words(
                trash,
                format!("the work item could not be written: {reason}").as_str(),
                Next::Nobody,
            ));
        }
    }
    let record: PathBuf = record_path(item, PENDING);
    let told: Result<(), String> =
        match (reach.router)(context.real_git.as_path(), trash.common_dir.as_path()) {
            // The record stays for the next wake a command of this repository gives, which is a commit's own ask or an add's own hand-over of a trash.
            None => Err(String::from(
                "no commit service can be started from this session",
            )),
            Some(Route {
                address,
                host,
            }) => match started_host(reach.starter, host.as_ref()) {
                Some(failure) => Err(render(&failure)),
                None => {
                    let config: ClientConfig = ClientConfig {
                        address,
                        activation: Activation::for_host(host.as_ref()),
                        start_wait: reach.start_wait,
                        heartbeat_silence: HEARTBEAT_SILENCE,
                        // What: No process of this program is a unit any more, so nothing watches a manager's answer
                        //       about one.
                        // Why:  The start above waited for the service's greeting itself
                        //       (`service_server_start_by_the_wrapper.rs`).
                        start_watch: None,
                        keep_fresh: None,
                        answer_ceiling: ANSWER_CEILING,
                        withdraw_ceiling: WITHDRAW_CEILING,
                        waiting_notice_after: waiting_notice_after(),
                        extra_wait: SHORT_EXTRA_WAIT,
                        // A wake reads the record once and returns: the commit's own start ceiling would hold the add for a
                        //  start this command does not need, so the wait ends at the hand-over's own bound.
                        start_ceiling: reach.start_wait,
                    };
                    // The wait says what it is for, and the line is the add's own: the trash is handed over once, so there is no
                    //  second report of it.
                    match wake(&config, trash.common_dir.as_path(), None, &[], notices) {
                        Ok(()) => Ok(()),
                        Err(failure) => Err(render(&failure)),
                    }
                }
            },
        };
    return match told {
        Ok(()) => {
            // A routine hand-over says nothing: every add hands over the stand-ins and the `.git` copy it made itself, so the
            //  line is kept for the one trash nothing of this add would ever have emptied.
            if !trash.quiet && trash.taken_over > 0 {
                let _told = writeln!(notices, "{}", handed_words(trash));
            }
            Ok(())
        }
        // The record stays and the service it names runs when the repository is next worked on, so this is a report and never
        //  the add's failure: the worktree is whole either way.
        Err(why) => Err(stays_words(
            trash,
            why.as_str(),
            Next::TheService(record.as_path()),
        )),
    };
}

/// What:
///  The line that tells the person about directories the hand-over took over from trash an earlier add left.
/// Why:
///   Every add hands the snapshot's stand-ins and its own `.git` copy over,
/// so a line about the add's own trash would print on every add and tell nobody anything.
/// What the person cannot learn anywhere else is a trash an earlier add left:
/// nothing of this add would ever have emptied it,
/// and the line names it,
/// says where its directories went,
/// and
///  who empties them now.
/// One directory is said in the singular,
/// and every verb and pronoun agrees with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handedWords = (trash) => { const n = trash.manifest.entries.length; const one = n === 1; return `... took over ${trash.takenOver === 1 ? 'one directory' : `${trash.takenOver} directories`} an earlier add left ... The ${n} ${one ? 'directory' : 'directories'} left out of the new worktree ${trash.destination} ${one ? 'was' : 'were'} handed ..., which empties ${one ? 'it' : 'them'} ...`; };
/// ```
fn handed_words(trash: &PendingTrash) -> String {
    let count: usize = trash.manifest.entries.len();
    let (directories, verb, pronoun): (&str, &str, &str) = match count {
        1 => ("directory", "was", "it"),
        _ => ("directories", "were", "them"),
    };
    let taken_over: String = match trash.taken_over {
        1 => String::from("one directory"),
        many => format!("{many} directories"),
    };
    return format!(
        "monochromatic-git-policy-cli: the new worktree {} took over {taken_over} that an earlier add left in the trash of the source. The {count} {directories} left out of the new worktree {} {verb} handed to the commit service, which empties {pronoun} after this command returns, one worktree's trashes at a time and at the lowest I/O priority; the add did not wait for that.",
        trash.destination.display(),
        trash.destination.display()
    );
}

/// What:
///  Who empties a trash that stays.
/// Why:
///   The last part of the report says what happens to the trash next,
/// and three states have three answers:
/// no record names it,
/// a written record means the service empties it when it next runs,
/// and a record the service gave up on means only the person will.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Next = { kind: 'nobody' } | { kind: 'service' | 'given-up', record: string };
/// ```
enum Next<'a> {
    /// No record names the trash.
    Nobody,
    /// A pending record names it,
    /// and the service empties it when it next runs.
    TheService(&'a Path),
    /// The service gave up on its record and never claims it again.
    GivenUp(&'a Path),
}

/// What:
///  What stays when the service could not be told,
///  named with the reason,
///  the trash and the record that holds it.
/// Why:
///   The trash outlives the command in that case,
/// so the person is told which directory to look at and why nothing empties it now,
/// and who empties it if anything will.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staysWords = (trash, why, next) => next.kind === 'nobody' ? `... no record names them, so only you will remove them` : next.kind === 'given-up' ? `... the record ${next.record} is settled as failed, so only you will remove them` : `... the record ${next.record} names them, so the commit service empties them when it next runs for this repository`;
/// ```
fn stays_words(
    trash: &PendingTrash,
    why: &str,
    next: Next<'_>,
) -> String {
    let trash_shown: PathBuf = trash
        .destination
        .join(TRASH_PARENT)
        .join(&trash.manifest.name);
    let quoted: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(trash_shown.as_os_str().as_bytes());
    let empties: String = match next {
        Next::Nobody => String::from("no record names them, so only you will remove them"),
        Next::TheService(path) => format!(
            "the record {} names them, so the commit service empties them when it next runs for this repository",
            path.display()
        ),
        Next::GivenUp(path) => format!(
            "the record {} holds its failure, and the commit service never claims it again, so only you will remove them",
            path.display()
        ),
    };
    return format!(
        "the directories left out of the new worktree {} were not handed to the commit service ({why}); the trash {quoted} stays inside the worktree, {empties}, and every later command in this worktree names it and deletes nothing from it.",
        trash.destination.display()
    );
}

/// The hand-over's controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_trash_hand_over_tests.rs"]
mod tests;

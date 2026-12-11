//! What:
//!  The record of an index update a landed batch still owes,
//! written in the worktree's own Git directory where both the service and
//!  the person's next command read it,
//! the settlement of a delivered record whose index file is gone,
//! and the repair that repeats the update for the entries the landing itself left.
//! Why:
//!   A batch whose branch moved and whose index update did not finish is finished by a restart,
//! and the journal's intent names the paths,
//!  the index and the commit.
//! The intent is one file of many fields,
//! and a build that cannot read it finishes nothing:
//! a person's
//!  next commit then records a file the landed commit added as a staged deletion,
//! because the index still describes the branch before
//!  the landing (`doc/planning/cli-git-commit-and-landing-route-findings-on-main.md`,
//! finding 1 and finding 2).
//! This record is the
//!  obligation on its own:
//! small,
//! fixed in shape,
//! and beside the worktree the update belongs to,
//! so it outlives the intent and is read by the command
//!  that would record the deletion.
//!   The repair resets only the entries that still hold what the batch started from,
//! so staging that is the person's
//!  own is kept,
//! and a path the person staged since the landing is named and left.
//!   A record whose named index file is not there any more can never be paid,
//! and when the branch already holds the commit its landing made there is nothing left for it to protect:
//! the commit service settles one like that as it sweeps the batches an earlier service left open,
//! and the repository's `keepOrphanedOwedIndexRecords` keeps them where a person wants the report to name them
//! (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
//! "Delivered orphaned owed index records (issue 6657)").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await writeOwed({ gitDir, index, old, new, paths }); const left = await leftovers(owed, realIndex); await reset(left);
//! settleDeliveredOrphanedRecords(git, gitDir); // a record whose index file is gone and whose branch holds the landing
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationCapture;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::TransactionStop;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::CaptureIndexes;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::TransactionMode;
use std::path::{
    Path,
    PathBuf,
};

use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::Owed;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::SETTLED_EXTENSION;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::directory_of;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::encode;
/// Ask about the directory entry itself, including when it is a link.
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::index_entry_is_absent;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::path_of;
use crate::the_background_commit_helper::landing_commits::the_record_of_an_owed_index_update::records_and_unreadable_read_only;
/// Read a bounded plain file with its original path bytes.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::small_file_bytes;
/// Check the return link with the same reader as repository discovery.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_layout_git_entry_and_head::dot_git_target;
/// Preserve a path the checkout spells with bytes outside UTF-8.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
/// Accept the full object names supported by the commit service.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::is_object_name;
/// Restrict the proof to the branch namespace Git uses for a local landing.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::HEADS_PREFIX;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
/// The one reading of the real Git this module starts is the branch question a settlement asks.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The repository a start names,
/// which a settlement asks about a branch of one worktree.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection;
/// The request and the answer of one Git start.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitOutput,
    GitRequest,
};
/// The repository's own `monochromatic-git-policy-cli.config.jsonc`,
/// read for the one key that keeps a record.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::load_repository_config;
/// What the filesystem proves about a place a record names that is not there.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::{
    Proof,
    prove,
    the_mounts,
};

/// What:
///  Records that a batch's index update is owed,
/// before anything tries to install it.
/// Why:
///   A kill,
/// a failing step or a restart that declines to replay leaves the obligation here,
/// where the person's own next
///  command reads it.
/// The write is not flushed:
/// what a power loss loses is the intent's own record too,
/// and a record that is
///  lost costs the notice,
/// never the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeOwed(owed) // the path, or nothing when the folder cannot be made
/// ```
pub fn write(owed: &Owed) -> Option<PathBuf> {
    let path: PathBuf = path_of(owed.git_dir.as_path(), owed.seq);
    let folder: PathBuf = directory_of(owed.git_dir.as_path());
    if let Err(error) = create_private_directory_all(folder.as_path()) {
        service_error_line(format!(
            "batch {} {}: the record of its owed index update cannot be made in {} ({error})",
            owed.seq,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                owed.repository.as_path()
            ),
            folder.display()
        ).as_str());
        return None;
    }
    // A replay writes what the first landing wrote, and a batch built again under its own number replaces the commit it names: an
    //  identical record is left as it is and anything else goes before the new one is published.
    let text: String = encode(owed);
    // A record that is a named pipe is not the record this batch wrote, and it answers at once rather than waiting on.
    let unchanged: bool = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) {
        Ok(existing) => existing == text,
        Err(_) => false,
    };
    if unchanged {
        return Some(path);
    }
    let _gone: std::io::Result<()> = std::fs::remove_file(path.as_path());
    return match write_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Some(path),
        Err(error) => {
            service_error_line(format!(
                "batch {} {}: the record of its owed index update cannot be written in {} ({error})",
                owed.seq,
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(
                    owed.repository.as_path()
                ),
                path.display()
            ).as_str());
            None
        }
    };
}

/// The path that says one batch's obligation is over.
pub fn settled_path_of(
    git_dir: &Path,
    seq: u64,
) -> PathBuf {
    return directory_of(git_dir).join(format!("{seq}.{SETTLED_EXTENSION}"));
}

/// What:
///  Says that a batch's owed index update is settled.
/// Why:
///   The rename is atomic,
/// so a command that finds the owed name still sees an obligation,
/// and one that finds the
///  settled name sees that there is none.
/// The settled file is removed at once;
/// one a kill leaves is removed by the next command,
/// and it
///  carries no obligation either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settle(gitDir, seq) // rename `.owed` to `.settled`, then unlink
/// ```
pub fn settle(
    git_dir: &Path,
    seq: u64,
) {
    // Ordinary landings can have paid this update already.
    let _changed = mark_settled(git_dir, seq);
}

/// What:
///  Say whether this call changed the owed name to the settled name.
/// Why:
///  Only that rename ends an obligation. A leftover settled file is safe to remove on the next scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!renameOwed(gitDir, seq)) return false;
/// removeIfPossible(settledPathOf(gitDir, seq)); return true;
/// ```
fn mark_settled(
    git_dir: &Path,
    seq: u64,
) -> bool {
    let settled: PathBuf = settled_path_of(git_dir, seq);
    // Report no change if the active name could not be moved.
    if std::fs::rename(path_of(git_dir, seq), settled.as_path()).is_err() {
        return false;
    }
    // A restart can finish this cleanup after a successful rename.
    let _removed: std::io::Result<()> = std::fs::remove_file(settled.as_path());
    return true;
}

/// Removes the record of one batch,
/// settled or not;
/// a record that cannot be removed stays for the next command to find.
pub fn remove(
    git_dir: &Path,
    seq: u64,
) {
    let _removed: std::io::Result<()> = std::fs::remove_file(path_of(git_dir, seq));
    let _settled: std::io::Result<()> = std::fs::remove_file(settled_path_of(git_dir, seq));
}

//region Settling a delivered record whose index file is gone

/// The name a Git directory has when the worktree it belongs to holds it,
/// which is the plain layout Git finds by itself.
const THE_NAME_A_GIT_DIRECTORY_HAS_IN_ITS_WORKTREE: &str = ".git";

/// One owed index record the commit service settled,
/// with what the line about it names.
/// Why:
///  A settlement renames the record away,
///  so the file it was and the index it owed exist nowhere afterwards:
///  the log line is the only place a person can learn what was settled and what removing the record forgot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeliveredRecord = { seq: number; reference: string; landed: string; index: string; record: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DeliveredRecord {
    /// The worktree whose configuration allowed the settlement,
    /// which is the repository the line about it names.
    pub(crate) repository: PathBuf,
    /// The batch whose index update the record held.
    pub(crate) seq: u64,
    /// The branch the record names,
    /// as the record spells it.
    pub(crate) reference: String,
    /// The commit that batch landed,
    /// which the branch already holds.
    pub(crate) landed: String,
    /// The index file the record names,
    /// which is not there any more.
    pub(crate) index: PathBuf,
    /// The record's own file,
    /// which the settlement renamed away.
    pub(crate) record: PathBuf,
}

/// What:
///  The worktree whose Git directory is `git_dir`,
///  or nothing when no file on disk says which one it is.
/// Why:
///   A settlement reads the configuration of the repository it settles a record of,
///  and the configuration stands at the worktree's top level.
///  A Git directory Git made for a worktree of its own is named `.git` and stands in that worktree,
///  and a linked worktree's Git directory stands under the common directory's `worktrees`
///  with a file named `gitdir` holding a path to the worktree's own `.git` file.
///  The checkout's file carries the `gitdir: ` prefix. Both files must agree.
///  Without that check a moved checkout could supply another worktree's settings.
///  In particular,
///  a Git directory made with `git init --separate-git-dir`,
///  and one whose back-pointer names something that is not a `.git` entry,
///  answer nothing,
///  and a record of such a repository is left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeOf(gitDir) // dirname(gitDir) for the main checkout, otherwise follow and verify both links
/// ```
pub(crate) fn worktree_of_the_git_directory(git_dir: &Path) -> Option<PathBuf> {
    if git_dir.file_name()
        == Some(std::ffi::OsStr::new(
            THE_NAME_A_GIT_DIRECTORY_HAS_IN_ITS_WORKTREE,
        ))
    {
        return git_dir.parent().map(Path::to_path_buf);
    }
    // What:
    //  A Vec<u8> owns the bytes returned by the read. A borrowed &[u8] needs a living owner
    //  and a fixed [u8; N] would need the length in advance. The question mark returns None on failure.
    // Why:
    //  The link can hold an arbitrary path. A missing or refused file gives no permission to settle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pointer = smallFileBytes(join(gitDir, 'gitdir')); if (!pointer) return undefined;
    // ```
    let pointer: Vec<u8> = small_file_bytes(git_dir.join("gitdir").as_path())?;
    // Borrow just the file name bytes, excluding Git's terminating line feed.
    let named = pointer.strip_suffix(b"\n").unwrap_or(pointer.as_slice());
    // An absolute path replaces the base. A relative one starts at the registration.
    let entry = git_dir.join(os_from_path_bytes(named));
    if !entry.ends_with(THE_NAME_A_GIT_DIRECTORY_HAS_IN_ITS_WORKTREE) {
        return None;
    }
    // Resolve relative components before reading the checkout's settings.
    let worktree = std::fs::canonicalize(entry.parent()?).ok()?;
    // Require a plain .git file and its own link back to this registration.
    let (target, linked) = dot_git_target(worktree.as_path())??;
    if !linked || std::fs::canonicalize(target).ok()? != std::fs::canonicalize(git_dir).ok()? {
        return None;
    }
    // Keep the verified checkout for the settings read and the log.
    return Some(worktree);
}

/// What:
///  Whether the place the record names still answers,
///  so that only the index file itself is gone.
/// Why:
///   A file that is not there is two states a person lives through differently:
///  an index file a command removed or a landing finished,
///  which nothing can install any more,
///  and an index file on a drive that is not mounted,
///  which comes back with the drive.
///  A place that answers settles the first;
///  the second is asked of the proof the service's own sweep uses for a worktree that is gone,
///  which keeps a place that may return and proves one that was deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeStillAnswers = index => existsSync(dirname(index)) || prove(index).kind === 'gone';
/// ```
fn the_place_still_answers_or_is_proven_gone(index: &Path) -> bool {
    if index.parent().is_some_and(Path::is_dir) {
        return true;
    }
    return matches!(prove(index, None, &the_mounts()), Proof::Gone(_));
}

/// What:
///  The commit the branch a record names holds,
///  or nothing when Git does not name one.
/// Why:
///   A ref that cannot be read proves nothing about the landing,
///  and a record is settled only on a branch Git answers for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// showRef(worktree, gitDir, ['--verify', '--hash', '--', reference])
/// ```
fn commit_of_reference(
    context: &GitContext,
    worktree: &Path,
    git_dir: &Path,
    reference: &str,
) -> Option<String> {
    // Exact lookup rejects revision expressions, short names and a same-named tag.
    if !reference.starts_with(HEADS_PREFIX) {
        return None;
    }
    let arguments = ["show-ref", "--verify", "--hash", "--", reference];
    let answered: GitOutput = run_git(
        context,
        &GitRequest::new(worktree, &arguments)
            .in_the_callers_repository(repository_selection::of_paths(git_dir, worktree)),
    )
    .ok()?;
    if !answered.succeeded() {
        return None;
    }
    // Keep a single full object name, even if the branch moves before the ancestry check.
    let named = String::from_utf8(answered.stdout).ok()?;
    let tip = named.trim();
    if !is_object_name(tip) {
        return None;
    }
    return Some(tip.to_owned());
}

/// What:
///  Whether the commit a record landed is an ancestor of the branch it names now,
///  which is what says the branch already holds that landing.
/// Why:
///  `git merge-base --is-ancestor` answers `0` for yes and `1` for no,
///  and any other status is a read that failed and never a no:
///  a record is settled only on the one answer that proves the landing is in the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAncestor(worktree, gitDir, landed, tip) // true only for status 0
/// ```
fn the_branch_holds_the_landing(
    context: &GitContext,
    worktree: &Path,
    git_dir: &Path,
    landed: &str,
    tip: &str,
) -> bool {
    // A replacement object can change a commit's apparent parents without delivering the landing.
    let arguments = [
        "--no-replace-objects",
        "merge-base",
        "--is-ancestor",
        landed,
        tip,
    ];
    let Ok(answered) = run_git(
        context,
        &GitRequest::new(worktree, &arguments)
            .in_the_callers_repository(repository_selection::of_paths(git_dir, worktree)),
    ) else {
        return false;
    };
    return answered.succeeded();
}

/// What:
///  Whether one record states a landing this repository has already delivered,
///  which is the whole of what a settlement acts on:
///  the index file the record names is not there,
///  the branch it names holds the commit it landed,
///  and that branch was read.
/// Why:
///   Every other state is one a command may still pay:
///  an index file that stands is settled by a command working in it,
///  a record whose landing the branch does not hold still owes that landing's update,
///  and a record whose branch cannot be read is one nothing here may speak for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delivered = (record) => !existsSync(record.index) && branchHoldsLanding(record) && commitOf(record.reference) !== undefined;
/// ```
fn delivered(
    context: &GitContext,
    worktree: &Path,
    git_dir: &Path,
    owed: &Owed,
) -> bool {
    if !index_entry_is_absent(owed.index.as_path()) || !is_object_name(owed.new.as_str()) {
        return false;
    }
    if !the_place_still_answers_or_is_proven_gone(owed.index.as_path()) {
        return false;
    }
    // Read the actual branch once. The landing must be a full name in that repository's format.
    let Some(tip) = commit_of_reference(context, worktree, git_dir, owed.reference.as_str()) else {
        return false;
    };
    return owed.new.len() == tip.len()
        && the_branch_holds_the_landing(
            context,
            worktree,
            git_dir,
            owed.new.as_str(),
            tip.as_str(),
        );
}

/// What:
///  Settles every owed index record of one worktree whose named index file is gone and whose
///  landing the branch it names already holds,
///  unless the repository's configuration keeps them,
///  and answers what it settled.
/// Why:
///   A checkout that moved and a worktree that disappeared after a landing leave records of an index
///  update nothing can install any more,
///  and until one is settled `git monochromatic-git-policy-cli doctor` names it after every landing
///  for as long as the person leaves it there (issue 6657).
///  Settling here keeps the rule that one program settles a record:
///  the commit service is the
///  program that installs index updates and settles their records,
///  and `doctor` only says what stands on disk.
///  Nothing is lost to a person by settling one:
///  the entries the record names are the branch's own,
///  since the branch holds the commit the landing made,
///  and no index file is left that could hold the update.
///  The rename is the one an ordinary landing makes,
///  so a kill between the two leaves either an owed record or none.
///  The configuration key `keepOrphanedOwedIndexRecords` keeps every record where it is,
///  for the person who wants the report to go on naming them,
///  and a configuration that cannot be loaded,
///  and a Git directory whose worktree no file on disk names,
///  settle nothing:
///  a setting nobody can read is no permission,
///  and a repository whose configuration stands elsewhere is not this one's to speak for.
///  A record that cannot be read is left alone,
///  because its batch number is all a settlement would have to go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleDeliveredOrphanedRecords(git, gitDir); // [DeliveredRecord]
/// ```
pub(crate) fn settle_delivered_orphaned_records(
    context: &GitContext,
    git_dir: &Path,
) -> Vec<DeliveredRecord> {
    // The read-only listing: a sweep that settles a delivered record writes nothing else, and says nothing about a record it
    //  cannot read, which the next commit's own repair names. A worktree that owes nothing, which is every worktree of a
    //  repository that lands and settles in one step, costs this one listing and no configuration read.
    let (records, _unreadable): (Vec<Owed>, Vec<(PathBuf, String)>) =
        records_and_unreadable_read_only(git_dir);
    if records.is_empty() {
        return Vec::new();
    }
    let Some(worktree) = worktree_of_the_git_directory(git_dir) else {
        return Vec::new();
    };
    let Ok(loaded) = load_repository_config(worktree.as_path()) else {
        return Vec::new();
    };
    if loaded.config.keep_orphaned_owed_index_records {
        return Vec::new();
    }
    let mut settled: Vec<DeliveredRecord> = Vec::new();
    for owed in records {
        if !delivered(context, worktree.as_path(), git_dir, &owed) {
            continue;
        }
        // An index can appear while Git reads the branch. Leave its update to the ordinary repair.
        if !index_entry_is_absent(owed.index.as_path()) || !mark_settled(git_dir, owed.seq) {
            continue;
        }
        settled.push(DeliveredRecord {
            repository: worktree.clone(),
            seq: owed.seq,
            reference: owed.reference,
            landed: owed.new,
            index: owed.index,
            record: path_of(git_dir, owed.seq),
        });
    }
    return settled;
}

//endregion

/// What:
///  What this commit does about a landed batch's owed index update,
/// or the stop that ends the command when the repair it decided on cannot be made.
/// Why:
///   The repair returns a reason,
/// and a commit that would otherwise record the content the landing replaced must not
///  be made:
/// the reason becomes the command's own message.
/// This is the whole of the wiring between two files,
/// so it is
///  asked here rather than inlined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// excludeOrStop(context, capture, indexes, mode, witness)
/// ```
pub fn exclude_or_stop(
    context: &GitContext,
    capture: &InvocationCapture,
    indexes: &CaptureIndexes,
    mode: TransactionMode,
    captured: &crate::the_background_commit_helper::landing_commits::service_land_start::IndexWitness,
) -> Result<(Vec<String>, Option<String>), TransactionStop> {
    let mut note: Option<String> = None;
    let repair: Result<Vec<String>, String> =
        crate::the_background_commit_helper::landing_commits::owed_index_repair::exclude_with_note(
            context,
            capture.layout.repository_root.as_path(),
            capture.layout.git_dir.as_path(),
            capture.layout.real_index_path.as_path(),
            match mode {
                TransactionMode::Index => Some(indexes.commit_index.as_path()),
                TransactionMode::ExplicitPath => None,
            },
            Some(indexes.captured_index.as_path()),
            captured,
            &mut note,
        );
    return match repair {
        Ok(excluded) => Ok((excluded, note)),
        Err(reason) => Err(crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::failed(reason)),
    };
}

/// The settlement's controls stay out of the release executable.
#[cfg(test)]
#[path = "owed_index_update_tests.rs"]
mod tests;

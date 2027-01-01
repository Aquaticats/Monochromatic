//! What:
//!  How a commit headed for the service notices that the content it prepared was removed from the repository before it
//!  landed:
//! the policy read that fails on a missing object,
//! the check of the request's objects after the service could not land it,
//! and the numbered phase markers a test uses to remove content at a chosen instant.
//! Why:
//!  A commit's blobs,
//! trees and commit object are unreferenced until the branch moves,
//! and `git gc --prune=now` deletes every unreferenced object at once.
//! The Git manual for `git gc` (the installed 2.56.0 manual and
//!  <https://git-scm.com/docs/git-gc>,
//! section NOTES,
//! checked 2026-11-01) says:
//! "when git gc runs concurrently with another process,
//! there is a risk of it deleting an object that the other process is using but hasn't created a reference to.
//!  This may just cause the other process to fail or may corrupt the repository if the other process later adds a
//!  reference to the deleted object",
//! and for the option itself:
//! "--prune=now prunes loose objects regardless of their age
//!  and increases the risk of corruption if another process is writing to the repository concurrently".
//! Git's own mitigation is the two-week grace of the default `--prune` date,
//! which `--prune=now` removes.
//! This commit path therefore says plainly what happened and what to do (`ClientFailure::ContentPruned`),
//! instead of showing a policy event for a machine or a failure of the service.
//! It does not prepare the commit again:
//! the bytes the command captured are what is gone,
//! and reading the worktree again would commit whatever it holds by then.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (contentWasRemoved(events) || preparedContentMissing(request)) fail(CONTENT_PRUNED);
//! ```

use super::service_pruned_tree_closures::tree_closures_missing;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_long_lived_cat_file_process::OBJECT_MISSING_PREFIX;
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{Change, CommitRequest};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    PhaseMarkerError,
    reach_transaction_phase,
};
use std::path::Path;
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// The layout of the captured invocation a request was prepared from.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::InvocationLayout;

/// Counts how often this process reached `ServiceStaged`,
/// which numbers the marker files of a commit prepared again.
static STAGED_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ServicePrepared`.
static PREPARED_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ServiceChangedPathsRead`,
/// which numbers the marker files of a change list read more than once.
static CHANGED_PATHS_READ_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ServiceTreeRead`,
/// which numbers the marker files of a tree read more than once.
static TREE_READ_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ServiceBuildStart`,
/// which numbers the marker files of a commit built again.
static BUILD_START_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ServiceSentBack`.
static SENT_BACK_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ShadowHanded`,
/// which numbers the marker files of a commit prepared again.
static SHADOW_HANDED_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ShadowBuilt`,
/// which numbers the marker files of a commit that builds again.
static SHADOW_BUILT_REACHED: AtomicU64 = AtomicU64::new(0);

/// Counts how often this process reached `ShadowReadable`,
/// which numbers the marker files of a commit that builds again.
static SHADOW_READABLE_REACHED: AtomicU64 = AtomicU64::new(0);

/// What:
///  Whether an event says the content to check was removed:
/// an engine failure that the content is unavailable,
/// naming a missing object.
/// Why:
///  `content_was_removed` asks it of every event of a check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRemovedContent = (event: PolicyEvent) => event.code === 'content-unavailable' && event.message.startsWith(OBJECT_MISSING_PREFIX);
/// ```
fn is_removed_content(event: &PolicyEvent) -> bool {
    return matches!(
        event,
        PolicyEvent::EngineFailure { code: EngineFailureCode::ContentUnavailable, message, .. } if message.starts_with(OBJECT_MISSING_PREFIX)
    );
}

/// What:
///  Whether a policy run stopped because an object it had to read is missing from the repository.
/// Why:
///   That is the instant a pruning `git gc` is seen from the policies;
/// preparing the commit again writes the content anew.
///   Other content failures (a Git that did not start,
/// an object of the wrong kind) are not this and keep their event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// events.some((event) => event.type === 'engine-failure' && event.message.startsWith(OBJECT_MISSING_PREFIX))
/// ```
pub fn content_was_removed(events: &[PolicyEvent]) -> bool {
    return events.iter().any(is_removed_content);
}

/// What:
///  Whether an object the request depends on (a blob it names,
/// the tree of an amend with everything below it,
/// the commit Git built) is gone from the object store the client wrote it to.
/// Why:
///   When the service cannot land a request it answers with a general failure;
/// whether the cause is removed content is something only the objects can say.
/// A store the in-process reader declines (a replace ref,
///  a reftable ref store) is asked of Git,
/// which is what the service's own answer was read against;
/// a decline taken as an answer reported removed content as present,
/// so the person met the service's general words instead of the plain ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesOf(request).some((name) => !objectStore.has(name))
/// ```
pub fn prepared_content_missing(
    git: &GitContext,
    repository: &Path,
    common_dir: &Path,
    objects_dir: &Path,
    object_format: &str,
    request: &CommitRequest,
) -> bool {
    // The format the captured text names, which is the one the objects are stored under.
    let format: ObjectFormat = ObjectFormat::from_name(object_format);
    let Some(database) = ObjectDatabase::open(common_dir, Some(objects_dir), format) else {
        let named: Vec<&str> = request
            .changes
            .iter()
            .filter_map(blob_of_change)
            .chain(request.tree.as_deref())
            .collect();
        // A question Git could not be asked says nothing about the content, so it is not an answer here.
        if crate::waiting_your_turn_to_change_git_files::asking_git_what_the_object_reader_would_not_answer::service_object_questions_left_to_git::objects_missing(
            git,
            repository,
            common_dir,
            named.as_slice(),
        ) == Some(true)
        {
            return true;
        }
        return match request.commit.as_deref() {
            Some(commit) => crate::waiting_your_turn_to_change_git_files::asking_git_what_the_object_reader_would_not_answer::service_object_questions_left_to_git::object_missing(
                git, repository, commit,
            ),
            None => false,
        };
    };
    let named = request
        .changes
        .iter()
        .filter_map(blob_of_change)
        .chain(request.tree.as_deref())
        .chain(request.commit.as_deref());
    for name in named {
        match from_hex(name.as_bytes(), format) {
            Some(bytes) if !database.contains(bytes.as_slice()) => return true,
            Some(_) | None => {}
        }
    }
    return match request.tree.as_deref() {
        Some(tree) => tree_closures_missing(&database, &[tree], format),
        None => false,
    };
}

/// What:
///  Whether the objects the request names are gone from the repository the capture wrote them to.
/// Why:
///   The service answers a request it cannot land with a general failure,
/// and removed content is the one such answer that must say what happened instead of naming the service;
/// the three locations it reads are the capture's,
/// so a caller asks this question and never assembles them itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (theObjectsItNamesAreGone(git, repository, request, layout)) fail(CONTENT_PRUNED);
/// ```
pub(crate) fn the_objects_it_names_are_gone(
    git: &GitContext,
    repository: &Path,
    request: &CommitRequest,
    layout: &InvocationLayout,
) -> bool {
    return prepared_content_missing(
        git,
        repository,
        layout.common_dir.as_path(),
        layout.object_directory.as_path(),
        layout.object_format.as_str(),
        request,
    );
}

/// What:
///  The blob a change names,
/// nothing for a deletion.
/// Why:
///  The objects a request depends on are its blobs,
/// its tree and its commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobOfChange = (change: Change) => change.blob ?? undefined;
/// ```
fn blob_of_change(change: &Change) -> Option<&str> {
    return change.blob.as_deref();
}

/// What:
///  Whether the loose object file of a name is in the objects directory.
/// Why:
///  A loose object needs no reader of the object store;
/// only the others are looked up in the packs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLoose = (objects: string, name: string) => name.length > 2 && existsSync(join(objects, name.slice(0, 2), name.slice(2)))
/// ```
fn is_loose(
    objects: &std::path::Path,
    name: &str,
) -> bool {
    return name.len() > 2 && objects.join(&name[..2]).join(&name[2..]).is_file();
}

/// What:
///  Whether any object the requests of a batch depend on is gone from the repository's object store.
/// Why:
///   The landing asks this before it imports anything or moves the branch:
/// `fast-import` dies on a missing blob and leaves a crash report in the Git directory,
/// and Git moves a branch to a commit whose objects are gone without looking.
/// Loose objects are found with one lookup each;
/// the packs are opened only when an object is not loose.
/// A store the in-process reader declines is asked of Git,
/// which is the question's owner;
/// a decline taken as an answer imported over missing content and left `fast_import_crash_<pid>` behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// requests.flatMap(namesOf).some((name) => !store.has(name))
/// ```
pub fn batch_content_missing(
    git: &GitContext,
    repository: &Path,
    common_dir: &Path,
    requests: &[&CommitRequest],
) -> bool {
    let objects: std::path::PathBuf = common_dir.join("objects");
    let mut absent: Vec<&str> = Vec::new();
    // The commits are asked apart from the objects: walking a commit walks its history, and presence of the commit
    //  object alone is what the reader answered.
    let mut commits: Vec<&str> = Vec::new();
    // An embedded tree is walked whether or not its own object is loose, so a request with one always needs the walk.
    let mut trees: Vec<&str> = Vec::new();
    for request in requests {
        for name in request
            .changes
            .iter()
            .filter_map(blob_of_change)
            .chain(request.tree.as_deref())
        {
            if !is_loose(objects.as_path(), name) {
                absent.push(name);
            }
        }
        if let Some(commit) = request.commit.as_deref()
            && !is_loose(objects.as_path(), commit)
        {
            commits.push(commit);
        }
        if let Some(tree) = request.tree.as_deref() {
            trees.push(tree);
        }
    }
    let Some(sample) = absent.first().or(commits.first()).or(trees.first()) else {
        return false;
    };
    let format: ObjectFormat = if sample.len() == ObjectFormat::Sha256.hex_length() {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    let Some(database) = ObjectDatabase::open(common_dir, None, format) else {
        // A declined reader: Git answers both questions, presence and what the trees hold.
        // Each question is asked even when another could not be: a start that failed says nothing about the content,
        //  and the caller's old answer is only kept when no question answered.
        return crate::waiting_your_turn_to_change_git_files::asking_git_what_the_object_reader_would_not_answer::service_object_questions_left_to_git::objects_missing(
            git,
            repository,
            common_dir,
            absent.as_slice(),
        ) == Some(true)
            || crate::waiting_your_turn_to_change_git_files::asking_git_what_the_object_reader_would_not_answer::service_object_questions_left_to_git::objects_missing(
                git,
                repository,
                common_dir,
                trees.as_slice(),
            ) == Some(true)
            || crate::waiting_your_turn_to_change_git_files::asking_git_what_the_object_reader_would_not_answer::service_object_questions_left_to_git::built_commits_missing(
                git,
                repository,
                commits.as_slice(),
            );
    };
    for name in &absent {
        if let Some(bytes) = from_hex(name.as_bytes(), format)
            && !database.contains(bytes.as_slice())
        {
            return true;
        }
    }
    for name in &commits {
        if let Some(bytes) = from_hex(name.as_bytes(), format)
            && !database.contains(bytes.as_slice())
        {
            return true;
        }
    }
    return tree_closures_missing(&database, &trees, format);
}

/// What:
///  Reaches a service-commit phase marker,
/// numbering the files by how often this process reached the phase.
/// Why:
///   A commit prepared again reaches each phase again,
/// and a test that removes content at the phase must be able to answer each time separately (`<phase>-<n>.reached`,
/// `<phase>-<n>.release`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reachServicePhase('service-staged')
/// ```
pub fn reach_service_phase(phase: Phase) -> Result<(), PhaseMarkerError> {
    // One counter per phase, so a number always counts the arrivals at that phase and nothing else.
    let counter: &AtomicU64 = match phase {
        Phase::ServiceStaged => &STAGED_REACHED,
        Phase::ServiceChangedPathsRead => &CHANGED_PATHS_READ_REACHED,
        Phase::ServiceTreeRead => &TREE_READ_REACHED,
        Phase::ServiceBuildStart => &BUILD_START_REACHED,
        Phase::ServiceSentBack => &SENT_BACK_REACHED,
        Phase::ShadowHanded => &SHADOW_HANDED_REACHED,
        Phase::ShadowBuilt => &SHADOW_BUILT_REACHED,
        Phase::ShadowReadable => &SHADOW_READABLE_REACHED,
        Phase::MergeCarried
        | Phase::MergeClearIndex
        | Phase::MergeClearFile
        | Phase::MergeCleared
        | Phase::MergeIntent
        | Phase::MergeApplied
        | Phase::MergeBeforeNativeGit
        | Phase::MergeBeforeRetryStateRead
        | Phase::MergeCarryIndex
        | Phase::MergeCarryFile
        | Phase::MergeCarriedBack
        | Phase::ServicePrepared
        | Phase::MergeStopPrepared
        | Phase::MergeStopClaimed
        | Phase::MergeStopLocked
        | Phase::MergeStopMade
        | Phase::MergeStopBeforeIndex
        | Phase::MergeStopAfterIndex
        | Phase::KeptReferencesListed
        | Phase::PushRecordWritten
        | Phase::MergePushOwed
        | Phase::MergeRecordRemoved
        | Phase::MergeSavedRecordWritten
        | Phase::MergeSavedMadeAgainMade
        | Phase::MergeRecoveryPlanned
        | Phase::MergeRecoveryLockSeen
        | Phase::MergeRecoveryInstalled
        | Phase::ZfsSlotRecordBeforeEnd
        | Phase::OriginSnapshotBeforeClaim
        | Phase::OriginSnapshotBeforeAct
        | Phase::PlainRemovalRecorded
        | Phase::PlainRemovalRenamed
        | Phase::PlainRemovalDeleting => &PREPARED_REACHED,
    };
    let number: u64 = counter.fetch_add(1, Ordering::SeqCst) + 1;
    return reach_transaction_phase(phase, Some(number));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_pruned_tests.rs"]
mod tests;

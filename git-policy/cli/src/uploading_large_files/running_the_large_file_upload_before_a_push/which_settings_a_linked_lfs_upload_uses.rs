//! What:
//!  Keep Git LFS on the settings of the linked checkout throughout a service upload.
//! Why:
//!  Git LFS reads `.lfsconfig` from the working tree,
//!  the index or HEAD,
//!  in that order.
//!  A branch switch in the main checkout can change all of those between children.
//!  Give every child the same private file or keep the original checkout.
//!  A security profile can let this program read the private file and refuse it to Git,
//!  so Git reads it once before any upload depends on it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const upload = await privateUploadSettings(linked, common) ?? linked;
//! ```

use super::where_a_service_transfer_starts::independent_lfs_config;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::small_file_bytes;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{PushGit, run_query, run_query_awaiting};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::{
    private_scratch_places::prepare_user_scratch,
    saving_private_files::write_exclusive_scratch,
    tree_held_by_a_live_process::{ClaimOnAMadeTree, claim_a_made_tree},
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
use std::ffi::OsString;

/// An LFS working file must be present even when it is intentionally empty.
const SETTINGS: &str = ".lfsconfig";

/// The child reads this directory until its last transfer exits.
/// Its claim also protects it from a sweep after a clock change.
pub(super) struct UploadCheckout {
    /// The real repository remains in the common Git directory.
    pub(super) git: PushGit,
    /// Drop the temporary directory while the claim still belongs to us.
    _directory: tempfile::TempDir,
    /// A service in another process may sweep abandoned directories.
    _claim: ClaimOnAMadeTree,
}

/// A missing file is different from an empty one until the fallback checks finish.
enum WorkingFile {
    /// The same ordinary file in both places.
    Present(Vec<u8>),
    /// The linked index and HEAD still need checking.
    Missing,
}

/// Uncertain,
/// non-regular or different files retain their original checkout.
fn working_file(repo: &RepoLayout) -> Option<WorkingFile> {
    let first = repo.worktree_root.join(SETTINGS);
    let second = repo.common_dir.parent()?.join(SETTINGS);
    match (
        std::fs::symlink_metadata(&first),
        std::fs::symlink_metadata(&second),
    ) {
        (Err(left), Err(right))
            if left.kind() == std::io::ErrorKind::NotFound
                && right.kind() == std::io::ErrorKind::NotFound =>
        {
            return Some(WorkingFile::Missing);
        }
        (Ok(left), Ok(right)) if left.is_file() && right.is_file() && left.len() == right.len() => {
            let bytes = small_file_bytes(&first)?;
            if independent_lfs_config(&bytes) && small_file_bytes(&second).as_ref() == Some(&bytes)
            {
                return Some(WorkingFile::Present(bytes));
            }
            return None;
        }
        _ => return None,
    }
}

/// Query the literal file,
/// including unmerged stages or a file missing from the index.
fn index_query() -> Vec<OsString> {
    return ["ls-files", "--stage", "--", SETTINGS]
        .into_iter()
        .map(OsString::from)
        .collect();
}

/// HEAD can still supply the file after a staged deletion.
fn head_query() -> Vec<OsString> {
    return ["ls-tree", "HEAD", "--", SETTINGS]
        .into_iter()
        .map(OsString::from)
        .collect();
}

/// A failed lookup never proves absence.
fn absent(answer: &QueryOutput) -> bool {
    return answer.code == Some(0) && answer.stdout.is_empty();
}

/// A separate checkout containing only the settings keeps Git LFS from falling through
/// to another worktree's index or commit.
/// The private parent is already swept for abandoned files.
fn pin(
    mut git: PushGit,
    bytes: &[u8],
) -> Option<UploadCheckout> {
    let private = prepare_user_scratch(&git.environment, SCRATCH_PLACES).ok()?;
    let directory = tempfile::tempdir_in(private).ok()?;
    let claim = claim_a_made_tree(directory.path().to_path_buf()).ok()?;
    if matches!(claim, ClaimOnAMadeTree::TheVolumeCannotSay(_)) {
        return None;
    }
    write_exclusive_scratch(&directory.path().join(SETTINGS), bytes).ok()?;
    let overlay = [(
        OsString::from("GIT_WORK_TREE"),
        directory.path().as_os_str().to_owned(),
    )];
    git.environment = environment_with_overlay(&git.environment, &overlay);
    return Some(UploadCheckout {
        git,
        _directory: directory,
        _claim: claim,
    });
}

/// Ask for the private file the way Git LFS does.
/// Git LFS goes on without the settings when this read fails,
/// and then uploads to an address it made up from the remote's name.
/// The answers this program gives without starting Git leave out `--file`,
/// so a real Git child always does the reading.
/// Only the names come back,
/// because a value can hold a password.
fn private_file_query(checkout: &UploadCheckout) -> Vec<OsString> {
    let mut query: Vec<OsString> = [
        "config",
        "--includes",
        "--name-only",
        "--null",
        "--list",
        "--file",
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    query.push(checkout._directory.path().join(SETTINGS).into_os_string());
    return query;
}

/// Settings may be empty,
/// so only the exit code says whether Git read them.
fn git_read_it(answer: &QueryOutput) -> bool {
    return answer.code == Some(0);
}

/// Dropping a refused copy removes its folder,
/// and the upload stays in the linked checkout.
fn keep_if_git_reads_it(checkout: UploadCheckout) -> Option<UploadCheckout> {
    let answer = run_query(&checkout.git, &private_file_query(&checkout)).ok()?;
    return git_read_it(&answer).then_some(checkout);
}

/// Prepare a checkout only when a child will run and the Git transport can already move.
pub(super) fn pin_upload(
    linked: &PushGit,
    candidate: Option<&PushGit>,
    location: Option<&RepoLayout>,
) -> Option<UploadCheckout> {
    let stable = candidate?;
    match working_file(location?)? {
        WorkingFile::Present(bytes) => return keep_if_git_reads_it(pin(stable.clone(), &bytes)?),
        WorkingFile::Missing => {
            if !absent(&run_query(linked, &index_query()).ok()?)
                || !absent(&run_query(linked, &head_query()).ok()?)
            {
                return None;
            }
            return keep_if_git_reads_it(pin(stable.clone(), &[])?);
        }
    }
}

/// The service uses its bounded queries and keeps filesystem operations off the runtime.
pub(super) async fn pin_upload_awaiting(
    linked: &PushGit,
    candidate: Option<&PushGit>,
    location: Option<&RepoLayout>,
) -> Option<UploadCheckout> {
    let stable = candidate?.clone();
    let repo = location?.clone();
    let settings = run_blocking_job_within_the_budget(move || return working_file(&repo))
        .await
        .ok()??;
    let bytes = match settings {
        WorkingFile::Present(contents) => contents,
        WorkingFile::Missing => {
            let index = index_query();
            let head = head_query();
            let (staged, committed) = tokio::join!(
                run_query_awaiting(linked, &index),
                run_query_awaiting(linked, &head),
            );
            if !absent(&staged.ok()?) || !absent(&committed.ok()?) {
                return None;
            }
            Vec::new()
        }
    };
    let checkout = run_blocking_job_within_the_budget(move || return pin(stable, &bytes))
        .await
        .ok()??;
    let query = private_file_query(&checkout);
    if let Ok(answer) = run_query_awaiting(&checkout.git, &query).await
        && git_read_it(&answer)
    {
        return Some(checkout);
    }
    // Removing the refused copy touches the disk,
    // so it leaves the runtime's threads too.
    // A failed removal is left to the sweep of abandoned scratch folders.
    run_blocking_job_within_the_budget(move || drop(checkout))
        .await
        .ok()?;
    return None;
}

/// Verify both the ordinary and asynchronous upload choices through Git.
#[cfg(test)]
#[path = "which_settings_a_linked_lfs_upload_uses_tests.rs"]
mod tests;

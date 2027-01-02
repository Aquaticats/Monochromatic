//! What:
//!  Keeps the repository's one index of the functions on `main` up to date after a landing:
//!  builds it anew from Git's tree when there is none or it cannot be read,
//!  and otherwise brings it forward over the files that differ from the commit it names.
//! Why:
//!  A commit that brings a copied function must find the older place quickly,
//!  and searching every tracked file at every commit is too slow.
//!  The index reads Git's objects and never a worktree's files,
//!  gives way at idle I/O priority,
//!  holds no lock,
//!  and publishes whole new bytes in one rename so a killed service leaves the old index or none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const update = updateTheFunctionsIndexOfMain(context, repository, gitDir);
//! ```

/// The idle I/O priority guard that makes the update give way to every other step of the service.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::idle_io_priority::LoweredIoPriority;
/// The validated Git object name.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::parse_object_id;
/// The store that lists a commit's trees and reads many blobs through one Git process.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::owner_of_candidate_versions::CandidateStore;
/// The raw diff records and their change kind.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::{
    CandidateChange,
    CandidateRecord,
};
/// The reading and publishing steps of the index.
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_functions_index_files::{
    build_fresh,
    changed_records,
    commit_is_known,
    language_of_indexed_path,
    main_commit,
    publish_index_file,
    read_functions_files,
    rooted_at,
};
/// The index operations the copied-functions crate publishes.
use monochromatic_copied_functions::open_index;
/// The folder name the service keeps its repository files in.
use monochromatic_waits_logs_and_checksums::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
/// The reader of the index file that turns a link or pipe away.
use monochromatic_waits_logs_and_checksums::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// The Git context,
/// request and output the real runner takes.
use monochromatic_waits_logs_and_checksums::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The largest file the wrapper reads whole,
/// used for the index file's own read bound.
use monochromatic_waits_logs_and_checksums::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES;
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The file name of the repository's index of the functions on `main`,
/// inside the wrapper's data folder under the common Git directory.
pub(crate) const FUNCTIONS_INDEX_FILE: &str = "functions-index";

/// What:
///  What one run of the index update came to.
/// Why:
///  The service logs how much work the update did,
///  and controls check that a later landing read only the changed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FunctionsIndexUpdate = { rebuilt: boolean; changedFiles: number; filesRead: number; sourceBytesRead: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FunctionsIndexUpdate {
    /// Whether the index was built from the whole tree instead of brought forward.
    pub(crate) rebuilt: bool,
    /// How many source paths differed from the indexed commit,
    ///  or how many were indexed in a rebuild.
    pub(crate) changed_files: usize,
    /// How many source blobs were read.
    pub(crate) files_read: usize,
    /// How many bytes of source blobs were read from Git.
    pub(crate) source_bytes_read: u64,
}

/// What:
///  An update that found the index already at `main` and wrote nothing.
/// Why:
///  The service runs upkeep after every landing of every branch in the main checkout,
///  and most of them left `main` where it stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unchanged = { rebuilt: false, changedFiles: 0, filesRead: 0, sourceBytesRead: 0 };
/// ```
fn unchanged() -> FunctionsIndexUpdate {
    return FunctionsIndexUpdate {
        rebuilt: false,
        changed_files: 0,
        files_read: 0,
        source_bytes_read: 0,
    };
}

/// What:
///  The index file's path for a repository whose common Git directory is `common_dir`.
/// Why:
///  The service of the main checkout and the commit path both name this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indexFile = (commonDir) => join(commonDir, 'monochromatic-git-policy-cli', 'functions-index');
/// ```
pub(crate) fn index_file_path(common_dir: &Path) -> PathBuf {
    return common_dir
        .join(DATA_FOLDER.current)
        .join(FUNCTIONS_INDEX_FILE);
}

/// What:
///  Brings the repository's one functions index up to date with `refs/heads/main`.
/// Why:
///  The service of the main checkout runs this after a landing;
///  a first time or an unreadable index or one whose commit Git does not know is built anew,
///  and otherwise only the files that differ from the indexed commit are read.
///
/// # Errors
/// A Git command or the index write failed with a message naming it.
pub(crate) fn update_the_functions_index_of_main(
    context: &GitContext,
    repository: &Path,
    git_dir: &Path,
) -> Result<FunctionsIndexUpdate, String> {
    let common_dir: PathBuf =
        monochromatic_waits_logs_and_checksums::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of(git_dir);
    let index_path: PathBuf = index_file_path(common_dir.as_path());
    let rooted: GitContext = rooted_at(context, repository);
    let Some(main) = main_commit(&rooted, repository)? else {
        return Ok(unchanged());
    };
    let existing: Option<Vec<u8>> =
        match read_plain_file(index_path.as_path(), MAX_FIXED_BYTES as u64) {
            Ok(bytes) => Some(bytes),
            Err(_unreadable) => None,
        };
    let mut store: CandidateStore = CandidateStore::new(
        rooted.real_git.as_path(),
        rooted.global_prefix.as_slice(),
        rooted.overlay.as_slice(),
    );
    if let Some(bytes) = existing.as_deref()
        && let Ok(mut index) = open_index(bytes)
    {
        let old_bytes: Vec<u8> = index.commit().to_vec();
        if old_bytes == main.as_str().as_bytes() {
            return Ok(unchanged());
        }
        if let Some(old_commit) = parse_object_id(old_bytes.as_slice())
            && commit_is_known(&rooted, repository, &old_commit)?
        {
            let records: Vec<CandidateRecord> = changed_records(&mut store, &old_commit, &main)?;
            let mut removed_paths: Vec<Vec<u8>> = Vec::new();
            let mut to_read: Vec<CandidateRecord> = Vec::new();
            for record in records {
                if language_of_indexed_path(record.path.as_slice()).is_none() {
                    continue;
                }
                if record.change == CandidateChange::Deleted {
                    removed_paths.push(record.path);
                } else {
                    to_read.push(record);
                }
            }
            let changed_files: usize = to_read.len() + removed_paths.len();
            let (files, files_read, source_bytes_read) = read_functions_files(&mut store, to_read)?;
            if let Ok(new_bytes) = index.bring_forward(
                files.as_slice(),
                removed_paths.as_slice(),
                main.as_str().as_bytes(),
            ) {
                publish_index_file(index_path.as_path(), new_bytes.as_slice())?;
                return Ok(FunctionsIndexUpdate {
                    rebuilt: false,
                    changed_files,
                    files_read,
                    source_bytes_read,
                });
            }
        }
    }
    let (new_bytes, count, files_read, source_bytes_read) = build_fresh(&mut store, &main)?;
    publish_index_file(index_path.as_path(), new_bytes.as_slice())?;
    return Ok(FunctionsIndexUpdate {
        rebuilt: true,
        changed_files: count,
        files_read,
        source_bytes_read,
    });
}

/// What:
///  The update as one job at idle I/O priority on a thread no runtime owns,
///  taking its owned folders from the service's upkeep.
/// Why:
///  The upkeep runs on a task of the service's runtime,
///  and a thread of the blocking pool still carries that runtime,
///  so a Git wait the index starts would refuse to run inside it;
///  a thread of its own runs those waits and gives way to the rest of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const updateInAJob = ([context, repository, gitDir]) => new Promise((resolve, reject) => {
///   const worker = spawn(() => { using quiet = LoweredIoPriority.lower(); resolve(updateTheFunctionsIndexOfMain(context, repository, gitDir)); });
///   worker.on('error', reject);
/// });
/// ```
pub(crate) fn update_the_functions_index_in_a_job(
    folders: (GitContext, PathBuf, PathBuf)
) -> Result<FunctionsIndexUpdate, String> {
    let started = std::thread::Builder::new()
        .name(String::from("functions-index"))
        .spawn(move || {
            let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
            let (context, repository, git_dir) = folders;
            return update_the_functions_index_of_main(
                &context,
                repository.as_path(),
                git_dir.as_path(),
            );
        });
    let worker = match started {
        Ok(worker) => worker,
        Err(error) => {
            return Err(format!(
                "the system refused a thread for the functions index of main: {error}"
            ));
        }
    };
    return match worker.join() {
        Ok(result) => result,
        Err(_) => Err(String::from(
            "the thread of the functions index of main ended without an answer",
        )),
    };
}

/// Controls of the functions index of main stay out of the release executable.
#[cfg(test)]
#[path = "service_work_functions_index_tests.rs"]
mod tests;

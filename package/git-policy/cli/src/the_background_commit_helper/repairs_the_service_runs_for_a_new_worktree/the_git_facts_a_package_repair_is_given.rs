//! What:
//!  The Git facts a package repair is given by its caller:
//! the directories of the worktree's tracked `Cargo.toml` files,
//! and the repository's common Git directory.
//! Why:
//!  The repair library runs no Git of its own:
//! its caller asks Git for the manifest folders before it calls and hands the answer in,
//! and hands in the ask for the common directory,
//! which the repair makes at most once and only where it reads it
//! (`CommonDirectoryAskedAtMostOnce`),
//! so the repair depends on no module of this program
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! "The repair is given the manifest folders").
//! Both facts are read here rather than in the repair
//! because both are Git's answer,
//! and the blocking job the manifest reading needs is this program's.
//! A caller asks for a fact only where the repair reads it:
//! an add whose repair answers before it reads one,
//! such as `git worktree add --no-checkout`,
//! starts no Git process here at all,
//! and hands the request no answer for a fact nothing reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manifests = await manifestDirectories(git, destination);
//! const common = await commonDirectory(git, destination);
//! ```

// Whether one byte is the NUL byte that ends each path of `git ls-files -z`.
// `&u8` borrows the byte,
// as `split` hands it over.
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

/// The refusal a job of the blocking pool answers with.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
/// The runner that does a blocking job on the pool or in this thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
/// Entering the runtime,
/// for the synchronous face beside each awaited one.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// The Git child awaited on the runtime.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// The real Git and one request it runs.
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// A borrowed and an owned filesystem path.
use std::path::{
    Path,
    PathBuf,
};

/// The file name Cargo gives a package's or a workspace's manifest.
/// The repair holds its own copy of the name (`package_repair_cargo_workspaces::MANIFEST`),
/// because a library of its own owns no fact of this program.
const MANIFEST_FILE_NAME: &str = "Cargo.toml";

/// What:
///  The directories of the tracked `Cargo.toml` files in one `git ls-files -z` listing.
/// Why:
///   The two faces of the listing differ only in how they wait for Git,
/// so the reading of its output is one code,
/// and a path is a directory only when the file it names is still on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoriesOfTheListing(listing: Uint8Array, destination: string): string[];
/// ```
fn directories_of_the_listing(
    listing: &[u8],
    destination: &Path,
) -> Vec<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let mut directories: Vec<PathBuf> = Vec::new();
    for entry in listing.split(is_nul_byte) {
        if entry.is_empty() {
            continue;
        }
        let path: PathBuf = destination.join(std::ffi::OsStr::from_bytes(entry));
        let is_manifest: bool = match path.file_name() {
            Some(name) => name == MANIFEST_FILE_NAME,
            None => false,
        };
        if !(is_manifest && path.is_file()) {
            continue;
        }
        if let Some(parent) = path.parent() {
            directories.push(parent.to_path_buf());
        }
    }
    directories.sort();
    directories.dedup();
    return directories;
}

/// What:
///  `directories_of_the_listing` for the state a job of the blocking pool owns.
/// Why:
///  A job reads only what it was handed,
/// so the listing and the worktree travel together as owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoriesInAJob([listing, destination]: [Uint8Array, string]): string[];
/// ```
fn directories_in_a_job((listing, destination): (Vec<u8>, PathBuf)) -> Vec<PathBuf> {
    return directories_of_the_listing(listing.as_slice(), destination.as_path());
}

/// What:
///  The directories of the tracked manifests,
/// as a job of the process's blocking pool.
/// Why:
///  Whether a listed path is a regular file is a storage question,
/// and the task that polls the three repairs must never ask it:
/// a filesystem that stopped answering would then stop the pnpm repair's quiet window and its ceiling with it.
/// A refusal from the system runs the same reading in turn,
/// under a place of the process's bound on blocking jobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directories = await directoriesOfTheListingWithinTheBudget(listing, destination);
/// ```
async fn directories_of_the_listing_within_the_budget(
    listing: Vec<u8>,
    destination: &Path,
) -> Result<Vec<PathBuf>, BlockingJobError> {
    return run_a_job_or_in_turn((listing, destination.to_path_buf()), directories_in_a_job).await;
}

/// What:
///  The directories of the worktree's tracked `Cargo.toml` files,
/// with the Git child awaited on the runtime.
/// Why:
///   Git knows which manifests belong to the checkout,
/// so no walk reads `node_modules` or build output,
/// and a task of the runtime cannot enter that runtime to run one (`RuntimeError::Nested`).
/// The listing is what the new worktree's index holds,
/// so the in-process reader answers these words from that index and starts no Git
/// (`the_answers_about_the_index_and_the_working_tree.rs`,
/// `manifest_listing`);
/// Git is started where the reader declines,
/// such as under a global option or an index shape it does not know.
/// The question each listed path answers (is it a regular file) is asked as a job of the blocking pool,
/// so no filesystem of the worktree can hold the task's other waits open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function manifestDirectoriesAwaiting(git: GitContext, destination: string): Promise<string[]>;
/// ```
pub(crate) async fn manifest_directories_awaiting(
    git: &GitContext,
    destination: &Path,
) -> Result<Vec<PathBuf>, String> {
    // `--full-name` names every manifest from the top of the worktree, which is how each name is joined to the
    // destination, so a caller whose `-C` moved Git below the top is still answered `sub/Cargo.toml`.
    // The pattern is the wrapper's own pathspec, so no mode the caller set reaches it: under literal mode it would
    // match nothing, case-insensitive matching would widen it, and two glob modes at once make Git refuse the
    // listing and fail the repair.
    let listing: GitRequest = own_pathspecs(GitRequest::new(
        destination,
        &["ls-files", "-z", "--full-name", "--", "*Cargo.toml"],
    ));
    let output = match run_git_awaiting(git, &listing).await {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "git could not list the tracked manifests ({error})"
            ));
        }
    };
    if !output.succeeded() {
        return Err(format!(
            "git could not list the tracked manifests: {}",
            output.error_text()
        ));
    }
    return match directories_of_the_listing_within_the_budget(output.stdout, destination).await {
        Ok(directories) => Ok(directories),
        // No directory was learned, and the reason is the person's to read.
        Err(refusal) => Err(format!(
            "the tracked manifests could not be read ({refusal})"
        )),
    };
}

/// What:
///  `manifest_directories_awaiting` for a caller that is not a task of the runtime.
/// Why:
///   Both callers of a package repair are synchronous commands,
/// and a task of the runtime refuses the entering this face makes:
/// a synchronous caller asks for this one,
/// and the awaiting face is what a task would use instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestDirectories(git: GitContext, destination: string): string[];
/// ```
pub(crate) fn manifest_directories(
    git: &GitContext,
    destination: &Path,
) -> Result<Vec<PathBuf>, String> {
    return match run_on_runtime(manifest_directories_awaiting(git, destination)) {
        Ok(listed) => listed,
        Err(refusal) => Err(format!(
            "the tracked manifests could not be listed ({refusal})"
        )),
    };
}

/// What:
///  The repository's common Git directory,
/// as Git names it for a worktree,
/// with the child awaited on the runtime.
/// Why:
///  A prewarm record lives where the repository's service drains its work,
/// and `is_acceptable` refuses a record whose Git directory is not the one it was read from,
/// so the common directory is asked of Git rather than assembled from paths.
/// `--path-format=absolute` answers an absolute path even when Git's answer is relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commonDirectoryAwaiting(git, destination): Promise<string>;
/// ```
pub(crate) async fn common_directory_awaiting(
    git: &GitContext,
    destination: &Path,
) -> Result<PathBuf, String> {
    let request: GitRequest = GitRequest::new(
        destination,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let output = match run_git_awaiting(git, &request).await {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "git could not name the repository's common directory ({error})"
            ));
        }
    };
    if !output.succeeded() {
        return Err(format!(
            "git could not name the repository's common directory: {}",
            output.error_text()
        ));
    }
    let named: &[u8] = without_the_terminator(output.stdout.as_slice());
    return if named.is_empty() {
        Err(String::from(
            "git named no common directory for the worktree",
        ))
    } else {
        Ok(path_of_the_answer(named))
    };
}

/// What:
///  One answer of Git without the single line feed it ends a path with.
/// Why:
///   Exactly one line feed is the terminator;
/// a pathname that ends in a space is that pathname and keeps it.
///  Git ends the common directory with one line feed;
/// every other byte is the path's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.endsWith('\n') ? bytes.slice(0, -1) : bytes
/// ```
fn without_the_terminator(answer: &[u8]) -> &[u8] {
    return match answer.strip_suffix(b"\n".as_slice()) {
        Some(body) => body,
        None => answer,
    };
}

/// What:
///  A pathname from the bytes Git printed for it.
/// Why:
///   A pathname is a byte string here,
/// so a directory whose name is not UTF-8 is named exactly as Git named it.
///  It is written in this file rather than read from `hooks_path_values`
/// because the folder that holds `hooks_path_values` is no folder this one uses today,
/// so reading it would add a use inside a loop the allow list tolerates,
/// and a tolerated loop may only lose uses (`layout-allow-list/folder-rule.txt`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes); // Node pathnames are byte strings
/// ```
fn path_of_the_answer(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    return PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
}

/// What:
///  One answer to an ask for a repository's common Git directory,
///  pinned and boxed so the ask is `'static`.
/// Why:
///  The boxed ask below returns this shape,
///  and naming it once keeps `clippy::type_complexity` satisfied without a lint suppression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommonDirectoryAnswer = Promise<Result<PathBuf, string>>;
/// ```
type CommonDirectoryAnswer =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<PathBuf, String>> + Send>>;

/// What:
///  Box one ask for a repository's common Git directory.
/// Why:
///  `CommonDirectoryAskedAtMostOnce::of` takes a boxed callable,
///  and this names a `'static` bound
///  where callers pass closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxedCommonDirectoryAsk(ask: () => Promise<Path>): () => Promise<Path> {
///   return ask;
/// }
/// ```
pub(crate) fn boxed_common_directory_ask<Ask>(
    ask: Ask
) -> Box<dyn Fn() -> CommonDirectoryAnswer + Send + Sync>
where
    Ask: Fn() -> CommonDirectoryAnswer + Send + Sync + 'static,
{
    return Box::new(ask);
}

/// The repair of a new worktree's own controls,
/// every one of whose scenes hands the repair the facts this file answers,
/// so they stand with the program's read of them and not in the library:
/// a file the placement data places in `fix-packages-after-copying-a-folder` may name no program file.
#[cfg(test)]
#[path = "the_repairs_a_new_worktree_gets_tests.rs"]
pub(crate) mod the_repairs_a_new_worktree_gets_tests;

/// The controls of the two listings below and the common directory above,
/// which a package repair is given by the program and never reads itself.
#[cfg(test)]
#[path = "the_manifest_folders_a_repair_is_given_tests.rs"]
mod the_manifest_folders_a_repair_is_given_tests;

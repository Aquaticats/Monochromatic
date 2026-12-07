//! What:
//!  The Git facts a package repair is given by its caller:
//! the directories of the worktree's tracked `Cargo.toml` files,
//! and the repository's common Git directory.
//! Why:
//!  The repair library runs no Git of its own:
//! its caller asks Git for these two facts before it calls,
//! and hands the answers in,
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
//! The manifest folders are listed before the repair is called,
//! because one answer serves the whole repair;
//! the common directory travels as `CommonDirectoryAskedAtMostOnce`,
//! which a repair asks the first time one of its readers uses the directory,
//! so an add whose repair reads none starts no Git process for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manifests = await manifestDirectories(git, destination);
//! const common = new CommonDirectoryAskedAtMostOnce(git, destination);
//! ```

/// The refusal a job of the blocking pool answers with.
use crate::blocking_job::BlockingJobError;
/// The runner that does a blocking job on the pool or in this thread.
use crate::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
/// Entering the runtime,
/// for the synchronous face beside each awaited one.
use crate::lazy_runtime::run_on_runtime;
/// The real Git and one request it runs.
use crate::transaction_git::{
    GitContext,
    GitRequest,
};
/// The Git child awaited on the runtime.
use crate::transaction_git_awaiting::run_git_awaiting;
/// A borrowed and an owned filesystem path.
use std::path::{
    Path,
    PathBuf,
};

/// The file name Cargo gives a package's or a workspace's manifest.
/// The repair holds its own copy of the name (`package_repair_cargo_workspaces::MANIFEST`),
/// because a library of its own owns no fact of this program.
const MANIFEST_FILE_NAME: &str = "Cargo.toml";

/// Whether one byte is the NUL byte that ends each path of `git ls-files -z`.
/// `&u8` borrows the byte,
/// as `split` hands it over.
fn is_nul_byte(byte: &u8) -> bool {
    return *byte == 0;
}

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
    let listing: GitRequest = GitRequest::new(
        destination,
        &["ls-files", "-z", "--full-name", "--", "*Cargo.toml"],
    )
    .own_pathspecs();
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
///  The repository's common Git directory,
///  as the one value a package repair is given for it,
///  asked of Git the first time a reader of the repair asks and answered from that one answer every time after.
/// Why:
///   A repair reads this fact in two places only:
/// the Cargo lane, once the worktree has manifests and the `cargo` program is on the search path,
/// and the relink hand-over, once a tool is needed.
/// A caller that asked before the repair started therefore cost every ordinary add one Git process,
/// in series before the repair's lanes, that nothing read.
///  It is published because it is a field's type of `RepairRequest`,
/// which a caller outside this crate builds to hand `repair_copied_folder` its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommonDirectoryAskedAtMostOnce { #asked?: Promise<string>; async named(): Promise<string> { return (this.#asked ??= askGit()); } }
/// ```
pub struct CommonDirectoryAskedAtMostOnce {
    /// What:
    ///  The real Git and the variables every child of this program receives.
    /// Why:
    ///  The ask is one child of Git, and this value outlives the arguments of the command that made it.
    git: GitContext,
    /// What:
    ///  The worktree the question is asked about, as this value's own path.
    /// Why:
    ///  A path borrowed from the caller would tie this value to the caller's frame,
    /// and the repair's waits are awaited on the runtime after that frame may end.
    destination: PathBuf,
    /// What:
    ///  The one answer, or the words that say why Git named none,
    /// held in a cell two lanes of one repair may await together.
    /// Why:
    ///  The Cargo repair and the relink hand-over run beside each other,
    /// so both may ask, and this cell makes the second wait for the first answer rather than start a second Git.
    asked: tokio::sync::OnceCell<Result<PathBuf, String>>,
}

impl CommonDirectoryAskedAtMostOnce {
    /// What:
    ///  The value for one worktree, made before anything is asked of Git.
    /// Why:
    ///  The caller of a repair builds it where the add's other facts are gathered,
    /// and it starts no process until a reader asks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const common = new CommonDirectoryAskedAtMostOnce(git, destination);
    /// ```
    pub fn of(
        git: &GitContext,
        destination: &Path,
    ) -> CommonDirectoryAskedAtMostOnce {
        // What: `clone` copies the real Git's path and the variables every child receives, so this value owns them;
        //       `to_path_buf` copies the path for the same reason, and `new` makes the cell that holds no answer yet.
        // Why:  the repair's waits outlive the caller's frame, and the cell is what keeps the ask to one.
        return CommonDirectoryAskedAtMostOnce {
            git: git.clone(),
            destination: destination.to_path_buf(),
            asked: tokio::sync::OnceCell::new(),
        };
    }

    /// What:
    ///  The repository's common Git directory,
    ///  asked of Git the first time this is read and answered from that one answer every time after.
    /// Why:
    ///  An add whose repair never uses the directory starts no Git process for it,
    /// and an add whose two lanes both use it pays one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async named(): Promise<string> { return (this.#asked ??= await askGit()); }
    /// ```
    pub(crate) async fn named(&self) -> Result<PathBuf, String> {
        // What: `get_or_init` asks Git with the closure below only while the cell holds no answer, and hands every
        //       caller a borrow of the one answer the cell keeps; the `async` block is the wait that ask makes.
        // Why:  the two lanes of one repair meet here, and one Git process answers both.
        let answer: &Result<PathBuf, String> = self
            .asked
            .get_or_init(|| {
                return async {
                    return common_directory_awaiting(&self.git, self.destination.as_path()).await;
                };
            })
            .await;
        // What: `clone` hands the reader its own copy of the answer the cell keeps, a `PathBuf` or the words.
        // Why:  the borrow ends with this call, and the repair owns what it goes on to use.
        return answer.clone();
    }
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

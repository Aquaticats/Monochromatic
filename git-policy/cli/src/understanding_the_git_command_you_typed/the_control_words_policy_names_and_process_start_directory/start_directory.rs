//! What:
//!  The directory a command was started in,
//!  read from the process where the command begins
//!  and handed to the code that needs it.
//! Why:
//!  The current directory belongs to the whole process,
//!  and a test runner runs a crate's tests as threads of one process,
//!  so a library read of it answers with whatever directory another test happens to have moved the process to,
//!  or with one that test has already deleted.
//!  One read where the command starts makes that answer an input,
//!  so a caller that starts somewhere else says so
//!  and no caller changes the directory of anyone else.
//!  The command's entry does that read;
//!  six other places of the release executable still read the process's directory themselves
//!  (`StartDirectory::read_from_the_process` names them),
//!  which is why the source guard forbids a test to change it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const start: StartDirectory = StartDirectory.readFromTheProcess();
//! ```

/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The directory the process was started in,
///  or the operating system's own words for why there is none.
/// Why:
///  Every reader of the current directory asks the same question but answers a missing one differently:
///  a path with no answer,
///  a fallback of its own,
///  or a refusal that names the reason.
///  Carrying both outcomes lets each reader keep the answer it always gave,
///  and lets a caller that was told where to start say so without a read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartDirectory = { path: string } | { unreadable: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StartDirectory {
    /// The directory,
    ///  or the reason there is none.
    outcome: Result<PathBuf, String>,
}

impl StartDirectory {
    /// What:
    ///  Read the directory this process was started in,
    ///  once,
    ///  where the command begins.
    /// Why:
    ///   The command's entry reads it here,
    ///  and the code that needs it takes that one answer as an input,
    ///  so no caller has to read the process's directory again and no test moves it.
    ///  Six places of the release executable still read it themselves,
    ///  which this type does not serve yet:
    ///  `the_commit_command/running_the_typed_push_upload_on_the_persons_own_terminal/lfs_interactive.rs`,
    ///  `extra_working_folders_for_one_project/clearing_the_locks_before_a_fetch_or_push_goes_to_git/forwarded_lock_notice.rs`,
    ///  `saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discard_audit.rs`,
    ///  `running_the_real_git_program/answering_questions_without_starting_git/answers_to_the_wrappers_own_git_queries.rs`,
    ///  `reading_what_git_saved_on_disk/finding_the_git_folders/disk_and_directory_facts.rs` and
    ///  `reading_what_git_saved_on_disk/finding_the_git_folders/git_folder_roots.rs`.
    ///  A test that changed the process's directory would still be seen by those,
    ///  which is what the source guard against changing it exists for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// StartDirectory.readFromTheProcess() // { path: process.cwd() }
    /// ```
    pub fn read_from_the_process() -> StartDirectory {
        let outcome: Result<PathBuf, String> = match std::env::current_dir() {
            Ok(path) => Ok(path),
            Err(error) => Err(error.to_string()),
        };
        return StartDirectory {
            outcome,
        };
    }

    /// What:
    ///  The directory a caller names as the place this command starts in.
    /// Why:
    ///   A test starts the code under test in a fixture of its own,
    ///  and a management command that was told where to work names that directory,
    ///  so neither reads nor changes the directory of the process it runs in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// StartDirectory.at(fixture) // { path: fixture }
    /// ```
    pub fn at(directory: &Path) -> StartDirectory {
        return StartDirectory {
            outcome: Ok(directory.to_path_buf()),
        };
    }

    /// What:
    ///  No directory at all,
    ///  as when a caller knows of none.
    /// Why:
    ///   A caller that was given nothing must not fall back to the process's directory,
    ///  which is the answer this type exists to stop reading;
    ///  every reader then takes its own "no directory" ending.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// StartDirectory.unknown() // { unreadable: 'the caller named no directory' }
    /// ```
    pub fn unknown() -> StartDirectory {
        return StartDirectory {
            outcome: Err(String::from(
                "the caller named no directory the command starts in",
            )),
        };
    }

    /// What:
    ///  The directory,
    ///  or nothing when there is none.
    /// Why:
    ///   Most readers use an absent directory as "this answer cannot be worked out";
    ///  `Option` is that ending.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const path = 'path' in start ? start.path : undefined;
    /// ```
    pub fn path(&self) -> Option<&Path> {
        return self.outcome.as_deref().ok();
    }

    /// What:
    ///  The two outcomes this type holds,
    ///  as the values a library file may carry them as:
    ///  the directory,
    ///  or the operating system's own words for why there is none.
    /// Why:
    ///   A library may name no file of the program,
    ///  so a request that travels into one carries the two outcomes as `PathBuf` and `String`,
    ///  and the program converts the one read here rather than reading the process's directory a second time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start.intoOutcome() // { path } | { unreadable }
    /// ```
    pub(crate) fn into_outcome(self) -> Result<PathBuf, String> {
        return self.outcome;
    }

    /// What:
    ///  Why there is no directory,
    ///  in the operating system's own words,
    ///  or nothing when there is one.
    /// Why:
    ///   A refusal that names the reason is the only thing a person can act on,
    ///  and readers that refuse say the reason they were given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const reason = 'unreadable' in start ? start.unreadable : undefined;
    /// ```
    pub fn reason(&self) -> Option<&str> {
        return self.outcome.as_ref().err().map(String::as_str);
    }
}

/// The two outcomes and the two callers' answers stay out of the release executable.
#[cfg(test)]
#[path = "start_directory_tests.rs"]
mod tests;

/// The controls of finding a program on the person's search path,
/// every one of which hands the lookup a directory of this file's own read.
#[cfg(test)]
#[path = "a_program_is_found_where_the_start_directory_points_tests.rs"]
mod a_program_is_found_where_the_start_directory_points_tests;

/// The pnpm repair's controls,
/// every one of whose scenes names the directory the repair was started in,
/// so they stand with the program's own read of it and not in the library:
/// a file the placement data places in `fix-packages-after-copying-a-folder` may name no program file.
#[cfg(test)]
#[path = "the_pnpm_repair_of_a_worktree_that_starts_there_tests.rs"]
mod the_pnpm_repair_of_a_worktree_that_starts_there_tests;

/// The toolchain repair's controls,
/// every one of whose scenes names the directory the repair was started in,
/// so they stand with the program's own read of it and not in the library.
#[cfg(test)]
#[path = "the_toolchain_repair_of_a_worktree_that_starts_there_tests.rs"]
mod the_toolchain_repair_of_a_worktree_that_starts_there_tests;

//! What:
//!  Every name this program answers to or keeps on disk,
//! as a pair:
//! the name of this release and the name an earlier
//!  release used before the program became `monochromatic-git-policy-cli`.
//! Why:
//!  The owner renamed the program,
//! its command word,
//! its settings file and the folders and files it keeps inside the Git
//!  directory (`doc/planning/git-policy-cli-program-rename.md`).
//! An older install,
//! a settings file in a repository that has
//!  not been renamed and a folder an older release wrote must all keep working,
//! so each place that reads or writes one of these names takes the pair from here and never spells either half itself.
//!  The prefix a commit's scratch tree is made under stands here with the program's other names,
//!  and reaches the sweep through the names this program hands it
//!  (`SCRATCH_PLACES` below,
//!  `ScratchPlaceNames`):
//!  a library that spelled the program's own name could not stand beside another program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const PROGRAM = { current: 'monochromatic-git-policy-cli', earlier: 'cli-git-native' } as const;
//! ```

/// What:
///  The borrowed and owned filesystem path types.
///  `Path` borrows a path a caller owns (its sibling `PathBuf` owns one),
///  and `PathBuf` owns the joined path this function returns.
/// Why:
///  The index path joins the caller's common Git directory with the program's data folder and file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One renamed name:
///  the spelling this release writes and the spelling an earlier release wrote.
///  `&'static str` is text compiled into the executable.
/// Why:
///   Reading code needs both spellings,
///  and writing code needs only the current one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenamedName = { readonly current: string; readonly earlier: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RenamedName {
    /// The spelling this release writes.
    pub current: &'static str,
    /// The spelling an earlier release wrote,
    ///  still accepted for reading.
    pub earlier: &'static str,
}

/// The executable's file name,
///  which is the crate's name.
pub const PROGRAM: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli",
    earlier: "cli-git-native",
};

/// The word after `git` that the wrapper answers itself,
///  as in `git monochromatic-git-policy-cli doctor`.
pub const COMMAND_WORD: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli",
    earlier: "cli-git",
};

/// The settings file at a repository's top level.
pub const SETTINGS_FILE: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli.config.jsonc",
    earlier: "cli-git.config.jsonc",
};

/// The prefix of the wrapper's own lines on standard error,
///  and the name its messages call it by.
pub const MESSAGE_PREFIX: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli",
    earlier: "cli-git",
};

/// The folder inside a Git directory that holds the saved copies,
///  notices,
///  work records,
///  removal snapshots and the standards-review log.
pub const DATA_FOLDER: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli",
    earlier: "cli-git",
};

/// What:
///  The file name of the repository's one index of the functions on `main`,
///  inside the program's data folder under the common Git directory.
///  `&str` borrows the compiled-in text (its sibling `String` owns a copy).
/// Why:
///  The service that writes the index and the commit path that reads it name one file and never spell its name
///  apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FUNCTIONS_INDEX_FILE = 'functions-index';
/// ```
pub const FUNCTIONS_INDEX_FILE: &str = "functions-index";

/// What:
///  The path of the repository's one functions index,
///  below `common_dir` in the program's data folder.
///  `PathBuf` owns the returned path because its caller keeps it past this call.
/// Why:
///  The commit service writes this one file and the commit path reads exactly this place,
///  and both ask this function where it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const functionsIndexPath = (commonDir: string): string => join(commonDir, DATA_FOLDER.current, FUNCTIONS_INDEX_FILE);
/// ```
pub fn functions_index_path(common_dir: &Path) -> PathBuf {
    return common_dir
        .join(DATA_FOLDER.current)
        .join(FUNCTIONS_INDEX_FILE);
}

/// The log of discarded conflict sides and their prunes,
///  inside the common Git directory.
pub const DISCARD_AUDIT_LOG: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-audit.jsonl",
    earlier: "cli-git-audit.jsonl",
};

/// The log of where the time of each commit went,
///  inside the common Git directory.
pub const COMMIT_TIMING_LOG: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-commit-timing.jsonl",
    earlier: "cli-git-commit-timing.jsonl",
};

/// The log of where the time of each `git worktree add` went,
///  inside the common Git directory.
pub const WORKTREE_ADD_TIMING_LOG: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-worktree-add-timing.jsonl",
    earlier: "cli-git-worktree-add-timing.jsonl",
};

/// The log of what each worktree removal printed in full,
/// inside the common Git directory.
/// This release is the first to keep one,
/// so it has no earlier spelling.
pub(crate) const WORKTREE_REMOVAL_LOG: &str = "monochromatic-git-policy-cli-worktree-removal.log";

/// The log of what triggered each automatic push,
///  inside the common Git directory.
pub const PUSH_TRIGGER_LOG: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-push-trigger.jsonl",
    earlier: "cli-git-push-trigger.jsonl",
};

/// The records of a merge that was started and not yet concluded,
///  inside a Git directory.
pub const MERGE_INTENT_FOLDER: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-merges",
    earlier: "cli-git-merges",
};

/// The folder of ignored-state copy records,
///  inside the common Git directory.
pub const WORKTREE_COPY_RECORD_FOLDER: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-worktree-copy",
    earlier: "cli-git-worktree-copy",
};

/// The folder inside a Git directory that holds the repository scratch:
///  short-lived private files that a command makes and a later preparation sweeps once they are stale.
pub const REPOSITORY_SCRATCH: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli-scratch",
    earlier: "cli-git-scratch",
};

/// The folder inside a Git common directory that holds the finished shadows a commit can take instead of making one.
///  It sits beside the repository scratch directory,
/// not inside it,
///  because a member is standing state the owner asked for and not scratch:
///  the check that a commit leaves no scratch behind must keep meaning what it says.
///  This release is the first to keep one,
///  so it has no earlier spelling.
pub const SHADOW_POOL_FOLDER: &str = "monochromatic-git-policy-cli-shadow-pool";

/// The folder inside a Git common directory that holds the finished shadows the resident service drew
/// out of the pool ahead of the commits that ask for one.
///  It sits beside the pool's folder and never inside it:
///  a claim takes a member by renaming it out of the pool,
///  and the removal of a removed worktree takes the pool's folder out of its name with one rename before anything
///  of it is deleted,
///  while a drawn tree is used where it stands and must be left alone while a commit holds it.
///  This release is the first to keep one,
///  so it has no earlier spelling.
pub const SHADOW_DRAWN_FOLDER: &str = "monochromatic-git-policy-cli-shadow-drawn";

/// The prefix of a commit's scratch directory:
///  the private indexes Git's scratch repository is built from,
///  kept inside the repository scratch directory.
pub const SERVICE_SCRATCH_PREFIX: &str = "monochromatic-git-policy-cli-service-";

/// The end of the name an entry of an earlier folder takes when the current folder holds an entry of the same name,
///  so that both are kept (`standards-review-shadow.md` and `standards-review-shadow.md.from-earlier-release`).
pub const KEPT_BESIDE_SUFFIX: &str = ".from-earlier-release";

/// The commit service's units and sockets,
///  by the name `systemd` knows them as.
pub const SERVICE_UNIT: RenamedName = RenamedName {
    current: "monochromatic-git-policy-cli",
    earlier: "cli-git",
};

/// What:
///  The names the scratch places are made under,
///  in the spelling this release writes and in the earlier spelling a sweep still collects.
/// Why:
///  The scratch location library reads no program name of its own,
///  so every caller that keeps scratch passes this value
///  (`saving_files_so_a_crash_leaves_no_half_file/private_scratch_places.rs`,
///  `ScratchPlaceNames`):
///  the state folder and the word this program's sentences begin with are its own name,
///  the two repository folders are the pair below,
///  and the prefix a commit's tree inside the repository folder is named with is this program's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_PLACES = { stateFolder: PROGRAM.current, messagePrefix: MESSAGE_PREFIX.current, repositoryFolder: REPOSITORY_SCRATCH.current, earlierRepositoryFolder: REPOSITORY_SCRATCH.earlier, commitTreePrefix: SERVICE_SCRATCH_PREFIX };
/// ```
pub const SCRATCH_PLACES: crate::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::ScratchPlaceNames<'static> =
    crate::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::ScratchPlaceNames {
        state_folder: PROGRAM.current,
        message_prefix: MESSAGE_PREFIX.current,
        repository_folder: REPOSITORY_SCRATCH.current,
        earlier_repository_folder: REPOSITORY_SCRATCH.earlier,
        commit_tree_prefix: SERVICE_SCRATCH_PREFIX,
    };

/// Controls for the old and new wrapper names.
#[cfg(test)]
#[path = "wrapper_names_old_and_new_tests.rs"]
mod tests;

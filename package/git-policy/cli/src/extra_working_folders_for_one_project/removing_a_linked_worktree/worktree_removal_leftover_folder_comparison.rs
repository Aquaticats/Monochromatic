//! What:
//!  Whether a leftover folder holds only files main ignores or files equal to main.
//! Why:
//!  The owner's rule removes a leftover folder only when every file in it is covered by main's ignore
//!  rules or holds the same bytes main holds at the same path.
//!  The comparison never follows a symlink,
//!  keeps the whole folder for a mount point,
//!  subvolume,
//!  nested repository or a process working inside,
//!  and refuses a file whose bytes or kind differ from main.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = whyTheLeftoverFolderStays({ context, commonDir, procRoot }, target, age); // string | undefined
//! ```

/// Import the Git setup and its request/answer types.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the bounded process walk that says whether anything works in the folder.
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside::process_working_inside;
/// Import the read-only boundary look that refuses mounts and subvolumes.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_around_look::{
    BoundaryLook,
    look_for_boundaries,
};
/// Import the mount/subvolume boundary type.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
/// Import the descriptor-root open that refuses links among ancestors.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// Import the long-lived object reader that compares main's blob bytes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_long_lived_cat_file_process::{
    ObjectReader,
    start_object_reader,
};
/// Import main's file map and ignore-rule materialization.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_main_rules::{
    MainRules,
    TempIgnoreRules,
    materialize_ignore_rules,
    read_main_rules,
};
/// Import the directory walk and chunk comparison steps.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder_files::{
    Directory,
    PendingEntry,
    compare_chunk,
    visit_directory,
};
/// Import the chunk size one ignore query receives.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE;
/// Import owned OS strings for entry names.
use std::ffi::OsString;
/// Import File for held directory descriptors.
use std::fs::File;
/// Import borrowed paths.
use std::path::Path;
/// Import the folder age.
use std::time::Duration;

/// What:
///  Where one comparison looks and what it compares against.
/// Why:
///  The Git setup reads main and the rules,
///  the common directory owns the repository,
///  and the process table is the machine's for the service and a fixture's for a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftoverLook<'a> = { context: &'a GitContext; commonDir: &'a Path; procRoot: &'a Path };
/// ```
pub(crate) struct LeftoverLook<'a> {
    /// The Git setup every query runs in.
    pub(crate) context: &'a GitContext,
    /// The repository's common Git directory.
    pub(crate) common_dir: &'a Path,
    /// The process table to read.
    pub(crate) proc_root: &'a Path,
}

/// What:
///  Why the leftover folder may not be removed now,
///  or nothing when every file in it is ignored by main's rules or equals main.
/// Why:
///  The service keeps a folder on any reason this answers,
///  and leaves it exactly as it was found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyTheLeftoverFolderStays(look: LeftoverLook, target: string, age?: Duration): string | undefined
/// ```
pub(crate) fn why_the_leftover_folder_stays(
    look: &LeftoverLook<'_>,
    target: &Path,
    age: Option<Duration>,
) -> Option<String> {
    // What: whether any process works inside the folder.
    // Why: a process's working folder or open file in the tree must keep it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const working = processWorkingInside(target, join(target, '.git'), procRoot, age);
    // ```
    if let Some(working) =
        process_working_inside(target, target.join(".git").as_path(), look.proc_root, age)
    {
        return Some(working.why());
    }
    // What: the open handle of the folder itself.
    // Why: every later step stays below this descriptor and follows no link.
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = openRoot(target);
    // ```
    let root: File = match open_root(target) {
        Ok(held) => held,
        Err(error) => {
            return Some(format!(
                "the folder cannot be opened without following a link ({error})"
            ));
        }
    };
    // What: every mount point and subvolume below the folder.
    // Why: a boundary anywhere below it keeps the whole folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundaries = lookForBoundaries(root, target);
    // ```
    let boundaries: BoundaryLook = look_for_boundaries(&root, target);
    if let Some(reason) = boundaries.unreadable {
        return Some(format!(
            "nothing proves no volume lies below the folder, so nothing is removed: {reason}"
        ));
    }
    if let Some(found) = boundaries.found.first() {
        return Some(volume_words(found));
    }
    // What: main's files and ignore rules.
    // Why: the comparison needs both before a path can be judged.
    // In TS you'd write (pseudocode):
    // ```ts
    // const rules = readMainRules(context, commonDir);
    // ```
    let rules: MainRules = match read_main_rules(look.context, look.common_dir) {
        Ok(read) => read,
        Err(reason) => {
            return Some(format!(
                "the files and ignore rules of main cannot be read, so nothing is removed: {reason}"
            ));
        }
    };
    // What: the temporary work tree holding main's ignore rules.
    // Why: Git reads only those rules and none from the leftover folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // const temp = materializeIgnoreRules(commonDir, rules);
    // ```
    let temp: TempIgnoreRules = match materialize_ignore_rules(look.common_dir, &rules) {
        Ok(made) => made,
        Err(reason) => {
            return Some(format!(
                "main's ignore rules cannot be put where Git reads them, so nothing is removed: {reason}"
            ));
        }
    };
    // What: the object reader that reads main's blob bytes by object name.
    // Why: one long-lived process reads every compared file without starting Git per file.
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = startObjectReader(context.realGit, ['--git-dir', commonDir], context.overlay);
    // ```
    let prefix: Vec<OsString> = vec![
        OsString::from("--git-dir"),
        look.common_dir.as_os_str().to_owned(),
    ];
    let mut reader: ObjectReader = match start_object_reader(
        look.context.real_git.as_path(),
        prefix.as_slice(),
        look.context.overlay.as_slice(),
    ) {
        Ok(started) => started,
        Err(error) => {
            return Some(format!(
                "the object reader of main cannot be started, so nothing is removed: {}",
                error.message
            ));
        }
    };
    // What: the first reason the walk finds, or nothing when every file passed.
    // Why: one failing entry is enough to keep the whole folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // let reason: string | undefined;
    // ```
    let mut reason: Option<String> = None;
    // What: the directories still to visit.
    // Why: a stack walks an arbitrarily deep tree without recursion.
    // In TS you'd write (pseudocode):
    // ```ts
    // const stack = [{ directory: root, relative: Buffer.alloc(0) }];
    // ```
    let mut stack: Vec<Directory> = vec![Directory {
        directory: root.try_clone().unwrap_or(root),
        relative: Vec::new(),
    }];
    // What: entries not yet sent to an ignore query.
    // Why: one Git process judges at most one chunk of names.
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending: PendingEntry[] = [];
    // ```
    let mut pending: Vec<PendingEntry> = Vec::new();
    while let Some(current) = stack.pop() {
        reason = visit_directory(target, &current, &mut pending, &mut stack);
        if reason.is_some() {
            return reason;
        }
        while pending.len() >= PATHSPEC_CHUNK_SIZE && reason.is_none() {
            let chunk: Vec<PendingEntry> = pending.drain(..PATHSPEC_CHUNK_SIZE).collect();
            reason = compare_chunk(
                look.context,
                look.common_dir,
                target,
                &rules,
                &temp,
                &mut reader,
                chunk,
            );
        }
        if reason.is_some() {
            return reason;
        }
    }
    if !pending.is_empty() {
        reason = compare_chunk(
            look.context,
            look.common_dir,
            target,
            &rules,
            &temp,
            &mut reader,
            pending,
        );
    }
    return reason;
}

/// What:
///  The words for one mount point or subvolume found inside the folder.
/// Why:
///  The report names the boundary and says the folder stays for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumeWords(found: Boundary): string
/// ```
fn volume_words(found: &Boundary) -> String {
    return format!(
        "{} is a {} below it, so the folder stays",
        found.path.display(),
        found.what
    );
}

//! What:
//!  Whether a leftover folder holds only files main ignores or files equal to main,
//!  and what the look found to record for a later command.
//! Why:
//!  The owner's rule removes a leftover folder only when every file in it is covered by main's ignore
//!  rules or holds the same bytes main holds at the same path,
//!  and a path main holds is always compared with main even when an ignore rule also covers it.
//!  The comparison never follows a symlink,
//!  keeps the whole folder for a mount point,
//!  subvolume,
//!  nested repository or a process working inside,
//!  and refuses a file whose bytes or kind differ from main.
//!  Its answer carries the commit of `main` and the entry that kept the folder,
//!  so a later command asks only that entry whether a new look is owed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = lookAtLeftoverFolder({ context, commonDir, procRoot }, target);
//! ```

/// Import the Git setup and its request/answer types.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the bounded process walk that says whether anything works in the folder.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::processes_working_inside_a_folder::worktree_process_inside::process_working_inside;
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
/// Import main's file map,
/// its commit resolver and ignore-rule materialization.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_main_rules::{
    MainRules,
    TempIgnoreRules,
    main_commit,
    materialize_ignore_rules,
    read_main_rules_for,
};
/// Import the proof's blocker type and its stamp helper.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::{
    LeftoverBlocker,
    stamp_of_relative,
};
/// Import the directory walk and chunk comparison steps.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder_entry::PendingEntry;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder_files::{
    ChunkBlocker,
    Directory,
    compare_chunk,
    visit_directory,
};
/// Import the chunk size one ignore query receives.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE;
/// Import owned OS strings for entry names.
use std::ffi::OsString;
/// Import File for held directory descriptors.
use std::fs::File;
/// Import raw path bytes for a boundary blocker.
use std::os::unix::ffi::OsStrExt;
/// Import borrowed paths.
use std::path::Path;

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
///  Everything one look answers:
///  the commit of `main` it compared with,
///  the entry that kept the folder when one did,
///  and the words saying why the folder stays or nothing when it may be removed.
/// Why:
///  The service records the commit and the entry in the proof so a later command knows whether a new look is owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LookResult = { main: string | undefined; blocker: Blocker | undefined; why: string | undefined };
/// ```
pub(crate) struct LeftoverLookResult {
    /// The commit of `main` this look resolved,
    /// as lowercase hexadecimal text,
    /// or nothing when `main` could not be resolved.
    pub(crate) main: Option<String>,
    /// The entry that kept the folder when one entry did.
    pub(crate) blocker: Option<LeftoverBlocker>,
    /// The words saying why the folder stays,
    /// or nothing when every file passed.
    pub(crate) why: Option<String>,
    /// The complete list of processes that kept the folder,
    /// when processes kept it,
    /// for the service's log.
    pub(crate) complete: Option<String>,
}

/// What:
///  An answer that keeps the folder.
/// Why:
///  One constructor keeps the commit,
///  blocker and words together for every reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kept(main, why, blocker): LookResult
/// ```
fn kept(
    main: Option<String>,
    why: String,
    blocker: Option<LeftoverBlocker>,
) -> LeftoverLookResult {
    return LeftoverLookResult {
        main,
        blocker,
        why: Some(why),
        complete: None,
    };
}

/// What:
///  The proof blocker of one chunk blocker,
///  with the entry's current stamp.
/// Why:
///  A later command compares this stamp with one `lstat` of that same relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockerOf(target: string, block: ChunkBlocker): Blocker
/// ```
fn blocker_of(
    target: &Path,
    block: ChunkBlocker,
) -> LeftoverBlocker {
    let stamp: String = stamp_of_relative(target, block.relative.as_slice()).unwrap_or_default();
    return LeftoverBlocker {
        relative: block.relative,
        stamp,
    };
}

/// What:
///  The proof blocker of one volume below the folder,
///  when its path lies below the folder.
/// Why:
///  A boundary that went allows another look,
///  while a process or an unreadable look has no one entry to ask about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundaryBlocker(target: string, found: Boundary): Blocker | undefined
/// ```
fn boundary_blocker(
    target: &Path,
    found: &Boundary,
) -> Option<LeftoverBlocker> {
    let relative: &Path = found.path.strip_prefix(target).ok()?;
    let bytes: Vec<u8> = relative.as_os_str().as_bytes().to_vec();
    let stamp: String = stamp_of_relative(target, bytes.as_slice()).unwrap_or_default();
    return Some(LeftoverBlocker {
        relative: bytes,
        stamp,
    });
}

/// What:
///  Everything one look of a leftover folder answers.
/// Why:
///  The service keeps the folder on any reason this answers,
///  leaves it exactly as it was found,
///  and records what another look would have to see change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtLeftoverFolder(look: LeftoverLook, target: string): LookResult
/// ```
pub(crate) fn look_at_leftover_folder(
    look: &LeftoverLook<'_>,
    target: &Path,
) -> LeftoverLookResult {
    // What: the commit main names now, or the reason it cannot be resolved.
    // Why: every kept answer records this commit so an unchanged main does not queue another look.
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = mainCommit(context, commonDir); const main = resolved?.toString();
    // ```
    let resolved = main_commit(look.context, look.common_dir);
    let main_text: Option<String> = match resolved.as_ref() {
        Ok(found) => Some(found.as_str().to_owned()),
        Err(_missing) => None,
    };
    if crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_work::waits_for_the_chromapm_worker(target) {
        return kept(
            main_text,
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_work::chromapm_worker_refusal_sentence(),
            None,
        );
    }
    // What: whether any process works inside the folder.
    // Why: a process's working folder or open file in the tree must keep it,
    // and a process table that cannot be read keeps it until a later pass.
    // In TS you'd write (pseudocode):
    // ```ts
    // const working = processWorkingInside(target, join(target, '.git'), look.procRoot);
    // ```
    match process_working_inside(target, target.join(".git").as_path(), look.proc_root) {
        Ok(Some(working)) => {
            return LeftoverLookResult {
                main: main_text,
                blocker: None,
                why: Some(working.why()),
                complete: Some(working.all_named()),
            };
        }
        Ok(None) => {}
        Err(reason) => return kept(main_text, reason, None),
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
            return kept(
                main_text,
                format!("the folder cannot be opened without following a link ({error})"),
                None,
            );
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
        return kept(
            main_text,
            format!(
                "nothing proves no volume lies below the folder, so nothing is removed: {reason}"
            ),
            None,
        );
    }
    if let Some(found) = boundaries.found.first() {
        return kept(
            main_text,
            volume_words(found),
            boundary_blocker(target, found),
        );
    }
    // What: main's files and ignore rules for the commit resolved above.
    // Why: the comparison needs both before a path can be judged.
    // In TS you'd write (pseudocode):
    // ```ts
    // const rules = readMainRulesFor(context, commonDir, resolved);
    // ```
    let rules: MainRules = match resolved {
        Ok(commit) => match read_main_rules_for(look.context, look.common_dir, &commit) {
            Ok(read) => read,
            Err(reason) => {
                return kept(
                    main_text,
                    format!(
                        "the files and ignore rules of main cannot be read, so nothing is removed: {reason}"
                    ),
                    None,
                );
            }
        },
        Err(reason) => {
            return kept(
                main_text,
                format!(
                    "the files and ignore rules of main cannot be read, so nothing is removed: {reason}"
                ),
                None,
            );
        }
    };
    let compared_main: Option<String> = Some(rules.commit.clone());
    // What: the temporary work tree holding main's ignore rules.
    // Why: Git reads only those rules and none from the leftover folder.
    // In TS you'd write (pseudocode):
    // ```ts
    // const temp = materializeIgnoreRules(commonDir, rules);
    // ```
    let temp: TempIgnoreRules = match materialize_ignore_rules(look.common_dir, &rules) {
        Ok(made) => made,
        Err(reason) => {
            return kept(
                compared_main,
                format!(
                    "main's ignore rules cannot be put where Git reads them, so nothing is removed: {reason}"
                ),
                None,
            );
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
            return kept(
                compared_main,
                format!(
                    "the object reader of main cannot be started, so nothing is removed: {}",
                    error.message
                ),
                None,
            );
        }
    };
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
        if let Some(block) = visit_directory(target, &current, &mut pending, &mut stack) {
            let why: String = block.why.clone();
            let main: Option<String> = compared_main.clone();
            return kept(main, why, Some(blocker_of(target, block)));
        }
        while pending.len() >= PATHSPEC_CHUNK_SIZE {
            let chunk: Vec<PendingEntry> = pending.drain(..PATHSPEC_CHUNK_SIZE).collect();
            if let Some(block) = compare_chunk(
                look.context,
                look.common_dir,
                target,
                &rules,
                &temp,
                &mut reader,
                chunk,
            ) {
                let why: String = block.why.clone();
                let main: Option<String> = compared_main.clone();
                return kept(main, why, Some(blocker_of(target, block)));
            }
        }
    }
    if !pending.is_empty()
        && let Some(block) = compare_chunk(
            look.context,
            look.common_dir,
            target,
            &rules,
            &temp,
            &mut reader,
            pending,
        )
    {
        let why: String = block.why.clone();
        let blocker: Option<LeftoverBlocker> = if block.relative.is_empty() {
            None
        } else {
            Some(blocker_of(target, block))
        };
        return kept(compared_main, why, blocker);
    }
    return LeftoverLookResult {
        main: compared_main,
        blocker: None,
        why: None,
        complete: None,
    };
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

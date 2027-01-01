//! What:
//!  Which roots and paths a stage leaves out:
//!  the registered worktrees nested strictly under the source,
//!  the stage container itself,
//!  and any path through a private stage or a snapshot the wrapper made ahead.
//! Why:
//!  A nested worktree holds another checkout's state and a private stage holds another copy's,
//! so neither is ever staged,
//!  and a snapshot the ignored state of one new worktree carried would be a second copy of the source inside a worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const exclusions = sourceExclusions({ sourceRoot, registeredRoots, stageContainer });
//! if (namesPrivateStage(repositoryPath) || liesWithinAny(path, exclusions)) skip(path);
//! ```

/// Import the leave-out rule a selection walks with.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::{
    filesystem_path,
    is_separator_byte,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use std::path::{
    Path,
    PathBuf,
};

/// The start of the name an earlier release gave a snapshot of a source made ahead of an add.
const AHEAD_PREFIX: &str = ".cli-git-worktree-ahead-";

/// What:
///  The registered roots strictly nested under the source,
/// and the stage container,
/// as exclusions.
/// Why:
///   A nested worktree or the stage itself must never be walked as ignored state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sourceExclusions({ sourceRoot, registeredRoots, stageContainer })
/// ```
pub(super) fn source_exclusions(
    source_root: &Path,
    registered_roots: &[PathBuf],
    stage_container: &Path,
) -> Vec<PathBuf> {
    let mut exclusions: Vec<PathBuf> = registered_roots.to_vec();
    exclusions.push(stage_container.to_path_buf());
    return nested_under(source_root, exclusions.as_slice());
}

/// What:
///  The roots strictly inside the source root,
/// never the source root itself.
/// Why:
///   A registered worktree nested in the source is another checkout's state,
/// so the source's own walk must skip it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// roots.filter((root) => root !== sourceRoot && isInside(sourceRoot, root))
/// ```
pub(super) fn nested_under(
    source_root: &Path,
    roots: &[PathBuf],
) -> Vec<PathBuf> {
    let mut nested: Vec<PathBuf> = Vec::new();
    for root in roots {
        if root.as_path() != source_root && root.starts_with(source_root) {
            nested.push(root.clone());
        }
    }
    return nested;
}

/// What:
///  Whether a path component begins the name of a private stage container or of a snapshot the wrapper made ahead.
/// Why:
///   A path that goes through one is part of another copy's stage,
/// or a whole copy of the source that no worktree owns yet,
/// and is never staged:
/// a snapshot ahead that the ignored state of one new worktree carried would be a second copy of the
///  source inside a worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// component.startsWith(STAGE_PREFIX) || component.startsWith(AHEAD_PREFIX)
/// ```
pub(super) fn starts_private_stage(component: &[u8]) -> bool {
    return component.starts_with(STAGE_PREFIX.as_bytes())
        || component.starts_with(AHEAD_PREFIX.as_bytes());
}

/// What:
///  Whether a path is at or below any of the roots.
/// Why:
///   Registered worktrees and the stage itself inside the source are never staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// roots.some((root) => path.startsWith(root))
/// ```
pub(super) fn lies_within_any(
    path: &Path,
    roots: &[PathBuf],
) -> bool {
    for root in roots {
        if path.starts_with(root.as_path()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a repository path names a private stage at any component.
/// Why:
///   A private stage is never selected,
/// even when Git lists it as ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryPath.split('/').some((component) => component.startsWith(STAGE_PREFIX))
/// ```
pub(super) fn names_private_stage(repository_path: &[u8]) -> bool {
    return repository_path
        .split(is_separator_byte)
        .any(starts_private_stage);
}

/// What:
///  The roots Git listed that a copy walks:
///  without another command's stage,
///  without what the leave-out rule skips,
///  and without a nested worktree.
///  `Vec<Vec<u8>>` is a list of repository paths as raw bytes
///  (the sibling `Vec<String>` would need paths that are UTF-8).
/// Why:
///   The copy and the count said before a plain add must walk the same roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const roots = gitSelected.filter((path) => !isStage(path) && !prune.skips(path) && !within(path, excluded));
/// ```
pub(super) fn the_roots_a_copy_walks(
    source_root: &Path,
    git_selected: Vec<Vec<u8>>,
    excluded_source_roots: &[PathBuf],
    prune: Prune,
) -> Vec<Vec<u8>> {
    let mut candidate_roots: Vec<Vec<u8>> = Vec::new();
    for repository_path in git_selected {
        if names_private_stage(repository_path.as_slice())
            || prune.skips_path(repository_path.as_slice())
        {
            continue;
        }
        let Ok(source_path) = filesystem_path(source_root, repository_path.as_slice()) else {
            continue;
        };
        if lies_within_any(source_path.as_path(), excluded_source_roots) {
            continue;
        }
        candidate_roots.push(repository_path);
    }
    return candidate_roots;
}

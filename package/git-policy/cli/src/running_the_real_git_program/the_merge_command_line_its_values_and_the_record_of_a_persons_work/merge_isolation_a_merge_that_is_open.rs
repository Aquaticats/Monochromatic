//! What:
//!  The merge another command left open in this checkout:
//!  the `MERGE_HEAD` it wrote,
//!  what that file says,
//!  and the look a caller makes when it must not write under it.
//! Why:
//!  A merge that stops on a conflict writes `MERGE_HEAD` and leaves conflict stages in the index until the person
//!  concludes or aborts it,
//!  and native Git then refuses every other merge of that checkout at once:
//!  `error: Merging is not possible because you have unmerged files.` and
//!  `fatal: Exiting because of an unresolved conflict.`,
//!  with status 128
//!  (`require_clean_work_tree`,
//!  `builtin/merge.c`).
//!  The owner's bar is that nothing the machine or other processes do ends a merge the person typed with a nonzero
//!  status (`SPEC.md`,
//!  "Merges and commits never fail"),
//!  and a merge another session left open in the same checkout is exactly such a thing.
//!  This file answers the question without starting Git,
//!  so the wait for that merge and the recovery that must not write under it ask one question one way,
//!  and a command that only has to know whether the checkout is free pays two metadata reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const open = aMergeIsOpenIn(gitDir) ? { mergeHead: theHeadsOfTheOpenMerge(gitDir) } : undefined;
//! ```

/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The file Git writes for a merge it has started and not concluded,
/// and removes when that merge is concluded or aborted.
pub(crate) const MERGE_HEAD: &str = "MERGE_HEAD";

/// The markers of the operations that are not a merge,
/// which `MERGE_HEAD` may stand beside.
/// Why:
///  A rebase,
///  a cherry-pick and a revert write their own markers,
///  and the wrapper leaves every one of those to native Git,
///  so a checkout that carries one is no merge a second one may be held for.
///  The list is the one `IN_PROGRESS_MARKERS` names without `MERGE_HEAD`,
///  written here because this file answers its question before that one is declared;
///  `the_markers_of_other_operations_are_the_ones_the_round_knows` keeps the two from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_OPERATIONS = ['CHERRY_PICK_HEAD', 'REVERT_HEAD', 'rebase-merge', 'rebase-apply', 'sequencer'];
/// ```
pub(crate) const OTHER_OPERATIONS: &[&str] = &[
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
];

/// What the checkout holds of the merge another command left open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnOpenMerge = { mergeHead: string[]; unmergedPaths: Uint8Array[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AnOpenMerge {
    /// The object names `MERGE_HEAD` holds,
    /// or nothing when the file could not be read as names.
    pub merge_head: Vec<String>,
    /// The paths the index holds unmerged,
    /// each once,
    /// in Git's own order.
    pub unmerged_paths: Vec<Vec<u8>>,
}

/// The questions a merge that is open answers about itself.
impl AnOpenMerge {
    /// What:
    ///  Whether this merge left `path` unmerged.
    /// Why:
    ///   A path with a conflict stage holds a resolution in progress,
    ///   which no layer of a carry may take,
    ///   and no later command may write over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (open) => open.unmergedPaths.some((held) => Buffer.compare(held, path) === 0)
    /// ```
    pub(crate) fn holds(
        &self,
        path: &[u8],
    ) -> bool {
        for held in &self.unmerged_paths {
            if held.as_slice() == path {
                return true;
            }
        }
        return false;
    }
}

/// Whether a file of this name stands in `git_dir`.
fn a_file_named(
    git_dir: &Path,
    name: &str,
) -> bool {
    return std::fs::symlink_metadata(git_dir.join(name)).is_ok();
}

/// What:
///  Whether a merge another command started is open in this checkout:
///  `MERGE_HEAD` stands and no other operation left its own marker.
/// Why:
///   This is the look a caller makes when it must not write the checkout,
///  and it costs at most six metadata reads and no Git start,
///  so a command that must not write under an open merge asks it on its own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMergeIsOpenIn(gitDir): boolean { return exists(MERGE_HEAD) && OTHER_OPERATIONS.every((m) => !exists(m)); }
/// ```
pub(crate) fn a_merge_is_open_in(git_dir: &Path) -> bool {
    if !a_file_named(git_dir, MERGE_HEAD) {
        return false;
    }
    for name in OTHER_OPERATIONS {
        if a_file_named(git_dir, name) {
            return false;
        }
    }
    return true;
}

/// What:
///  The object names `MERGE_HEAD` holds,
///  each once,
///  or nothing when the file holds none.
/// Why:
///   A merge of two heads writes one name and an octopus writes one per line,
///  and a file this command could not read leaves the list empty rather than failing the wait:
///  the merge's own refusal reports an unreadable file in Git's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeadsOfTheOpenMerge(gitDir): string[] { return lines(readPlainText(join(gitDir, 'MERGE_HEAD'))).map((l) => l.trim()).filter(Boolean); }
/// ```
pub(crate) fn the_heads_of_the_open_merge(git_dir: &Path) -> Vec<String> {
    let Ok(text) =
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(git_dir.join(MERGE_HEAD).as_path())
    else {
        return Vec::new();
    };
    let mut heads: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            heads.push(String::from(trimmed));
        }
    }
    return heads;
}

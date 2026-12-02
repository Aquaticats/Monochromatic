//! What:
//!  The lines one recovery pass says to the person,
//!  each said once.
//! Why:
//!  One kill can leave one worktree named by two records of one copy,
//!  and the passes that read them build the same line twice:
//!  the pass that finishes an owed copy names the worktree it did not fill,
//!  and the pass that reads a dead copy's journal names it too.
//!  The person reads one line about a folder,
//!  and which pass built the line does not change what it says.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const saidOnce = (lines: string[]) => [...new Set(lines)];
//! ```

use std::collections::HashSet;

/// What:
///  `said_once` answers the lines of `notices` in the order they were built,
///  with every line equal to one before it left out.
/// Why:
///  The recovery writes what it answers,
///  so a line that two records of one worktree produced would cost the person a second look
///  at a folder that nothing new is said about.
/// Gotcha:
///  A repeat is decided by the whole line,
///  so two lines that differ in one character are both said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function saidOnce(notices: string[]): string[]
/// ```
pub(crate) fn said_once(notices: Vec<String>) -> Vec<String> {
    // What: the whole lines already met, so a later line equal to one of them is left out.
    // Why: comparing each line with every line met before it would cost a scan of the whole report per line.
    let mut said: HashSet<String> = HashSet::new();
    // What: the lines to answer, in the order they were built.
    // Why: the first line about a worktree is the one that stays, so the order of the two passes does not matter.
    let mut once: Vec<String> = Vec::new();
    for notice in notices {
        // What: `insert` answers whether this line was new, and records it either way.
        // Why: the lookup and the record are this one step, so a repeat costs no second search.
        if said.insert(notice.clone()) {
            once.push(notice);
        }
    }
    return once;
}

/// The lines-said-once controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_recovery_lines_said_once_tests.rs"]
mod tests;

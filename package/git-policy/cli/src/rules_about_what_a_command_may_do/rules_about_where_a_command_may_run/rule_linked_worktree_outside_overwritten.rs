//! What:
//!  The entries that stand outside the worktree where a command writes,
//!  recorded before Git runs and read again after it,
//!  and the one notice that names the ones Git overwrote.
//! Why:
//!  The owner's answer of 2026-12-17 for a file outside the worktree is "Only warn":
//!  the command runs and the wrapper names the overwritten file afterwards.
//!  Nothing is blocked there,
//!  and the wrapper keeps no copy.
//!  The files that stood there are known only before Git runs,
//!  and which of them Git overwrote is known only after it ran,
//!  so each is recorded with the identity the operating system gave it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const watching = standingOutside(['/abs/outside/a.txt']);
//! // const written = overwrittenOutside(watch.standing); // ['/abs/outside/a.txt']
//! ```

/// A filesystem path:
///  borrowed (`Path`) and owned (`PathBuf`).
use std::path::{
    Path,
    PathBuf,
};

/// The kind of entry that stood at an outside place,
///  its identity and the function reading one.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::{
    EntryIdentity,
    EntryKind,
    StandingOutsideEntry,
    entry_identity_of,
};
/// What:
///  The first entry standing at each outside place or on the way to it,
///  each with its identity,
///  or why the look gave no answer.
///  `&[PathBuf]` borrows the places outside the worktree.
/// Why:
///  The repository holds nothing outside its worktree,
///  so an entry standing at one of those places,
///  or anywhere on the way to it,
///  is a person's file the form replaces:
///  `git checkout-index -f --prefix=../outside/ -a` wrote over a file outside the worktree.
///  Git creates the directories a place needs,
///  and a file standing where one must go is removed to make it,
///  which is why every component is asked about and not only the place.
///  A place that is missing,
///  and a directory where a file must go,
///  answer nothing:
///  Git creates the one and its own error answers the other.
///  A lookup that fails for any other reason is a failure,
///  never "nothing stands there".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standingOutside([resolved('/abs/outside/a.txt')]) === [{ shown: '/abs/outside/a.txt', identity, path }];
/// ```
pub(crate) fn standing_outside_entries(
    places: &[PathBuf],
) -> Result<Vec<StandingOutsideEntry>, String> {
    let mut found: Vec<StandingOutsideEntry> = Vec::<StandingOutsideEntry>::new();
    for place in places {
        let mut current: Option<&Path> = Some(place.as_path());
        while let Some(named) = current {
            match std::fs::symlink_metadata(named) {
                Ok(metadata) if metadata.file_type().is_dir() => break,
                Ok(metadata) => {
                    let entry: StandingOutsideEntry = StandingOutsideEntry {
                        shown: named.display().to_string(),
                        path: named.to_path_buf(),
                        identity: entry_identity_of(&metadata),
                    };
                    let mut already: bool = false;
                    for known in &found {
                        if known.path == entry.path {
                            already = true;
                            break;
                        }
                    }
                    if !already {
                        found.push(entry);
                    }
                    break;
                }
                Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound
                        || error.kind() == std::io::ErrorKind::NotADirectory =>
                {
                    current = named.parent();
                }
                Err(error) => {
                    return Err(format!(
                        "Git would write `{}`, and the wrapper could not read what stood there: {error}",
                        named.display()
                    ));
                }
            }
        }
    }
    found.sort_by(compare_shown);
    return Ok(found);
}

/// The order the notice's entries are kept in,
/// by the path each is shown as.
fn compare_shown(left: &StandingOutsideEntry, right: &StandingOutsideEntry) -> std::cmp::Ordering {
    return left.shown.cmp(&right.shown);
}

/// What:
///  The entries that stood outside the worktree and no longer hold the identity they had,
///  each as the notice names it.
///  `&[StandingOutsideEntry]` borrows what the pre-run look recorded.
/// Why:
///  An entry Git left alone still holds the same device,
///  inode,
///  kind,
///  size and time;
///  one Git replaced,
///  removed or wrote in place does not.
///  A path that cannot be read after the run is named too:
///  it is not the entry that stood there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// overwrittenOutside(standing) === ['/abs/outside/a.txt'];
/// ```
pub(crate) fn overwritten_outside_entries(standing: &[StandingOutsideEntry]) -> Vec<String> {
    let mut overwritten: Vec<String> = Vec::<String>::new();
    for entry in standing {
        let same: bool = match std::fs::symlink_metadata(entry.path.as_path()) {
            Ok(metadata) => entry.identity.same(&entry_identity_of(&metadata)),
            Err(_) => false,
        };
        if !same {
            overwritten.push(entry.shown.clone());
        }
    }
    overwritten.sort();
    overwritten.dedup();
    return overwritten;
}

/// The most paths the notice lists before it counts the rest.
/// Why:
///  A notice stays short however many files a prefix wrote over,
///  and the count tells the person how many were left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTSIDE_OVERWRITTEN_LIMIT = 5;
/// ```
pub(crate) const OUTSIDE_OVERWRITTEN_LIMIT: usize = 5;

/// What:
///  The one short notice naming the files and links Git overwrote outside the worktree,
///  with at most `OUTSIDE_OVERWRITTEN_LIMIT` paths and the count of the rest,
///  or nothing when none was overwritten.
///  `&[String]` borrows the paths in the order the look found them.
/// Why:
///  The owner's answer is that the command runs and the wrapper names the overwritten file afterwards;
///  the notice says the files were overwritten and that the wrapper kept no copy,
///  and promises nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outsideOverwrittenNotice(['/abs/outside/a.txt']) === 'monochromatic-git-policy-cli: this command overwrote ...';
/// ```
pub(crate) fn outside_overwritten_notice(paths: &[String]) -> Option<String> {
    if paths.is_empty() {
        return None;
    }
    let listed: Vec<&str> = paths
        .iter()
        .take(OUTSIDE_OVERWRITTEN_LIMIT)
        .map(String::as_str)
        .collect();
    let rest: usize = paths.len().saturating_sub(OUTSIDE_OVERWRITTEN_LIMIT);
    let names: String = if rest > 0 {
        format!("{}, and {rest} more", listed.join(", "))
    } else {
        match listed.split_last() {
            Some((last, earlier)) if !earlier.is_empty() => {
                format!("{}, and {last}", earlier.join(", "))
            }
            _ => listed.join(", "),
        }
    };
    let pronoun: &str = if paths.len() == 1 { "it" } else { "them" };
    return Some(format!(
        "monochromatic-git-policy-cli: this command overwrote {names} outside the worktree, and the wrapper kept no copy of {pronoun}.\n"
    ));
}

/// What:
///  The notice that the look before the run could not tell what stood outside the worktree.
///  `&str` borrows why the look failed.
/// Why:
///  The command still runs when that look fails,
///  and one line says the wrapper could not tell what stood there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outsideLookFailedNotice('permission denied') === 'monochromatic-git-policy-cli: ...';
/// ```
pub(crate) fn outside_look_failed_notice(reason: &str) -> String {
    return format!(
        "monochromatic-git-policy-cli: the wrapper could not tell what stood outside the worktree at the paths this command writes: {reason}\n"
    );
}

/// What:
///  The notice one watched command owes after Git ran,
///  or nothing when Git overwrote none of the recorded entries.
///  `&[StandingOutsideEntry]` borrows the pre-run record.
/// Why:
///  The post-run step names only what changed and says nothing when Git failed before it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = outsideWatchNotice(watch); // string | undefined
/// ```
pub(crate) fn outside_watch_notice(standing: &[StandingOutsideEntry]) -> Option<String> {
    let overwritten: Vec<String> = overwritten_outside_entries(standing);
    return outside_overwritten_notice(overwritten.as_slice());
}

/// Controls of the notice and the identity comparison.
#[cfg(test)]
#[path = "rule_linked_worktree_outside_overwritten_tests.rs"]
mod tests;

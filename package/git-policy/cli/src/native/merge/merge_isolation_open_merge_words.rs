//! What:
//!  The sentences a person reads about the merge another command left open in this checkout:
//!  what the merge that stands is,
//!  what the second merge waits for,
//!  what stands when that wait ends,
//!  the refusal for a merge whose own paths the open merge holds,
//!  and the phrase the line of a saved merge is built from.
//! Why:
//!  The wait is on the person's terminal,
//!  and three facts decide what each line may say:
//!  which merge is open (`MERGE_HEAD` and its object names),
//!  which paths it left unmerged,
//!  and what becomes of the command at the bound.
//!  Each sentence is built from those facts alone,
//!  so the file that reads and waits stays inside the code-line limit,
//!  and the bound comes from the ceiling the wait itself runs on,
//!  so the line and the wait cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // merge_isolation_open_merge_words.ts: one exported sentence per function below.
//! ```

/// The merge that is open in this checkout,
/// which every sentence here describes.
use crate::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// A path's own bytes as a line may hold them.
use crate::path_bytes::path_message_text;
/// How long a span lasts.
use std::time::Duration;

/// What:
///  The object names `MERGE_HEAD` holds,
///  as one line names them.
/// Why:
///   A merge of two heads writes one name and an octopus writes several,
///  and a file this command could not read as names is said to be unreadable rather than shown as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeadsNamed(open) { return open.mergeHead.length === 0 ? 'MERGE_HEAD, which this command could not read' : ... ; }
/// ```
fn the_heads_named(open: &AnOpenMerge) -> String {
    match open.merge_head.as_slice() {
        [] => return String::from("MERGE_HEAD, which this command could not read"),
        [one] => return format!("MERGE_HEAD {one}"),
        many => {
            return format!(
                "MERGE_HEAD, which names {} commits ({})",
                many.len(),
                many.join(", ")
            );
        }
    }
}

/// What:
///  The paths the open merge left unmerged,
///  as the count and the names a line prints.
/// Why:
///   A merge that stopped on a conflict is the state this whole wait is about,
///  and a person who reads the line must be able to tell that merge from one whose conflicts are all resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnmergedPaths(open) { return open.unmergedPaths.length === 0 ? 'no path is unmerged' : `${n} unmerged paths (${names})`; }
/// ```
fn the_unmerged_paths(open: &AnOpenMerge) -> String {
    if open.unmerged_paths.is_empty() {
        return String::from("its index holds no unmerged path");
    }
    let mut names: Vec<String> = Vec::with_capacity(open.unmerged_paths.len());
    for path in &open.unmerged_paths {
        names.push(path_message_text(path.as_slice()));
    }
    return format!(
        "its index holds {} unmerged {} ({})",
        names.len(),
        if names.len() == 1 { "path" } else { "paths" },
        names.join(", ")
    );
}

/// What:
///  The merge that is open in this checkout,
///  as a thing a sentence can name:
///  the object names its `MERGE_HEAD` holds and the paths it left unmerged,
///  and nothing said about them,
///  because each line that names it adds its own verb.
/// Why:
///   Two lines name this state:
///  the wait's own notice,
///  which says what it waits for,
///  and the line a merge that is saved behind it ends on,
///  which says that merge has not concluded,
///  so the words that say which merge it is are written once,
///  and neither line can put a clause where a thing belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMergeThatIsOpen(open) { return `the merge that is already open in this checkout (${heads}; ${paths})`; }
/// ```
pub(crate) fn the_merge_that_is_open(open: &AnOpenMerge) -> String {
    return format!(
        "the merge that is already open in this checkout ({heads}; {paths})",
        heads = the_heads_named(open),
        paths = the_unmerged_paths(open)
    );
}

/// What:
///  The line that says what a merge waits for when another merge is open in this checkout,
///  and the line that repeats while it still waits.
/// Why:
///   A person who typed a merge has to be able to tell a queued command from a hung one,
///  so the first line names the merge that stands,
///  its `MERGE_HEAD`,
///  its unmerged paths,
///  the end this wait has,
///  and what the next git command here does in each ending:
///  lands the saved merge once the open one is aborted,
///  and merges the branch that was typed again on the head the open one concluded at,
///  keeping the saved merge on its side reference,
///  named,
///  when what was typed would conflict there;
///  the repeat says the same in one clause,
///  because it comes every notice interval until the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForTheOpenMerge({ reference, open, waited, ceiling, first }): string;
/// ```
pub(crate) fn waits_for_the_open_merge(
    reference: &str,
    open: &AnOpenMerge,
    waited: Duration,
    ceiling: Duration,
    first: bool,
) -> String {
    if !first {
        return format!(
            "monochromatic-git-policy-cli: git merge {reference} still waits for the merge that is already open in this \
             checkout ({heads}), {seconds} seconds so far; it is waited for at most {ceiling} seconds, and after that this \
             merge is saved on a side reference and this command exits 0.\n",
            heads = the_heads_named(open),
            seconds = waited.as_secs(),
            ceiling = ceiling.as_secs()
        );
    }
    return format!(
        "monochromatic-git-policy-cli: git merge {reference} waits for {held}. This waits until that merge is concluded or \
         aborted, for at most {ceiling} seconds; after that, this merge is saved on a side reference and this command exits 0. \
         If that merge is aborted, the next git command here lands the saved merge and the side reference goes. If that merge \
         is concluded, the next git command here merges the branch you typed again on the head it made, and the side reference \
         goes; if what you typed would conflict there, it keeps the saved merge on its side reference and names it.\n",
        held = the_merge_that_is_open(open),
        ceiling = ceiling.as_secs()
    );
}

/// What:
///  The line the wait ends on when the merge that is open is still open at the bound.
/// Why:
///   Nothing waits for ever,
///  so the wait names the merge that is still open,
///  how long it was waited for,
///  and what becomes of this command.
///  The saved merge's own line follows this one,
///  so this line says only what the bound found and that the open merge was not touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOpenMergeOutlastedTheWait({ open, waited }): string;
/// ```
pub(crate) fn the_open_merge_outlasted_the_wait(
    open: &AnOpenMerge,
    waited: Duration,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge that is open in this checkout ({heads}; {paths}) is still open after \
         {seconds} seconds, so this merge stops waiting and its result is saved beside the checkout; that merge was left \
         exactly as it was.\n",
        heads = the_heads_named(open),
        paths = the_unmerged_paths(open),
        seconds = waited.as_secs()
    );
}

/// What:
///  The refusal for a merge whose own paths the merge that is open holds unmerged.
/// Why:
///   Those bytes are a resolution in progress,
///  which no layer of this command's carry may take and no later command may write over,
///  so the merge stops before the first write with the paths named.
///  That is the one refusal `SPEC.md` allows here:
///  a content conflict no resolver settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsTheOpenMergeHolds(reference, paths): string;
/// ```
pub(crate) fn the_paths_the_open_merge_holds(
    reference: &str,
    paths: &[&[u8]],
) -> String {
    let mut names: Vec<String> = Vec::with_capacity(paths.len());
    for path in paths {
        names.push(path_message_text(path));
    }
    return format!(
        "monochromatic-git-policy-cli: git merge {reference}: the merge that is already open in this checkout holds these \
         paths unmerged, and this merge changes them: {}. This merge was not made and nothing was changed, because those \
         bytes are a resolution in progress: no carry of this command may take them, so this merge cannot be kept beside \
         the checkout while that merge is open. Finish that merge first, with `git merge --continue` or `git commit`, or \
         drop it with `git merge --abort`, then run this one again.\n",
        names.join(", ")
    );
}

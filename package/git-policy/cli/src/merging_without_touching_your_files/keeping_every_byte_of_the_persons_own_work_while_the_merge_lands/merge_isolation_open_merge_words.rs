//! What:
//!  The sentences a person reads about the merge another command left open in this checkout:
//!  what the merge that stands is,
//!  what the second command waits for,
//!  what stands when that wait ends,
//!  the refusal for a merge whose own paths the open merge holds,
//!  and the phrase the line of a saved merge is built from.
//! Why:
//!  The wait is on the person's terminal,
//!  and three facts decide what each line may say:
//!  which merge is open (`MERGE_HEAD` and its object names),
//!  which paths it left unmerged,
//!  and what becomes of the command at the bound.
//!  The last of those has two answers,
//!  because a merge this wrapper completes is finished beside the checkout,
//!  saved where a save comes,
//!  and a command it passes to Git is saved nowhere,
//!  so each line is built for its own answer and no line promises the person something that cannot happen.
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
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// A path's own bytes as a line may hold them.
use crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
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
///  What becomes of a command that waited here when the wait ends:
///  a merge this wrapper completes and saves beside the checkout,
///  or a whole command it passes to Git unchanged and saves nothing of.
/// Why:
///   Both cases wait for the same open merge,
///  under the same bound,
///  and name it the same way,
///  and what the command is and what happens to it differ in every sentence after that,
///  so the case is named once where the wait starts and read wherever a line of the wait is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheWaitIsFor = { kind: 'completed merge'; reference: string } | { kind: 'forwarded command'; command: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WhatTheWaitIsFor<'a> {
    /// A merge this wrapper completes,
    /// named by the reference the person typed;
    /// at the bound its result is saved on a side reference and the command exits 0.
    CompletedMerge(&'a str),
    /// The command as it was typed,
    /// `git merge` and its own words included,
    /// which the wrapper passes to Git unchanged at the bound and saves nothing of.
    ForwardedCommand(&'a str),
}

/// What:
///  The line that says what a command waits for when another merge is open in this checkout,
///  and the line that repeats while it still waits.
/// Why:
///   A person who typed a merge has to be able to tell a queued command from a hung one,
///  so the first line names the command,
///  the merge that stands with its `MERGE_HEAD` and its unmerged paths,
///  the end this wait has,
///  and what becomes of the command in each ending;
///  the repeat says the same in one clause,
///  because it comes every notice interval until the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForTheOpenMerge({ what, open, waited, ceiling, first }): string;
/// ```
pub(crate) fn waits_for_the_open_merge(
    what: WhatTheWaitIsFor<'_>,
    open: &AnOpenMerge,
    waited: Duration,
    ceiling: Duration,
    first: bool,
) -> String {
    return match what {
        WhatTheWaitIsFor::CompletedMerge(reference) => {
            waits_for_the_open_merge_of_a_completed_merge(reference, open, waited, ceiling, first)
        }
        WhatTheWaitIsFor::ForwardedCommand(command) => {
            waits_for_the_open_merge_of_a_forwarded_command(command, open, waited, ceiling, first)
        }
    };
}

/// What:
///  The two lines of the wait in front of a merge this wrapper completes:
///  the first says that after the bound the merge is saved on a side reference and the command exits 0,
///  and what the next git command here does in each ending:
///  lands the saved merge once the open one is aborted,
///  and merges the branch that was typed again on the head the open one concluded at,
///  keeping the saved merge on its side reference,
///  named,
///  wherever that merge cannot be made again;
///  the repeat says the same about the bound in one clause.
/// Why:
///   This merge is one the wrapper made,
///  so it has a result a side reference can keep,
///  and the person has to know that the next git command lands it once the open merge is aborted,
///  and keeps it on its side reference,
///  named,
///  once the open merge is concluded instead.
///  The make-again declines more than a conflict:
///  a branch that names nothing any more,
///  one already in the head,
///  a fast-forward,
///  the person's own bytes at a path the merge writes,
///  and a saved commit that cannot be made again are endings too,
///  so the line names the rule and the states it knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForTheOpenMergeOfACompletedMerge(reference, open, waited, ceiling, first): string;
/// ```
fn waits_for_the_open_merge_of_a_completed_merge(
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
         goes where that merge can be made again; where it cannot (what you typed would conflict there, names nothing any \
         more, or is already in the head it made, would only fast-forward, your own bytes stand at a path it writes, the saved \
         commit is signed or cannot be read, or another program holds the index; or another reason the command finds), it keeps \
         the saved merge on its side reference and names it.\n",
        held = the_merge_that_is_open(open),
        ceiling = ceiling.as_secs()
    );
}

/// What:
///  The two lines of the wait in front of a command the wrapper passes to Git unchanged:
///  the first says that after the bound the whole command goes to Git exactly as it was typed,
///  that nothing is saved in either ending,
///  and what the two endings are;
///  the repeat says the same about the bound in one clause.
/// Why:
///   The wrapper never made this merge,
///  so there is nothing to save and no side reference to keep,
///  and a line that promised a saved merge would tell the person something that never happens;
///  what does happen is Git's own answer,
///  and both of its endings are stated as what Git does with the whole command rather than as what the merge becomes:
///  Git runs the command on the checkout the open merge leaves when it ends inside the wait,
///  and it refuses the command on the checkout that merge still holds when it does not.
///  So the line stays true where Git refuses the whole command for a reason of its own,
///  as it does for a commit word it cannot resolve or for an `--abort` typed after another word,
///  and it leaves the reason and the remedy to the words Git prints.
///  Both sentences are built in the words a person who knows only `git merge` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForTheOpenMergeOfAForwardedCommand(command, open, waited, ceiling, first): string;
/// ```
fn waits_for_the_open_merge_of_a_forwarded_command(
    command: &str,
    open: &AnOpenMerge,
    waited: Duration,
    ceiling: Duration,
    first: bool,
) -> String {
    if !first {
        return format!(
            "monochromatic-git-policy-cli: {command} still waits for the merge that is already open in this checkout \
             ({heads}), {seconds} seconds so far; it is waited for at most {ceiling} seconds, and after that this command is \
             passed to Git exactly as it was typed, with nothing saved.\n",
            heads = the_heads_named(open),
            seconds = waited.as_secs(),
            ceiling = ceiling.as_secs()
        );
    }
    return format!(
        "monochromatic-git-policy-cli: {command} waits for {held}. This waits until that merge is concluded or aborted, for \
         at most {ceiling} seconds, and then this command is passed to Git exactly as it was typed, with nothing saved in \
         either ending. If that merge ends within that time, Git runs this command on the checkout that merge leaves. If it \
         does not, this command reaches Git on the checkout the open merge still holds, where Git refuses it in its own words, \
         and nothing here is changed: where those words name the open merge, run this command again once that merge has ended.\n",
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
///  and what becomes of this command;
///  the merge this wrapper completed says it is finished beside the checkout and that the lines after it say what
///  stopped a save,
///  and the command it passed to Git says it goes there as typed and that nothing was saved.
///  That merge's own line follows either one,
///  so this line says only what the bound found and that the open merge was not touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOpenMergeOutlastedTheWait({ what, open, waited }): string;
/// ```
pub(crate) fn the_open_merge_outlasted_the_wait(
    what: WhatTheWaitIsFor<'_>,
    open: &AnOpenMerge,
    waited: Duration,
) -> String {
    return match what {
        WhatTheWaitIsFor::CompletedMerge(_) => {
            the_open_merge_outlasted_a_completed_merges_wait(open, waited)
        }
        WhatTheWaitIsFor::ForwardedCommand(command) => {
            the_open_merge_outlasted_a_forwarded_commands_wait(command, open, waited)
        }
    };
}

/// What:
///  The line that ends the wait in front of a merge this wrapper completes:
///  the open merge is still open,
///  so that merge stops waiting and is finished beside the checkout,
///  saved on a side reference where a save comes,
///  and the lines after this one say what stopped it otherwise.
/// Why:
///   The saved merge's own line follows this one,
///  which names the side reference,
///  so this line says only what the bound found and that the open merge was left exactly as it was.
///  It may not promise the save alone:
///  a merge whose paths the open merge holds unmerged is refused first,
///  and a save that cannot be made says so in its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOpenMergeOutlastedACompletedMergesWait(open, waited): string;
/// ```
fn the_open_merge_outlasted_a_completed_merges_wait(
    open: &AnOpenMerge,
    waited: Duration,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge that is open in this checkout ({heads}; {paths}) is still open after \
         {seconds} seconds, so this merge stops waiting and is finished beside the checkout: it is saved on a side reference \
         and this command exits 0; where it is not saved, or is refused instead, the lines after this one say why; that merge \
         was left exactly as it was.\n",
        heads = the_heads_named(open),
        paths = the_unmerged_paths(open),
        seconds = waited.as_secs()
    );
}

/// What:
///  The line that ends the wait in front of a command the wrapper passes to Git:
///  the open merge is still open,
///  so the command stops waiting and goes to Git exactly as it was typed,
///  nothing is saved,
///  and the open merge was left alone.
/// Why:
///   The wrapper never made this merge,
///  so nothing is saved and no side reference stands;
///  what follows is Git's own ending on a checkout that still holds the open merge,
///  and the reason is Git's own too:
///  a merge typed with words Git reads as a usage error is refused for those words,
///  so the person has to know that a second run lands it only where Git's words name that merge.
///  The line names the command as it was typed,
///  so it says which of several typed merges this is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theOpenMergeOutlastedAForwardedCommandsWait(command, open, waited): string;
/// ```
fn the_open_merge_outlasted_a_forwarded_commands_wait(
    command: &str,
    open: &AnOpenMerge,
    waited: Duration,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the merge that is open in this checkout ({heads}; {paths}) is still open after \
         {seconds} seconds, so {command} stops waiting and is passed to Git exactly as it was typed, with nothing saved; \
         that merge was left exactly as it was. Git refuses this command on the checkout the open merge holds, in its own \
         words, which follow; where those words name the open merge, run this command again once that merge has ended.\n",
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

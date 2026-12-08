//! What:
//!  The proof that a removal may go,
//!  made again immediately before the destruction.
//! Why:
//!  The proof a landed sweep makes is made on the merge's side,
//! and the destruction is made later,
//!  by the commit service,
//! for as long as the handed-over record waits there.
//!  Everything the proof looked at can change in between:
//!  a worktree registered inside the candidate,
//!  a lock,
//!  an unfinished merge or rebase,
//!  a process that started working in it,
//!  an ignored file the person wrote,
//!  a push failure recorded in its own Git directory.
//!  So the proof belongs where the destruction is,
//!  and this is that proof:
//!  one function,
//!  called by the sweep before it decides what becomes of a candidate,
//!  and by the service's own removal immediately before Git deletes the worktree.
//!  It answers the reason the worktree stays,
//!  or nothing when every condition still holds.
//!  Nothing here decides what stands in the way of the removal itself:
//!  a modified or an untracked file is Git's own refusal,
//!  in Git's own words,
//!  and the destroy of a subvolume has the proofs of `worktree_remove.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = whyTheWorktreeStays({ context, commonDir, procRoot, source }, worktree, admin); // string | undefined
//! ```

use crate::lock::lock_birth_times::birth_time_of;
use crate::merging_without_touching_your_files::merge_isolation_run_types::IN_PROGRESS_MARKERS;
use crate::running_the_real_git_program::starting_git_and_describing_a_run::what_a_git_run_asks_and_answers::GitContext;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_landed_ignored_files::ignored_entries_alone_here;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_registrations::{
    RegisteredWorktree,
    registrations_a_removal_takes,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_process_inside::process_working_inside_and_the_programs_it_went_past;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_one;
use std::path::Path;
use std::time::{
    Duration,
    SystemTime,
};

/// The start of every name Git gives a file an unfinished bisect keeps in a worktree's Git directory.
/// Why:
///  `IN_PROGRESS_MARKERS` answers the same question for a merge the wrapper runs itself,
///  so its list is reused rather than written again,
///  and a bisect needs the question answered too,
/// because it never touches `HEAD`:
///  the checkout stays on its branch and every file stays clean,
///  and `git worktree remove` deletes the worktree and Git's own bisect records without a word.
///  `git bisect start` writes `BISECT_START`,
/// then `BISECT_NAMES`,
/// and opens `BISECT_LOG` only after both
///  (measured with Git 2.56 under `strace`),
///  so a process killed between those writes leaves a bisect whose marks are only the files written before the kill.
///  A proof that knew only the log let the removal take the worktree with the rest:
///  a fixture whose bisect was killed at the first open of `BISECT_LOG` had `BISECT_START` and `BISECT_NAMES`,
///  no log,
///  a clean checkout on its branch,
///  and the wrapped merge removed it and every file with it
///  (a cross-vendor audit of the landed sweep).
///  Every file a bisect keeps in that directory is named under this prefix,
///  and `git bisect reset` removes every one of them
///  (a fixture had none left after the reset),
///  so the prefix is what a removal can ask for without falling behind a Git that adds another file.
const BISECT_MARK_PREFIX: &str = "BISECT_";

/// What:
///  Where one reading of the proof looks,
/// and what it compares the worktree's ignored files with.
/// Why:
///   The sweep and the service read the same facts from different processes:
///  the repository is the common Git directory both name,
///  the process table is the machine's for a service and a fixture's for a control,
///  and the worktree the ignored files are compared with is the one the proof was made from,
///  which a service reads from the registration because no command of the merge is there any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SecondLook = { context: GitContext; commonDir: string; procRoot: string; source?: string };
/// ```
pub(crate) struct SecondLook<'a> {
    /// How to start real Git.
    pub(crate) context: &'a GitContext,
    /// The canonical common Git directory,
    /// which owns every registration.
    pub(crate) common_dir: &'a Path,
    /// The process table to read.
    pub(crate) proc_root: &'a Path,
    /// The worktree the ignored files are compared with,
    /// which is the one the proof was first made from.
    pub(crate) source: Option<&'a Path>,
}

/// What:
///  Why this worktree may not be removed now,
///  or nothing when everything the proof asks for still holds,
///  and the name the kernel shows for each listed program the walk of processes went past.
/// Why:
///   A removal that goes on past a program whose hidden working folder it could not read must say so,
///  and the names come back from the one read that decided it rather than from a second walk of the process table:
///  the walk costs one listing and one link read per descriptor of every process
///  (`worktree_process_inside.rs`),
///  and a second read could meet a different table.
///  The service that performs a handed-over removal reads the same answer and keeps the name for its own log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const past: string[] = [];
/// const why = whyTheWorktreeStaysAndTheProgramsItWentPast(look, worktree, admin, past);
/// ```
pub(crate) fn why_the_worktree_stays_and_the_programs_it_went_past(
    look: &SecondLook<'_>,
    worktree: &Path,
    admin: &Path,
    past: &mut Vec<String>,
) -> Option<String> {
    // A worktree a command added inside this one is in the registrations only once that command has finished, so the
    // list any earlier reading answered with proves nothing about it: a removal of the outer one takes the nested
    // worktree's changed files and its own record with it (a cross-vendor review of the landed sweep, round 208).
    // Every registration inside this one, whether or not its `HEAD` names a branch: a worktree a command added here
    // with `--detach` holds files that exist nowhere else, and a reading that kept only branch-bearing registrations
    // could not see it (issue 6428's finding 3).
    let inside: Vec<RegisteredWorktree> = match registrations_a_removal_takes(
        look.common_dir,
        worktree,
    ) {
        Ok(found) => found,
        Err(reason) => {
            return Some(format!(
                "nothing proves no other worktree lies inside this one, so nothing is removed: {reason}"
            ));
        }
    };
    if !inside.is_empty() {
        let named: Vec<&RegisteredWorktree> = inside.iter().collect();
        return Some(nested_worktree_reason_of_every_registration(
            named.as_slice(),
        ));
    }
    if admin.join("locked").exists() {
        return Some(String::from(
            "it is locked, and a lock is a promise to keep it",
        ));
    }
    for marker in IN_PROGRESS_MARKERS {
        if admin.join(marker).exists() {
            return Some(format!(
                "a {marker} stands in it, so an operation there is unfinished"
            ));
        }
    }
    if let Some(mark) = bisect_mark_in(admin) {
        return Some(format!(
            "a bisect is unfinished there, and its {mark} is still in the worktree"
        ));
    }
    // A commit only this worktree's own state names dies with it, and an edit a mark hides goes with it unseen: both are
    // Git work no removal destroys, and one question asks about both.
    if let Some(why) = git_work_it_would_destroy(look.context, look.common_dir, worktree, admin) {
        return Some(why);
    }
    // How long ago the worktree was made, which is what tells a process that hides its working folder whether it could
    // be inside at all: a process older than the worktree cannot have changed into it. The time is the one the record Git
    // wrote as it added the worktree names, never the birth time of the worktree's folder, which a btrfs snapshot copies
    // from the subvolume it was taken from.
    if let Some(working) = process_working_inside_and_the_programs_it_went_past(
        worktree,
        admin,
        look.proc_root,
        worktree_age(admin),
        past,
    ) {
        return Some(working.why());
    }
    let Some(source) = look.source else {
        return Some(String::from(
            "this command runs in a repository without a worktree, so nothing proves the ignored files there are not yours",
        ));
    };
    match ignored_entries_alone_here(look.context, worktree, admin, source) {
        Ok(alone) if alone.is_empty() => {}
        Ok(alone) => {
            return Some(format!(
                "it holds ignored files that {} does not hold with the same bytes ({}), and nothing proves they are not yours",
                source.display(),
                alone.list()
            ));
        }
        Err(reason) => {
            return Some(format!(
                "nothing proves the ignored files there are not yours, so nothing is removed: {reason}"
            ));
        }
    }
    // The unshown push failures and the unfinished pushes of this worktree live in its own Git directory, which the
    // removal deletes, so they are copied into a removal snapshot before anything is deleted. A record that cannot be
    // copied keeps the worktree, because the copy is the only thing left of it after the removal.
    let unsaved: Vec<String> = snapshot_one(look.common_dir, admin);
    if !unsaved.is_empty() {
        return Some(format!(
            "the unshown push failures and the unfinished pushes its own Git directory holds could not all be copied into a removal snapshot, so nothing is removed and they stay in {}: {}",
            admin.display(),
            unsaved.join(" ")
        ));
    }
    return None;
}

/// How many worktrees a kept worktree's sentence names before it counts the rest.
/// Why:
///  A person decides about their own worktrees,
///  and a list longer than a few would bury the sentence they are named in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_INSIDE = 2;
/// ```
const SHOWN_INSIDE: usize = 2;

/// What:
///  The other worktrees this repository registers whose checkout lies inside `worktree`,
///  which a removal of it would take with them.
/// Why:
///  A worktree can be added from inside another one,
/// and this repository's own agents do it:
///  the nested checkout is a directory of the outer worktree,
///  usually under an ignored name.
///  Removing the outer one took the nested worktree's files,
///  a modified tracked file and an untracked file among them,
///  and left its registration naming a path that is gone,
///  so `git worktree prune` could then delete the nested worktree's own record,
///  its reflog and the commits held in it
///  (a cross-vendor audit of `574063773d`,
///  finding F2).
///  The paths compared are the canonical ones Git's own registration names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreesInside(worktree, registered) // the registrations whose worktree starts with worktree
/// ```
pub(crate) fn worktrees_inside<'a>(
    worktree: &Path,
    registered: &'a [RegisteredWorktree],
) -> Vec<&'a RegisteredWorktree> {
    let mut inside: Vec<&RegisteredWorktree> = Vec::new();
    for other in registered {
        if other.worktree != worktree && other.worktree.starts_with(worktree) {
            inside.push(other);
        }
    }
    return inside;
}

/// What:
///  The paths of the worktrees found inside,
/// as the person reads them,
///  a few named and the rest counted.
/// Why:
///  A person decides about their own worktrees,
///  so the ones that keep this one are named,
///  and a list longer than a few would bury the sentence it sits in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesOf(inside) // '`a` and 2 more'
/// ```
fn names_of(inside: &[&RegisteredWorktree]) -> String {
    const SHOWN: usize = SHOWN_INSIDE;
    let mut parts: Vec<String> = Vec::new();
    for other in inside.iter().take(SHOWN) {
        parts.push(format!("`{}`", other.worktree.display()));
    }
    let rest: usize = inside.len().saturating_sub(parts.len());
    if rest > 0 {
        parts.push(format!("and {rest} more"));
    }
    return parts.join(", ");
}

/// What:
///  Why a worktree that holds another registered worktree stays.
/// Why:
///  The two readings that keep it,
///  the one over the registrations a sweep read at its start and the one over the registrations read as the removal
///  runs,
///  answer a person in the same words,
///  so the sentence is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nestedWorktreeReason(inside) // the sentence a kept parent prints
/// ```
pub(crate) fn nested_worktree_reason(inside: &[&RegisteredWorktree]) -> String {
    return format!(
        "another worktree this repository registers is inside it ({}), and a removal of this one would take that worktree's files and its own record with it",
        names_of(inside)
    );
}

/// What:
///  The same sentence for the registrations a removal read itself,
///  each named with the branch its `HEAD` has or saying that it has none.
/// Why:
///  A detached `HEAD` is a worktree state like any other,
///  and a person who reads which worktree stands in the way has to know that nothing there says which branch its
///  commits belong to:
///  the sweep's early reading names only the paths,
///  and the reading made inside the removal is the
///  one that answers for the worktree a destroy would take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nestedWorktreeReasonOfEveryRegistration(inside) // 'another worktree ..., (`/a/b`, whose HEAD is on no branch)'
/// ```
pub(crate) fn nested_worktree_reason_of_every_registration(
    inside: &[&RegisteredWorktree]
) -> String {
    let mut parts: Vec<String> = Vec::new();
    for other in inside.iter().take(SHOWN_INSIDE) {
        parts.push(match other.branch.as_ref() {
            Some(branch) => format!("`{}`, on {branch}", other.worktree.display()),
            None => format!("`{}`, whose HEAD is on no branch", other.worktree.display()),
        });
    }
    let rest: usize = inside.len().saturating_sub(parts.len());
    if rest > 0 {
        parts.push(format!("and {rest} more"));
    }
    return format!(
        "another worktree this repository registers is inside it ({}), and a removal of this one would take that worktree's files and its own record with it",
        parts.join(", ")
    );
}

/// What:
///  The name of a file an unfinished bisect left in `admin`,
///  or nothing when no bisect is in progress there.
/// Why:
///   The file is Git's own record that a bisect is unfinished,
///  and its name is what tells a person where Git kept the bisect,
///  while a question about `BISECT_LOG` alone answers nothing when the kill came before that file was opened.
///  The smallest name is taken,
/// not the one the filesystem listed first,
///  so the reason reads the same every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bisectMarkIn(admin) // 'BISECT_NAMES'
/// ```
fn bisect_mark_in(admin: &Path) -> Option<String> {
    let mut marks: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(admin).ok()?.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with(BISECT_MARK_PREFIX) {
            marks.push(name);
        }
    }
    marks.sort();
    return marks.into_iter().next();
}

/// What:
///  How long ago the worktree whose registration is `admin` was made,
///  as the record Git wrote when it added that worktree says.
/// Why:
///   A process that hides its working folder can only be working inside a worktree that existed when it started,
///  so the time the worktree was made is what separates the services that start at login from a process this worktree's
///  own work began.
///  The worktree's own folder does not say that time:
///  a btrfs snapshot keeps the birth time of the subvolume it was taken from,
///  so a worktree this program made as a snapshot reads as old as the checkout it came from,
///  and every process of this account that started after that checkout and before the worktree,
///  the account's service manager above all,
///  kept it for as long as that process lived
///  (the issue records on 2026-11-13:
///  a worktree made at 20:16 carried the folder birth time `2026-11-08T03:33:27.264647059-05:00`).
///  The registration is a directory of the repository's own Git directory,
///  written as Git adds the worktree and outside every snapshot of the checkout,
///  so its birth time is when the add happened.
///  A file system that records no birth time for it says nothing,
///  and the hidden process then keeps the worktree,
///  as it keeps it when the process's own start cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeAge(admin) // Duration | undefined
/// ```
pub(crate) fn worktree_age(admin: &Path) -> Option<Duration> {
    let made: SystemTime = birth_time_of(admin)?;
    return SystemTime::now().duration_since(made).ok();
}

/// Controls of the proof made again stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_second_look_tests.rs"]
mod tests;

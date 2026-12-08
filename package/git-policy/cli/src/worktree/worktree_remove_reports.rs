//! What:
//!  The reports a removal can end with:
//! the command that forgets a registration whose directory is gone,
//! the report of a refused
//!  removal,
//! the report of one that destroyed the files and could not remove the registration,
//! the report of one
//!  refused because the snapshots this program made ahead of an add cannot be taken,
//! the report of one refused because the registration holds a submodule's own
//! repository,
//! and the reports of one refused because
//!  the registration holds a volume it cannot empty.
//! Why:
//!  Each report is text a person acts on,
//! so each names the paths and every command that finishes the job,
//! and they live
//!  together instead of inside the removal's steps.
//! The refusal and the incomplete ending are different outcomes:
//! one changed nothing,
//! the other destroyed
//!  files and left a registration,
//! and neither may be reported as the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const prune = pruneCommand(commonDir);
//! const refused = leftoverStageReport(target, converting);
//! const blocked = snapshotsAheadReport({ target, admin, reason });
//! const incomplete = incompleteReport({ target, registration, commonDir, reason });
//! const held = registrationVolumeReport({ target, admin, found });
//! const submodule = aSubmoduleRepositoryReport({ target, folder });
//! const left = aSubmoduleRepositoryLeftInTheRegistrationReport({ target, admin, folder });
//! const unreadable = unwalkableRegistrationReport({ target, admin, reason });
//! ```

use crate::subvolume::subvolume_remove_walk_boundary_and_refusal::Boundary;
use crate::worktree::worktree_remove_registry::Registration;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How many names one line lists before it says that the list goes on.
/// Why:
///  One line stays one line,
///  whether a folder holds three entries or a copy of an ignored `node_modules`,
///  and the words and the listing of the folder read the same count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMED_NAMES = 3;
/// ```
pub(crate) const NAMED_NAMES: usize = 3;

/// The command that forgets a registration whose directory is gone,
/// aimed at the repository of `common_dir`.
pub(crate) fn prune_command(common_dir: &Path) -> String {
    let main_checkout: Option<&str> = match common_dir.to_str() {
        Some(text) => text.strip_suffix("/.git"),
        None => None,
    };
    let quoted_git_directory: String =
        crate::worktree::shell_quote::shell_quote(common_dir.as_os_str().as_encoded_bytes());
    return match main_checkout {
        Some(main) => format!(
            "git -C {} worktree prune",
            crate::worktree::shell_quote::shell_quote(main.as_bytes())
        ),
        None => format!("git --git-dir={quoted_git_directory} worktree prune"),
    };
}

/// What:
///  The report of a removal refused because the registration holds a `modules`
///  folder,
///  where a submodule's own repository stands.
/// Why:
///   Git refuses to move or remove such a worktree without a force.
///  That folder is the one place a commit in that repository can be,
///  so a pass that makes no cleanliness proof of its own,
///  or that resumes one an earlier pass started,
///  refuses here rather than emptying the registration.
///  The person's way forward is to take the repository out first and then to use
///  the one force that deletes the folder,
///  and the report names both commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSubmoduleRepositoryReport(target: string, folder: string): string;
/// ```
pub(crate) fn a_submodule_repository_report(
    target: &Path,
    folder: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} keeps the `modules` folder {folder} beside its own Git directory, where `git submodule update` puts each submodule's own repository, and this removal carried no force to delete it. Git refuses to move or remove a worktree holding one, and a commit in that repository may exist nowhere else, so nothing was removed. \n\
         Copy each submodule's repository out of that folder first, then run `git worktree remove --force {operand_target}`, whose one force takes that folder with the registration.",
        target = target.display(),
        folder = folder.display(),
        operand_target = crate::worktree::shell_quote::operand_after_the_end_of_options(
            target.as_os_str().as_encoded_bytes()
        )
    );
}

/// What:
///  The report of a removal whose files are gone and whose registration holds a
///  `modules` folder,
///  where a submodule's own repository stands.
/// Why:
///   A forced removal that was cut short runs on as an unforced command,
///  and the registration is emptied only with the force that removal carried,
///  so the folder stands when the worktree's files are already gone.
///  The general report for an unfinished removal sends the person to
///  `git worktree prune`,
///  which deletes the whole registration and that repository
///  with it,
///  so this one names the folder to copy out first and the removal that takes it
///  afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSubmoduleRepositoryLeftInTheRegistrationReport(target: string, admin: string, folder: string): string;
/// ```
pub(crate) fn a_submodule_repository_left_in_the_registration_report(
    target: &Path,
    admin: &Path,
    folder: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} was removed (its subvolume was destroyed), but its registration {admin} was not: it keeps the `modules` folder {folder}, where `git submodule update` puts each submodule's own repository, and this command carried no force to delete it. \n\
         Copy each submodule's repository out of that folder first, because a commit in one may exist nowhere else. Then remove the registration yourself (`rm --recursive {operand_admin}`), which takes the folder with it. Do not run `git worktree prune` for this: it deletes the same folder. Git lists the worktree as missing until the registration goes.",
        target = target.display(),
        admin = admin.display(),
        folder = folder.display(),
        operand_admin = crate::worktree::shell_quote::operand_after_the_end_of_options(
            admin.as_os_str().as_encoded_bytes()
        )
    );
}

/// What:
///  The report of a removal refused because a conversion's copy lies beside the worktree:
/// what is there,
/// why removing the worktree now
///  would orphan it,
/// and the commands that clear it,
/// which depend on how far the conversion got.
/// Why:
///   The removal deletes the registration,
/// and the journal that names that copy lives in it,
/// so the copy must be
///  finished or discarded first.
/// `--abandon` refuses every conversion at or past its exchange ("past the swap:
/// run the command again"),
/// so naming it for a post-swap copy sends the person to a command that cannot work;
/// the
///  remedy that does work there is the conversion itself,
/// which resumes,
/// rewrites the index,
/// removes the copy and drops
///  the journal.
/// A worktree with no journal beside it has no conversion to finish and only the copy a removal left:
/// that is the
///  one `--abandon` discards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverStageReport(target: string, converting: string, stage: StageState): string;
/// ```
pub(crate) fn leftover_stage_report(
    target: &Path,
    converting: &Path,
    stage: StageState,
) -> String {
    let quoted_target: String =
        crate::worktree::shell_quote::shell_quote(target.as_os_str().as_encoded_bytes());
    let remedy: String = match stage {
        StageState::PastTheSwap => format!(
            "Finish the conversion with `git monochromatic-git-policy-cli convert-worktree-to-subvolume {quoted_target}`, which completes it in place (the index, then the copy, then the journal), and then run the removal again. `--abandon` cannot help here: it refuses every conversion at or past its exchange."
        ),
        StageState::BeforeTheSwap => format!(
            "Finish the conversion with `git monochromatic-git-policy-cli convert-worktree-to-subvolume {quoted_target}`, or discard what it copied with `git monochromatic-git-policy-cli convert-worktree-to-subvolume --abandon {quoted_target}`, and then run the removal again."
        ),
        StageState::NoJournal => format!(
            "Discard the copy with `git monochromatic-git-policy-cli convert-worktree-to-subvolume --abandon {quoted_target}`, and then run the removal again."
        ),
    };
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} has {converting} beside it, the copy a conversion of it left when it stopped. \n\
         Removing the worktree now would leave that copy behind with nothing that names it, so nothing was removed. \n\
         {remedy}",
        target = target.display(),
        converting = converting.display()
    );
}

/// What:
///  How far the conversion of one worktree got,
/// as far as its journal says.
/// Why:
///   The remedy the report names depends on it:
/// before the exchange the stage is the copy `--abandon` may discard,
/// and at or
///  past the exchange the stage is the original tree the conversion itself removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StageState = 'past-the-swap' | 'before-the-swap' | 'no-journal';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StageState {
    /// A journal records the exchange or a later phase.
    PastTheSwap,
    /// A journal records an earlier phase.
    BeforeTheSwap,
    /// No journal is there:
    /// the copy is one a removal left behind.
    NoJournal,
}

/// What:
///  The stage state of one worktree,
/// from the journal in its registration.
/// Why:
///   A conversion killed right after its exchange has its journal still at `Synced`,
/// because that phase's checkpoint
///  comes before the phase is recorded,
/// so the journal alone would name the remedy for a copy that is no longer
///  there.
/// The journal and the two names together say where the original tree is,
/// which is what the resume itself asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = stageState({ admin, target, converting });
/// ```
pub(crate) fn stage_state(
    admin: &Path,
    target: &Path,
    converting: &Path,
) -> StageState {
    let journal = match crate::worktree::worktree_convert_journal_text::Journal::load(admin) {
        Ok(Some(found)) => found,
        // A journal that cannot be read is not a conversion this report can finish; the copy is treated as one a removal
        // left, which is the state `--abandon` reaches.
        Ok(None) | Err(_) => return StageState::NoJournal,
    };
    if journal.phase >= crate::worktree::worktree_convert_journal_text::Phase::Exchanged {
        return StageState::PastTheSwap;
    }
    if journal.phase == crate::worktree::worktree_convert_journal_text::Phase::Synced
        && crate::worktree::worktree_convert_swap_and_removal::old_tree_is_at(
            &journal, target, converting,
        ) == crate::worktree::worktree_convert_swap_and_removal::Where::AtConverting
    {
        return StageState::PastTheSwap;
    }
    return StageState::BeforeTheSwap;
}

/// What:
///  The report of a removal that destroyed the files but left the registration:
/// what is gone,
/// what is left and where,
/// why,
///  and each way to finish.
/// Why:
///   Git would now answer that the path is not a working tree,
/// so the person needs the leftover's name and the command
///  that removes it,
/// and must not be told that the removal succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function incompleteReport(args: { target: string; admin: string; commonDir: string; reason: string }): string;
/// ```
pub(crate) fn incomplete_report(
    target: &Path,
    registration: &Registration,
    common_dir: &Path,
    reason: &str,
) -> String {
    let prune: String = prune_command(common_dir);
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} was removed (its subvolume was destroyed), but its registration {admin} was not: {reason}.\n\
         Git still lists the worktree as missing. To finish, run `{prune}`; it forgets every registration whose directory is \
         missing, and `{prune} --dry-run --verbose` lists them first.\n\
         If that fails the same way, make {admin} and {worktrees} writable by you (`chmod --recursive u+rwx {operand_admin}`) and \
         remove {admin} yourself (`rm --recursive {operand_admin}`).\n\
         Running `git worktree remove` for {target} again cannot finish this: the directory is already gone.",
        target = target.display(),
        admin = registration.admin.display(),
        worktrees = registration.worktrees.display(),
        operand_admin = crate::worktree::shell_quote::operand_after_the_end_of_options(
            registration.admin.as_os_str().as_encoded_bytes()
        ),
        reason = reason,
        prune = prune
    );
}

/// What:
///  The report of a removal refused because the Git directory of the worktree holds a subvolume or a mount point this
///  program did not make.
/// Why:
///   The registration is emptied after the destroy and that emptying refuses a nested subvolume,
/// so a volume below it
///  that this program does not own is the one state in which the destroy would take the worktree's files and leave the
///  registration behind,
/// with a notice on every later command until a person acted.
/// The proof is made before anything irreversible,
/// so the worktree and every file of it are still there,
/// and
///  the report names the volume and each way forward,
/// exactly as the refusal for a volume below the worktree's own
///  root does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registrationVolumeReport(target: string, admin: string, found: Boundary): string;
/// ```
pub(crate) fn registration_volume_report(
    target: &Path,
    admin: &Path,
    found: &Boundary,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the Git directory {admin} of the worktree {target} holds {inner}, which is {what}, \
         and a registration that holds one cannot be emptied, so the removal of {target} could never finish. Nothing was \
         removed, and nothing of {inner} was deleted.\n\
         Move {inner} out of {admin} and run this removal again: a move keeps every file of it. A mount point of it goes \
         with `umount {operand_inner}`, which keeps its contents. `btrfs subvolume delete {operand_inner}` destroys everything inside \
         that subvolume, so use it only for one you know holds nothing of yours. To keep it where it is, remove the \
         worktree by hand, one file at a time.",
        target = target.display(),
        admin = admin.display(),
        inner = found.path.display(),
        operand_inner = crate::worktree::shell_quote::operand_after_the_end_of_options(
            found.path.as_os_str().as_encoded_bytes()
        ),
        what = found.what
    );
}

/// What:
///  The report of a removal refused because the registration of the worktree cannot be read at all.
/// Why:
///   Nothing proves the registration can be emptied,
/// and the destroy cannot be undone,
/// so the removal stops while
///  the worktree is whole and names what could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unwalkableRegistrationReport(target: string, admin: string, reason: string): string;
/// ```
pub(crate) fn unwalkable_registration_report(
    target: &Path,
    admin: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the Git directory {admin} of the worktree {target} cannot be read, so nothing proves \
         the registration could be emptied after the destroy: {reason}. Nothing was removed, and nothing of {target} changed.\n\
         Make {admin} readable by you (`chmod --recursive u+rwx {operand_admin}`) and run this removal again.",
        target = target.display(),
        admin = admin.display(),
        operand_admin = crate::worktree::shell_quote::operand_after_the_end_of_options(
            admin.as_os_str().as_encoded_bytes()
        ),
        reason = reason
    );
}

/// What:
///  The report of a removal refused because a subvolume this program left for its commit service to delete cannot be
///  moved out of the worktree.
/// Why:
///   The leftover is this program's own and holds nothing a person still owns:
/// the removal that renamed it
///  proved the worktree clean and unlocked,
/// and the record of its delete outlives that command.
/// So the person is told what stands in the way of taking it,
/// and that nothing of the worktree was removed,
///  rather than being sent to delete it by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pendingDeletionReport(target: string, reason: string): string;
/// ```
pub(crate) fn pending_deletion_report(
    target: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} holds a subvolume this program already renamed for its \
         commit service to delete, and it cannot be moved out of the tree: {reason}.\n\
         Nothing was removed, and nothing of {target} changed. The subvolume holds no work of yours: the removal that \
         renamed it proved the worktree it came from clean and unlocked, and its delete is recorded. Fix what the reason \
         names and run this removal again.",
        target = target.display(),
        reason = reason
    );
}

/// What:
///  The report of a removal refused because the snapshots the wrapper made ahead of an add cannot be taken.
/// Why:
///   A worktree that was the source of one `git worktree add` keeps those snapshots in its administrative
///  directory,
/// the removal destroys the worktree's subvolume before it empties that directory,
/// and the emptying
///  refuses a nested subvolume,
/// so a pool that cannot go first has to stop the removal while nothing has happened yet
///  (a Sonnet finding,
/// F1).
///  The pool is the wrapper's own,
/// so the person is told which folder holds it and the one command that takes each member,
///  and that nothing of the worktree was removed.
/// What stands there is said as well:
///   an entry of that pool is a copy of this worktree the wrapper took for a later add,
///   so deleting one loses nothing the worktree does not still hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotsAheadReport(target: string, admin: string, reason: string): string;
/// ```
pub(crate) fn snapshots_ahead_report(
    target: &Path,
    admin: &Path,
    reason: &str,
) -> String {
    let pool: std::path::PathBuf = crate::worktree::worktree_snapshot_ahead::pool_folder(admin);
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} holds the snapshots this program made ahead of an add, in \
         {pool}, and they cannot be removed: {reason}.\n\
         Removing the worktree now would leave them behind with no registration that names them, so nothing was removed \
         and nothing of the worktree changed.\n\
         Fix what the reason names and run the removal again. Each entry of {pool} is a copy of this worktree this \
         program took for a later add, so deleting one takes no work of yours that the worktree does not still hold: \
         `btrfs subvolume delete <entry>` for one that is a subvolume, and remove any other entry as the file or folder \
         it is.",
        target = target.display(),
        pool = pool.display(),
        reason = reason
    );
}

/// What:
///  Why a folder stood at the name the removal freed when the removal answered:
///  nothing showed it to be a writer of this program's leftovers,
///  or the look that takes such leftovers could not take it.
/// Why:
///  The two states need different words:
///  the first says that the folder was kept,
///  and the second quotes what the walk met there,
///  which is the one thing a person has to act on.
///  One answer for both would either claim a deletion the command did not make
///  or hide the reason its own walk gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyItStayed = { kind: 'not-shown-to-be-ours' } | { kind: 'the-walk-refused'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum WhyItStayed {
    /// Nothing standing in the folder is a name a record of this program says its writer writes there,
    /// so nothing in it was deleted.
    NotShownToBeOurs,
    /// The folder was shown to be a writer's and the walk that takes such a folder refused it,
    /// or the name could not be examined at all.
    TheLookCouldNotTakeIt(String),
}

/// What:
///  The report of a removal whose folder stands at the name it was asked to free,
///  because something wrote into it again after the removal's own pass:
///  what is there,
///  which record of this wrapper names the writer when one does,
///  why the folder stayed,
///  and every command that ends the state.
/// Why:
///  The removal promises a folder that is gone,
///  so a folder that is there must never be reported as a
///  removal that finished;
///  the words name the folder,
///  what put it back,
///  and what ends it,
///  because a person who reads of one
///  `git worktree add` that the path still exists would otherwise look for a worktree that is gone.
///  A writer this wrapper knows is named with its record,
///  and a folder the record does not account for says in so many words that it was kept,
///  because a command that deleted it would be a command discarding what no record of this program names.
///  The command that takes the folder comes with the caution `README.md` and `SPEC.md` promise,
///  that a person runs it once they are sure the folder holds nothing of theirs:
///  a condition weaker than that one would invite a delete of another program's work.
///  A walk that refused the folder quotes its own reason,
///  so a link or a volume someone put there is
///  answered with what the person has to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFolderThatCameBackReport(target, names, more, writer, stayed): string;
/// ```
pub(crate) fn a_folder_that_came_back_report(
    target: &Path,
    names: &[String],
    more: bool,
    writer: Option<AWriterOfOurs>,
    stayed: &WhyItStayed,
) -> String {
    let operand_target: String = crate::worktree::shell_quote::operand_after_the_end_of_options(
        target.as_os_str().as_encoded_bytes(),
    );
    // What: the names of what the folder holds, or the one line that says it could not be listed.
    // Why:  a copy of an ignored `node_modules` is told from something else by the names at the top, and
    //       a folder this process may not read still has to be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = names.length === 0 ? 'and nothing of it can be listed' : `holding ${names.join(', ')}${more ? ' and more' : ''}`;
    // ```
    let holds: String = match names.is_empty() {
        true => String::from("and nothing of it can be listed"),
        false => format!(
            "holding {}{}",
            names.join(", "),
            if more { " and more" } else { "" }
        ),
    };
    // What: what put the folder back, in the answers this command can give.
    // Why:  a record it holds is named with what ends it, a record that names no name of its own says
    //       so, and a writer it cannot name is said to be unknown rather than guessed at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whose = writer === undefined ? 'no record of this program names it any more, so a program outside it wrote there, and this command cannot tell which one' : `this program writes there: ${writer.what}, and the record of that work is ${writer.record}. ${writer.ends}${writer.writes === undefined ? ', and the record does not say what names that writer writes there' : `, and the record names the names it writes there: ${aShortList(writer.writes)}`}`;
    // ```
    let whose: String = match writer {
        Some(found) => {
            let named: String = match found.writes {
                Some(these) => format!(
                    ", and the record names what that writer writes there: {}",
                    a_short_list(these.as_slice())
                ),
                None => String::from(
                    ", and the record does not say what names that writer writes there",
                ),
            };
            format!(
                "this program writes there: {what}, and the record of that work is {record}. {ends}{named}.",
                what = found.what,
                record = found.record.display(),
                ends = found.ends,
                named = named
            )
        }
        None => String::from(
            "no record of this program names it any more, so a program outside it wrote there, and this \
             command cannot tell which one",
        ),
    };
    // What: whether the folder was taken again, or why it was not.
    // Why:  a link or a volume at that name is not something this removal may delete, and a folder no
    //       record shows to be this program's own was kept instead, which a person has to read before
    //       reaching for the command below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = stayed.kind === 'the-walk-refused' ? ` Taking it again stopped at: ${stayed.reason}` : ' Nothing in it was deleted, so this command kept it and the name stays taken.';
    // ```
    let kept: String = match stayed {
        WhyItStayed::TheLookCouldNotTakeIt(reason) => {
            format!(" Taking it again stopped at: {reason}")
        }
        WhyItStayed::NotShownToBeOurs => String::from(
            " Nothing in it was deleted, so this command kept it and the name stays taken.",
        ),
    };
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} was removed, and the folder stands at that path again, \
         {holds}. {whose}.{kept} The worktree's own files are gone and its registration is not in this repository any \
         more, so `git worktree remove` cannot take this folder. Once you are sure it holds nothing of yours, \
         `rm --recursive {operand_target}` takes it, and the `git worktree add` you want then finds the path free.",
        target = target.display(),
        holds = holds,
        whose = whose,
        kept = kept,
        operand_target = operand_target
    );
}

/// What:
///  The one sentence a command says about a folder a removal that did not finish left standing
///  while no registration of this repository serves it.
/// Why:
///  The record of that removal is the only thing left that names the folder,
///  and the person has to read three things from it:
///  which folder stands there,
///  what stands in it,
///  and what takes it,
///  because `git worktree remove` cannot take a directory this repository does not register.
///  The reason the removal stopped is the repository's own words for why it no longer serves the path,
///  so a person reads the file that is missing rather than this program's guess at it,
///  and the sentence says in plain words that nothing in the folder was deleted because nothing
///  here proves the folder is still the worktree's.
///  The names at the top are what tells a copy of this repository's ignored state from something
///  a person wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRemovalThatDidNotFinishLeftAFolderReport(commonDir: Path, target: Path, reason: string, names: string[], more: boolean): string;
/// ```
pub(crate) fn a_removal_that_did_not_finish_left_a_folder_report(
    common_dir: &Path,
    target: &Path,
    reason: &str,
    names: &[String],
    more: bool,
) -> String {
    let operand_target: String = crate::worktree::shell_quote::operand_after_the_end_of_options(
        target.as_os_str().as_encoded_bytes(),
    );
    // What: the names standing at the top of the folder, or the one line that says it could not be listed.
    // Why:  a copy of an ignored `node_modules` is told from something else by those names, and a folder this process may
    //       not read still has to be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = names.length === 0 ? 'and nothing of it can be listed' : `holding ${names.join(', ')}${more ? ' and more' : ''}`;
    // ```
    let holds: String = match names.is_empty() {
        true => String::from("and nothing of it can be listed"),
        false => format!(
            "holding {}{}",
            names.join(", "),
            if more { " and more" } else { "" }
        ),
    };
    return format!(
        "monochromatic-git-policy-cli: a removal of the worktree {target} that a merge handed over did not finish, and \
         the folder stands at that path, {holds}. This repository does not serve a worktree there any more, so nothing \
         proves the folder is still the one that removal was written for, and nothing in it was deleted: {reason}. \
         The registration that named it is gone from {worktrees}, and `git worktree remove` cannot take a folder this \
         repository does not register, so once you are sure it holds nothing of yours, `rm --recursive {operand_target}` \
         takes it, and the `git worktree add` you want then finds the path free.",
        target = target.display(),
        holds = holds,
        reason = reason.trim_end_matches('.'),
        worktrees = common_dir.join("worktrees").display(),
        operand_target = operand_target
    );
}

/// What:
///  The names of what a folder holds at its top,
///  at most as many as the words name.
/// Why:
///  A person reading a line about a folder needs to know what wrote there rather than that something did,
///  and the first names are what tells a copy of an ignored `node_modules` from something else;
///  the listing reads the top only,
///  follows no link,
///  and counts nothing.
///  It stands in this file because two reports cut a folder's top to one line,
///  one for a folder a writer of this program put back where a removal had freed the name
///  (`worktree_removal_the_folder_a_removal_left.rs`)
///  and one for a folder a removal that did not finish left behind
///  (`worktree_removal_a_folder_a_failed_removal_left.rs`),
///  and a folder has one top however many sentences are made about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFoldersFirstNames(folder: string): { names: string[]; more: boolean };
/// ```
pub(crate) fn a_folders_first_names(folder: &Path) -> (Vec<String>, bool) {
    // What:     the names kept, which the words print in one list.
    // Why:      a folder of thousands of entries is one line, so the count of names is the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What:     the listing of the folder, which a folder this process may not read answers as none.
    // Why:      the words are worth less than the removal, so an unreadable listing is no failure here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = fs.readdirSync(folder, { withFileTypes: true }); // throws -> []
    // ```
    let listing = match std::fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(_unreadable) => return (names, false),
    };
    // What:     the count of names the words name before they say "and more".
    // Why:      one line stays one line, whatever a writer left behind, and the line a folder that
    //           stays answers with reads the same count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = NAMED_NAMES;
    // ```
    let named: usize = NAMED_NAMES;
    for entry in listing.flatten() {
        if names.len() == named {
            return (names, true);
        }
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    return (names, false);
}

/// What:
///  Some of a list of names in one line,
///  saying that the list goes on when it does.
/// Why:
///  The names a record holds are as many as the source ignored,
///  and the line a person reads stays one line whatever that count is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aShortList(names: string[]): string; // 'node_modules, .cache and more'
/// ```
fn a_short_list(names: &[OsString]) -> String {
    let shown: Vec<String> = names
        .iter()
        .take(NAMED_NAMES)
        .map(|name: &OsString| {
            return name.to_string_lossy().into_owned();
        })
        .collect();
    return match names.len() > NAMED_NAMES {
        true => format!("{} and more", shown.join(", ")),
        false => shown.join(", "),
    };
}

/// What:
///  The wrapper's own record that names one worktree,
/// as the words of a folder that came back say it,
///  and the names that record says are written there.
/// Why:
///  A writer of this wrapper keeps a record of what it is doing in one worktree,
///  so the person can be told which program wrote there and what ends it,
///  and the words have one shape whatever record it was;
///  the same record is what decides whether a folder at that name is a writer's own leftovers,
///  and nothing weaker may take such a folder away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AWriterOfOurs = { record: string; what: string; ends: string; writes?: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AWriterOfOurs {
    /// The path of the record,
    /// which the line prints.
    pub(crate) record: PathBuf,
    /// What that record says is being written.
    pub(crate) what: &'static str,
    /// What ends it,
    /// in the person's words.
    pub(crate) ends: &'static str,
    /// The first names of the paths the record says are written at the top of the worktree,
    /// or nothing when the record names its writer and not what names it writes.
    pub(crate) writes: Option<Vec<OsString>>,
}

/// Controls for the commands these reports print stay out of the release executable.
#[cfg(test)]
#[path = "worktree_remove_reports_tests.rs"]
mod tests;

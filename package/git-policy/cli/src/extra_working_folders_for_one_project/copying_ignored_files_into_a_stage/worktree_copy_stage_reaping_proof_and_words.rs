//! What:
//!  Whether the record of an object a stage's creation made proves the folder standing at the container's name,
//! and the words a sweep says about it.
//! Why:
//!  A stage an add left can be a whole snapshot of the checkout,
//! so the removal rests on two proofs:
//! the record
//!  names the object still at the name,
//! and nothing in the folder was born after the instant that record holds,
//! except the entries the
//!  wrapper itself writes there later.
//! A record that names no object proves the folder by what the filesystem wrote into it:
//! the source the snapshot was taken from,
//! and a creation transaction later than the one the record holds.
//! Everything else keeps the folder,
//! and the reason is the words the person reads,
//! so this
//!  module is the one place both the answer and its words are decided.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proved = await proofOf({ claim, container }); // 'proved' | 'gone' | { unproved: string }
//! writeln(proved === 'proved' ? removedStageWords(container) : keptStageWords(container, proved.unproved));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_made_object::{
    is_the_recorded_object,
    made_record_beside_claim,
    read_made,
};
use std::path::Path;

/// What:
///  Whether the container can be examined at all,
/// and nothing when it is already gone.
/// Why:
///   Another command may remove the same stage at the same moment,
/// and a folder that is gone is nobody's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const present = exists(container); // absence is an answer, every other refusal is a fault
/// ```
pub(crate) fn still_there(container: &Path) -> Result<bool, WorktreeCopyError> {
    // `match` on the lookup: absence is the answer false, every other failure is reported.
    match std::fs::symlink_metadata(container) {
        Ok(_) => return Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(raw_failure(&error)),
    }
}

/// What:
///  What the record of the object a stage's creation made says about what stands at the container's name.
/// Why:
///   Three answers are needed:
/// the record proves the object and the folder holds only what the record accounts for,
/// it proves nothing
///  and the folder is kept with the reason the person reads,
/// or the folder is already gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Provenance = 'proved' | 'gone' | { unproved: string };
/// ```
pub(crate) enum Provenance {
    /// The record proves this wrapper made the object there,
    /// and the folder holds nothing it does not account for.
    Proved,
    /// Nothing stands at the name any more.
    Gone,
    /// No record of the object the creation made stands beside the claim at all,
    /// which is every stage a plain copy fills,
    /// so what decides that folder is the process that made it.
    Unrecorded,
    /// Nothing proves the folder is one the wrapper made and still holds what it made,
    /// in words the person reads.
    Unproved(String),
}

/// What:
///  The first entry of a stage the record cannot account for,
/// where the accounting is built.
/// Why:
///   Only the Linux build writes a record of a stage's object,
/// so only there can a folder be judged;
/// a build without it
///  keeps every such folder and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unaccounted = firstUnaccountedEntry(container, written);
/// ```
#[cfg(target_os = "linux")]
fn unaccounted_entry(
    container: &Path,
    written: std::time::SystemTime,
) -> Option<String> {
    return crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_entries_the_record_accounts_for::unaccounted_entry(
        container, written,
    );
}

/// `unaccounted_entry` where the accounting is not built.
#[cfg(not(target_os = "linux"))]
fn unaccounted_entry(
    _container: &Path,
    _written: std::time::SystemTime,
) -> Option<String> {
    return Some(String::from(
        "this build cannot examine what the folder holds, so nothing in it was removed",
    ));
}

/// What:
///  Whether the record beside a claim proves the object at the container's name is the one the wrapper made,
/// and that
///  the folder holds only what that record accounts for.
/// Why:
///   This is the whole proof the reaping of an add's stage rests on:
/// a record this release writes,
/// naming this container,
/// whose
///  identity is still the one at the name,
/// and a folder holding no entry born after the recorded instant except the ones
///  the wrapper itself makes there.
/// Anything less keeps the folder,
/// and the reason is the words the person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function provenanceOf(claim: string, container: string): Provenance;
/// ```
pub(crate) fn provenance_of(
    claim: &Path,
    container: &Path,
) -> Result<Provenance, WorktreeCopyError> {
    if !still_there(container)? {
        return Ok(Provenance::Gone);
    }
    let Some(made) = read_made(claim) else {
        let stands: bool =
            std::fs::symlink_metadata(made_record_beside_claim(claim).as_path()).is_ok();
        // A file that stands there and does not read is damage, which is said differently from an absent record, so the
        // person knows whether to look at a file of their own or at nothing.
        return Ok(match stands {
            true => Provenance::Unproved(String::from(
                "the record of the object its creation made does not read as this release writes it",
            )),
            // A stage a plain copy fills never gets this record: only a creation that records the object it is about to
            // make writes one (`worktree_copy_stage_made_object.rs`).
            false => Provenance::Unrecorded,
        });
    };
    if made.container.as_path() != container {
        return Ok(Provenance::Unproved(format!(
            "the record of the object its creation made names {} and not the folder the claim names",
            quote(made.container.to_string_lossy().as_ref())
        )));
    }
    // An entry born after the instant is examined first, so a person's own file there is named by its path.
    if let Some(reason) = unaccounted_entry(container, made.written) {
        return Ok(Provenance::Unproved(reason));
    }
    // The record a command writes before it creates the container names the container, the instant and no identity,
    // because an object's identity cannot be read before it exists. Such a record names the source the snapshot is
    // taken from and the transaction it must follow, and the filesystem writes both into the snapshot itself, so the
    // folder is judged by what it was made from and when, never by its shape: a plain directory answers with the
    // subvolume that holds it, and a snapshot another party took before that transaction answers with an earlier one.
    if made.object.is_none() {
        let Some(origin) = made.snapshot.as_ref() else {
            return Ok(Provenance::Unproved(String::from(
                "the record of the object its creation made names no object and no source the snapshot was taken from, so nothing proves which folder this is",
            )));
        };
        return match crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot_origin::proved_created_after_the_record(
            container, origin,
        ) {
            Ok(()) => Ok(Provenance::Proved),
            Err(reason) => Ok(Provenance::Unproved(reason)),
        };
    }
    if !is_the_recorded_object(container, &made) {
        return Ok(Provenance::Unproved(String::from(
            "the object there now is not the one the record of its creation made",
        )));
    }
    return Ok(Provenance::Proved);
}

/// What:
///  The words for a stage an add left that the reaping keeps,
/// with the reason it was kept.
/// Why:
///   The person reads which folder stands,
/// why nothing in it was changed,
/// and when to leave it alone.
/// A plain copy has no add record and its owner can still be writing.
/// Only an add gets the instructions for removing an interrupted add's folder.
///
/// What the person may do with an add's folder follows from these facts:
/// every command of the repository reads this name,
/// the folder's own directories are made writable first and its files need not be,
/// so a plain `rm -r` can fail on one,
/// and a command finishing an interrupted add's copy writes there under the dead add's claim,
/// so the process the line names is not the only one that may be writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!ofAnAdd) return `The copy of ignored files at ${path} was kept. ${reason}. Check for a writer first.`;
/// return howToRemoveAnInterruptedAdd(path, reason);
/// ```
pub(crate) fn kept_stage_words(
    container: &Path,
    of_an_add: bool,
    reason: &str,
) -> String {
    if !of_an_add {
        return format!(
            "monochromatic-git-policy-cli: the staging folder {} for a copy of ignored files was not changed because {reason}. Leave the folder and its claim in place while a copy may be running. Check for a running copy and save any files you need before removing the folder.",
            quote(container.to_string_lossy().as_ref())
        );
    }
    let quoted: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(container);
    return format!(
        "monochromatic-git-policy-cli: the stage {} was left by an interrupted `git worktree add` and was not changed: {reason}; when no `git` command of this repository is finishing a copy into that worktree, make its directories writable and remove it yourself: `chmod -R u+w -- {quoted}` and then `rm -r -- {quoted}`, or `btrfs subvolume delete -- {quoted}` when it is a snapshot.",
        quote(container.to_string_lossy().as_ref())
    );
}

/// What:
///  The words for a stage the reaping keeps because the process that made it still runs,
///  and the words for one it keeps because nothing proves that process gone or running.
/// Why:
///   A stage a plain copy fills has no record of the object its creation made,
/// so the person reads the other fact that decides it:
/// which process made the folder and what this command could make of it,
/// so a live copy is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keptStageWords(container, ofAnAdd, `the process that made it, process ${pid}, still runs, and no record of the object its creation made stands beside its claim`)
/// ```
pub(crate) fn kept_stage_of_a_live_maker_words(
    container: &Path,
    of_an_add: bool,
    pid: i64,
) -> String {
    return kept_stage_words(
        container,
        of_an_add,
        format!(
            "the process that made it, process {pid}, still runs, and no record of the object its creation made stands beside its claim"
        )
        .as_str(),
    );
}

/// What:
///  The words for a stage the reaping keeps because nothing proves the process that made it gone or running.
/// Why:
///   The person reads what could not be compared and,
/// where the record names one,
/// which process to look for,
/// so they can check for a live copy before changing the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keptStageWords(container, ofAnAdd, `nothing shows whether the process that made it, process ${pid}, still runs: ${reason}, and no record of the object its creation made stands beside its claim`)
/// ```
pub(crate) fn kept_stage_of_an_unjudged_maker_words(
    container: &Path,
    of_an_add: bool,
    pid: Option<i64>,
    reason: &str,
) -> String {
    let caused: String = match pid {
        Some(number) => format!(
            "nothing shows whether the process that made it, process {number}, still runs: {reason}"
        ),
        None => format!("nothing shows which process made it: {reason}"),
    };
    return kept_stage_words(
        container,
        of_an_add,
        format!("{caused}, and no record of the object its creation made stands beside its claim")
            .as_str(),
    );
}

/// What:
///  The words for a stage a live command is filling,
///  and for one whose filling command this reaping will not call dead.
/// Why:
///   The person reads that the folder is being written now,
/// by which process,
/// and that nothing was changed because of it,
/// and no command to remove it is offered:
/// what fills it may be a copy of their own that is still going.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the stage ${path} was left by an interrupted \`git worktree add\` and was not changed: the command filling it, process ${pid}, still runs.`
/// ```
pub(crate) fn kept_stage_a_live_command_is_filling_words(
    container: &Path,
    pid: i64,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the stage {} was left by an interrupted `git worktree add` and was not changed: the command filling it, process {pid}, still runs, so nothing here removes it while that command does.",
        quote(container.to_string_lossy().as_ref())
    );
}

/// The words for a stage whose filling command nothing proves gone,
/// with the reason the marker could not be judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `… and was not changed: nothing shows whether the command filling it still runs: ${reason}, so nothing here removes it.`
/// ```
pub(crate) fn kept_stage_of_an_unjudged_filling_command_words(
    container: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the stage {} was left by an interrupted `git worktree add` and was not changed: nothing shows whether the command filling it still runs: {reason}, so nothing here removes it.",
        quote(container.to_string_lossy().as_ref())
    );
}

/// What:
///  The words for a stage whose removal the filesystem refused.
/// Why:
///   The release before this round kept and named such a folder,
/// and a refusal is not the command's own failure:
/// the person reads what stands there,
/// why it stood,
/// and how to proceed with this kind of copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keptStageWords(container, ofAnAdd, `removing it was refused, so it stands as it was (${cause})`)
/// ```
pub(crate) fn kept_stage_that_could_not_be_removed_words(
    container: &Path,
    of_an_add: bool,
    cause: &str,
) -> String {
    return kept_stage_words(
        container,
        of_an_add,
        format!("removing it was refused, so it stands as it was ({cause})").as_str(),
    );
}

/// What:
///  The words for a name that does not hold a private stage of this account,
/// and what the wrapper made of the refusal.
/// Why:
///   A link,
/// a folder of another account and a path that is not its own canonical path are not this wrapper's to remove,
/// so the person is told what stands there and given no removal command:
/// the command would act on whatever the name reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the stage ${path} was left by an interrupted \`git worktree add\` and was not changed: the name does not hold a private directory of this account at its own canonical path (${cause}), so nothing there is this wrapper's to remove.`
/// ```
pub(crate) fn kept_stage_whose_name_is_not_its_own_words(
    container: &Path,
    cause: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the stage {} was left by an interrupted `git worktree add` and was not changed: the name does not hold a private directory of this account at its own canonical path ({cause}), so nothing there is this wrapper's to remove.",
        quote(container.to_string_lossy().as_ref())
    );
}

/// What:
///  The words for a stage an add left that the record of its maker proved gone,
///  and that the reaping therefore removed.
/// Why:
///   The person reads what went and which process turned out to be gone,
/// so a folder that held a copy of their ignored state does not disappear without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `removed the stage ${path} that an interrupted \`git worktree add\` left behind: the process that made it, process ${pid}, is not running (${why}).`
/// ```
pub(crate) fn removed_stage_of_a_gone_maker_words(
    container: &Path,
    pid: i64,
    why: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: removed the stage {} that an interrupted `git worktree add` left behind: the process that made it, process {pid}, is not running ({why}).",
        quote(container.to_string_lossy().as_ref())
    );
}

/// What:
///  The words for a stage an add left that the record proved and the reaping removed.
/// Why:
///   The person reads what went,
/// so a folder that held a copy of their ignored state does not disappear without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `removed the stage ${path} that an interrupted \`git worktree add\` left behind.`
/// ```
pub(crate) fn removed_stage_words(container: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: removed the stage {} that an interrupted `git worktree add` left behind.",
        quote(container.to_string_lossy().as_ref())
    );
}

/// What:
///  The words for a stage container a copy left that the reaping removed.
/// Why:
///   The same line the incumbent says,
/// so a copy's stage and an add's stage are told apart by what made them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `removed the stage ${path} that an interrupted ignored-state copy left behind.`
/// ```
pub(crate) fn removed_copy_stage_words(container: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: removed the stage {} that an interrupted ignored-state copy left behind.",
        quote(container.to_string_lossy().as_ref())
    );
}

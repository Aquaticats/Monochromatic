//! What:
//! The words a failed prune leaves behind:
//! the error it stopped at,
//! restated with everything this run had already removed,
//! the directory a recursive removal left partly gone,
//! and the removal of one version directory.
//! Why:
//! The report is the only place a person learns what a failed run deleted,
//! so a failure after a removal must name what is gone and never say that nothing was deleted,
//! and a copy another prune took first is no failure at all.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function afterRemoving(error: ToolchainError, removed: string[]): ToolchainError;
//! function partlyRemoved(directory: string, error: Error, removed: string[]): ToolchainError;
//! function removeAVersionDirectory(path: string, removed: string[]): boolean;
//! function whatALaterPruneDoesWithACopyItMovedAside(judged: Liveness): string;
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports the directory types a removal is held in.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports what this reader can say about the run that moved a copy aside,
/// and why it can say nothing,
/// which decides the sentence about who removes that copy.
use super::super::archive_staging::{
    Liveness,
    WhyItCannotBeJudged,
};
/// What:
/// `error`,
/// restated with what this run has already removed from the tree.
/// Why:
/// The report is the only place a person learns what a failed run deleted,
/// so a failure after a removal must name what is gone and never say that nothing was deleted.
pub(crate) fn after_removing(
    error: ToolchainError,
    removed: &[PathBuf],
) -> ToolchainError {
    if removed.is_empty() {
        return ToolchainError {
            kind: error.kind,
            message: format!("{}; nothing was deleted", error.message),
        };
    }
    let message: String = format!(
        "{}; already removed: {}",
        error.message,
        paths_named(removed)
    );
    return ToolchainError {
        kind: error.kind,
        message,
    };
}

/// What:
/// The failure of a recursive removal,
/// which may already have unlinked part of the tree,
/// with what else this run removed.
/// Why:
/// `remove_dir_all` unlinks what it can before it stops,
/// and the directory never reaches the list of removed directories,
/// so the report must name it and say that part of it may be gone,
/// whatever that list holds.
pub(super) fn partly_removed(
    directory: &Path,
    error: &std::io::Error,
    removed: &[PathBuf],
) -> ToolchainError {
    let mut message: String = format!(
        "cannot remove {}: {error}; part of it may be gone",
        directory.display()
    );
    if !removed.is_empty() {
        message.push_str(&format!(", and already removed: {}", paths_named(removed)));
    }
    return ToolchainError::failure(message);
}

/// The removed directories as one list of paths,
/// for a report.
fn paths_named(removed: &[PathBuf]) -> String {
    return removed
        .iter()
        .map(|path| return path.display().to_string())
        .collect::<Vec<String>>()
        .join(", ");
}

/// What:
/// Removes the version directory at `path`,
/// answering whether this run unlinked it,
/// and saying what a failed removal left.
/// Why:
/// Two `prune --toolchain` runs read the same locks and plan the same copy,
/// so the second one's removal meets a path the first has taken:
/// that is the outcome both runs wanted,
/// and a run that stopped there would leave its remaining deletions undone and print a failure about a copy that is
/// gone (L-1 of the second-pass read of `0.2.7-alpha.31`).
/// A copy another run took is not counted as this run's deletion,
/// because the report a person reads says what this run did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAVersionDirectory(path: string, removed: string[]): boolean  // throws
/// ```
pub(super) fn remove_a_version_directory(
    path: &Path,
    removed: &[PathBuf],
) -> Result<bool, ToolchainError> {
    return match fs::remove_dir_all(path) {
        Ok(()) => Ok(true),
        // What: the path is gone, which is the state the other run left behind it.
        // Why: nothing is left to delete, so this run's remaining deletions are still its work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return false;
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(partly_removed(path, &error, removed)),
    };
}

/// What:
/// What a person does about the copy a `prune --toolchain` moved aside and did not finish removing,
/// as the failure that leaves it and the line that prints it both say.
/// Why:
/// The copy sits under a hidden name,
/// so a person who reads the path cannot tell from the name alone who removes it,
/// and every message about that name says the same thing.
/// The sentence differs by what this reader can say about the run that moved the copy aside,
/// because the answers differ:
/// no run removes a name that carries no boot and no process namespace,
/// a run in another process namespace removes that namespace's name,
/// and a run after a reboot removes a name this boot cannot place by its start time.
/// One sentence for all of them promised a removal no run makes in two states
/// (M1 of the second-pass read of `0.2.7-alpha.32`),
/// and a person told it waited for a run that never came.
/// The last clause is the same in every state:
/// the copy was already decided against,
/// so deleting it by hand loses nothing a prune would keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatALaterPruneDoesWithACopyItMovedAside(judged: Liveness): string {
///   return `${whoRemovesIt(judged)}; ${DELETING_SUCH_A_COPY_BY_HAND_COSTS_NOTHING}`;
/// }
/// ```
pub(crate) fn what_a_later_prune_does_with_a_copy_it_moved_aside(judged: Liveness) -> String {
    return format!(
        "{}; {DELETING_SUCH_A_COPY_BY_HAND_COSTS_NOTHING}",
        who_removes_it(judged)
    );
}

/// What:
/// Which run removes a copy a prune moved aside,
/// said by what this reader can say about the run that moved it.
/// Why:
/// The sentence a person reads has to name a run that comes,
/// and the run that comes differs by the facts the name carries and by what this reader could read;
/// a run this reader still holds is removed by the next run of this process namespace,
/// whatever the copy's own start time says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoRemovesIt(judged: Liveness): string {
///   if (judged === 'running' || judged === 'gone') return THE_NEXT_PRUNE_IN_THIS_NAMESPACE_REMOVES_IT;
///   return whoRemovesACopyWhoseRunCannotBeJudged(judged.unknown);
/// }
/// ```
fn who_removes_it(judged: Liveness) -> &'static str {
    return match judged {
        Liveness::Running | Liveness::Gone => THE_NEXT_PRUNE_IN_THIS_NAMESPACE_REMOVES_IT,
        Liveness::Unknown(why) => who_removes_a_copy_whose_run_cannot_be_judged(why),
    };
}

/// What:
/// Which run removes a copy a prune moved aside,
/// said by the reason this reader concluded nothing about the run that moved it.
/// Why:
/// Each reason names a different remover or no remover at all,
/// so one sentence for all of them would promise a removal no run makes,
/// and here each reason is answered in one place for both messages that carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoRemovesACopyWhoseRunCannotBeJudged(why: WhyItCannotBeJudged): string {
///   const answers: Record<WhyItCannotBeJudged, string> = {
///     'this-run-cannot-place-itself': A_PRUNE_THAT_CAN_PLACE_ITSELF_REMOVES_IT,
///     'the-name-carries-no-boot-or-namespace': NO_RUN_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_PLACE,
///     'the-name-carries-no-start-time': ONLY_A_PRUNE_AFTER_A_REBOOT_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_START_TIME,
///     'the-name-is-of-another-process-namespace': A_PRUNE_IN_THAT_NAMESPACE_REMOVES_A_COPY_ANOTHER_NAMESPACE_WROTE,
///     'the-record-cannot-be-read': A_PRUNE_THAT_READS_THE_RECORD_REMOVES_A_COPY_WHOSE_RECORD_WAS_UNREADABLE,
///   };
///   return answers[why];
/// }
/// ```
fn who_removes_a_copy_whose_run_cannot_be_judged(why: WhyItCannotBeJudged) -> &'static str {
    return match why {
        WhyItCannotBeJudged::ThisRunCannotPlaceItself => A_PRUNE_THAT_CAN_PLACE_ITSELF_REMOVES_IT,
        WhyItCannotBeJudged::TheNameCarriesNoBootOrNamespace => {
            NO_RUN_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_PLACE
        }
        WhyItCannotBeJudged::TheNameCarriesNoStartTime => {
            ONLY_A_PRUNE_AFTER_A_REBOOT_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_START_TIME
        }
        WhyItCannotBeJudged::TheNameIsOfAnotherProcessNamespace => {
            A_PRUNE_IN_THAT_NAMESPACE_REMOVES_A_COPY_ANOTHER_NAMESPACE_WROTE
        }
        WhyItCannotBeJudged::TheRecordCannotBeRead => {
            A_PRUNE_THAT_READS_THE_RECORD_REMOVES_A_COPY_WHOSE_RECORD_WAS_UNREADABLE
        }
    };
}

/// What:
/// Which run removes a copy a prune moved aside whose remover this run holds,
/// as the failure that left the copy and the line about it say.
/// Why:
/// The run that moved the copy aside is the one reading these words,
/// so the copy waits for the next run of this process namespace,
/// and a reboot ends the run that holds it whatever the copy's start time says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NEXT_PRUNE_IN_THIS_NAMESPACE_REMOVES_IT = 'the next prune --toolchain in this process namespace removes it once the run that moved it aside has ended, and a prune that reads its own boot identifier after a reboot removes it too';
/// ```
const THE_NEXT_PRUNE_IN_THIS_NAMESPACE_REMOVES_IT: &str = "the next `prune --toolchain` in this process namespace removes it \
     once the run that moved it aside has ended, \
     and a prune that reads its own boot identifier after a reboot removes it too";

/// What:
/// Which run removes a copy a prune moved aside when this run cannot read its own boot or its own process namespace.
/// Why:
/// This run judges no name at all,
/// so the sentence names a reader that can read both and promises nothing of a run after a reboot:
/// the facts this reader misses are missing for a run after a reboot too, unless that run can read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_THAT_CAN_PLACE_ITSELF_REMOVES_IT = 'a prune --toolchain that can read its own boot and process namespace removes it once the run that moved it aside has ended, and this run cannot read one of the two, so it judges no name at all';
/// ```
const A_PRUNE_THAT_CAN_PLACE_ITSELF_REMOVES_IT: &str = "a `prune --toolchain` that can read its own boot and process namespace \
     removes it once the run that moved it aside has ended, \
     and this run cannot read one of the two, so it judges no name at all";

/// What:
/// Which run removes a copy whose name carries no boot and no process namespace.
/// Why:
/// No fact in the name places the run that moved the copy aside,
/// so no boot can differ and no run ever judges it:
/// the promise a run after a reboot makes is false for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_RUN_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_PLACE = 'no prune --toolchain removes it, not even after a reboot, because its name carries no boot and no process namespace to judge the run that moved it aside by';
/// ```
const NO_RUN_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_PLACE: &str = "no `prune --toolchain` removes it, \
     not even after a reboot, \
     because its name carries no boot and no process namespace to judge the run that moved it aside by";

/// What:
/// Which run removes a copy whose name carries this boot and this process namespace but no start time.
/// Why:
/// A run of this boot reads the zero in the name as a moment nobody reported and concludes nothing,
/// while a run after a reboot judges the name by the boot alone,
/// which is another one by then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_A_PRUNE_AFTER_A_REBOOT_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_START_TIME = 'no prune --toolchain in this boot removes it, because the name carries no start time to judge the run that moved it aside by, and the next prune that reads its own boot identifier after a reboot removes it';
/// ```
const ONLY_A_PRUNE_AFTER_A_REBOOT_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_START_TIME: &str =
    "no `prune --toolchain` in this boot removes it, \
     because the name carries no start time to judge the run that moved it aside by, \
     and the next prune that reads its own boot identifier after a reboot removes it";

/// What:
/// Which run removes a copy another process namespace wrote.
/// Why:
/// The process numbers of one namespace mean nothing in another,
/// so a run inside the namespace that wrote the name judges it and this run cannot,
/// and a reboot removes it because no process survives one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_IN_THAT_NAMESPACE_REMOVES_A_COPY_ANOTHER_NAMESPACE_WROTE = 'a prune --toolchain in the process namespace that wrote it removes it once that run has ended, a prune that reads its own boot identifier after a reboot removes it too, and no run in this process namespace judges it';
/// ```
const A_PRUNE_IN_THAT_NAMESPACE_REMOVES_A_COPY_ANOTHER_NAMESPACE_WROTE: &str =
    "a `prune --toolchain` in the process namespace that wrote it removes it \
     once that run has ended, \
     a prune that reads its own boot identifier after a reboot removes it too, \
     and no run in this process namespace judges it";

/// What:
/// Which run removes a copy whose remover's record this run could not read.
/// Why:
/// An unreadable record is not a dead process,
/// so this run concludes nothing;
/// a run whose read answers judges the name,
/// and a reboot removes it because no process survives one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_THAT_READS_THE_RECORD_REMOVES_A_COPY_WHOSE_RECORD_WAS_UNREADABLE = 'a prune --toolchain whose read of that process record answers removes it once the run that moved it aside has ended, a prune that reads its own boot identifier after a reboot removes it too, and this run read of the record said nothing';
/// ```
const A_PRUNE_THAT_READS_THE_RECORD_REMOVES_A_COPY_WHOSE_RECORD_WAS_UNREADABLE: &str =
    "a `prune --toolchain` whose read of that process's record answers removes it \
     once the run that moved it aside has ended, \
     a prune that reads its own boot identifier after a reboot removes it too, \
     and this run's read of the record said nothing";

/// What:
/// What deleting a copy a prune moved aside by hand costs,
/// which is the same in every state of that name.
/// Why:
/// The copy was decided against before it was moved:
/// the pass over hidden names removes such a name whatever the known locks say,
/// so a person who deletes it takes nothing a prune keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETING_SUCH_A_COPY_BY_HAND_COSTS_NOTHING = 'deleting it by hand loses nothing a prune would keep, because the run that moved it aside chose to delete this copy whatever the known locks say';
/// ```
const DELETING_SUCH_A_COPY_BY_HAND_COSTS_NOTHING: &str = "deleting it by hand loses nothing a prune would keep, \
     because the run that moved it aside chose to delete this copy whatever the known locks say";

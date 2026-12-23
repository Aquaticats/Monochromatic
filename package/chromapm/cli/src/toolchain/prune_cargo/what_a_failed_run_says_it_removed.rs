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

/// Imports what this reader can say about the run that moved a copy aside,
/// and why it can say nothing,
/// which decides the sentence about who removes that copy.
use super::super::archive_staging::{
    Liveness,
    Owner,
    REMOVING_PURPOSE,
    WhyItCannotBeJudged,
    hidden_sibling,
};
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// What:
/// `error`,
/// restated with what this run has already removed from the tree.
/// Why:
/// The report is the only place a person learns what a failed run deleted,
/// so a failure after a removal must name what is gone and never say that nothing was deleted.
/// The clause joins the refusal's last part,
/// where the text form would have put it,
/// so the parts before it stay parts of their own.
pub(crate) fn after_removing(
    error: ToolchainError,
    removed: &[PathBuf],
) -> ToolchainError {
    // What:     the refusal's own parts, which the clause about the removal is added to.
    // Why:      a part is what a person reads as a unit, and the refusal's structure must survive a restatement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [...error.lines];
    // ```
    let mut parts: Vec<String> = error.lines;
    // What:     the clause a run that removed something adds, or the words a run that removed nothing adds.
    // Why:      the two arms say opposite things and only this function knows which one is true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clause = removed.length === 0 ? '; nothing was deleted' : `; already removed: ${pathsNamed(removed)}`;
    // ```
    let clause: String = if removed.is_empty() {
        String::from("; nothing was deleted")
    } else {
        format!("; already removed: {}", paths_named(removed))
    };
    // What:     the refusal's last part, which gains the clause.
    // Why:      a refusal of no part gets no clause, and one that has a part keeps every part it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = parts[parts.length - 1]; if (last !== undefined) parts[parts.length - 1] = last + clause;
    // ```
    if let Some(last) = parts.last_mut() {
        last.push_str(&clause);
    }
    return ToolchainError {
        kind: error.kind,
        lines: parts,
    };
}

/// What:
/// `result` on success,
/// or its refusal restated with what this run has already removed.
/// Why:
/// Every removal site wraps a fallible call the same way,
/// so one helper keeps the restatement in one place without a closure capturing the removed list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterRemovingOn<T>(result: Result<T, ToolchainError>, removed: string[]): Result<T, ToolchainError>
/// ```
pub(super) fn after_removing_on<T>(
    result: Result<T, ToolchainError>,
    removed: &[PathBuf],
) -> Result<T, ToolchainError> {
    return match result {
        Ok(value) => Ok(value),
        Err(error) => Err(after_removing(error, removed)),
    };
}

/// What:
/// One removed path as the text a report names it by.
/// Why:
/// A report joins the removed paths with commas,
/// and a named helper keeps that join free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: PathBuf): string { return String(path); }
/// ```
fn path_text(path: &Path) -> String {
    return path.display().to_string();
}

/// The removed directories as one list of paths,
/// for a report.
fn paths_named(removed: &[PathBuf]) -> String {
    return removed
        .iter()
        .map(PathBuf::as_path)
        .map(path_text)
        .collect::<Vec<String>>()
        .join(", ");
}

/// What:
/// Removes the version directory at `path`,
/// answering whether this run unlinked it,
/// and saying what a failed removal left.
/// Why:
/// Two `store prune` runs read the same locks and plan the same copy,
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
    let remover: Owner = Owner::here();
    let taken_aside: PathBuf = hidden_sibling(path, REMOVING_PURPOSE, remover.clone());
    match fs::rename(path, &taken_aside) {
        Ok(()) => {}
        // What: the path is gone, which is the state the other run left behind it.
        // Why: nothing is left to delete, so this run's remaining deletions are still its work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return false;
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(after_removing(
                ToolchainError::failure(format!(
                    "cannot move {} aside to remove it: {error}",
                    shown_in_a_sentence(path)
                )),
                removed,
            ));
        }
    }
    match fs::remove_dir_all(&taken_aside) {
        Ok(()) => return Ok(true),
        Err(error) => {
            let mut message: String = format!(
                "cannot remove {}: {error}; part of it may be gone; this run moved it aside to {} and {}",
                shown_in_a_sentence(path),
                shown_in_a_sentence(&taken_aside),
                what_a_later_prune_does_with_a_copy_it_moved_aside(remover.liveness())
            );
            if !removed.is_empty() {
                message.push_str(&format!(", and already removed: {}", paths_named(removed)));
            }
            return Err(ToolchainError::failure(message));
        }
    }
}

/// What:
/// What a person does about the copy a `store prune` moved aside and did not finish removing,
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
///   if (judged === 'running' || judged === 'gone') return A_PRUNE_THAT_READS_THIS_RUNS_RECORD_REMOVES_IT;
///   return whoRemovesACopyWhoseRunCannotBeJudged(judged.unknown);
/// }
/// ```
fn who_removes_it(judged: Liveness) -> &'static str {
    return match judged {
        Liveness::Running | Liveness::Gone => A_PRUNE_THAT_READS_THIS_RUNS_RECORD_REMOVES_IT,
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
///     'this-run-cannot-place-itself': A_PRUNE_THAT_READS_BOTH_FACTS_JUDGES_IT,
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
        WhyItCannotBeJudged::ThisRunCannotPlaceItself => A_PRUNE_THAT_READS_BOTH_FACTS_JUDGES_IT,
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
/// Which run removes a copy a prune moved aside whose remover this run holds.
/// Why:
/// Such a copy goes when a run of this process namespace reads that run as ended,
/// which needs three reads to answer:
/// this run's record,
/// the boot of the name,
/// and the reader's own boot and process namespace;
/// and any run after a reboot removes it,
/// because no process survives one and the boot of the name is another boot by then,
/// although that run still has to read both of its own facts to say so.
/// A sentence that named a run and left the reads out promised a removal a `hidepid` mount keeps from coming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_THAT_READS_THIS_RUNS_RECORD_REMOVES_IT = 'a store prune of this process namespace removes it once the run that moved it aside has ended, when its read of that run record and of its own boot and process namespace answer, and any prune after a reboot that can read its own boot and process namespace removes it';
/// ```
const A_PRUNE_THAT_READS_THIS_RUNS_RECORD_REMOVES_IT: &str = "a `store prune` of this process namespace removes it \
     once the run that moved it aside has ended, \
     when its read of that run's record and of its own boot and process namespace answer, \
     and any prune after a reboot that can read its own boot and process namespace removes it";

/// What:
/// Which run removes a copy a prune moved aside when this run cannot read its own boot or its own process namespace.
/// Why:
/// This run judges no name at all,
/// and the facts it cannot read are the reader's,
/// so the reason says nothing about whether a run that reads them judges this name:
/// such a run judges it by the facts its name carries,
/// which may be another namespace's or a zero start time,
/// and the sentence promises no removal it cannot know of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_THAT_READS_BOTH_FACTS_JUDGES_IT = 'this run cannot read its own boot or its own process namespace, so it judges no name at all, and a prune that can read both judges this one by the facts its name carries';
/// ```
const A_PRUNE_THAT_READS_BOTH_FACTS_JUDGES_IT: &str = "this run cannot read its own boot or its own process namespace, \
     so it judges no name at all, \
     and a prune that can read both judges this one by the facts its name carries";

/// What:
/// Which run removes a copy whose name carries no boot and no process namespace.
/// Why:
/// No fact in the name places the run that moved the copy aside,
/// so no boot can differ and no run ever judges it:
/// the promise a run after a reboot makes is false for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_RUN_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_PLACE = 'no store prune removes it, not even after a reboot, because its name carries no boot and no process namespace to judge the run that moved it aside by';
/// ```
const NO_RUN_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_PLACE: &str = "no `store prune` removes it, \
     not even after a reboot, \
     because its name carries no boot and no process namespace to judge the run that moved it aside by";

/// What:
/// Which run removes a copy whose name carries this boot and this process namespace but no start time.
/// Why:
/// A run of this boot reads the zero in the name as a moment nobody reported and concludes nothing,
/// while a run after a reboot judges the name by the boot alone,
/// which is another one by then,
/// once it has read its own boot and its own process namespace,
/// which every comparison of this kind needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_A_PRUNE_AFTER_A_REBOOT_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_START_TIME = 'no store prune in this boot removes it, because the name carries no start time to judge the run that moved it aside by, and a prune after a reboot that can read its own boot and process namespace removes it';
/// ```
const ONLY_A_PRUNE_AFTER_A_REBOOT_REMOVES_A_COPY_WHOSE_NAME_CARRIES_NO_START_TIME: &str = "no `store prune` in this boot removes it, \
     because the name carries no start time to judge the run that moved it aside by, \
     and a prune after a reboot that can read its own boot and process namespace removes it";

/// What:
/// Which run removes a copy another process namespace wrote.
/// Why:
/// The process numbers of one namespace mean nothing in another,
/// so only a run inside the namespace that wrote the name judges it before a reboot,
/// and that run needs its own facts and the name's record to answer;
/// a reboot ends the run that holds the copy whatever the namespace says,
/// because the boot is compared before it.
/// A clause that said no run of this namespace ever judges the name was false after a reboot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_IN_THAT_NAMESPACE_REMOVES_A_COPY_ANOTHER_NAMESPACE_WROTE = 'no store prune of this process namespace judges it before a reboot, a prune in the namespace that wrote it removes it once that run has ended when its reads of that run and of its own boot and process namespace answer, and a prune after a reboot that can read its own boot and process namespace removes it';
/// ```
const A_PRUNE_IN_THAT_NAMESPACE_REMOVES_A_COPY_ANOTHER_NAMESPACE_WROTE: &str = "no `store prune` of this process namespace judges it before a reboot, \
     a prune in the namespace that wrote it removes it once that run has ended \
     when its reads of that run and of its own boot and process namespace answer, \
     and a prune after a reboot that can read its own boot and process namespace removes it";

/// What:
/// Which run removes a copy whose remover's record this run could not read.
/// Why:
/// An unreadable record is not a dead process,
/// so this run concludes nothing;
/// a run whose read answers judges the name,
/// and a reboot removes it because no process survives one.
/// Both promises rest on the reading run's own boot and process namespace,
/// which every comparison of this kind reads first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PRUNE_THAT_READS_THE_RECORD_REMOVES_A_COPY_WHOSE_RECORD_WAS_UNREADABLE = 'a store prune whose read of that process record answers removes it once the run that moved it aside has ended, when it can read its own boot and process namespace, and a prune after a reboot that can read both removes it too, and this run read of the record said nothing';
/// ```
const A_PRUNE_THAT_READS_THE_RECORD_REMOVES_A_COPY_WHOSE_RECORD_WAS_UNREADABLE: &str = "a `store prune` whose read of that process's record answers removes it \
     once the run that moved it aside has ended, \
     when it can read its own boot and process namespace, \
     and a prune after a reboot that can read both removes it too, \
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

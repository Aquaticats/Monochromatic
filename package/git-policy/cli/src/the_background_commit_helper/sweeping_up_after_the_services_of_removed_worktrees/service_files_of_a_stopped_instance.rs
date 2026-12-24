use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::JournalAfterStop;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::Kept;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::KeptJournal;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_files_of_a_stopped_instance_journal_entries::kept_entry_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::TAG;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
/// What:
///  Import the removal that takes only what was listed.
/// Why:
///   A service that writes while the journal goes loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listedIn, removeWhatWasListed } from './service_journal_removal_of_what_was_judged';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_journal_removal_of_what_was_judged::{
    listed_in,
    remove_what_was_listed,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The journal folder of an instance,
///  and nothing when the caller has no state directory to look in.
/// Why:
///   The folder is named in the lines that keep it,
/// so the words and the removal name the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// journalOfTheInstance(stateDir, instance) // stateDir && join(stateDir, SERVICE_UNIT, 'service', instance)
/// ```
pub fn journal_of_the_instance(
    state_dir: Option<&Path>,
    instance: &str,
) -> Option<PathBuf> {
    let state: &Path = state_dir?;
    return Some(journal_of(
        state.join(SERVICE_UNIT.current).as_path(),
        instance,
    ));
}

/// What:
///  The first entry of a stopped instance's journal that is work a person may still want,
///  with the words that say what it is,
///  and nothing when every entry is a landed batch's record or a folder the service left empty.
/// Why:
///   A service that stops its own socket never removes its own journal,
/// because it is still one of its writers (`service_units_of_removed_worktrees.rs`),
/// and work in that journal is still the person's business:
/// it is named in the service's own log so they can look,
/// and the sweep names it again when it finally removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workAPersonMayWant(stateDir, instance) // { journal, entry, reason } or undefined
/// ```
pub fn work_a_person_may_want(
    state_dir: Option<&Path>,
    instance: &str,
) -> Option<KeptJournal> {
    let journal: PathBuf = journal_of_the_instance(state_dir, instance)?;
    return match kept_entry_of(journal.as_path(), &ClaimTime::read()) {
        Ok(Some(Kept::Work(entry, reason))) => Some(KeptJournal {
            journal,
            entry,
            reason,
        }),
        Err(reason) => Some(KeptJournal {
            journal,
            entry: String::from("something this command could not read"),
            reason,
        }),
        _ => None,
    };
}

/// What:
///  The answer for a journal whose service was already proven gone:
///  it is still unused.
///  `&()` is a borrow of the empty value,
///  as `undefined`.
/// Why:
///   The removal asks its caller this,
///  and this caller has nothing further to look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alwaysUnused = (): boolean => true;
/// ```
fn always_unused(_nothing: &()) -> bool {
    return true;
}

/// What:
///  Removes the service journal of an instance whose units were stopped,
///  when every entry in it is the record of a batch that landed that no client can still read,
///  given that the service which writes it is gone,
///  and says what kept it otherwise.
/// Why:
///   Keeping those records left one state directory per removed worktree with up to `DONE_RETAINED` files in it,
/// and nothing swept them;
/// the note and the socket file go with the journal,
/// so no later survey asks this instance about its worktree.
/// A journal that holds anything else is kept whole and reported,
/// a journal a client may still read is kept quietly for it,
/// and a service that may still write keeps the journal and the files that name it,
/// which a later sweep tries again.
/// A state directory that is not known removes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeJournalOfAStoppedInstance(stateDir, instance, serviceIsGone) // 'removed' | { journal, entry, reason } | { keptForAReader: journal }
/// ```
pub fn remove_journal_of_a_stopped_instance(
    state_dir: Option<&Path>,
    instance: &str,
    service_is_gone: bool,
) -> Option<JournalAfterStop> {
    let state: &Path = state_dir?;
    let journal: PathBuf = journal_of_the_instance(Some(state), instance)?;
    // A service that may still run writes into the journal, so nothing about it is decided here.
    if !service_is_gone {
        return Some(JournalAfterStop::StillRead(KeptJournal {
            journal,
            entry: format!("the service of the instance {instance}"),
            reason: String::from("the service that writes it may still be running"),
        }));
    }
    // The list is taken before the judgment, so a record written after it is never removed.
    let listed = listed_in(journal.as_path());
    return Some(match kept_entry_of(journal.as_path(), &ClaimTime::read()) {
        Ok(None) => {
            // What: A journal that is not there is already removed; otherwise what was listed goes, and nothing else.
            // Why:  A service that arrived keeps its record and its folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const removed = !existsSync(journal) || removeWhatWasListed(journal, listed, undefined, () => true);
            // ```
            let removed: Result<bool, String> = match journal.exists() {
                true => match listed {
                    Ok(entries) => remove_what_was_listed(
                        journal.as_path(),
                        entries.as_slice(),
                        &(),
                        always_unused,
                    ),
                    Err(reason) => Err(reason),
                },
                false => Ok(true),
            };
            let failure: Option<String> = match removed {
                Ok(true) => None,
                Ok(false) => Some(String::from(
                    "something was written into it while it was removed",
                )),
                Err(error) => Some(error),
            };
            if let Some(error) = failure {
                warn(TAG, format!("the journal of {instance} could not be removed ({error}), so it is left at {}", journal.display()).as_str());
                JournalAfterStop::StillRead(KeptJournal {
                    journal,
                    entry: String::from("something this command could not remove"),
                    reason: String::from("it could not be removed"),
                })
            } else {
                JournalAfterStop::Removed
            }
        }
        Ok(Some(Kept::Work(entry, reason))) => JournalAfterStop::HoldsWork(KeptJournal {
            journal,
            entry,
            reason,
        }),
        Ok(Some(Kept::Read(entry, reason))) => JournalAfterStop::StillRead(KeptJournal {
            journal,
            entry,
            reason: String::from(reason),
        }),
        Err(reason) => JournalAfterStop::HoldsWork(KeptJournal {
            journal,
            entry: String::from("something this command could not read"),
            reason,
        }),
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_files_of_a_stopped_instance_tests.rs"]
mod tests;

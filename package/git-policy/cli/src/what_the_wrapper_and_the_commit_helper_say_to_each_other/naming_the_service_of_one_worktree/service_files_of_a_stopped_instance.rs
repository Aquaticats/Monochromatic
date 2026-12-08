use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::names_this_release_and_the_one_before::wrapper_names_old_and_new::SERVICE_UNIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_files_of_a_stopped_instance_journal_entries::JournalAfterStop;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_files_of_a_stopped_instance_journal_entries::Kept;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_files_of_a_stopped_instance_journal_entries::KeptJournal;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_files_of_a_stopped_instance_journal_entries::kept_entry_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_files_of_a_stopped_instance_note_beside_socket::TAG;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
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
    return Some(match kept_entry_of(journal.as_path(), &ClaimTime::read()) {
        Ok(None) => {
            if let Err(error) = std::fs::remove_dir_all(journal.as_path())
                && error.kind() != std::io::ErrorKind::NotFound
            {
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

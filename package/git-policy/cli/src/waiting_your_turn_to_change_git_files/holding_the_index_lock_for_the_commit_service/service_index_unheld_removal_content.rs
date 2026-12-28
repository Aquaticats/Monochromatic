//! What:
//!  Whether an open index lock carries no service marker and which removable content it holds.
//! Why:
//!  An empty lock keeps its own proof,
//!  while a lock whose content is not a whole index may be removed only where the proof
//!  covers a cut lock too;
//!  a whole index or content this reader cannot judge keeps the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removableContent(file, index); // 'empty' | 'not-whole' | undefined
//! ```

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::whole_index_judged_from_the_file::{
    IndexContent,
    judge_index_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_of_file;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_record_reads::proved_gone_writer;
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::PidFile;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::LockMetadata;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::Disuse;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_found::PidFile as JudgedPidFile;
use std::io::{
    Seek,
    SeekFrom,
};
use std::path::Path;

/// The removable content an open lock was judged to hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RemovableIndexContent {
    /// No bytes at all:
    /// the owner's removal of 2026-11-07 covers it.
    Empty,
    /// Bytes that are not a whole index:
    /// a writer died before its last byte.
    NotWholeIndex,
}

/// What:
///  The open lock's removable content,
///  when it carries no service marker and holds either no bytes or content that is not a whole index.
/// Why:
///  A whole index is what a native `git commit --all`,
///  `--only` or with paths keeps in the lock through its editor;
///  the empty lock and the cut lock also differ in which PID-file proofs may remove them.
pub(crate) fn removable_content(
    file: &mut std::fs::File,
    index: &Path,
) -> Option<RemovableIndexContent> {
    if file.seek(SeekFrom::Start(0)).is_err() {
        return None;
    }
    if marker_of_file(file).is_some() {
        return None;
    }
    return match judge_index_at(file, index) {
        IndexContent::Empty => Some(RemovableIndexContent::Empty),
        IndexContent::NotWholeIndex => Some(RemovableIndexContent::NotWholeIndex),
        IndexContent::WholeIndex | IndexContent::Unjudged(_) => None,
    };
}

/// What:
///  Whether a cut lock's PID file names no number this process table has and no wrapper record names it.
/// Why:
///  A cut lock whose PID file names a number this table does not have is cleared only where a record of our own
///  commands proves that very process ended:
///  a Git of another PID namespace writes such a number too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = cutLockHasNoProofOfItsWriter(index, content, pidFile);
/// ```
pub(crate) fn cut_lock_has_no_proof_of_its_writer(
    index: &Path,
    content: RemovableIndexContent,
    pid_file: &PidFile,
) -> bool {
    let cut_content: bool = content == RemovableIndexContent::NotWholeIndex;
    return cut_content
        && matches!(pid_file, PidFile::Owner(pid, owner) if owner.gone() && proved_gone_writer(common_directory_of(index.parent().unwrap_or(Path::new("."))).as_path(), *pid).is_none());
}

/// What:
///  Whether the open lock still holds the removable content it was judged to hold.
/// Why:
///  A Git that wrote the index into the lock while the scan ran is the editor-phase holder,
///  so the file is judged again through the descriptor it was opened with as late as the removal can be decided.
///
/// In TS you'd write (pseudocode):
///
pub(crate) fn still_the_removable_content(
    file: &mut std::fs::File,
    index: &Path,
    content: RemovableIndexContent,
) -> bool {
    let Ok(filled) = file.metadata() else {
        return false;
    };
    return filled.is_file() && removable_content(file, index) == Some(content);
}

/// What:
///  Whether the disuse proof holds for the lock's PID file and the live-writer answer.
/// Why:
///  An empty lock and a cut lock share the PID-file rules,
///  and only some cases mark the stale PID file to be set aside with the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proved = disuse_is_proved(disuse, pidFile, pidState, identity, noLiveWriter, stalePidFile);
/// ```
pub(crate) fn disuse_is_proved(
    disuse: Disuse,
    pid_file: &PidFile,
    pid_state: &JudgedPidFile,
    identity: &LockMetadata,
    no_live_writer: bool,
    stale_pid_file: &mut bool,
) -> bool {
    return match disuse {
        Disuse::Unowned => match pid_file {
            // A PID file that names nobody says nothing, so the other proofs decide and it goes with the lock.
            PidFile::Absent => no_live_writer,
            PidFile::Malformed(_) | PidFile::Unreadable(_) => {
                *stale_pid_file = true;
                no_live_writer
            }
            PidFile::Owner(_, owner) => match pid_state {
                JudgedPidFile::Names(_) if owner.names_git() && !owner.starts_after(identity) => {
                    false
                }
                JudgedPidFile::Names(_) | JudgedPidFile::Unproven(_) if owner.gone() => true,
                JudgedPidFile::Names(_) | JudgedPidFile::Unproven(_)
                    if owner.starts_after(identity) =>
                {
                    *stale_pid_file = true;
                    true
                }
                // A PID file born strictly before the lock belongs to an earlier holder, so it is no record of this lock's maker.
                JudgedPidFile::Older(_) => {
                    *stale_pid_file = owner.gone() || owner.starts_after(identity);
                    no_live_writer
                }
                _ => false,
            },
        },
    };
}

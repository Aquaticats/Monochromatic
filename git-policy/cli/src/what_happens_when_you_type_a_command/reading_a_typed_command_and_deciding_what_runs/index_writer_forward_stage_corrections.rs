//! What:
//!  The callback that hands an isolated merge's corrections to the commit command's private-index staging.
//! Why:
//!  The isolated merge raises package versions in its tree without importing the commit command's folder,
//!  so the forwarded index writer,
//!  which already uses that folder,
//!  passes the staging method in as the merge's input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function stageCorrectionsInThePrivateIndex(context, cwd, index, corrections) { stageCorrections({ context, cwd, index }, corrections); }
//! ```

/// Running real Git for the location query.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Borrowed filesystem paths handed to the private-index writer.
use std::path::Path;
/// Shared byte handles the correction records hold.
use std::rc::Rc;
/// The candidate modes the private-index writer takes.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// The whole-content correction record the private-index writer takes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::Correction;
/// The commit command's private-index staging,
/// the code this callback hands the merge's corrections to.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::private_index_stage::{
    PrivateStage,
    stage_corrections,
};

/// What:
///  Writes each correction's bytes and index entry into the private index at the given path,
///  through the commit command's own staging.
/// Why:
///  The isolated merge raises package versions in its tree without importing the commit command's folder,
///  so this caller already using that folder hands the staging in as the merge's input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageCorrectionsInThePrivateIndex(context, cwd, index, corrections) { stageCorrections({ context, cwd, index }, corrections); }
/// ```
pub(crate) fn stage_corrections_in_the_private_index(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    corrections: &[(Vec<u8>, u32, Vec<u8>, Vec<u8>)],
) -> Result<(), String> {
    let mut written: Vec<Correction> = Vec::with_capacity(corrections.len());
    for (path, mode, before, after) in corrections {
        let candidate_mode: CandidateMode = match *mode {
            0o100644 => CandidateMode::Regular,
            0o100755 => CandidateMode::Executable,
            0o120000 => CandidateMode::Symlink,
            0o160000 => CandidateMode::Gitlink,
            other => {
                return Err(format!(
                    "a correction names file mode {other:o}, which is no Git mode"
                ));
            }
        };
        written.push(Correction {
            path: path.clone(),
            mode: candidate_mode,
            before: Rc::from(before.as_slice()),
            after: Rc::from(after.as_slice()),
        });
    }
    let stage: PrivateStage<'_> = PrivateStage {
        context,
        cwd,
        index,
        object_directory: None,
    };
    return stage_corrections(&stage, written.as_slice());
}

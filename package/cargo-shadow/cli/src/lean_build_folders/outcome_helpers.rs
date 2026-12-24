//! What:
//! The outcome constructors shared by the fast phase and the dry run.
//! Why:
//! A folder that vanished,
//! one whose times could not be read and one skipped by the deadline get one sentence each wherever they are produced.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function keepFromAgeError(folder: string, error: AgeUnknown): FolderOutcome
//! export function skipOutcome(folder: string, why: string): FolderOutcome
//! ```
/// The folder age error.
use super::folder_age::AgeUnknown;
/// The verdict and keep types.
use super::verdicts::{
    FolderKeepCause,
    FolderKeepReason,
    FolderOutcome,
    FolderVerdict,
};
/// The path type.
use std::path::Path;

/// What:
/// `pub(super) fn keep_from_age_error(folder, error) -> FolderOutcome` turns a survey failure into a kept outcome.
/// Why:
/// A folder that vanished and one whose timestamps could not be read each get their own keep cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function keepFromAgeError(folder: string, error: AgeUnknown): FolderOutcome { ... }
/// ```
pub(super) fn keep_from_age_error(
    folder: &Path,
    error: &AgeUnknown,
) -> FolderOutcome {
    return match error {
        AgeUnknown::Gone => FolderOutcome {
            folder: folder.to_path_buf(),
            verdict: FolderVerdict::Keep(FolderKeepReason {
                cause: FolderKeepCause::GoneBeforeJudged,
                why: String::from("it was gone before this pass judged it"),
            }),
        },
        AgeUnknown::FolderNotRead(not_read) => FolderOutcome {
            folder: folder.to_path_buf(),
            verdict: FolderVerdict::Keep(FolderKeepReason {
                cause: FolderKeepCause::Unreadable,
                why: format!(
                    "the folder {:?} could not be listed, so its timestamps were not read: {}",
                    not_read.folder, not_read.why
                ),
            }),
        },
        AgeUnknown::Unreadable {
            path,
            why,
        } => FolderOutcome {
            folder: folder.to_path_buf(),
            verdict: FolderVerdict::Keep(FolderKeepReason {
                cause: FolderKeepCause::Unreadable,
                why: format!("{} could not be read: {why}", path.display()),
            }),
        },
        AgeUnknown::DeadlinePassed => FolderOutcome {
            folder: folder.to_path_buf(),
            verdict: FolderVerdict::Skip(String::from(
                "the deadline passed while its profile directories were listed",
            )),
        },
    };
}

/// What:
/// `pub(super) fn skip_outcome(folder, why) -> FolderOutcome` is one skipped outcome.
/// Why:
/// One constructor keeps the folder and sentence together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const skipOutcome = (folder: string, why: string): FolderOutcome => ({ folder, verdict: { skip: why } })
/// ```
pub(super) fn skip_outcome(
    folder: &Path,
    why: String,
) -> FolderOutcome {
    return FolderOutcome {
        folder: folder.to_path_buf(),
        verdict: FolderVerdict::Skip(why),
    };
}

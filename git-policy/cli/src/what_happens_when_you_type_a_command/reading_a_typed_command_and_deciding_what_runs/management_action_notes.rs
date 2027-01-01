//! What:
//!  The notes the doctor's action gains on standard error:
//!  the commit service units of worktrees that no longer exist,
//!  and the batches an earlier release left open for this worktree.
//! Why:
//!  Both are informational and read-only,
//!  neither changes the status or standard output,
//!  and both leave a run that could not examine the repository alone;
//!  one file holds them so the management decision keeps within its line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // management_action_notes.ts: the notes appended to a doctor action.
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// The exit shapes a note is appended to.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
/// Which repository a Git start runs in.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_repository_selection::{
    Selection,
    status_git_dir,
};
/// The note about the batches an earlier release left open,
/// and where this worktree keeps them.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_settle_earlier_batches::{
    earlier_batches_note,
    state_dir_of,
};
/// The commit service units of worktrees that no longer exist.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_stop_units_of_removed_worktrees::units_note;
/// `OsString` is owned operating-system text of raw OS bytes.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The doctor's action with the note about commit service units that belong to worktrees that no longer exist.
/// Why:
///   Like the note about earlier batches it is informational and read-only,
/// and a run that could not examine the repository (status 2) gets none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withUnitsNote(action, environment)
/// ```
pub fn with_units_note(
    action: Action,
    environment: &[(OsString, OsString)],
) -> Action {
    // `match` picks the exit shape and gives its report back unchanged;
    //  `stderr: text` binds the field under a new name.
    match action {
        Action::Exit {
            code,
            stdout,
            stderr,
        } => {
            if code == ENGINE_FAILURE_EXIT_CODE {
                return Action::Exit {
                    code,
                    stdout,
                    stderr,
                };
            }
            let note: String = units_note(environment);
            return Action::Exit {
                code,
                stdout,
                stderr: format!("{stderr}{note}"),
            };
        }
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => {
            if code == ENGINE_FAILURE_EXIT_CODE {
                return Action::ExitBytes {
                    code,
                    stdout,
                    stderr,
                };
            }
            let note: String = units_note(environment);
            let mut explained: Vec<u8> = stderr;
            explained.extend_from_slice(note.as_bytes());
            return Action::ExitBytes {
                code,
                stdout,
                stderr: explained,
            };
        }
        other => return other,
    }
}

/// What:
///  The doctor's action with the note about the batches the earlier release left open for this worktree on standard error.
/// Why:
///   The note is informational and read-only;
/// it changes neither the status nor standard output,
/// and a run that could not examine the repository (status 2) gets none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withEarlierBatchesNote(action, globalArguments, environment, realGit)
/// ```
pub fn with_earlier_batches_note(
    action: Action,
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    real_git: &Path,
) -> Action {
    // `match` picks the exit shape and gives its report back unchanged.
    match action {
        Action::Exit {
            code,
            stdout,
            stderr,
        } => {
            if code == ENGINE_FAILURE_EXIT_CODE {
                return Action::Exit {
                    code,
                    stdout,
                    stderr,
                };
            }
            let selection: Selection =
                status_git_dir(global_arguments, environment, Some(real_git));
            let note: String =
                earlier_batches_note(&selection, state_dir_of(environment).as_deref());
            return Action::Exit {
                code,
                stdout,
                stderr: format!("{stderr}{note}"),
            };
        }
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => {
            if code == ENGINE_FAILURE_EXIT_CODE {
                return Action::ExitBytes {
                    code,
                    stdout,
                    stderr,
                };
            }
            let selection: Selection =
                status_git_dir(global_arguments, environment, Some(real_git));
            let note: String =
                earlier_batches_note(&selection, state_dir_of(environment).as_deref());
            let mut explained: Vec<u8> = stderr;
            explained.extend_from_slice(note.as_bytes());
            return Action::ExitBytes {
                code,
                stdout,
                stderr: explained,
            };
        }
        other => return other,
    }
}

/// The line that introduces the counted part of a short report,
/// with the word that prints each line.
pub(crate) const COUNTED_INTRODUCTION: &str = "git monochromatic-git-policy-cli doctor: the rest needs nobody and is counted; `git monochromatic-git-policy-cli doctor --every-line` prints each line:";

/// What:
///  The doctor's action with the counted lines at the end of standard error.
/// Why:
///  They follow everything that needs a person.
///  A run that could not examine the repository gets none,
///  and neither does a report that counted nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withCountedLines(action, counted)
/// ```
pub(crate) fn with_counted_lines(
    action: Action,
    counted: &[String],
) -> Action {
    if counted.is_empty() {
        return action;
    }
    // `join` puts a line feed between the lines.
    let said: String = format!("{COUNTED_INTRODUCTION}\n  {}\n", counted.join("\n  "));
    // `match` picks the exit shape and binds its fields.
    match action {
        Action::Exit {
            code,
            stdout,
            stderr,
        } if code != ENGINE_FAILURE_EXIT_CODE => {
            return Action::Exit {
                code,
                stdout,
                stderr: format!("{stderr}{said}"),
            };
        }
        Action::ExitBytes {
            code,
            stdout,
            mut stderr,
        } if code != ENGINE_FAILURE_EXIT_CODE => {
            stderr.extend_from_slice(said.as_bytes());
            return Action::ExitBytes {
                code,
                stdout,
                stderr,
            };
        }
        other => return other,
    }
}

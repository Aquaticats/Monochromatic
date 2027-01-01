//! What:
//!  The call that tells chromapm a removed worktree's folder is gone,
//!  `chromapm forget <folder>`.
//! Why:
//!  Chromapm records the folders it installed for;
//!  a folder removed without that call is later judged by the evidence of a missing path.
//!  The call changes nothing about the removal:
//!  it runs after the removal ended,
//!  and its absence is one debug line while every other refusal is one warning line.
//!  Two endings of one removal may both ask:
//!  chromapm answers the second with "was not recorded" and success,
//!  so nothing is kept to remember the first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! forgetTheRemovedFolder(folder); // throws nothing; one line when chromapm cannot forget
//! ```

use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
// What:     `debug` and `warn` write the removal's diagnostic lines: a missing chromapm is a debug line, and every other refusal a warning.
// Why:      A removal with no chromapm has nothing left undone, so a person sees no line by default;
//           a command's refusal is a plain line without the service log's `at_ms`.
//
// In TS you'd write (pseudocode):
// ```ts
// // The package's own logger, called by tag.
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};

/// The tag every diagnostic line of this subject carries.
const TAG: &str = "worktreeRemovalForgetsTheFolder";

/// What:
///  Whether a worktree stands at `folder`,
///  which its `.git` entry says.
/// Why:
///  The service ends a removal some time after its answer,
///  and somebody may have made a worktree of the same name by then:
///  chromapm installed for that one,
///  so its record stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const again = existsSync(join(folder, '.git'));
/// ```
fn a_worktree_stands_there_again(folder: &Path) -> bool {
    return std::fs::symlink_metadata(folder.join(".git")).is_ok();
}

/// What:
///  The first non-empty line of a failed chromapm's words,
///  with its line breaks turned into spaces.
/// Why:
///  The one line a person reads names chromapm's own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = oneLine((stderr.trim() || stdout.trim()).split('\n')[0] ?? '');
/// ```
fn first_line(
    stderr: &[u8],
    stdout: &[u8],
) -> String {
    let spelled: String = match String::from_utf8_lossy(stderr).trim().is_empty() {
        true => String::from_utf8_lossy(stdout).into_owned(),
        false => String::from_utf8_lossy(stderr).into_owned(),
    };
    let mut line: String = String::with_capacity(spelled.len());
    for character in spelled.trim().chars() {
        line.push(match character {
            '\n' | '\r' => ' ',
            other => other,
        });
    }
    return line;
}

/// What:
///  Tell chromapm that `folder` is no longer a worktree it installed for.
/// Why:
///  Every removal of a worktree ends here,
///  after its answer,
///  and this call only edits chromapm's record:
///  it changes no removal answer or status,
///  and a missing,
///  old or failing chromapm gives one line and no error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetTheRemovedFolder(folder);
/// ```
pub(crate) fn forget_the_removed_folder(folder: &Path) {
    if a_worktree_stands_there_again(folder) {
        return;
    }
    let start_directory: Result<PathBuf, String> =
        StartDirectory::read_from_the_process().into_outcome();
    let search_path: Option<std::ffi::OsString> = std::env::var_os("PATH");
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path.as_deref(), &start_directory)
    else {
        debug(TAG, format!("chromapm was not found; the removed worktree {} was not forgotten in chromapm's record", folder.display()).as_str());
        return;
    };
    let mut command: Command = Command::new(program.as_path());
    command.arg("forget").arg(folder).stdin(Stdio::null());
    if let Ok(directory) = start_directory.as_ref() {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output = match output_of_within_bound(
        &mut command,
        PLUMBING_STEP_CEILING,
    ) {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            debug(TAG, format!("chromapm was not found; the removed worktree {} was not forgotten in chromapm's record", folder.display()).as_str());
            return;
        }
        Err(error) => {
            warn(TAG, format!("chromapm forget {} could not be run ({error}); the removed worktree was not forgotten in chromapm's record", folder.display()).as_str());
            return;
        }
    };
    if output.status.success() {
        return;
    }
    if output.status.code() == Some(2) {
        warn(TAG, format!("chromapm is too old to answer forget; the removed worktree {} was not forgotten in chromapm's record. Update chromapm", folder.display()).as_str());
        return;
    }
    let reason: String = first_line(output.stderr.as_slice(), output.stdout.as_slice());
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    warn(TAG, format!("chromapm forget {} failed ({status}): {reason}; the removed worktree was not forgotten in chromapm's record", folder.display()).as_str());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_forgets_the_folder_tests.rs"]
mod tests;

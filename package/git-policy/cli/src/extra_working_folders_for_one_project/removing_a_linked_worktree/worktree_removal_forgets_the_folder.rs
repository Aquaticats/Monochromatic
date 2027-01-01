//! What:
//!  The call that tells chromapm a removed worktree's folder is gone,
//!  `chromapm forget <folder>`.
//! Why:
//!  Chromapm records the folders it installed for;
//!  a folder removed without that call is later judged by the evidence of a missing path.
//!  The call changes nothing about the removal:
//!  it runs after the removal ended,
//!  its absence or failure is one line in the service's log or on standard error,
//!  and a folder is asked for once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! forgetTheRemovedFolder(folder, commonDir); // throws nothing; one line when chromapm cannot forget
//! ```

use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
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

/// The folder inside the common Git directory that remembers one failed or answered forget for a folder.
const MARKERS_FOLDER: &str = "forgotten-worktrees";

/// What:
///  The marker file of one removed folder in one repository.
/// Why:
///  Every removal that ends asks chromapm once,
///  and a repeated command must not say the same failure line again for the same folder;
///  the parent folder's change time lets a folder added and removed again at the same path be forgotten again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = join(commonDir, DATA_FOLDER.current, 'forgotten-worktrees', sha1(folder + parentMtime));
/// ```
fn marker_path(
    common_dir: &Path,
    folder: &Path,
) -> PathBuf {
    let mut key: Vec<u8> = folder.as_os_str().as_encoded_bytes().to_vec();
    if let Some(parent) = folder.parent()
        && let Ok(metadata) = std::fs::metadata(parent)
        && let Ok(modified) = metadata.modified()
        && let Ok(age) = modified.duration_since(std::time::UNIX_EPOCH)
    {
        key.extend_from_slice(format!("\0{}:{}", age.as_secs(), age.subsec_nanos()).as_bytes());
    }
    let name: String = hexadecimal_of_bytes(sha1(key.as_slice()).as_slice());
    return common_dir
        .join(DATA_FOLDER.current)
        .join(MARKERS_FOLDER)
        .join(name);
}

/// What:
///  Remember that this folder's removal already asked chromapm,
///  answering false when it already did.
/// Why:
///  A service retry and a command that finds the removal already done must not ask or report twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = openSync(marker, 'wx'); // throws EEXIST when already asked
/// ```
fn first_ask(
    common_dir: &Path,
    folder: &Path,
) -> bool {
    let marker: PathBuf = marker_path(common_dir, folder);
    if let Some(parent) = marker.parent() {
        let _made: std::io::Result<()> = create_private_directory_all(parent);
    }
    return match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(marker.as_path())
    {
        Ok(_made) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => false,
        Err(_unwritable) => true,
    };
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
/// forgetTheRemovedFolder(folder, commonDir);
/// ```
pub(crate) fn forget_the_removed_folder(
    folder: &Path,
    common_dir: &Path,
) {
    if !first_ask(common_dir, folder) {
        return;
    }
    let start_directory: Result<PathBuf, String> = StartDirectory::read_from_the_process().into_outcome();
    let search_path: Option<std::ffi::OsString> = std::env::var_os("PATH");
    let Some(program): Option<PathBuf> = find_chromapm_for_folder(
        folder,
        search_path.as_deref(),
        &start_directory,
    ) else {
        warn(format!("chromapm was not found; the removed worktree {} was not forgotten in chromapm's record", folder.display()).as_str());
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
            warn(format!("chromapm was not found; the removed worktree {} was not forgotten in chromapm's record", folder.display()).as_str());
            return;
        }
        Err(error) => {
            warn(format!("chromapm forget {} could not be run ({error}); the removed worktree was not forgotten in chromapm's record", folder.display()).as_str());
            return;
        }
    };
    if output.status.success() {
        return;
    }
    if output.status.code() == Some(2) {
        warn(format!("chromapm is too old to answer forget; the removed worktree {} was not forgotten in chromapm's record. Update chromapm", folder.display()).as_str());
        return;
    }
    let reason: String = first_line(output.stderr.as_slice(), output.stdout.as_slice());
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    warn(format!("chromapm forget {} failed ({status}): {reason}; the removed worktree was not forgotten in chromapm's record", folder.display()).as_str());
}

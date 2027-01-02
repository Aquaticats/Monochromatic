//! What:
//!     The setup phase script:
//!     checks out the pushed commit,
//!     prepares the toolchain,
//!     creates the empty Git configuration and answers status 125 when anything before the command fails.
//! Why:
//!     A provider that saves the worktree template before the command sends this phase first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommitSetupScriptOf in run-commit-phase-scripts.ts
//! ```

/// What:
///     Import the setup script's input record.
/// Why:
///     The caller hands every path,
///     line and commit in this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SetupScriptOf } from './script_inputs.ts';
/// ```
use crate::scripts_that_run_in_the_machine::script_inputs::SetupScriptOf;

/// What:
///     Import the lines that write the file a typed `exec` starts through.
/// Why:
///     They stand after the ownership lines,
/// where the setup still is the machine's administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startFileLinesOf } from './start-file.ts';
/// ```
use crate::scripts_that_run_in_the_machine::file_that_starts_a_command_where_the_run_works::start_file_lines_of;

/// What:
///     Import the fixed setup marker and early-writeback value.
/// Why:
///     The flush switch writes the measured byte count and the script names its own phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_EARLY_WRITEBACK_BYTES, RUN_COMMIT_SETUP_MARKER } from './fixed_guest_values.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    GUEST_EARLY_WRITEBACK_BYTES,
    RUN_COMMIT_SETUP_MARKER,
};

/// What:
///     Import the not-started exit status.
/// Why:
///     The setup trap reports this status when the caller's command never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS } from './machine-gone.ts';
/// ```
use crate::sentences_and_exit_statuses::RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS;

/// What:
///     Import the POSIX shell quoting rule.
/// Why:
///     Every path and commit in the script is quoted as one shell word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseQuotedWord(word: string): string { return `'${word.replaceAll("'", `'\\''`)}'`; }
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     Import the guest path helper.
/// Why:
///     The lock directory is the repository directory's parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posixDirname } from './shell-words-and-guest-paths.ts';
/// ```
use crate::scripts_that_run_in_the_machine::shell_words_and_guest_paths::posix_dirname;

/// What:
///     Import the command status path helper.
/// Why:
///     Setup clears the status file before the snapshot so an earlier run's status cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandStatusPathIn } from './run-commit-command-status.ts';
/// ```
use crate::scripts_that_run_in_the_machine::command_status_file::command_status_path_in;

/// What:
///     Import the bounded fetch lines.
/// Why:
///     A missing or wrong commit is fetched with the retry and low-speed bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommitFetchLinesOf } from './commit-fetch-retry.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fetch_and_ignored_files::{
    remove_ignored_files_no_tool_checks_line_of,
    run_commit_fetch_lines_of,
};

/// What:
///     Import the normal-account lines.
/// Why:
///     Normal user mode creates the account and gives it ownership of the checkout and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalUserAccountLinesOf, normalUserOwnershipLinesOf } from './normal-user.ts';
/// ```
use crate::scripts_that_run_in_the_machine::normal_user_lines::{
    normal_user_account_lines_of,
    normal_user_manager_lines_of,
    normal_user_ownership_lines_of,
};

/// What:
///     Import the exported-value recording helpers.
/// Why:
///     Setup writes every value the preparation exported to the file the command reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exportedNamesOf, exportedValuesPathOf, recordExportedValuesLinesOf } from './setup-exports-reach-the-command.ts';
/// ```
use crate::scripts_that_run_in_the_machine::preparation_exports::{
    exported_names_of,
    exported_values_path_of,
    record_exported_values_lines_of,
};

/// What:
///     Import the shared environment lines.
/// Why:
///     Setup and command export the same home,
///     Cargo,
///     Rustup and Git configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommitEnvironmentLinesOf } from './run-commit-phase-scripts.ts';
/// ```
use crate::scripts_that_run_in_the_machine::guest_environment_lines::run_commit_environment_lines_of;

/// What:
///     Import the checkout-complete mark variable name.
/// Why:
///     Setup writes the checkout time only when the metrics wrapper exported this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_METRICS_CHECKOUT_ENV } from '../run-report/guest-metrics.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::RUN_METRICS_CHECKOUT_ENV;

/// What:
///     The setup phase script.
/// Why:
///     A provider that saves the worktree template before the command sends this phase first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitSetupScriptOf(options: SetupScriptOf): string;
/// ```
pub fn run_commit_setup_script_of(setup: SetupScriptOf) -> String {
    let dir: String = posix_quoted_word(setup.repository_dir);
    let lock_path: String = posix_quoted_word(format!("{}.lock", setup.repository_dir).as_str());
    let lock_directory: String = posix_quoted_word(posix_dirname(setup.repository_dir).as_str());
    let marker_directory: String = posix_dirname(setup.git_config_path);
    let status_path: String =
        posix_quoted_word(command_status_path_in(marker_directory.as_str()).as_str());
    let commit: String = posix_quoted_word(setup.source.commit);
    let url: String = posix_quoted_word(setup.source.remote_url);
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    if setup.early_writeback {
        lines.push(String::from(
            "if [ \"$(id --user)\" -eq 0 ] && [ -w /proc/sys/vm/dirty_background_bytes ]; then",
        ));
        lines.push(format!(
            "  printf '%s\\n' {GUEST_EARLY_WRITEBACK_BYTES} > /proc/sys/vm/dirty_background_bytes 2>/dev/null || true"
        ));
        lines.push(String::from("fi"));
    }
    lines.push(format!(": {RUN_COMMIT_SETUP_MARKER}"));
    lines.push(format!(
        "trap 'status=$?; if [ \"$status\" -eq 75 ]; then exit 75; fi; if [ \"$status\" -ne 0 ]; then exit {RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS}; fi' EXIT"
    ));
    if let Some(fresh) = setup.fresh_temporary {
        let directory: String = posix_quoted_word(fresh.directory);
        let mount_point: String = posix_quoted_word(fresh.mount_point);
        lines.push(format!("rm --recursive --force {directory}"));
        lines.push(format!("mkdir --parents {directory}"));
        lines.push(format!("chmod 1777 {directory}"));
        lines.push(format!(
            "if ! mount --bind {directory} {mount_point} 2>/dev/null; then"
        ));
        lines.push(format!(
            "  printf '%s\\n' {} >&2",
            posix_quoted_word(
                format!(
                    "mvm run-commit: could not mount a fresh {} for this run, so it may hold files from the template",
                    fresh.mount_point
                )
                .as_str()
            )
        ));
        lines.push(String::from("fi"));
    }
    lines.push(format!("mkdir --parents {lock_directory}"));
    lines.push(format!("exec 9>{lock_path}"));
    lines.push(String::from("if ! flock --nonblock 9; then"));
    lines.push(String::from(
        "  printf '%s\\n' 'mvm run-commit: another command is running in this checkout; wait for it to finish, or run this command with another --name' >&2",
    ));
    lines.push(String::from("  exit 75"));
    lines.push(String::from("fi"));
    lines.push(format!("export GIT_ASKPASS={}", posix_quoted_word("")));
    lines.extend(run_commit_environment_lines_of(
        setup.git_config_path,
        setup.home,
        setup.repository_dir,
    ));
    let quoted_marker_directory: String = posix_quoted_word(marker_directory.as_str());
    lines.push(format!("mkdir --parents {quoted_marker_directory}"));
    lines.push(format!(": > {}", posix_quoted_word(setup.git_config_path)));
    lines.push(format!("rm --force {status_path}"));
    if !setup.as_normal_user {
        lines.push(format!(
            "chown --recursive \"$(id --user):$(id --group)\" {dir} {lock_directory} 2>/dev/null || true"
        ));
    }
    let git: String = format!("git -c safe.directory={dir}");
    lines.push(format!("if ! test -d {dir}/.git; then"));
    lines.push(format!("  rm --recursive --force {dir}"));
    lines.push(format!("  mkdir --parents {dir}"));
    lines.push(format!("  {git} -C {dir} init --quiet"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if ! {git} -C {dir} remote get-url origin > /dev/null 2>&1; then"
    ));
    lines.push(format!("  {git} -C {dir} remote add origin {url}"));
    lines.push(String::from("else"));
    lines.push(format!("  {git} -C {dir} remote set-url origin {url}"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if test \"$({git} -C {dir} rev-parse HEAD 2>/dev/null || true)\" != {commit}; then"
    ));
    lines.extend(run_commit_fetch_lines_of(
        commit.as_str(),
        dir.as_str(),
        git.as_str(),
        setup.fetch_low_speed_limit_bytes_per_second,
    ));
    lines.push(format!(
        "  {git} -C {dir} checkout --quiet --force --detach {commit}"
    ));
    lines.push(String::from("fi"));
    lines.push(format!("{git} -C {dir} reset --hard --quiet {commit}"));
    lines.push(format!("{git} -C {dir} clean --force -d --quiet"));
    lines.push(remove_ignored_files_no_tool_checks_line_of(
        dir.as_str(),
        git.as_str(),
    ));
    lines.push(format!(
        "if test \"$({git} -C {dir} rev-parse HEAD)\" != {commit}; then"
    ));
    lines.push(format!("  rm --recursive --force {dir}"));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!("cd {dir}"));
    lines.push(format!(
        "if [ -n \"${{{RUN_METRICS_CHECKOUT_ENV}:-}}\" ]; then"
    ));
    lines.push(String::from("  mvm_metrics_checkout_up=0.00"));
    lines.push(String::from(
        "  read -r mvm_metrics_checkout_up mvm_metrics_checkout_rest 2>/dev/null < /proc/uptime || true",
    ));
    lines.push(format!(
        "  printf '%s\\n' \"$mvm_metrics_checkout_up\" 2>/dev/null > \"${RUN_METRICS_CHECKOUT_ENV}\" || true"
    ));
    lines.push(String::from("fi"));
    lines.extend(setup.preparation.iter().cloned());
    if setup.as_normal_user {
        lines.extend(normal_user_account_lines_of());
        lines.extend(normal_user_manager_lines_of());
        let temporary_folders: Vec<&str> = match setup.fresh_temporary {
            Some(fresh) => vec![fresh.directory, fresh.mount_point],
            None => vec!["/tmp"],
        };
        lines.extend(normal_user_ownership_lines_of(
            setup.repository_dir,
            setup.git_config_path,
            marker_directory.as_str(),
            setup.home,
            temporary_folders.as_slice(),
        ));
    }
    lines.extend(start_file_lines_of(
        setup.as_normal_user,
        setup.repository_dir,
    ));
    let exported_names: Vec<String> = exported_names_of(setup.preparation);
    let exported_values_path: String =
        posix_quoted_word(exported_values_path_of(setup.git_config_path).as_str());
    lines.extend(record_exported_values_lines_of(
        exported_names.as_slice(),
        exported_values_path.as_str(),
    ));
    lines.push(String::new());
    return lines.join("\n");
}

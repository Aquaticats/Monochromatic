//! What:
//!     The command phase script:
//!     the same environment and working folder as setup,
//!     every value setup exported,
//!     then only the caller's command line.
//! Why:
//!     A provider that saves the worktree template before the command sends this phase second,
//!     and its status file tells the host the command's own exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommitCommandScriptOf in run-commit-phase-scripts.ts
//! ```

/// What:
///     Import the command script's input record.
/// Why:
///     The caller hands every path and word in this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandScriptOf } from './script_inputs.ts';
/// ```
use crate::scripts_that_run_in_the_machine::script_inputs::CommandScriptOf;

/// What:
///     Import the POSIX shell quoting rule.
/// Why:
///     Every path in the script is quoted as one shell word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseQuotedWord(word: string): string { return `'${word.replaceAll("'", `'\\''`)}'`; }
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     Import the guest path helper and the shell word line builder.
/// Why:
///     The script takes the status path's parent and builds the line the guest shell reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posixDirname, shellLineFromWords } from './shell-words-and-guest-paths.ts';
/// ```
use crate::scripts_that_run_in_the_machine::shell_words_and_guest_paths::{
    posix_dirname,
    shell_line_from_words,
};

/// What:
///     Import the command status path helper.
/// Why:
///     The phase writes the command's status beside the run's Git configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandStatusPathIn } from './run-commit-command-status.ts';
/// ```
use crate::scripts_that_run_in_the_machine::command_status_file::command_status_path_in;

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
///     Import the exported-value reader.
/// Why:
///     The command shell takes every value setup exported before it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exportedValuesPathOf, readExportedValuesLineOf } from './setup-exports-reach-the-command.ts';
/// ```
use crate::scripts_that_run_in_the_machine::preparation_exports::{
    exported_values_path_of,
    read_exported_values_line_of,
};

/// What:
///     Import the normal-account command wrapper.
/// Why:
///     Normal user mode runs the command line through runuser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalUserCommandLineOf } from './normal-user.ts';
/// ```
use crate::scripts_that_run_in_the_machine::normal_user_lines::normal_user_command_line_of;

/// What:
///     Import the metrics mark variable names.
/// Why:
///     The phase writes the start and end marks only when the wrapper exported them,
///     then unsets both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_METRICS_CHECKOUT_ENV, RUN_METRICS_MARK_ENV } from '../run-report/guest-metrics.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    RUN_METRICS_CHECKOUT_ENV,
    RUN_METRICS_MARK_ENV,
};

/// What:
///     The command phase script.
/// Why:
///     A provider that saves the worktree template before the command sends this phase second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitCommandScriptOf(options: CommandScriptOf): string;
/// ```
pub fn run_commit_command_script_of(command: CommandScriptOf) -> Result<String, String> {
    if command.words.is_empty() {
        return Err(String::from("run-commit needs a command line after --"));
    }
    let dir: String = posix_quoted_word(command.repository_dir);
    let status_path: String =
        command_status_path_in(posix_dirname(command.git_config_path).as_str());
    let quoted_status_path: String = posix_quoted_word(status_path.as_str());
    let status_directory: String = posix_quoted_word(posix_dirname(status_path.as_str()).as_str());
    let command_line: String = shell_line_from_words(command.words)?;
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.extend(run_commit_environment_lines_of(
        command.git_config_path,
        command.home,
        command.repository_dir,
    ));
    lines.push(read_exported_values_line_of(
        posix_quoted_word(exported_values_path_of(command.git_config_path).as_str()).as_str(),
    ));
    lines.push(format!("cd {dir}"));
    lines.push(String::from("mvm_command_end_path=\"\""));
    lines.push(format!("if [ -n \"${{{RUN_METRICS_MARK_ENV}:-}}\" ]; then"));
    lines.push(String::from("  mvm_metrics_mark_up=0.00"));
    lines.push(String::from(
        "  read -r mvm_metrics_mark_up mvm_metrics_mark_rest 2>/dev/null < /proc/uptime || true",
    ));
    lines.push(format!(
        "  printf '%s\\n' \"$mvm_metrics_mark_up\" 2>/dev/null > \"${RUN_METRICS_MARK_ENV}\" || true"
    ));
    lines.push(format!(
        "  mvm_command_end_path=\"${RUN_METRICS_MARK_ENV}.command-end\""
    ));
    lines.push(String::from("fi"));
    lines.push(format!(
        "unset {RUN_METRICS_MARK_ENV} {RUN_METRICS_CHECKOUT_ENV}"
    ));
    lines.push(format!("mvm_command_status_path={quoted_status_path}"));
    lines.push(format!("mkdir --parents {status_directory}"));
    lines.push(String::from("rm --force \"$mvm_command_status_path\""));
    lines.push(String::from("set +eu"));
    lines.push(String::from("("));
    if command.as_normal_user {
        lines.push(normal_user_command_line_of(command_line.as_str()));
    } else {
        lines.push(command_line.clone());
    }
    lines.push(String::from(")"));
    lines.push(String::from("run_commit_status=$?"));
    lines.push(format!(
        "printf '%s\\n' \"$run_commit_status\" > \"$mvm_command_status_path\""
    ));
    lines.push(String::from("if [ -n \"$mvm_command_end_path\" ]; then"));
    lines.push(String::from("  mvm_command_end_up=0.00"));
    lines.push(String::from(
        "  read -r mvm_command_end_up mvm_command_end_rest 2>/dev/null < /proc/uptime || true",
    ));
    lines.push(format!(
        "  printf '%s\\n' \"$mvm_command_end_up\" 2>/dev/null > \"$mvm_command_end_path\" || true"
    ));
    lines.push(String::from("fi"));
    if command.flush {
        lines.push(String::from("sync || true"));
        lines.push(String::from("if [ -n \"$mvm_command_end_path\" ]; then"));
        lines.push(String::from("  mvm_metrics_sync_end_up=0.00"));
        lines.push(String::from(
            "  read -r mvm_metrics_sync_end_up mvm_metrics_sync_end_rest 2>/dev/null < /proc/uptime || true",
        ));
        lines.push(format!(
            "  printf '%s\\n' \"$mvm_metrics_sync_end_up\" 2>/dev/null > \"$mvm_command_end_path.sync-end\" || true"
        ));
        lines.push(String::from("fi"));
    }
    lines.push(String::from("exit \"$run_commit_status\""));
    lines.push(String::new());
    return Ok(lines.join("\n"));
}

//! What:
//!     The one-script guest form:
//!     check out one pushed commit,
//!     prepare the toolchain and run the caller's command line in that checkout.
//! Why:
//!     A provider that sends one script instead of two phases runs the checkout and the command in one shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommitScriptOf in commit-checkout.ts
//! ```

/// What:
///     Import the one-script input record.
/// Why:
///     The caller hands every path,
///     line,
///     commit and word in this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckoutScriptOf } from './script_inputs.ts';
/// ```
use crate::scripts_that_run_in_the_machine::script_inputs::CheckoutScriptOf;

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
///     Import the fixed metrics variable names.
/// Why:
///     The script writes both metrics marks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_METRICS_CHECKOUT_ENV, RUN_METRICS_MARK_ENV } from './fixed_guest_values.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    RUN_METRICS_CHECKOUT_ENV,
    RUN_METRICS_MARK_ENV,
};

/// What:
///     Import the Rustup home the recipe installs into.
/// Why:
///     The script's fallback exports RUSTUP_HOME as this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEV_TOOLS_RUSTUP_HOME } from './dev-tools-recipe-paths.ts';
/// ```
use crate::lines_that_install_the_dev_tools::DEV_TOOLS_RUSTUP_HOME;

/// What:
///     Import the not-started exit status.
/// Why:
///     The script's trap reports this status when the caller's command never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS } from './machine-gone.ts';
/// ```
use crate::sentences_and_exit_statuses::RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS;

/// What:
///     Import the POSIX shell quoting rule and shell word line.
/// Why:
///     Every path is quoted and the command words become the line the guest shell reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function posixQuotedWord(word: string): string { return `'${word.replaceAll("'", `'\\''`)}'`; }
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     Import the guest path helper and the shell word line builder.
/// Why:
///     The script takes the lock path's parent and builds the line the guest shell reads.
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
///     Import the bounded fetch and ignored-file removal lines.
/// Why:
///     The checkout fetches with retry bounds and removes ignored files outside tool-checked folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommitFetchLinesOf } from './commit-fetch-retry.ts';
/// import { removeIgnoredFilesNoToolChecksLineOf } from './remove-ignored-files-no-tool-checks.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fetch_and_ignored_files::{
    remove_ignored_files_no_tool_checks_line_of,
    run_commit_fetch_lines_of,
};

/// What:
///     Import the normal-account lines.
/// Why:
///     Normal user mode creates the account,
///     gives ownership and wraps the command in runuser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalUserAccountLinesOf, normalUserCommandLineOf, normalUserOwnershipLinesOf } from './normal-user.ts';
/// ```
use crate::scripts_that_run_in_the_machine::normal_user_lines::{
    normal_user_account_lines_of,
    normal_user_command_line_of,
    normal_user_manager_lines_of,
    normal_user_ownership_lines_of,
};

/// What:
///     The one-script guest form.
/// Why:
///     A provider that sends one script instead of two phases runs the checkout and the command in one shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitScriptOf(options: CheckoutScriptOf): string;
/// ```
pub fn run_commit_script_of(checkout: CheckoutScriptOf) -> Result<String, String> {
    if checkout.words.is_empty() {
        return Err(String::from("run-commit needs a command line after --"));
    }
    let dir: String = posix_quoted_word(checkout.repository_dir);
    let lock_path: String = posix_quoted_word(format!("{}.lock", checkout.repository_dir).as_str());
    let lock_directory: String = posix_quoted_word(posix_dirname(checkout.repository_dir).as_str());
    let commit: String = posix_quoted_word(checkout.source.commit);
    let url: String = posix_quoted_word(checkout.source.remote_url);
    let command_line: String = shell_line_from_words(checkout.words)?;
    let marker_directory: String = posix_quoted_word(format!("{}/.mvm", checkout.home).as_str());
    let status_path: String =
        posix_quoted_word(format!("{}/.mvm/command-status", checkout.home).as_str());
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.push(String::from("command_started=0"));
    lines.push(format!(
        "trap 'status=$?; if [ \"$status\" -eq 75 ]; then exit 75; fi; if [ \"$command_started\" -eq 0 ]; then exit {RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS}; fi; exit \"$status\"' EXIT"
    ));
    lines.push(format!("mkdir --parents {lock_directory}"));
    lines.push(format!("exec 9>{lock_path}"));
    lines.push(String::from("if ! flock --nonblock 9; then"));
    lines.push(String::from(
        "  printf '%s\\n' 'mvm run-commit: another command is running in this checkout; wait for it to finish, or run this command with another --name' >&2",
    ));
    lines.push(String::from("  exit 75"));
    lines.push(String::from("fi"));
    lines.push(format!("export GIT_ASKPASS={}", posix_quoted_word("")));
    lines.push(format!("export HOME={}", posix_quoted_word(checkout.home)));
    lines.push(String::from("export GIT_TERMINAL_PROMPT=0"));
    lines.push(String::from("export GIT_CONFIG_GLOBAL=/dev/null"));
    lines.push(String::from("export GIT_CONFIG_NOSYSTEM=1"));
    lines.push(String::from("export GIT_LFS_SKIP_SMUDGE=1"));
    lines.push(format!(
        "chown --recursive \"$(id --user):$(id --group)\" {dir} 2>/dev/null || true"
    ));
    lines.push(format!("if ! test -d {dir}/.git; then"));
    lines.push(format!("  rm --recursive --force {dir}"));
    lines.push(format!("  mkdir --parents {dir}"));
    lines.push(format!("  git -C {dir} init --quiet"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if ! git -C {dir} remote get-url origin > /dev/null 2>&1; then"
    ));
    lines.push(format!("  git -C {dir} remote add origin {url}"));
    lines.push(String::from("else"));
    lines.push(format!("  git -C {dir} remote set-url origin {url}"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if test \"$(git -C {dir} rev-parse HEAD 2>/dev/null || true)\" != {commit}; then"
    ));
    lines.extend(run_commit_fetch_lines_of(
        commit.as_str(),
        dir.as_str(),
        "git",
        checkout.fetch_low_speed_limit_bytes_per_second,
    ));
    lines.push(format!(
        "  git -C {dir} checkout --quiet --force --detach {commit}"
    ));
    lines.push(String::from("fi"));
    lines.push(format!("git -C {dir} reset --hard --quiet {commit}"));
    lines.push(format!("git -C {dir} clean --force -d --quiet"));
    lines.push(remove_ignored_files_no_tool_checks_line_of(
        dir.as_str(),
        "git",
    ));
    lines.push(format!(
        "if test \"$(git -C {dir} rev-parse HEAD)\" != {commit}; then"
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
    lines.extend(checkout.preparation.iter().cloned());
    if checkout.as_normal_user {
        lines.push(format!(
            "export CARGO_HOME=\"${{CARGO_HOME:-{}/.cargo}}\"",
            checkout.home
        ));
        lines.push(format!(
            "export RUSTUP_HOME=\"${{RUSTUP_HOME:-{DEV_TOOLS_RUSTUP_HOME}}}\""
        ));
        lines.extend(normal_user_account_lines_of());
        lines.extend(normal_user_manager_lines_of());
        lines.extend(normal_user_ownership_lines_of(
            checkout.repository_dir,
            format!("{}/.mvm/gitconfig", checkout.home).as_str(),
            format!("{}/.mvm", checkout.home).as_str(),
            checkout.home,
            &["/tmp"],
        ));
    }
    lines.extend(start_file_lines_of(
        checkout.as_normal_user,
        checkout.repository_dir,
    ));
    lines.push(format!("if [ -n \"${{{RUN_METRICS_MARK_ENV}:-}}\" ]; then"));
    lines.push(String::from("  mvm_metrics_mark_up=0.00"));
    lines.push(String::from(
        "  read -r mvm_metrics_mark_up mvm_metrics_mark_rest 2>/dev/null < /proc/uptime || true",
    ));
    lines.push(format!(
        "  printf '%s\\n' \"$mvm_metrics_mark_up\" 2>/dev/null > \"${RUN_METRICS_MARK_ENV}\" || true"
    ));
    lines.push(String::from("fi"));
    lines.push(format!(
        "unset {RUN_METRICS_MARK_ENV} {RUN_METRICS_CHECKOUT_ENV}"
    ));
    lines.push(String::from("command_started=1"));
    lines.push(format!("mkdir --parents {marker_directory}"));
    lines.push(format!("rm --force {status_path}"));
    lines.push(String::from("set +eu"));
    lines.push(String::from("("));
    if checkout.as_normal_user {
        lines.push(normal_user_command_line_of(command_line.as_str()));
    } else {
        lines.push(command_line.clone());
    }
    lines.push(String::from(")"));
    lines.push(String::from("run_commit_status=$?"));
    lines.push(format!(
        "printf '%s\\n' \"$run_commit_status\" > {status_path}"
    ));
    lines.push(String::from("exit \"$run_commit_status\""));
    lines.push(String::new());
    return Ok(lines.join("\n"));
}

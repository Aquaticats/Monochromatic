//! What:
//!     The wrappers that measure one guest command with the shared metrics shell.
//! Why:
//!     The host reads one metrics file after the command while the command's output and status stay unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // guest-metrics.ts
//! ```

/// What:
///     Import the POSIX shell quoting rule.
/// Why:
///     The wrapper quotes each unique mark path and the inner script as one shell word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posixQuotedWord } from './guest-metrics-shell.ts';
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     Import the metrics environment variable names.
/// Why:
///     The wrapper exports the checkout and command marks under these names and the one-shot wrapper unsets them.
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
///     Import the shared metrics preamble.
/// Why:
///     Both wrappers write the same sampler,
///     marks and metrics file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { metricsShellPreamble } from './guest-metrics-shell.ts';
/// ```
use crate::scripts_that_run_in_the_machine::guest_metrics_shell::metrics_shell_preamble;

/// What:
///     Import the shared metrics epilogue.
/// Why:
///     Both wrappers stop the sampler and publish the metrics file with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { metricsShellEpilogue } from './guest-metrics-shell.ts';
/// ```
use crate::scripts_that_run_in_the_machine::guest_metrics_epilogue::metrics_shell_epilogue;

/// What:
///     The inputs of the `run-commit` metrics wrapper.
/// Why:
///     The caller hands the three paths,
///     the inner script and the run token that keeps two wrappers apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitGuestScript = {
///   readonly checkoutMarkPath: string;
///   readonly markPath: string;
///   readonly metricsPath: string;
///   readonly script: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct RunCommitGuestScriptOf<'a> {
    /// What:
    ///     Base guest path the wrapper derives its per-run checkout mark from.
    /// Why:
    ///     The setup phase writes the checkout mark here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly checkoutMarkPath: string;
    /// ```
    pub checkout_mark_path: &'a str,
    /// What:
    ///     Base guest path the wrapper derives its per-run command-start mark from.
    /// Why:
    ///     The command phase writes the command-start mark here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly markPath: string;
    /// ```
    pub mark_path: &'a str,
    /// What:
    ///     Guest path the wrapper publishes its metrics to.
    /// Why:
    ///     The host pulls this one file after the command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly metricsPath: string;
    /// ```
    pub metrics_path: &'a str,
    /// What:
    ///     Base guest script without measurement.
    /// Why:
    ///     The wrapper runs only this script and measures around it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly script: string;
    /// ```
    pub script: &'a str,
    /// What:
    ///     Token that keeps this wrapper's working files apart from another script's.
    /// Why:
    ///     Today's program takes it from `randomUUID`;
    ///     this crate takes it as an argument.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runToken = randomUUID();
    /// ```
    pub run_token: &'a str,
}

/// What:
///     Wraps a `run-commit` guest script with the measurement preamble and epilogue.
/// Why:
///     The host reads one metrics file after the command while the command's output and status stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitGuestScript({ checkoutMarkPath, markPath, metricsPath, script }): string {
///   const runToken = randomUUID();
///   const uniqueCheckoutMarkPath = `${checkoutMarkPath}.${runToken}`;
///   const uniqueMarkPath = `${markPath}.${runToken}`;
///   return [
///     ...metricsShellPreamble({ checkoutMarkPath: posixQuotedWord(uniqueCheckoutMarkPath), ... }),
///     `export ${RUN_METRICS_CHECKOUT_ENV}=${posixQuotedWord(uniqueCheckoutMarkPath)}`,
///     `export ${RUN_METRICS_MARK_ENV}=${posixQuotedWord(uniqueMarkPath)}`,
///     `sh -c ${posixQuotedWord(script)}`,
///     'mvm_metrics_status=$?',
///     ...metricsShellEpilogue('$mvm_metrics_status'),
///     'exit "$mvm_metrics_status"',
///     '',
///   ].join('\\n');
/// }
/// ```
pub fn run_commit_guest_script(options: RunCommitGuestScriptOf) -> String {
    let unique_checkout_mark_path: String =
        format!("{}.{}", options.checkout_mark_path, options.run_token);
    let unique_mark_path: String = format!("{}.{}", options.mark_path, options.run_token);
    let mut lines: Vec<String> = Vec::new();
    lines.extend(metrics_shell_preamble(
        posix_quoted_word(unique_checkout_mark_path.as_str()).as_str(),
        posix_quoted_word(unique_mark_path.as_str()).as_str(),
        posix_quoted_word(options.metrics_path).as_str(),
    ));
    lines.push(format!(
        "export {RUN_METRICS_CHECKOUT_ENV}={}",
        posix_quoted_word(unique_checkout_mark_path.as_str())
    ));
    lines.push(format!(
        "export {RUN_METRICS_MARK_ENV}={}",
        posix_quoted_word(unique_mark_path.as_str())
    ));
    lines.push(String::from("("));
    lines.push(String::from(options.script));
    lines.push(String::from(")"));
    lines.push(String::from("mvm_metrics_status=$?"));
    lines.extend(metrics_shell_epilogue("$mvm_metrics_status"));
    lines.push(String::from("exit \"$mvm_metrics_status\""));
    lines.push(String::new());
    return lines.join("\n");
}

/// What:
///     Builds one word for `run` that measures an inline shell command without changing its shell,
///     output or status.
/// Why:
///     `mvm run` wraps one shell line with the same metrics shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOneShotGuestScript(commandLine: string): string { ... }
/// ```
pub fn run_one_shot_guest_script(
    command_line: &str,
    run_token: &str,
) -> String {
    let checkout_expression: String = format!("\"${{HOME:-/tmp}}/.mvm-run-checkout.{run_token}\"");
    let mark_expression: String = format!("\"${{HOME:-/tmp}}/.mvm-run-command-start.{run_token}\"");
    let metrics_expression: String = String::from("\"${HOME:-/tmp}/.mvm-run-metrics\"");
    let mut lines: Vec<String> = Vec::new();
    lines.extend(metrics_shell_preamble(
        checkout_expression.as_str(),
        mark_expression.as_str(),
        metrics_expression.as_str(),
    ));
    lines.push(String::from("mvm_metrics_finish() {"));
    lines.push(String::from("  mvm_metrics_status=$1"));
    lines.push(String::from("  trap - EXIT 2>/dev/null || true"));
    lines.extend(metrics_shell_epilogue("$mvm_metrics_status"));
    lines.push(String::from("  exit \"$mvm_metrics_status\""));
    lines.push(String::from("}"));
    lines.push(String::from("trap 'mvm_metrics_finish $?' EXIT"));
    lines.push(String::from(
        "mvm_metrics_uptime 2>/dev/null > \"$mvm_metrics_mark_file\" || true",
    ));
    lines.push(format!(
        "unset {RUN_METRICS_MARK_ENV} {RUN_METRICS_CHECKOUT_ENV}"
    ));
    lines.push(String::from(command_line));
    lines.push(String::new());
    return lines.join("\n");
}

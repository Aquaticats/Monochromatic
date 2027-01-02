//! What:
//!     The wrapper that measures a two-phase guest so one metrics file spans setup and command.
//! Why:
//!     Setup writes the checkout mark and saves the measurement state,
//!     and the command restores that state,
//!     writes the command-start mark and finishes the one metrics file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-two-phase-metrics.ts
//! ```

/// What:
///     Import the POSIX shell quoting rule.
/// Why:
///     The mark paths and both inner scripts are quoted as single shell words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posixQuotedWord } from './guest-metrics-shell.ts';
/// ```
use crate::one_word_quoted_for_a_posix_shell::posix_quoted_word;

/// What:
///     Import the claim lines.
/// Why:
///     Each phase may claim its start before doing anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandStartClaimLines } from '../run-commit/command-start-claim.ts';
/// ```
use crate::scripts_that_run_in_the_machine::command_start_claim::command_start_claim_lines;

/// What:
///     Import the shared metrics preamble.
/// Why:
///     Both phases share the sampler,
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
///     The command phase stops the sampler and publishes the metrics file with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { metricsShellEpilogue } from './guest-metrics-shell.ts';
/// ```
use crate::scripts_that_run_in_the_machine::guest_metrics_epilogue::metrics_shell_epilogue;

/// What:
///     Import the metrics environment names.
/// Why:
///     Both phases export the unique checkout and command mark paths under these names.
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
///     The two wrapped phase scripts.
/// Why:
///     The caller sends the setup script first and the command script second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TwoPhaseGuestScripts = { readonly setupScript: string; readonly commandScript: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TwoPhaseGuestScripts {
    /// What:
    ///     The wrapped setup phase script.
    /// Why:
    ///     The caller sends this script to the machine first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly setupScript: string;
    /// ```
    pub setup_script: String,
    /// What:
    ///     The wrapped command phase script.
    /// Why:
    ///     The caller sends this script after setup saved the template.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandScript: string;
    /// ```
    pub command_script: String,
}

/// What:
///     The inputs of the two-phase metrics wrapper.
/// Why:
///     The caller hands both scripts,
///     the mark base paths and the run token that keeps two runs apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitTwoPhaseGuestScripts = {
///   readonly checkoutMarkPath?: string;
///   readonly commandClaimPath?: string;
///   readonly markPath?: string;
///   readonly metricsPath?: string;
///   readonly setupClaimPath?: string;
///   readonly setupScript: string;
///   readonly commandScript: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub(crate) struct RunCommitTwoPhaseGuestScriptsOf<'a> {
    /// What:
    ///     Base guest path the setup script derives its per-run checkout mark from.
    /// Why:
    ///     The setup phase writes the checkout time there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly checkoutMarkPath?: string;
    /// ```
    pub checkout_mark_path: &'a str,
    /// What:
    ///     Guest file the command phase may claim in one exclusive create.
    /// Why:
    ///     None when the provider does not claim phase starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandClaimPath?: string;
    /// ```
    pub command_claim_path: Option<&'a str>,
    /// What:
    ///     Base guest path the command script derives its per-run command-start mark from.
    /// Why:
    ///     The command phase writes the start mark there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly markPath?: string;
    /// ```
    pub mark_path: &'a str,
    /// What:
    ///     Guest path the wrapper publishes its metrics file to.
    /// Why:
    ///     The host pulls this one file after the command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly metricsPath?: string;
    /// ```
    pub metrics_path: &'a str,
    /// What:
    ///     Guest file the setup phase may claim in one exclusive create.
    /// Why:
    ///     None when the provider does not claim phase starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly setupClaimPath?: string;
    /// ```
    pub setup_claim_path: Option<&'a str>,
    /// What:
    ///     Guest setup script without measurement.
    /// Why:
    ///     The wrapper runs this script inside the shared metrics shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly setupScript: string;
    /// ```
    pub setup_script: &'a str,
    /// What:
    ///     Guest command script without measurement.
    /// Why:
    ///     The wrapper runs this script after restoring the setup state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandScript: string;
    /// ```
    pub command_script: &'a str,
    /// What:
    ///     Token keeping this run's working files apart from another script's.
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
///     Wraps the setup and command phases so one guest metrics file spans both.
/// Why:
///     The host reads the setup and command times from one metrics file after the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommitTwoPhaseGuestScripts(options): { setupScript, commandScript } { ... }
/// ```
pub(crate) fn run_commit_two_phase_guest_scripts(
    options: RunCommitTwoPhaseGuestScriptsOf
) -> TwoPhaseGuestScripts {
    let run_token: &str = options.run_token;
    let checkout_mark: String = format!("{}.{}", options.checkout_mark_path, run_token);
    let command_mark: String = format!("{}.{}", options.mark_path, run_token);
    let mut preamble: Vec<String> = metrics_shell_preamble(
        posix_quoted_word(checkout_mark.as_str()).as_str(),
        posix_quoted_word(command_mark.as_str()).as_str(),
        posix_quoted_word(options.metrics_path).as_str(),
    );
    let exports: Vec<String> = vec![
        format!(
            "export {RUN_METRICS_CHECKOUT_ENV}={}",
            posix_quoted_word(checkout_mark.as_str())
        ),
        format!(
            "export {RUN_METRICS_MARK_ENV}={}",
            posix_quoted_word(command_mark.as_str())
        ),
    ];
    let stop_sampler: Vec<String> = vec![
        String::from("if [ -n \"$mvm_sampler_pid\" ]; then"),
        String::from("  kill -TERM \"$mvm_sampler_pid\" 2>/dev/null || true"),
        String::from("  wait \"$mvm_sampler_pid\" 2>/dev/null || true"),
        String::from("  mvm_sampler_pid=\"\""),
        String::from("fi"),
    ];
    let epilogue: Vec<String> = metrics_shell_epilogue("$mvm_metrics_status");
    let mut command_lines: Vec<String> = Vec::new();
    if let Some(claim_path) = options.command_claim_path {
        command_lines.extend(command_start_claim_lines(claim_path));
    }
    command_lines.append(&mut preamble.clone());
    command_lines.extend(exports.iter().cloned());
    command_lines.push(String::from(
        "if [ -r \"$mvm_metrics_state_file\" ]; then . \"$mvm_metrics_state_file\"; fi",
    ));
    command_lines.push(String::from("("));
    command_lines.push(String::from(options.command_script));
    command_lines.push(String::from(")"));
    command_lines.push(String::from("mvm_metrics_status=$?"));
    command_lines.extend(epilogue.iter().cloned());
    command_lines.push(String::from("exit \"$mvm_metrics_status\""));
    command_lines.push(String::new());
    let mut setup_lines: Vec<String> = Vec::new();
    if let Some(claim_path) = options.setup_claim_path {
        setup_lines.extend(command_start_claim_lines(claim_path));
    }
    setup_lines.append(&mut preamble);
    setup_lines.extend(exports);
    setup_lines.push(String::from("("));
    setup_lines.push(String::from(options.setup_script));
    setup_lines.push(String::from(")"));
    setup_lines.push(String::from("mvm_metrics_status=$?"));
    setup_lines.extend(stop_sampler);
    setup_lines.push(String::from("if [ \"$mvm_metrics_status\" -ne 0 ]; then"));
    setup_lines.extend(epilogue);
    setup_lines.push(String::from("  exit \"$mvm_metrics_status\""));
    setup_lines.push(String::from("fi"));
    setup_lines.push(String::from("{"));
    setup_lines.push(String::from(
        r#"  printf 'mvm_metrics_start_uptime=%s\n' "$mvm_metrics_start_uptime""#,
    ));
    setup_lines.push(String::from(
        r#"  printf 'mvm_metrics_busy_start=%s\n' "$mvm_metrics_busy_start""#,
    ));
    setup_lines.push(String::from(
        r#"  printf 'mvm_metrics_total_start=%s\n' "$mvm_metrics_total_start""#,
    ));
    setup_lines.push(String::from(
        r#"  printf 'mvm_metrics_cpus=%s\n' "$mvm_metrics_cpus""#,
    ));
    setup_lines.push(String::from(
        r#"  printf 'mvm_metrics_usec_start=%s\n' "$mvm_metrics_usec_start""#,
    ));
    setup_lines.push(String::from("} > \"$mvm_metrics_state_file\""));
    setup_lines.push(String::from("exit 0"));
    setup_lines.push(String::new());
    return TwoPhaseGuestScripts {
        setup_script: setup_lines.join("\n"),
        command_script: command_lines.join("\n"),
    };
}

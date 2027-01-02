//! What:
//!     Prepares setup and command phase scripts for a port whose phases claim their start before doing anything else.
//! Why:
//!     The claim paths are unique per run and the optional metrics wrapper keeps one metrics file across both phases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // claim-phase-scripts.ts
//! ```

/// What:
///     Import the claim lines.
/// Why:
///     The claimed scripts prepend the exclusive claim before anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandStartClaimLines } from './command-start-claim.ts';
/// ```
use crate::scripts_that_run_in_the_machine::command_start_claim::command_start_claim_lines;

/// What:
///     Import the two-phase wrapper.
/// Why:
///     A measured claimed run wraps both phases in the metrics shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommitTwoPhaseGuestScripts } from '../run-report/run-commit-two-phase-metrics.ts';
/// ```
use crate::scripts_that_run_in_the_machine::two_phase_metrics_wrapper::{
    RunCommitTwoPhaseGuestScriptsOf,
    run_commit_two_phase_guest_scripts,
};

/// What:
///     Import the base mark path and the metrics paths and environment names.
/// Why:
///     The claim files sit beside the run's command-start mark,
///     and the metrics wrapper writes the shared metrics file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_CHECKOUT_MARK_PATH, RUN_COMMIT_MARK_PATH, RUN_COMMIT_METRICS_PATH } from '../run-report/guest-metrics.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    RUN_COMMIT_CHECKOUT_MARK_PATH,
    RUN_COMMIT_MARK_PATH,
    RUN_COMMIT_METRICS_PATH,
};

/// What:
///     Plain or measured phase scripts with the exclusive start claim paths they use.
/// Why:
///     The caller sends the scripts and passes the claim paths to its phase runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimedPhaseScripts = {
///   readonly commandClaimPath?: string;
///   readonly commandScript: string;
///   readonly setupClaimPath?: string;
///   readonly setupScript: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimedPhaseScripts {
    /// What:
    ///     Guest file the command phase claims,
    ///     or none when the port does not claim.
    /// Why:
    ///     The caller tells its start watch which file proves the command started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandClaimPath?: string;
    /// ```
    pub command_claim_path: Option<String>,
    /// What:
    ///     The command phase script,
    ///     wrapped or plain.
    /// Why:
    ///     The caller sends this script as the command phase.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandScript: string;
    /// ```
    pub command_script: String,
    /// What:
    ///     Guest file the setup phase claims,
    ///     or none when the port does not claim.
    /// Why:
    ///     The caller tells its start watch which file proves setup started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly setupClaimPath?: string;
    /// ```
    pub setup_claim_path: Option<String>,
    /// What:
    ///     The setup phase script,
    ///     wrapped or plain.
    /// Why:
    ///     The caller sends this script as the setup phase.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly setupScript: string;
    /// ```
    pub setup_script: String,
}

/// What:
///     The inputs of the claimed-phase builder.
/// Why:
///     The caller hands both plain scripts,
///     the claim switch,
///     the measurement switch and the random tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimedPhaseScriptsOf = {
///   readonly claimsGuestPhaseStart: boolean;
///   readonly commandScript: string;
///   readonly measured: boolean;
///   readonly setupScript: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ClaimedPhaseScriptsOf<'a> {
    /// What:
    ///     Whether the port claims each phase start.
    /// Why:
    ///     A claiming port gets the exclusive create lines and claim paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly claimsGuestPhaseStart: boolean;
    /// ```
    pub claims_guest_phase_start: bool,
    /// What:
    ///     Plain command phase script.
    /// Why:
    ///     The builder wraps or prefixes this script.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandScript: string;
    /// ```
    pub command_script: &'a str,
    /// What:
    ///     Whether the two-phase measurement wrapper is applied.
    /// Why:
    ///     Quiet runs and ports that write no guest metrics skip the wrapper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly measured: boolean;
    /// ```
    pub measured: bool,
    /// What:
    ///     Plain setup phase script.
    /// Why:
    ///     The builder wraps or prefixes this script.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly setupScript: string;
    /// ```
    pub setup_script: &'a str,
    /// What:
    ///     Token for the command claim path.
    /// Why:
    ///     Today's program takes it from `randomUUID`;
    ///     this crate takes it as an argument.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const commandClaim = `${RUN_COMMIT_MARK_PATH}.command-claim.${randomUUID()}`;
    /// ```
    pub command_claim_token: &'a str,
    /// What:
    ///     Token for the setup claim path.
    /// Why:
    ///     Today's program takes it from `randomUUID`;
    ///     this crate takes it as an argument.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const setupClaim = `${RUN_COMMIT_MARK_PATH}.setup-claim.${randomUUID()}`;
    /// ```
    pub setup_claim_token: &'a str,
    /// What:
    ///     Token for the two-phase metrics wrapper's working files.
    /// Why:
    ///     Today's program takes it from `randomUUID` inside the wrapper;
    ///     this crate takes it as an argument.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runToken = randomUUID();
    /// ```
    pub run_token: &'a str,
}

/// What:
///     Builds one port's phase scripts,
///     adding the exclusive start claim paths when the port claims its phase starts.
/// Why:
///     The provider chooses claims,
///     measurement and plain scripts,
///     and gets back the exact scripts it sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimedPhaseScriptsOf(options): ClaimedPhaseScripts { ... }
/// ```
pub fn claimed_phase_scripts_of(claimed: ClaimedPhaseScriptsOf) -> ClaimedPhaseScripts {
    if !claimed.claims_guest_phase_start {
        if claimed.measured {
            let scripts = run_commit_two_phase_guest_scripts(RunCommitTwoPhaseGuestScriptsOf {
                checkout_mark_path: RUN_COMMIT_CHECKOUT_MARK_PATH,
                command_claim_path: None,
                mark_path: RUN_COMMIT_MARK_PATH,
                metrics_path: RUN_COMMIT_METRICS_PATH,
                setup_claim_path: None,
                setup_script: claimed.setup_script,
                command_script: claimed.command_script,
                run_token: claimed.run_token,
            });
            return ClaimedPhaseScripts {
                command_claim_path: None,
                command_script: scripts.command_script,
                setup_claim_path: None,
                setup_script: scripts.setup_script,
            };
        }
        return ClaimedPhaseScripts {
            command_claim_path: None,
            command_script: String::from(claimed.command_script),
            setup_claim_path: None,
            setup_script: String::from(claimed.setup_script),
        };
    }
    let command_claim: String = format!(
        "{RUN_COMMIT_MARK_PATH}.command-claim.{}",
        claimed.command_claim_token
    );
    let setup_claim: String = format!(
        "{RUN_COMMIT_MARK_PATH}.setup-claim.{}",
        claimed.setup_claim_token
    );
    if claimed.measured {
        let scripts = run_commit_two_phase_guest_scripts(RunCommitTwoPhaseGuestScriptsOf {
            checkout_mark_path: RUN_COMMIT_CHECKOUT_MARK_PATH,
            command_claim_path: Some(command_claim.as_str()),
            mark_path: RUN_COMMIT_MARK_PATH,
            metrics_path: RUN_COMMIT_METRICS_PATH,
            setup_claim_path: Some(setup_claim.as_str()),
            setup_script: claimed.setup_script,
            command_script: claimed.command_script,
            run_token: claimed.run_token,
        });
        return ClaimedPhaseScripts {
            command_claim_path: Some(command_claim),
            command_script: scripts.command_script,
            setup_claim_path: Some(setup_claim),
            setup_script: scripts.setup_script,
        };
    }
    let mut command_lines: Vec<String> = command_start_claim_lines(command_claim.as_str());
    command_lines.push(String::from(claimed.command_script));
    let mut setup_lines: Vec<String> = command_start_claim_lines(setup_claim.as_str());
    setup_lines.push(String::from(claimed.setup_script));
    return ClaimedPhaseScripts {
        command_claim_path: Some(command_claim),
        command_script: command_lines.join("\n"),
        setup_claim_path: Some(setup_claim),
        setup_script: setup_lines.join("\n"),
    };
}

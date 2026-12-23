//! What:
//!     The data the raised part receives and checks again before sending anything to the service.
//! Why:
//!     The raised part gets the confirmed change as data,
//!     never a command line built from words,
//!     and refuses anything that no longer matches what a person could confirm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ElevatedAction = { kind: 'change'; change: ConfirmedChange } | { kind: 'setup'; steps: SetupStep[] };
//! export type ElevatedResult = ...;
//! export function validateElevatedAction(action: ElevatedAction, installFolder: WindowsPath): string | undefined
//! ```

/// What:
///     `crate::confirmed_check_setup::SetupResource` is the typed resource list for a take-over setup.
/// Why:
///     The raised part checks and carries these resources beside the setup steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupResource } from './confirmed_check_setup.ts';
/// ```
pub use crate::confirmed_check_setup::SetupResource;
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the structured change and its answer.
/// Why:
///     Elevated data files carry these values in both directions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `serde::{ Deserialize, Serialize }` turn elevated requests and results into JSON data files.
/// Why:
///     The unprivileged and raised processes exchange only structured data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `wfwc_rule_core::screen::{ SetupHolds, SetupStep, TakeoverResult, UninstallSummary }`
///     are the setup and end values the raised part sends back.
/// Why:
///     The result frame carries either setup holds or how the take-over ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupStep, TakeoverResult, UninstallSummary } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    SetupHolds,
    SetupStep,
    TakeoverResult,
    UninstallSummary,
};
/// What:
///     `wfwc_rule_core::{ TakeoverProgressLine, Target, WindowsPath }`
///     are the progress line and answer target values.
/// Why:
///     Validation checks answer targets and progress frames carry one parsed service line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverProgressLine,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::SeenTarget` is the fact a person saw before a change.
/// Why:
///     The raised part checks the answer names the same thing the seen fact names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeenTarget } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::SeenTarget;

/// What:
///     `ElevatedAction` is what the raised part was asked to do:
///     one confirmed change or the confirmed setup steps.
///     Its sibling is a ready-made service request,
///     which would not say which data file shape is being read.
/// Why:
///     The raised part reads one typed value and refuses anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ElevatedAction =
///   | { kind: 'change'; change: ConfirmedChange }
///   | { kind: 'setup'; steps: SetupStep[]; resources: SetupResource[] }
///   | { kind: 'stop' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ElevatedAction {
    /// One confirmed change to send to the service.
    Change {
        /// The confirmed change.
        change: Box<ConfirmedChange>,
    },
    /// The confirmed setup steps to run.
    Setup {
        /// The steps setup will do.
        steps: Vec<SetupStep>,
        /// The raised part needs from the console before it runs a take-over.
        resources: Vec<SetupResource>,
    },
    /// No further change follows the setup that just ran.
    Stop,
    /// Remove wfwc and leave lasting decisions in Windows only when `keep_decisions` is true.
    Uninstall {
        /// Whether lasting answers stay in Windows Firewall.
        keep_decisions: bool,
        /// The invoking person's own wfwc folder under LocalAppData,
        /// so the raised copy deletes it too.
        person_folder: Option<String>,
    },
}

/// What:
///     `ElevatedResult` is what the raised part reports back:
///     progress frames,
///     the change answer,
///     or the setup holds or error and take-over ending.
///     Its sibling is a single final value,
///     which could not count on while the work runs.
/// Why:
///     The unprivileged parent shows progress and the outcome through the same screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ElevatedResult =
///   | { kind: 'change'; answer: ChangeAnswer }
///   | { kind: 'progress'; line: TakeoverProgressLine }
///   | { kind: 'heartbeat' }
///   | { kind: 'setup_step_progress'; step: SetupStep; position: number; total: number }
///   | { kind: 'setup'; holds: SetupHolds | null; error: string | null; takeover: TakeoverResult | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ElevatedResult {
    /// The answer to one confirmed change.
    Change {
        /// The change answer.
        answer: ChangeAnswer,
    },
    /// One service progress line the console should show.
    Progress {
        /// The parsed service progress line.
        line: TakeoverProgressLine,
    },
    /// No progress arrived for a few seconds and the line should say it is still working.
    Heartbeat,
    /// One setup step beside the take-over runs now.
    SetupStepProgress {
        /// The setup step that runs now.
        step: SetupStep,
        /// Its one-based place in the confirmed steps.
        position: usize,
        /// How many confirmed steps there are.
        total: usize,
    },
    /// What setup reported:
    /// what holds or a plain error,
    /// and how the take-over ended when the steps included one.
    Setup {
        /// What holds after setup,
        /// when setup ran.
        holds: Option<SetupHolds>,
        /// What went wrong,
        /// when setup failed before reporting holds.
        error: Option<String>,
        /// How the take-over ended,
        /// when the steps included taking over an older wfwc.
        #[serde(default)]
        takeover: Option<TakeoverResult>,
    },
    /// What removal reported:
    /// what stayed and what went,
    /// when removal ran.
    Uninstall {
        /// What the done screen states,
        /// present when removal finished.
        summary: Option<UninstallSummary>,
        /// What failed,
        /// when removal stopped before finishing.
        error: Option<String>,
    },
}

/// What:
///     `target_matches_seen` checks that an answer names exactly what the person saw.
/// Why:
///     The raised part checks this again so a changed data file cannot store a different target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetMatchesSeen(target: Target, seen: SeenTarget): boolean
/// ```
pub fn target_matches_seen(
    target: &Target,
    seen: &SeenTarget,
) -> bool {
    // `match` compares only the same kind of target and seen fact.
    match (target, seen) {
        (
            Target::Program {
                path,
                ..
            },
            SeenTarget::Program {
                path: seen_path,
                ..
            },
        ) => return *path == *seen_path,
        (
            Target::Folder {
                path,
            },
            SeenTarget::Folder {
                path: seen_path,
            },
        ) => return *path == *seen_path,
        (
            Target::Port {
                port,
                protocol,
            },
            SeenTarget::Port {
                port: seen_port,
                protocol: seen_protocol,
            },
        ) => return port == seen_port && protocol == seen_protocol,
        _ => return false,
    }
}

/// What:
///     `folder_is_person_wfwc_folder` accepts only a folder named wfwc under LocalAppData.
/// Why:
///     The raised part deletes that folder,
///     so it must never be pointed anywhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderIsPersonWfwcFolder(folder: string): boolean
/// ```
fn folder_is_person_wfwc_folder(folder: &str) -> bool {
    let cleaned: String = folder.trim_end_matches(['\\', '/']).replace('/', "\\");
    let lower: String = cleaned.to_ascii_lowercase();
    if !lower.ends_with(r"\appdata\local\wfwc") {
        return false;
    }
    let prefix: &str = cleaned[..cleaned.len() - r"\appdata\local\wfwc".len()].trim();
    return prefix.len() >= 2 && prefix.as_bytes()[1] == b':';
}

/// What:
///     `validate_elevated_action` checks an elevated data file before the raised part acts.
/// Why:
///     The raised part refuses malformed or out-of-scope requests instead of trusting the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateElevatedAction(action: ElevatedAction, installFolder: WindowsPath): string | undefined
/// ```
pub fn validate_elevated_action(
    action: &ElevatedAction,
    install_folder: &WindowsPath,
) -> Option<String> {
    // `match` validates each elevated action kind separately.
    match action {
        ElevatedAction::Change {
            change,
        } => {
            // `match` checks every change kind's ids and seen targets.
            match change.as_ref() {
                ConfirmedChange::PutAnswer {
                    seen,
                    answer,
                } => {
                    if answer.id.trim().is_empty() {
                        return Some("the answer has no id".to_string());
                    }
                    if !target_matches_seen(&answer.target, seen) {
                        return Some(
                            "the answer names a different thing than the person saw".to_string(),
                        );
                    }
                    return None;
                }
                ConfirmedChange::OpenPort {
                    seen,
                    answer,
                    ..
                } => {
                    if answer.id.trim().is_empty() {
                        return Some("the answer has no id".to_string());
                    }
                    if !target_matches_seen(&answer.target, seen) {
                        return Some(
                            "the port answer names a different thing than the person saw"
                                .to_string(),
                        );
                    }
                    return None;
                }
                ConfirmedChange::DeleteAnswer {
                    seen,
                } => {
                    if seen.id.trim().is_empty() {
                        return Some("the answer has no id".to_string());
                    }
                    return None;
                }
                ConfirmedChange::ChangeAnswer {
                    seen,
                    replacement,
                } => {
                    if seen.id.trim().is_empty() || replacement.id.trim().is_empty() {
                        return Some("the answer has no id".to_string());
                    }
                    return None;
                }
                ConfirmedChange::DeleteOtherRule {
                    seen,
                } => {
                    if seen.name.trim().is_empty() {
                        return Some("the rule has no name".to_string());
                    }
                    return None;
                }
                ConfirmedChange::ChangeOtherRule {
                    seen,
                    replacement,
                } => {
                    if seen.name.trim().is_empty() || replacement.name.trim().is_empty() {
                        return Some("the rule has no name".to_string());
                    }
                    return None;
                }
                ConfirmedChange::Undo {
                    ..
                } => return None,
            }
        }
        ElevatedAction::Stop => return None,
        ElevatedAction::Uninstall {
            person_folder,
            ..
        } => {
            if let Some(folder) = person_folder
                && !folder_is_person_wfwc_folder(folder.as_str())
            {
                return Some(
                    "the removal names a folder other than the person's wfwc folder".to_string(),
                );
            }
            return None;
        }
        ElevatedAction::Setup {
            steps,
            resources,
        } => {
            return crate::confirmed_check_setup::validate_setup_action(
                steps.as_slice(),
                resources.as_slice(),
                install_folder,
            );
        }
    }
}

/// What:
///     `encode_elevated_action` writes the raised action as JSON data.
/// Why:
///     The parent hands the confirmed change to the raised part through this one encoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeElevatedAction(action: ElevatedAction): string
/// ```
pub fn encode_elevated_action(action: &ElevatedAction) -> Result<String, String> {
    // `serde_json::to_string` returns JSON or a plain error.
    return serde_json::to_string(action).map_err(|error| return error.to_string());
}

/// What:
///     `decode_elevated_action` parses one elevated data file.
/// Why:
///     The raised part reads only JSON shaped like `ElevatedAction`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeElevatedAction(text: string): ElevatedAction | undefined
/// ```
pub fn decode_elevated_action(text: &str) -> Option<ElevatedAction> {
    // `serde_json::from_str` returns the action or a parse error.
    let parsed: Result<ElevatedAction, _> = serde_json::from_str(text);
    // `match` returns the parsed action or nothing.
    match parsed {
        Ok(value) => return Some(value),
        Err(_) => return None,
    }
}

/// What:
///     `encode_elevated_result` writes the raised part's answer as JSON data.
/// Why:
///     The parent reads the answer from the result file and shows its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeElevatedResult(result: ElevatedResult): string
/// ```
pub fn encode_elevated_result(result: &ElevatedResult) -> Result<String, String> {
    return serde_json::to_string(result).map_err(|error| return error.to_string());
}

/// What:
///     `decode_elevated_result` parses one raised result file.
/// Why:
///     The parent refuses a missing or malformed result with the no-answer screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeElevatedResult(text: string): ElevatedResult | undefined
/// ```
pub fn decode_elevated_result(text: &str) -> Option<ElevatedResult> {
    let parsed: Result<ElevatedResult, _> = serde_json::from_str(text);
    match parsed {
        Ok(value) => return Some(value),
        Err(_) => return None,
    }
}

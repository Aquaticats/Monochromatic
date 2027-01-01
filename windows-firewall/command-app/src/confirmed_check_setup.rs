//! What:
//!     The take-over resources the raised setup action carries and the checks on setup steps.
//! Why:
//!     Keeping these checks in a sibling file leaves the raised data shapes under the line limit
//!     and keeps the take-over plan and service bytes checked on the private pipe.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SetupResource = { kind: 'takeover_plan' } | { kind: 'takeover_service'; fingerprint: FileFingerprint };
//! export function validateSetupAction(steps: SetupStep[], resources: SetupResource[], installFolder: WindowsPath): string | undefined
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` carry setup resources as JSON across the private pipe.
/// Why:
///     The raised part receives the checked service bytes and plan permission as typed data.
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
///     `wfwc_rule_core::screen::SetupStep` is one confirmed setup step.
/// Why:
///     Step checks read each step kind and its folder or take-over plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::SetupStep;
/// What:
///     `wfwc_rule_core::{ FileFingerprint, WindowsPath }` are the checked service bytes and folder path types.
/// Why:
///     The service resource carries the bytes and folder checks compare against the fixed install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    WindowsPath,
};

/// What:
///     `SetupResource` is what the raised part must get from the console before a take-over.
///     Its sibling is a path string,
///     which another program could repoint to a different program.
/// Why:
///     The plan and the checked service bytes travel on the private pipe,
///     never as a path to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupResource =
///   | { kind: 'takeover_plan' }
///   | { kind: 'takeover_service'; fingerprint: FileFingerprint };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    try_from = "SetupResourceWire",
    into = "SetupResourceWire"
)]
pub enum SetupResource {
    /// Permission to read the takeover plan again before changing anything.
    TakeoverPlan,
    /// The checked bytes of the service program the raised part starts.
    TakeoverService {
        /// The fingerprint the console read from wfwc-svc.exe beside wfwc.
        fingerprint: FileFingerprint,
    },
}

/// What:
///     `SetupResourceWire` is the exact JSON shape of `SetupResource` with unknown fields refused.
///     Its sibling is `SetupResource`,
///     whose internally tagged unit variant would silently ignore extra fields.
/// Why:
///     The raised part refuses a resource carrying any path or field the console never sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupResourceWire = { kind: 'takeover_plan' } | { kind: 'takeover_service'; fingerprint: FileFingerprint };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum SetupResourceWire {
    /// Permission to read the takeover plan again.
    TakeoverPlan {},
    /// The checked bytes of the service program.
    TakeoverService {
        /// The fingerprint the console read.
        fingerprint: FileFingerprint,
    },
}

/// What:
///     `SetupResourceWire::from` writes a setup resource in its exact JSON shape.
/// Why:
///     Encoding keeps the same kind and fingerprint fields every reader expects.
impl From<SetupResource> for SetupResourceWire {
    /// What:
    ///     `from` converts one setup resource into its wire shape.
    /// Why:
    ///     Serialization uses this exact kind and fingerprint pair.
    fn from(value: SetupResource) -> Self {
        return match value {
            SetupResource::TakeoverPlan => Self::TakeoverPlan {},
            SetupResource::TakeoverService {
                fingerprint,
            } => Self::TakeoverService {
                fingerprint,
            },
        };
    }
}

/// What:
///     `SetupResource::try_from` reads a wire resource back or refuses it.
/// Why:
///     The round trip changes nothing after the unknown fields were refused.
impl TryFrom<SetupResourceWire> for SetupResource {
    /// What:
    ///     `Error` is the plain rejection text of a malformed resource.
    /// Why:
    ///     A refused resource becomes a decode error without extra types.
    type Error = String;

    /// What:
    ///     `try_from` converts a checked wire resource back.
    /// Why:
    ///     The conversion runs only after unknown fields were already refused.
    fn try_from(value: SetupResourceWire) -> Result<Self, Self::Error> {
        return Ok(match value {
            SetupResourceWire::TakeoverPlan {} => Self::TakeoverPlan,
            SetupResourceWire::TakeoverService {
                fingerprint,
            } => Self::TakeoverService {
                fingerprint,
            },
        });
    }
}

/// What:
///     `validate_setup_action` checks every confirmed setup step and its take-over resources.
/// Why:
///     The raised part refuses malformed steps,
///     a folder other than its install folder,
///     or a take-over without its checked plan and service bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateSetupAction(steps: SetupStep[], resources: SetupResource[], installFolder: WindowsPath): string | undefined
/// ```
pub fn validate_setup_action(
    steps: &[SetupStep],
    resources: &[SetupResource],
    install_folder: &WindowsPath,
) -> Option<String> {
    if steps.len() > 7 {
        return Some("there are more setup steps than setup has".to_string());
    }
    // `has_takeover` records whether the steps include taking over an older wfwc.
    let mut has_takeover: bool = false;
    // `takeover_fingerprint` keeps the service bytes carried by the step for the resource check.
    let mut takeover_fingerprint: Option<FileFingerprint> = None;
    for step in steps {
        // `match` checks folder paths on the steps that carry one.
        match step {
            SetupStep::PutPrograms {
                folder,
            }
            | SetupStep::ReplacePrograms {
                folder,
            }
            | SetupStep::PutOnPath {
                folder,
            } => {
                if folder != install_folder {
                    return Some("setup names a folder other than the wfwc folder".to_string());
                }
            }
            SetupStep::InstallService
            | SetupStep::StartService
            | SetupStep::SwitchOnRecording
            | SetupStep::SwitchOnFirewall
            | SetupStep::RegisterInstalledApp => {}
            SetupStep::TakeOverOlder {
                plan,
                service_fingerprint,
            }
            | SetupStep::PutOlderBack {
                plan,
                service_fingerprint,
            } => {
                if has_takeover {
                    return Some("setup names more than one take-over step".to_string());
                }
                has_takeover = true;
                // `Some(...)` remembers the step's service bytes to compare with the resource.
                takeover_fingerprint = Some(service_fingerprint.clone());
                if !plan.trusted
                    || !plan.older
                    || !plan.problems.is_empty()
                    || !plan.unreadable.is_empty()
                {
                    return Some("taking over names a plan that was not trusted".to_string());
                }
                if service_fingerprint.length == 0 {
                    return Some(
                        "taking over names an empty service program fingerprint".to_string(),
                    );
                }
                let putting_back: bool = matches!(step, SetupStep::PutOlderBack { .. });
                if plan.rolling_back != putting_back {
                    return Some(
                        "the take-over step and its putting-back field disagree".to_string(),
                    );
                }
            }
        }
    }
    return validate_setup_resources(resources, has_takeover, takeover_fingerprint.as_ref());
}

/// What:
///     `validate_setup_resources` checks the take-over resources match the setup steps exactly.
/// Why:
///     A take-over needs both the plan permission and checked service bytes,
///     and other setup names neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateSetupResources(resources: SetupResource[], hasTakeover: boolean, stepFingerprint: FileFingerprint | undefined): string | undefined
/// ```
fn validate_setup_resources(
    resources: &[SetupResource],
    has_takeover: bool,
    step_fingerprint: Option<&FileFingerprint>,
) -> Option<String> {
    if !has_takeover {
        if resources.is_empty() {
            return None;
        }
        return Some("setup names take-over resources without a take-over step".to_string());
    }
    // `has_plan` and `has_service` record which two resources appeared.
    let mut has_plan: bool = false;
    let mut has_service: bool = false;
    for resource in resources {
        // `match` refuses duplicates and an empty service fingerprint.
        match resource {
            SetupResource::TakeoverPlan => {
                if has_plan {
                    return Some("setup names the take-over plan twice".to_string());
                }
                has_plan = true;
            }
            SetupResource::TakeoverService {
                fingerprint,
            } => {
                if has_service || fingerprint.length == 0 {
                    return Some(
                        "setup names the take-over service twice or without bytes".to_string(),
                    );
                }
                if step_fingerprint != Some(fingerprint) {
                    return Some(
                        "setup names a service fingerprint other than its take-over step"
                            .to_string(),
                    );
                }
                has_service = true;
            }
        }
    }
    if !has_plan || !has_service {
        return Some("setup names a take-over without its plan and service checks".to_string());
    }
    return None;
}

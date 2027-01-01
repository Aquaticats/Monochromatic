//! What:
//!     The plain service setup a fresh install and takeover write,
//!     and the old settings kept for rollback.
//! Why:
//!     One shared builder keeps the display name,
//!     failure policy and dependencies from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function newServiceConfiguration(binaryPath: string, startType: number): ServiceConfiguration
//! ```

/// What:
///     `Deserialize, Serialize` turn the old service settings into journal JSON and read them back.
/// Why:
///     Rollback restores the exact service settings read before takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deserialize, Serialize } from 'serde';
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `SERVICE_DISPLAY_NAME` is the friendly name fresh install and takeover write.
/// Why:
///     Both paths use one name so Services shows the same entry after either setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_DISPLAY_NAME = "wfwc directory firewall";
/// ```
pub const SERVICE_DISPLAY_NAME: &str = "wfwc directory firewall";
/// What:
///     `SERVICE_TYPE_OWN_PROCESS` is the Win32 own-process service type value.
/// Why:
///     The service is one executable with no shared host process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_TYPE_OWN_PROCESS = 16;
/// ```
pub const SERVICE_TYPE_OWN_PROCESS: u32 = 16;
/// What:
///     `SERVICE_START_AUTO` is the Win32 automatic start value.
/// Why:
///     Fresh install and a finished takeover start the service with Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_START_AUTO = 2;
/// ```
pub const SERVICE_START_AUTO: u32 = 2;
/// What:
///     `SERVICE_START_DEMAND` is the Win32 manual start value.
/// Why:
///     Takeover keeps the service from starting itself between stopping old and starting new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_START_DEMAND = 3;
/// ```
pub const SERVICE_START_DEMAND: u32 = 3;
/// What:
///     `SERVICE_ERROR_NORMAL` is the Win32 normal error control value.
/// Why:
///     A firewall reconciler failing to start does not halt boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_ERROR_NORMAL = 1;
/// ```
pub const SERVICE_ERROR_NORMAL: u32 = 1;
/// What:
///     `SERVICE_ACTION_RESTART` is the Win32 restart failure action value.
/// Why:
///     The failure policy restarts the service after a failed start or stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_ACTION_RESTART = 1;
/// ```
pub const SERVICE_ACTION_RESTART: u32 = 1;
/// What:
///     `SERVICE_FAILURE_RESET_SECONDS` is the failure counter reset period in seconds.
/// Why:
///     A clean day resets the restart counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_FAILURE_RESET_SECONDS = 86400;
/// ```
pub const SERVICE_FAILURE_RESET_SECONDS: u32 = 86_400;
/// What:
///     `SERVICE_FAILURE_RESTART_MILLIS` is the delay before the restart action in milliseconds.
/// Why:
///     The service restarts after a short pause without a tight loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_FAILURE_RESTART_MILLIS = 5000;
/// ```
pub const SERVICE_FAILURE_RESTART_MILLIS: u32 = 5_000;

/// What:
///     `ServiceActionSetting` is one failure action as plain values.
/// Why:
///     The old failure actions are stored in the journal and restored unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceActionSetting = { actionType: number; delay: number };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ServiceActionSetting {
    /// The Win32 failure action type.
    pub action_type: u32,
    /// The delay in milliseconds before this action.
    pub delay: u32,
}

/// What:
///     `ServiceFailureActionsSetting` is the failure policy as plain values.
/// Why:
///     Fresh install and takeover write one policy and rollback restores the old one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceFailureActionsSetting = {
///   resetPeriod: number; rebootMessage: string | null; command: string | null;
///   actions: ServiceActionSetting[];
/// };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ServiceFailureActionsSetting {
    /// The time in seconds before the failure counter resets.
    pub reset_period: u32,
    /// The reboot message text when one is set.
    pub reboot_message: Option<String>,
    /// The command text when one is set.
    pub command: Option<String>,
    /// The ordered failure actions.
    pub actions: Vec<ServiceActionSetting>,
}

/// What:
///     `ServiceConfiguration` holds every service setting install or takeover writes.
/// Why:
///     One value is both written by the shared setup and kept in the journal for rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceConfiguration = {
///   serviceType: number; startType: number; errorControl: number;
///   binaryPath: string; dependencies: string[]; displayName: string;
///   failureActions: ServiceFailureActionsSetting; failureActionsOnNonCrashFailures: boolean;
/// };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ServiceConfiguration {
    /// The Win32 service type value.
    pub service_type: u32,
    /// The Win32 service start type value.
    pub start_type: u32,
    /// The Win32 error control value.
    pub error_control: u32,
    /// The quoted service binary path.
    pub binary_path: String,
    /// The service dependency names.
    pub dependencies: Vec<String>,
    /// The friendly service display name.
    pub display_name: String,
    /// The failure policy.
    pub failure_actions: ServiceFailureActionsSetting,
    /// Whether non-crash failures trigger the failure policy.
    pub failure_actions_on_non_crash_failures: bool,
}

/// What:
///     `new_service_configuration` builds the service setup both fresh install and takeover write.
/// Why:
///     Display name,
///     dependencies,
///     failure policy and its flag cannot drift apart between the two paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newServiceConfiguration(binaryPath: string, startType: number): ServiceConfiguration
/// ```
pub fn new_service_configuration(
    binary_path: &str,
    start_type: u32,
) -> ServiceConfiguration {
    return ServiceConfiguration {
        service_type: SERVICE_TYPE_OWN_PROCESS,
        start_type,
        error_control: SERVICE_ERROR_NORMAL,
        binary_path: binary_path.to_string(),
        dependencies: vec!["BFE".to_string(), "EventLog".to_string()],
        display_name: SERVICE_DISPLAY_NAME.to_string(),
        failure_actions: ServiceFailureActionsSetting {
            reset_period: SERVICE_FAILURE_RESET_SECONDS,
            reboot_message: None,
            command: None,
            actions: vec![ServiceActionSetting {
                action_type: SERVICE_ACTION_RESTART,
                delay: SERVICE_FAILURE_RESTART_MILLIS,
            }],
        },
        failure_actions_on_non_crash_failures: true,
    };
}

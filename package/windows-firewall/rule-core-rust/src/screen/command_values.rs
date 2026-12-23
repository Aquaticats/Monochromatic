//! What:
//!     The plain values the command screens take:
//!     the setup steps and what holds after setup,
//!     and one change to how long a stored answer lasts.
//! Why:
//!     Values in and words out keeps these screens free of files,
//!     Windows and clocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { OwnDurationChange, SetupHolds, SetupPlan, SetupStep } from './command_values.ts';
//! ```

/// What:
///     `crate::rule::{ Expiry, Rule }` are the stored answer and its expiry a duration change shows.
/// Why:
///     The duration confirmation names the rule and both its old and new expiry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule } from '../rule.ts';
/// ```
use crate::rule::{
    Expiry,
    Rule,
};
/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Setup names the program folder it uses and later checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` turn setup values into saved data and build them back.
/// Why:
///     Setup steps and what holds cross to the raised part as JSON data.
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
///     `SetupStep` is one thing `wfwc setup` will do or repair.
///     Its sibling is a bare string,
///     which could hold a path from outside and would need escaping at every use.
/// Why:
///     The setup screen lists only the steps that are wrong,
///     and the same values tell the Windows side what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupStep =
///   | { kind: 'put_programs'; folder: WindowsPath }
///   | { kind: 'install_service' }
///   | { kind: 'start_service' }
///   | { kind: 'switch_on_recording' }
///   | { kind: 'put_on_path'; folder: WindowsPath }
///   | { kind: 'switch_on_firewall' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SetupStep {
    /// Copy the programs into the folder ordinary users cannot write to.
    PutPrograms {
        /// The install folder the programs go into.
        folder: WindowsPath,
    },
    /// Install or repair the background service.
    InstallService,
    /// Start the background service.
    StartService,
    /// Switch on Windows' recording of refused connections.
    SwitchOnRecording,
    /// Put the install folder on the machine PATH.
    PutOnPath {
        /// The install folder added to PATH.
        folder: WindowsPath,
    },
    /// Switch Windows Firewall on for every network.
    SwitchOnFirewall,
}

/// What:
///     `SetupPlan` is the ordered list of setup steps that are still needed.
/// Why:
///     An empty plan means everything already holds,
///     and a non-empty one is shown and confirmed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupPlan = { steps: SetupStep[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SetupPlan {
    /// The steps to do or repair,
    /// in the order they run.
    pub steps: Vec<SetupStep>,
}

/// What:
///     `SetupHolds` is what is true after setup ran.
/// Why:
///     The last lines of `wfwc setup` say what holds and what does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupHolds = {
///   folder: WindowsPath; programs_present: boolean; service_installed: boolean;
///   service_running: boolean; recording: boolean; on_path: boolean;
///   firewall_on: boolean; firewall_kept_off_by_policy: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SetupHolds {
    /// The install folder the programs belong in.
    pub folder: WindowsPath,
    /// Whether both programs sit in the install folder.
    pub programs_present: bool,
    /// Whether the background service is installed.
    pub service_installed: bool,
    /// Whether the background service is running.
    pub service_running: bool,
    /// Whether Windows records refused connections.
    pub recording: bool,
    /// Whether the install folder is on the machine PATH.
    pub on_path: bool,
    /// Whether Windows Firewall is on for every network this PC is on.
    pub firewall_on: bool,
    /// Whether a policy of whoever manages this PC keeps the firewall off.
    pub firewall_kept_off_by_policy: bool,
}

/// What:
///     `OwnDurationChange` is one of the person's own stored answers with a new duration.
/// Why:
///     Changing how long an answer lasts asks once,
///     naming the rule and both its old and its new duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnDurationChange = { rule: Rule; new_expiry: Expiry };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnDurationChange {
    /// The stored answer whose duration changes.
    pub rule: Rule,
    /// The duration the answer will have after the change.
    pub new_expiry: Expiry,
}

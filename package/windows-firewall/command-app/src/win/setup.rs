//! What:
//!     Observing and repairing the five setup items on Windows:
//!     the protected Program Files folder with both programs,
//!     the installed and running service,
//!     recording of refusals,
//!     and the machine PATH.
//! Why:
//!     Setup recognizes an older version and leaves it alone,
//!     and repairs only the items that are wrong.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function installFolder(): WindowsPath
//! export function inspectSetup(): Result<SetupState, string>
//! export function performSetupSteps(steps: SetupStep[]): Result<SetupHolds, string>
//! ```

/// What:
///     `crate::setup_plan::SetupState` is what setup observed.
/// Why:
///     This file fills the pure observation value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from '../setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `crate::win::setup_registry` reads and writes the machine PATH value and its registry type.
/// Why:
///     This file observes and repairs PATH through that one low-level module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as setupRegistry from './setup_registry.ts';
/// ```
use crate::win::setup_registry;
/// What:
///     `crate::win::setup_system` holds the SCM,
///     registry and permission calls.
/// Why:
///     This file decides what to repair and calls that one low-level module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as setupSystem from './setup_system.ts';
/// ```
use crate::win::setup_system;

/// What:
///     `std::path::{ Path, PathBuf }` are borrowed and owned filesystem paths.
/// Why:
///     Setup checks and copies programs at paths under Program Files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive Windows path value.
/// Why:
///     Setup returns its install folder and checks program paths as Windows path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_windows_access::refused_connections_recorded` reads whether Windows records
///     refused connections.
/// Why:
///     Setup observes that item on this PC,
///     and a read failure falls back to the service's recording flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refusedConnectionsRecorded } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::refused_connections_recorded;

/// What:
///     `MARKER_FILE` names the file this build writes into its install folder.
/// Why:
///     A folder with programs but no marker is another version's install and setup leaves it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_FILE = 'wfwc.layout';
/// ```
pub(super) const MARKER_FILE: &str = wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE;
/// What:
///     `MARKER_TEXT` identifies this build's install in the marker file.
/// Why:
///     A second setup reads it back to know the folder belongs to this build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_TEXT = 'design-g';
/// ```
pub(super) const MARKER_TEXT: &str = wfwc_rule_core::INSTALL_LAYOUT_MARKER_TEXT;

/// What:
///     `install_folder` returns the fixed folder under Program Files.
/// Why:
///     The host and the setup screen both name this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installFolder(): WindowsPath { return WindowsPath.from('C:\\Program Files\\wfwc'); }
/// ```
pub fn install_folder() -> WindowsPath {
    return WindowsPath::new(crate::win::INSTALL_FOLDER);
}

/// What:
///     `folder_path` turns the install folder text into an OS path.
/// Why:
///     File checks and copies use ordinary path values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderPath(): Path { return Path.of(installFolder().asStr()); }
/// ```
pub(super) fn folder_path() -> PathBuf {
    return PathBuf::from(crate::win::INSTALL_FOLDER);
}

/// What:
///     `programs_present` checks that `wfwc.exe`,
///     `wfwc-svc.exe` and `wfwc-popup.exe` sit in the install folder with the right bytes.
/// Why:
///     Setup repairs missing or replaced program files,
///     including the pop-up window the service starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsPresent(): boolean
/// ```
pub(super) fn programs_present() -> bool {
    let source: PathBuf = match setup_system::source_program_folder() {
        Ok(value) => value,
        Err(_) => return false,
    };
    let current: PathBuf = match std::env::current_exe() {
        Ok(value) => value,
        Err(_) => return false,
    };
    let target: PathBuf = folder_path();
    let source_service: PathBuf = source.join("wfwc-svc.exe");
    let source_popup: PathBuf = source.join("wfwc-popup.exe");
    let target_wfwc: PathBuf = target.join("wfwc.exe");
    let target_service: PathBuf = target.join("wfwc-svc.exe");
    let target_popup: PathBuf = target.join("wfwc-popup.exe");
    let base_ok: bool = same_file(current.as_path(), target_wfwc.as_path())
        || files_equal(current.as_path(), target_wfwc.as_path());
    let service_ok: bool = same_file(source_service.as_path(), target_service.as_path())
        || files_equal(source_service.as_path(), target_service.as_path());
    let popup_ok: bool = same_file(source_popup.as_path(), target_popup.as_path())
        || files_equal(source_popup.as_path(), target_popup.as_path());
    return base_ok && service_ok && popup_ok;
}

/// What:
///     `same_file` says whether two paths name the same file.
/// Why:
///     A setup run from the installed folder does not copy a running file onto itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameFile(left: string, right: string): boolean { return path.resolve(left).toLowerCase() === path.resolve(right).toLowerCase(); }
/// ```
fn same_file(
    left: &Path,
    right: &Path,
) -> bool {
    // Missing files are never the same file,
    // even when both paths point into the install folder.
    return left.exists()
        && right.exists()
        && left
            .to_string_lossy()
            .eq_ignore_ascii_case(right.to_string_lossy().as_ref());
}

/// What:
///     `files_equal` compares two files' bytes,
///     treating a missing destination as unequal.
/// Why:
///     Setup repairs a missing or changed installed program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesEqual(left: string, right: string): boolean
/// ```
fn files_equal(
    left: &Path,
    right: &Path,
) -> bool {
    let left_bytes: Vec<u8> = match std::fs::read(left) {
        Ok(value) => value,
        Err(_) => return false,
    };
    let right_bytes: Vec<u8> = match std::fs::read(right) {
        Ok(value) => value,
        Err(_) => return false,
    };
    return left_bytes == right_bytes;
}

/// What:
///     `path_has_folder` says whether one path list holds the install folder.
/// Why:
///     Setup checks and repairs the machine PATH without touching other folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathHasFolder(value: string): boolean { return value.split(';').some(p => p.trim().replace(/\\+$/, '').toLowerCase() === 'c:\\program files\\wfwc'); }
/// ```
pub fn path_has_folder(value: &str) -> bool {
    let wanted: &str = crate::win::INSTALL_FOLDER.trim_end_matches('\\');
    for part in value.split(';') {
        let trimmed: &str = part.trim();
        let trimmed_folder: &str = trimmed.trim_end_matches('\\');
        if trimmed_folder.eq_ignore_ascii_case(wanted) {
            return true;
        }
    }
    return false;
}

/// What:
///     `service_recording_flag` reads the recording flag the service saved when it started or switched recording on.
/// Why:
///     Reading Windows' audit policy needs raised rights,
///     so an ordinary prompt asks the running service that already recorded the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceRecordingFlag(): boolean | undefined
/// ```
fn service_recording_flag() -> Option<bool> {
    let answer = crate::win::pipe_client::send_read(&wfwc_service_messages::Request::ReadState);
    // `match` reads the service's saved flag or returns no answer when the service is stopped.
    return match answer {
        crate::environment::ReadAnswer::Value(wfwc_service_messages::Reply::ServiceState {
            state,
        }) => Some(state.recording),
        _ => None,
    };
}

/// What:
///     `takeover_is_unfinished` reads the service plan to see an interrupted take-over.
/// Why:
///     A marker written before an interruption must not hide that the offer has to go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverIsUnfinished(): boolean {
///   const plan = takeoverPlan();
///   return plan.unfinished || plan.error?.includes('rollback is in progress');
/// }
/// ```
fn takeover_is_unfinished() -> bool {
    return match crate::win::takeover_plan_command::read_takeover_plan() {
        Ok(plan) => plan.unfinished,
        Err(message) => message.to_lowercase().contains("rollback is in progress"),
    };
}

/// What:
///     `inspect_setup` observes the five setup items and any older version.
/// Why:
///     The pure planner turns these facts into the steps to repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspectSetup(): Result<SetupState, string>
/// ```
pub fn inspect_setup() -> Result<SetupState, String> {
    let folder: PathBuf = folder_path();
    let marker: PathBuf = folder.join(MARKER_FILE);
    // `marker_state` reads the marker text so only the take-over text looks at the plan.
    let marker_state: wfwc_rule_core::InstallMarker =
        match std::fs::read_to_string(marker.as_path()) {
            Ok(text) => wfwc_rule_core::classify_install_marker(Some(text.as_str())),
            Err(error) => {
                if error.kind() == std::io::ErrorKind::NotFound {
                    wfwc_rule_core::InstallMarker::Missing
                } else {
                    wfwc_rule_core::InstallMarker::Other
                }
            }
        };
    let marker_ok: bool = marker_state == wfwc_rule_core::InstallMarker::Final;
    let probe = setup_system::service_probe();
    let any_file: bool = folder.join("wfwc.exe").exists()
        || folder.join("wfwc-svc.exe").exists()
        || folder.join("wfwc-popup.exe").exists();
    // `older_version_from_marker` calls `takeover_is_unfinished` only for the take-over marker.
    let older: bool = crate::setup_plan::older_version_from_marker(
        marker_state,
        any_file,
        probe.installed,
        takeover_is_unfinished,
    );
    let on_path_older: bool = setup_registry::read_machine_path()
        .map(|(value, _)| return path_has_folder(value.as_str()))
        .unwrap_or(false);
    let older_firewall =
        wfwc_windows_access::firewall_policy_state().map_err(|error| return error.to_string())?;
    let mut older_firewall_off: bool = false;
    for (active, enabled) in [
        (older_firewall.active_domain, older_firewall.domain_enabled),
        (
            older_firewall.active_private,
            older_firewall.private_enabled,
        ),
        (older_firewall.active_public, older_firewall.public_enabled),
    ] {
        if active && !enabled {
            older_firewall_off = true;
        }
    }
    if older {
        return Ok(SetupState {
            older_version: true,
            programs_present: false,
            service_installed: false,
            service_running: false,
            recording: false,
            on_path: on_path_older,
            firewall_off: older_firewall_off,
            firewall_kept_off_by_policy: older_firewall.local_rules_overruled,
            install_entry_present: crate::win::installed_apps::install_entry_is_current(),
        });
    }
    let programs_ok: bool = marker_ok && programs_present();
    let expected_binary: String = format!("\"{}\"", folder.join("wfwc-svc.exe").to_string_lossy());
    let binary_ok: bool = probe.binary_path.trim().is_empty()
        || probe
            .binary_path
            .trim()
            .eq_ignore_ascii_case(expected_binary.as_str());
    let service_installed: bool = probe.installed && binary_ok;
    let service_running: bool = service_installed && probe.running;
    let observed_recording: Option<bool> = refused_connections_recorded().ok();
    let service_recording: Option<bool> = if observed_recording.is_none() {
        service_recording_flag()
    } else {
        None
    };
    let saved_recording: Option<bool> =
        if observed_recording.is_none() && service_recording.is_none() {
            crate::win::uninstall_recording::saved_current_recording_state()
        } else {
            None
        };
    let recording: bool = crate::setup_plan::recording_state_from_observations(
        observed_recording,
        service_recording,
        saved_recording,
    );
    let on_path: bool = setup_registry::read_machine_path()
        .map(|(value, _)| return path_has_folder(value.as_str()))
        .unwrap_or(false);
    let firewall =
        wfwc_windows_access::firewall_policy_state().map_err(|error| return error.to_string())?;
    let mut firewall_off: bool = false;
    for (active, enabled) in [
        (firewall.active_domain, firewall.domain_enabled),
        (firewall.active_private, firewall.private_enabled),
        (firewall.active_public, firewall.public_enabled),
    ] {
        if active && !enabled {
            firewall_off = true;
        }
    }
    let install_entry_present: bool = crate::win::installed_apps::install_entry_is_current();
    return Ok(SetupState {
        older_version: false,
        programs_present: programs_ok,
        service_installed,
        service_running,
        recording,
        on_path,
        firewall_off,
        firewall_kept_off_by_policy: firewall.local_rules_overruled,
        install_entry_present,
    });
}

/// What:
///     `run_service_command` runs the installed service program with one action and returns its error text.
/// Why:
///     The service-app owns installing itself and registers its event source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runServiceCommand(action: string): Result<void, string>
/// ```
pub(super) fn run_service_command(action: &str) -> Result<(), String> {
    let exe: PathBuf = folder_path().join("wfwc-svc.exe");
    let output = std::process::Command::new(exe.as_path())
        .arg(action)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output();
    // `match` returns success or the program's own error text.
    match output {
        Ok(result) => {
            if result.status.success() {
                return Ok(());
            }
            let stderr: String = String::from_utf8_lossy(result.stderr.as_slice()).to_string();
            let trimmed: String = stderr.trim().to_string();
            if trimmed.is_empty() {
                return Err(format!("wfwc-svc {action} failed"));
            }
            return Err(trimmed);
        }
        Err(error) => return Err(format!("cannot run wfwc-svc {action}: {error}")),
    }
}
/// What:
///     `crate::win::setup_steps::perform_setup_steps` is re-exported as `perform_setup_steps`.
/// Why:
///     Callers keep using the setup module while the steps live under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { performSetupSteps } from './setup_steps.ts';
/// ```
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { performSetupSteps } from './setup_steps.ts';
/// ```
pub use crate::win::setup_steps::perform_setup_steps;
/// What:
///     `mod tests` declares the sidecar tests for setup file checks.
/// Why:
///     The missing popup check is covered beside the setup code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `setup_tests.rs` beside `setup.rs`.
/// ```
#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;

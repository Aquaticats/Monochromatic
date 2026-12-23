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
///     `crate::win::setup_registry` reads and writes the machine PATH value.
/// Why:
///     This file observes and repairs PATH through that one low-level module.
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
///     `wfwc_rule_core::{ SetupHolds, SetupStep, WindowsPath }` are the setup values.
/// Why:
///     The pure planner and the screens share these setup values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupStep, WindowsPath } from 'wfwc_rule_core';
/// ```
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive Windows path value.
/// Why:
///     Setup returns its folder as a Windows path.
use wfwc_rule_core::WindowsPath;
/// What:
///     This import brings the names below into this file.
/// Why:
///     The file uses those names directly.
use wfwc_rule_core::screen::{
    SetupHolds as ScreenSetupHolds,
    SetupStep as ScreenSetupStep,
};
/// What:
///     `wfwc_windows_access::{ refused_connections_recorded, set_refused_connections_recorded }`
///     read and switch recorded refusals.
/// Why:
///     Setup observes and switches on Windows' recording of refused connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { refusedConnectionsRecorded, setRefusedConnectionsRecorded } from 'wfwc_windows_access';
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
const MARKER_FILE: &str = "wfwc.layout";
/// What:
///     `MARKER_TEXT` identifies this design G command build's install.
/// Why:
///     A second setup reads it back to know the folder belongs to this build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_TEXT = 'design-g';
/// ```
const MARKER_TEXT: &str = "design-g";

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
fn folder_path() -> PathBuf {
    return PathBuf::from(crate::win::INSTALL_FOLDER);
}

/// What:
///     `programs_present` checks that both programs sit in the install folder with the right bytes.
/// Why:
///     Setup repairs missing or replaced program files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsPresent(): boolean
/// ```
fn programs_present() -> bool {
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
    let target_wfwc: PathBuf = target.join("wfwc.exe");
    let target_service: PathBuf = target.join("wfwc-svc.exe");
    let base_ok: bool = same_file(current.as_path(), target_wfwc.as_path())
        || files_equal(current.as_path(), target_wfwc.as_path());
    let service_ok: bool = same_file(source_service.as_path(), target_service.as_path())
        || files_equal(source_service.as_path(), target_service.as_path());
    return base_ok && service_ok;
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
    return left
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
    let marker_ok: bool = marker.exists();
    let probe = setup_system::service_probe();
    let any_file: bool = folder.join("wfwc.exe").exists() || folder.join("wfwc-svc.exe").exists();
    let older: bool = !marker_ok && (any_file || probe.installed);
    if older {
        return Ok(SetupState {
            older_version: true,
            programs_present: false,
            service_installed: false,
            service_running: false,
            recording: false,
            on_path: false,
            firewall_off: false,
            firewall_kept_off_by_policy: false,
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
    let recording: bool = refused_connections_recorded().unwrap_or(false);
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
    return Ok(SetupState {
        older_version: false,
        programs_present: programs_ok,
        service_installed,
        service_running,
        recording,
        on_path,
        firewall_off,
        firewall_kept_off_by_policy: firewall.local_rules_overruled,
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
fn run_service_command(action: &str) -> Result<(), String> {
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
///     `perform_setup_steps` runs the confirmed setup steps and reports what holds after.
/// Why:
///     Every repair ends with a fresh check so setup never claims an item that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performSetupSteps(steps: SetupStep[]): Result<SetupHolds, string>
/// ```
pub fn perform_setup_steps(steps: &[ScreenSetupStep]) -> Result<ScreenSetupHolds, String> {
    let folder: PathBuf = folder_path();
    for step in steps {
        if matches!(step, ScreenSetupStep::SwitchOnFirewall) {
            wfwc_windows_access::switch_firewall_on()
                .map_err(|error| return format!("cannot switch on Windows Firewall: {error}"))?;
        }
    }
    let probe_before = setup_system::service_probe();
    let mut service_was_running: bool = probe_before.running;
    let mut restart_after_copy: bool = false;
    std::fs::create_dir_all(folder.as_path())
        .map_err(|error| return format!("cannot create the install folder: {error}"))?;
    for step in steps {
        // `match` runs one setup step's Windows work in plan order.
        match step {
            ScreenSetupStep::PutPrograms {
                ..
            } => {
                if service_was_running {
                    setup_system::stop_service_and_wait()?;
                    service_was_running = false;
                    restart_after_copy = true;
                }
                let current: PathBuf = std::env::current_exe()
                    .map_err(|error| return format!("cannot find the program path: {error}"))?;
                let source_folder: PathBuf = setup_system::source_program_folder()?;
                setup_system::copy_file_if_needed(
                    current.as_path(),
                    folder.join("wfwc.exe").as_path(),
                )?;
                setup_system::copy_file_if_needed(
                    source_folder.join("wfwc-svc.exe").as_path(),
                    folder.join("wfwc-svc.exe").as_path(),
                )?;
                setup_system::set_folder_permissions(folder.as_path())?;
                std::fs::write(folder.join(MARKER_FILE), MARKER_TEXT)
                    .map_err(|error| return format!("cannot write the setup marker: {error}"))?;
                if restart_after_copy {
                    setup_system::start_service_and_wait()?;
                }
            }
            ScreenSetupStep::InstallService => {
                run_service_command("install")?;
            }
            ScreenSetupStep::StartService => {
                setup_system::start_service_and_wait()?;
            }
            ScreenSetupStep::SwitchOnRecording => {
                let request = wfwc_service_messages::Request::SwitchRecordingOn;
                let answer = crate::win::pipe_client::send_change(&request);
                match answer {
                    crate::environment::ChangeAnswer::Changed {
                        ..
                    } => {}
                    crate::environment::ChangeAnswer::Refused {
                        reason,
                    } => return Err(format!("cannot switch on recording: {reason}")),
                    _ => {
                        return Err(
                            "cannot switch on recording: the background service did not answer"
                                .to_string(),
                        );
                    }
                }
            }
            ScreenSetupStep::SwitchOnFirewall => {}
            ScreenSetupStep::TakeOverOlder => {
                return Err("taking over an older wfwc is not built yet".to_string());
            }
            ScreenSetupStep::PutOnPath {
                ..
            } => {
                let (mut value, kind) = setup_registry::read_machine_path()?;
                if !path_has_folder(value.as_str()) {
                    if !value.is_empty() && !value.ends_with(';') {
                        value.push(';');
                    }
                    value.push_str(crate::win::INSTALL_FOLDER);
                    setup_registry::write_machine_path(value.as_str(), kind)?;
                }
            }
        }
    }
    let probe_after = setup_system::service_probe();
    let after_firewall =
        wfwc_windows_access::firewall_policy_state().map_err(|error| return error.to_string())?;
    let mut firewall_still_off: bool = false;
    for (active, enabled) in [
        (after_firewall.active_domain, after_firewall.domain_enabled),
        (
            after_firewall.active_private,
            after_firewall.private_enabled,
        ),
        (after_firewall.active_public, after_firewall.public_enabled),
    ] {
        if active && !enabled {
            firewall_still_off = true;
        }
    }
    let holds: ScreenSetupHolds = ScreenSetupHolds {
        folder: install_folder(),
        programs_present: programs_present(),
        service_installed: probe_after.installed,
        service_running: probe_after.running,
        recording: refused_connections_recorded().unwrap_or(false),
        on_path: setup_registry::read_machine_path()
            .map(|(value, _)| return path_has_folder(value.as_str()))
            .unwrap_or(false),
        firewall_on: !firewall_still_off,
        firewall_kept_off_by_policy: after_firewall.local_rules_overruled,
    };
    return Ok(holds);
}

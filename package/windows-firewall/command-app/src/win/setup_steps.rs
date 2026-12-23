//! What:
//!     Running the confirmed setup steps and reporting step by step what succeeded and what did not.
//! Why:
//!     Setup keeps the steps in a sibling file under the line limit,
//!     and a failure says what is done and what comes next.

/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use std::path::PathBuf;

/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use wfwc_rule_core::screen::{
    SetupHolds as ScreenSetupHolds,
    SetupStep as ScreenSetupStep,
};
/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use wfwc_windows_access::refused_connections_recorded;

/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use crate::win::setup::{
    MARKER_FILE,
    MARKER_TEXT,
    folder_path,
    install_folder,
    path_has_folder,
    programs_present,
    run_service_command,
};
/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use crate::win::setup_registry;
/// What:
///     This import brings the names used in this file.
/// Why:
///     The names are listed beside the code that uses them.
use crate::win::setup_system;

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
    let probe_before = setup_system::service_probe();
    let mut service_was_running: bool = probe_before.running;
    let mut restart_after_copy: bool = false;
    let mut done: Vec<usize> = Vec::new();
    let step_label = |step: &ScreenSetupStep| return wfwc_rule_core::screen::setup_step_label(step);
    let failure =
        |index: usize, step: &ScreenSetupStep, message: &str, done_steps: &[usize]| -> String {
            let mut lines: Vec<String> = Vec::from([format!(
                "Step {} ({}) did not work: {message}",
                index + 1,
                step_label(step)
            )]);
            if done_steps.is_empty() {
                lines.push("Done: nothing".to_string());
            } else {
                let done_labels: Vec<String> = done_steps
                    .iter()
                    .map(|position| return step_label(&steps[*position]))
                    .collect();
                lines.push(format!("Done: {}", done_labels.join("; ")));
            }
            let remaining: Vec<String> = steps
                .iter()
                .enumerate()
                .filter(|(position, _)| return !done_steps.contains(position) && *position != index)
                .map(|(_, extra)| return step_label(extra))
                .collect();
            if remaining.is_empty() {
                lines.push(format!("Not done: {}", step_label(step)));
            } else {
                lines.push(format!(
                    "Not done: {}; {}",
                    step_label(step),
                    remaining.join("; ")
                ));
            }
            lines
                .push("Next: run wfwc again to retry; steps already done are skipped.".to_string());
            return lines.join("\n");
        };
    if steps.is_empty() {
        let after_empty = wfwc_windows_access::firewall_policy_state()
            .map_err(|error| return format!("cannot read Windows Firewall: {error}"))?;
        let mut firewall_still_off: bool = false;
        for (active, enabled) in [
            (after_empty.active_domain, after_empty.domain_enabled),
            (after_empty.active_private, after_empty.private_enabled),
            (after_empty.active_public, after_empty.public_enabled),
        ] {
            if active && !enabled {
                firewall_still_off = true;
            }
        }
        return Ok(ScreenSetupHolds {
            folder: install_folder(),
            programs_present: programs_present(),
            service_installed: probe_before.installed,
            service_running: probe_before.running,
            recording: refused_connections_recorded().unwrap_or(false),
            on_path: setup_registry::read_machine_path()
                .map(|(value, _)| return path_has_folder(value.as_str()))
                .unwrap_or(false),
            firewall_on: !firewall_still_off,
            firewall_kept_off_by_policy: after_empty.local_rules_overruled,
        });
    }
    if let Err(error) = std::fs::create_dir_all(folder.as_path()) {
        return Err(failure(
            0,
            &steps[0],
            format!("cannot create the install folder: {error}").as_str(),
            &done,
        ));
    }
    for (index, step) in steps.iter().enumerate() {
        let result: Result<(), String> = match step {
            ScreenSetupStep::SwitchOnFirewall => wfwc_windows_access::switch_firewall_on()
                .map_err(|error| return format!("cannot switch on Windows Firewall: {error}")),
            ScreenSetupStep::PutPrograms {
                ..
            }
            | ScreenSetupStep::ReplacePrograms {
                ..
            } => (|| -> Result<(), String> {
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
                let popup_source: PathBuf = source_folder.join("wfwc-popup.exe");
                if popup_source.exists() {
                    setup_system::copy_file_if_needed(
                        popup_source.as_path(),
                        folder.join("wfwc-popup.exe").as_path(),
                    )?;
                }
                setup_system::set_folder_permissions(folder.as_path())?;
                std::fs::write(folder.join(MARKER_FILE), MARKER_TEXT)
                    .map_err(|error| return format!("cannot write the setup marker: {error}"))?;
                if restart_after_copy {
                    setup_system::start_service_and_wait()?;
                }
                return Ok(());
            })(),
            ScreenSetupStep::InstallService => run_service_command("install"),
            ScreenSetupStep::StartService => setup_system::start_service_and_wait(),
            ScreenSetupStep::SwitchOnRecording => {
                crate::win::uninstall_recording::remember_recording_before_setup();
                let request = wfwc_service_messages::Request::SwitchRecordingOn;
                let answer = crate::win::pipe_client::send_change(&request);
                match answer {
                    crate::environment::ChangeAnswer::Changed {
                        ..
                    } => Ok(()),
                    crate::environment::ChangeAnswer::Refused {
                        reason,
                    } => Err(format!("cannot switch on recording: {reason}")),
                    _ => Err(
                        "cannot switch on recording: the background service did not answer"
                            .to_string(),
                    ),
                }
            }
            ScreenSetupStep::RegisterInstalledApp => {
                crate::win::installed_apps::write_install_entry(folder.as_path())
            }
            ScreenSetupStep::PutOnPath {
                ..
            } => (|| -> Result<(), String> {
                let (mut value, kind) = setup_registry::read_machine_path()?;
                if !path_has_folder(value.as_str()) {
                    if !value.is_empty() && !value.ends_with(';') {
                        value.push(';');
                    }
                    value.push_str(crate::win::INSTALL_FOLDER);
                    setup_registry::write_machine_path(value.as_str(), kind)?;
                }
                return Ok(());
            })(),
            ScreenSetupStep::TakeOverOlder => {
                Err("taking over an older wfwc is not built yet".to_string())
            }
        };
        if let Err(message) = result {
            return Err(failure(index, step, message.as_str(), done.as_slice()));
        }
        done.push(index);
    }
    if let Err(message) = crate::win::installed_apps::write_install_entry(folder.as_path()) {
        return Err(format!(
            "cannot write the Installed apps entry: {message}"
        ));
    }
    let _adopted: usize = crate::win::kept_answers::adopt_kept_answers();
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

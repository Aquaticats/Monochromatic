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
///     `crate::setup_plan::has_takeover_step` says whether this run includes taking over an older wfwc.
/// Why:
///     Progress lines for other setup steps appear only when a take-over runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasTakeoverStep } from '../setup_plan.ts';
/// ```
use crate::setup_plan::has_takeover_step;
/// What:
///     `crate::setup_run::{ SetupProgressEvent, SetupRunFailure, SetupRunResult }` are the progress,
///     failure and success shapes.
/// Why:
///     The runner forwards progress and keeps take-over endings separate from ordinary step failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent, SetupRunFailure, SetupRunResult } from '../setup_run.ts';
/// ```
use crate::setup_run::{
    SetupProgressEvent,
    SetupRunFailure,
    SetupRunResult,
};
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
///     `crate::win::takeover_run::run_takeover` runs the checked service takeover as the take-over step.
/// Why:
///     The step handler hands the service work to that one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTakeover } from './takeover_run.ts';
/// ```
use crate::win::takeover_run::run_takeover;

/// What:
///     `perform_setup_steps` runs the confirmed setup steps and reports what holds after.
/// Why:
///     Every repair ends with a fresh check so setup never claims an item that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performSetupSteps(steps: SetupStep[], progress: (event: SetupProgressEvent) => void): Result<SetupRunResult, SetupRunFailure>
/// ```
pub fn perform_setup_steps(
    steps: &[ScreenSetupStep],
    progress: &mut dyn FnMut(SetupProgressEvent),
) -> Result<SetupRunResult, SetupRunFailure> {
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
        // `map_err` wraps a firewall read failure as an ordinary setup failure message.
        let after_empty = wfwc_windows_access::firewall_policy_state().map_err(|error| {
            return SetupRunFailure::Message(format!("cannot read Windows Firewall: {error}"));
        })?;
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
        return Ok(SetupRunResult::Holds(ScreenSetupHolds {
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
            adopted_decisions: 0,
        }));
    }
    if let Err(error) = std::fs::create_dir_all(folder.as_path()) {
        // `SetupRunFailure::Message` carries the existing step failure lines.
        return Err(SetupRunFailure::Message(failure(
            0,
            &steps[0],
            format!("cannot create the install folder: {error}").as_str(),
            &done,
        )));
    }
    // `has_takeover` says whether step progress lines and take-over endings belong to this run.
    let has_takeover: bool = has_takeover_step(steps);
    for (index, step) in steps.iter().enumerate() {
        if let ScreenSetupStep::TakeOverOlder {
            plan,
            service_fingerprint,
        }
        | ScreenSetupStep::PutOlderBack {
            plan,
            service_fingerprint,
        } = step
        {
            // `run_takeover` checks the program and plan again and runs the service takeover or put-back.
            match run_takeover(plan, service_fingerprint, progress) {
                Ok(Some(older)) => {
                    // `SetupRunResult::PutBack` carries the looked-up older state back to the console.
                    return Ok(SetupRunResult::PutBack {
                        older,
                    });
                }
                Ok(None) => {}
                Err(takeover_failure) => {
                    // `SetupRunFailure::Takeover` hands the take-over ending to the console.
                    return Err(SetupRunFailure::Takeover(takeover_failure));
                }
            }
            done.push(index);
            continue;
        }
        if has_takeover {
            // `SetupProgressEvent::SetupStep` names the other setup step about to run.
            progress(SetupProgressEvent::SetupStep {
                step: step.clone(),
                position: index + 1,
                total: steps.len(),
            });
        }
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
                // `copy_result` keeps a copy failure so the service still restarts afterwards.
                let copy_result: Result<(), String> = (|| -> Result<(), String> {
                    let current: PathBuf = std::env::current_exe().map_err(|error| {
                        return format!("cannot find the program path: {error}");
                    })?;
                    let source_folder: PathBuf = setup_system::source_program_folder()?;
                    setup_system::copy_file_if_needed(
                        current.as_path(),
                        folder.join("wfwc.exe").as_path(),
                    )?;
                    setup_system::copy_file_if_needed(
                        source_folder.join("wfwc-svc.exe").as_path(),
                        folder.join("wfwc-svc.exe").as_path(),
                    )?;
                    setup_system::copy_file_if_needed(
                        source_folder.join("wfwc-popup.exe").as_path(),
                        folder.join("wfwc-popup.exe").as_path(),
                    )?;
                    setup_system::set_folder_permissions(folder.as_path())?;
                    std::fs::write(folder.join(MARKER_FILE), MARKER_TEXT).map_err(|error| {
                        return format!("cannot write the setup marker: {error}");
                    })?;
                    return Ok(());
                })();
                // `restart_after_copy` restarts even after a failed copy so a working wfwc stays running.
                if restart_after_copy {
                    let start_result = setup_system::start_service_and_wait();
                    if let Err(start_error) = start_result {
                        return Err(match copy_result {
                            Err(copy_error) => {
                                format!(
                                    "{copy_error}; also cannot restart the service: {start_error}"
                                )
                            }
                            Ok(()) => start_error,
                        });
                    }
                }
                return copy_result;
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
            ScreenSetupStep::TakeOverOlder {
                ..
            }
            | ScreenSetupStep::PutOlderBack {
                ..
            } => {
                // `TakeOverOlder` and `PutOlderBack` are handled above; this phrase comes from rule-core if it is ever reached.
                let skipped: String = wfwc_rule_core::screen::takeover_failure_phrase(None);
                return Err(SetupRunFailure::Message(failure(
                    index,
                    step,
                    skipped.as_str(),
                    done.as_slice(),
                )));
            }
        };
        if let Err(message) = result {
            // `SetupRunFailure::Message` keeps the existing step failure lines.
            return Err(SetupRunFailure::Message(failure(
                index,
                step,
                message.as_str(),
                done.as_slice(),
            )));
        }
        done.push(index);
    }
    if let Err(message) = crate::win::installed_apps::write_install_entry(folder.as_path()) {
        // `SetupRunFailure::Message` reports a failed installed-apps write.
        return Err(SetupRunFailure::Message(format!(
            "cannot write the Installed apps entry: {message}"
        )));
    }
    let adopted: usize = crate::win::kept_answers::adopt_kept_answers();
    let probe_after = setup_system::service_probe();
    let after_firewall = wfwc_windows_access::firewall_policy_state()
        .map_err(|error| return SetupRunFailure::Message(error.to_string()))?;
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
        adopted_decisions: adopted,
    };
    return Ok(SetupRunResult::Holds(holds));
}

//! What:
//!     Running the confirmed setup steps and reporting step by step what succeeded and what did not.
//! Why:
//!     Setup keeps the steps in a sibling file under the line limit,
//!     and a failure says what is done and what comes next.

/// What:
///     `std::path::PathBuf` is an owned filesystem path that can grow and change;
///     its borrowed sibling is `&Path`.
/// Why:
///     The install folder and program paths are built during setup and copied
///     into several destination paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no separate owned/borrowed path type; `string` or `URL` is used.
/// ```
use std::path::PathBuf;

/// What:
///     `wfwc_rule_core::screen::SetupStep` is one step as the screens name it.
///     `as` gives it another name here,
///     because the crate has a setup step of its own.
/// Why:
///     The person said yes to these steps,
///     and this file carries out exactly them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupStep as ScreenSetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::SetupStep as ScreenSetupStep;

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
///     `crate::win::setup::{ MARKER_FILE, MARKER_TEXT, folder_path, path_has_folder, run_service_command }`
///     are the marker file and its text,
///     the folder of wfwc,
///     the test for it in PATH and the runner for one command of the service program.
/// Why:
///     Running a step writes the marker and copies programs to the same folder
///     and checks the same marker and PATH that setup inspection uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MARKER_FILE, MARKER_TEXT, folderPath, pathHasFolder, runServiceCommand } from './setup.ts';
/// ```
use crate::win::setup::{
    folder_path,
    path_has_folder,
    run_service_command,
    write_setup_marker,
};
/// What:
///     `crate::win::setup_holds::what_holds_now` looks at what is in place on this PC.
/// Why:
///     Every run ends with it,
///     also one with nothing to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatHoldsNow } from './setup_holds.ts';
/// ```
use crate::win::setup_holds::what_holds_now;
/// What:
///     `crate::win::setup_registry` reads and writes the machine PATH value in the Windows registry.
/// Why:
///     The PATH step appends the install folder with the same registry value type
///     and broadcast that inspection reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as setupRegistry from './setup_registry.ts';
/// ```
use crate::win::setup_registry;
/// What:
///     `crate::win::setup_system` probes,
///     stops and starts the service,
///     copies program files and sets folder permissions.
/// Why:
///     Each setup step that changes the machine calls one of these system helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as setupSystem from './setup_system.ts';
/// ```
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
    // `mut` marks a binding that changes later; `service_was_running` tracks whether
    // this run stopped the service before copying programs.
    let mut service_was_running: bool = probe_before.running;
    let mut restart_after_copy: bool = false;
    let mut firewall_switch: Option<wfwc_windows_access::FirewallSwitchOutcome> = None;
    // `done_plan` keeps the real take-over plan when the console offered without one.
    let mut done_plan: Option<wfwc_rule_core::screen::OlderTakeover> = None;
    // `Vec<usize>` is a growable list of unsigned index values, one per finished step.
    let mut done: Vec<usize> = Vec::new();
    // What:     `|step: &ScreenSetupStep| return ...` is a closure, the same as a TS arrow
    //           function; it is stored in `step_label` and called by the two closures below.
    // Why:      The step label and the failure text are used in several branches,
    //           and a closure keeps each one defined beside the steps it explains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepLabel = (step: ScreenSetupStep): string => setupStepLabel(step);
    // ```
    let step_label = |step: &ScreenSetupStep| return wfwc_rule_core::screen::setup_step_label(step);
    // What:     This closure takes the step index,
    //           step,
    //           error message and finished indexes,
    //           and returns one multi-line failure message as an owned `String`.
    // Why:      Every failed step reports what failed,
    //           what was already done and what is still left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failure = (index: number, step: ScreenSetupStep, message: string, doneSteps: number[]): string => { ... };
    // ```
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
                // What:     `.iter()` walks the finished indexes,
                //           `.map(|position| ...)` turns each into its step label,
                //           and `.collect()` gathers the results into one growable `Vec<String>`.
                //           `*position` copies the borrowed index out of the reference.
                // Why:      The message names finished steps in the order they ran.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const doneLabels: string[] = doneSteps.map(position => stepLabel(steps[position]));
                // ```
                let done_labels: Vec<String> = done_steps
                    .iter()
                    .map(|position| return step_label(&steps[*position]))
                    .collect();
                lines.push(format!("Done: {}", done_labels.join("; ")));
            }
            // `.enumerate()` pairs each step with its position; the closure filters out
            // finished steps and the failed one, then maps the rest to labels.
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
        // Nothing to do still ends with a look, which finds no decisions to bring back.
        return what_holds_now(None, 0)
            .map(|holds| {
                return SetupRunResult::Holds {
                    holds,
                    done_plan: None,
                };
            })
            .map_err(SetupRunFailure::Message);
    }
    // `if let Err(error) = ...` runs only when creating the folder failed.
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
        // `if let` with a struct pattern runs only for the TakeOverOlder step,
        // binding its plan and service fingerprint.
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
                Ok(crate::setup_run::TakeoverStepOutcome::PutBack {
                    older,
                }) => {
                    // `SetupRunResult::PutBack` carries the looked-up older state back to the console.
                    return Ok(SetupRunResult::PutBack {
                        older,
                    });
                }
                Ok(crate::setup_run::TakeoverStepOutcome::Continued {
                    plan: learned_plan,
                }) => {
                    // `learned_plan` carries the real plan when the offer could not read its numbers.
                    done_plan = learned_plan;
                }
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
            ScreenSetupStep::SwitchOnFirewall => (|| -> Result<(), String> {
                let outcome = wfwc_windows_access::switch_firewall_on().map_err(|error| {
                    return format!("cannot switch on Windows Firewall: {error}");
                })?;
                firewall_switch = Some(outcome);
                return Ok(());
            })(),
            // Both program-copy steps share one arm; the immediately invoked closure
            // `(|| -> Result<(), String> { ... })()` lets `?` return from the step
            // without leaving the whole loop.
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
                    write_setup_marker(folder.as_path())?;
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
                    } => {
                        crate::win::uninstall_recording::remember_current_recording_state(true);
                        Ok(())
                    }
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
        // `if let Err(message)` catches one failed step and turns its message into the report.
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
    let writes_the_path: bool = steps
        .iter()
        .any(|step| return matches!(step, ScreenSetupStep::PutOnPath { .. }));
    if !writes_the_path {
        // The folder was on PATH already; the desktop may not have heard of it.
        setup_registry::tell_windows_the_path_changed();
    }
    let adopted: usize = crate::win::kept_answers::adopt_kept_answers();
    return what_holds_now(firewall_switch, adopted)
        .map(|holds| {
            return SetupRunResult::Holds {
                holds,
                done_plan,
            };
        })
        .map_err(SetupRunFailure::Message);
}

//! What:
//!     Running the raised part's take-over step on Windows:
//!     checking the service program and plan again,
//!     starting `wfwc-svc.exe takeover --yes --progress json`,
//!     forwarding its progress,
//!     and looking up how the older version stands after a failure.
//! Why:
//!     The console offers and confirms,
//!     while the raised part performs and reports the truth of each ending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runTakeover(plan: OlderTakeover, fingerprint: FileFingerprint, progress: (event: SetupProgressEvent) => void): TakeoverStepFailure | undefined
//! ```

/// What:
///     `std::io::{ BufRead, BufReader }` read progress and ending lines.
/// Why:
///     The service prints one JSON object per line;
///     standard error is drained so the child cannot block and its words decide nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import readline from 'node:readline';
/// ```
use std::io::{
    BufRead,
    BufReader,
};
/// What:
///     `std::path::{ Path, PathBuf }` name the service program and its kept older copy.
/// Why:
///     The lookup and start use fixed paths under the install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///     `std::process::{ Command, Stdio }` start the service program without a console or input.
/// Why:
///     The raised part reads its progress from a pipe and never lets the child ask a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
///     `crate::setup_run::{ SetupProgressEvent, TakeoverStepFailure }` are the reported progress and failures.
/// Why:
///     Every ending and progress line goes back to the raised part in these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupProgressEvent, TakeoverStepFailure } from '../setup_run.ts';
/// ```
use crate::setup_run::{
    SetupProgressEvent,
    TakeoverStepFailure,
};
/// What:
///     `crate::takeover_plan::{ TakeoverPlan, parse_takeover_plan, plan_matches_seen, to_older_takeover }`
///     read and compare the plan the raised part saw again.
/// Why:
///     The raised part refuses when the plan is no longer what the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, parseTakeoverPlan, planMatchesSeen, toOlderTakeover } from '../takeover_plan.ts';
/// ```
use crate::takeover_plan::{
    TakeoverPlan,
    parse_takeover_plan,
    plan_matches_seen,
    to_older_takeover,
};
/// What:
///     `TakeoverRunTracking` remembers the forward failed step while rollback prints lines.
/// Why:
///     The failure screen names the step that failed on the way forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverRunTracking } from '../takeover_run_tracking.ts';
/// ```
use crate::takeover_run_tracking::TakeoverRunTracking;
/// What:
///     `crate::win::child_job::ChildJob` ends the child when the raised part dies.
/// Why:
///     No second take-over stays running after its parent is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildJob } from './child_job.ts';
/// ```
use crate::win::child_job::ChildJob;
/// What:
///     `crate::win::locked_program::{ LockOutcome, LockedProgram, open_locked_program }` open the checked service program.
/// Why:
///     No same-person program can swap wfwc-svc.exe before or during the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LockOutcome, LockedProgram, openLockedProgram } from './locked_program.ts';
/// ```
use crate::win::locked_program::{
    LockOutcome,
    LockedProgram,
    open_locked_program,
};
/// What:
///     `crate::win::takeover_lookup::{ look_up_older_version, runs_from_install_folder, service_program_path }`
///     read the fixed paths and the looked-up older-version state.
/// Why:
///     The runner uses the same Windows-folders-only path and service lookup as the failure screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lookUpOlderVersion, runsFromInstallFolder, serviceProgramPath } from './takeover_lookup.ts';
/// ```
use crate::win::takeover_lookup::{
    look_up_older_version,
    runs_from_install_folder,
    service_program_path,
};
/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, OlderVersionState, TakeoverFailureReport,
///     takeover_reading_plan_phrase, takeover_reading_service_program_phrase, takeover_safely_phrase,
///     takeover_unfinished_phrase }` are the plan,
///     lookup state,
///     failure report and the four person-facing phrases.
/// Why:
///     The screen values and every person-facing phrase come from rule-core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, OlderVersionState, TakeoverFailureReport, takeoverReadingPlanPhrase, takeoverReadingServiceProgramPhrase, takeoverSafelyPhrase, takeoverUnfinishedPhrase } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    OlderVersionState,
    TakeoverFailureReport,
    takeover_reading_plan_phrase,
    takeover_reading_service_program_phrase,
    takeover_safely_phrase,
    takeover_unfinished_phrase,
};
/// What:
///     `wfwc_rule_core::{ FileFingerprint, TakeoverEnding, TakeoverEndingDetails, TakeoverFailureReason, TakeoverProgressLine,
///     parse_takeover_ending_details, parse_takeover_progress_line }` are the expected bytes,
///     how the take-over ended and the old service's before state,
///     a progress line and the readers of both line kinds.
/// Why:
///     The child's lines are parsed by the Linux-tested readers before forwarding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, TakeoverEnding, TakeoverEndingDetails, TakeoverProgressLine, parseTakeoverEndingDetails, parseTakeoverProgressLine } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    TakeoverEnding,
    TakeoverEndingDetails,
    TakeoverFailureReason,
    parse_takeover_ending_details,
    parse_takeover_progress_line,
};

/// What:
///     `run_takeover` checks the service program and plan again and runs the take-over to its end.
/// Why:
///     The raised part performs the whole step and reports one plain ending to the console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTakeover(plan: OlderTakeover, fingerprint: FileFingerprint, progress: (event: SetupProgressEvent) => void): TakeoverStepFailure | undefined
/// ```
pub(crate) fn run_takeover(
    plan: &OlderTakeover,
    fingerprint: &FileFingerprint,
    progress: &mut dyn FnMut(SetupProgressEvent),
) -> Result<crate::setup_run::TakeoverStepOutcome, TakeoverStepFailure> {
    // `service_program_path` gives the fixed program beside wfwc.
    let program_path: PathBuf = match service_program_path() {
        Ok(value) => value,
        Err(_) => {
            return Err(before_start(
                takeover_reading_service_program_phrase().as_str(),
                fingerprint,
            ));
        }
    };
    // `allow_delete` lets the resumed take-over rename a program inside its own install folder.
    let allow_delete: bool = runs_from_install_folder(program_path.parent());
    // `open_locked_program` opens the file for reading only and compares its bytes.
    let locked: LockedProgram =
        match open_locked_program(program_path.as_path(), fingerprint, allow_delete) {
            LockOutcome::Locked(value) => value,
            LockOutcome::Changed => return Err(TakeoverStepFailure::ServiceChanged),
            LockOutcome::Failed(_) => {
                return Err(before_start(
                    takeover_reading_service_program_phrase().as_str(),
                    fingerprint,
                ));
            }
        };
    if !plan.plan_unknown {
        check_plan_again(&locked, plan, fingerprint)?;
    }
    // `ended` is a put-back state, a continued setup, or a step failure.
    let ended = run_takeover_process(&locked, fingerprint, progress, plan);
    return match ended {
        Ok(Some(older)) => Ok(crate::setup_run::TakeoverStepOutcome::PutBack {
            older,
        }),
        Ok(None) => {
            // `done_plan` reads the real plan after a plan-less offer finished.
            let done_plan: Option<OlderTakeover> = if plan.plan_unknown {
                crate::win::takeover_plan_command::read_done_plan_from_journal()
            } else {
                None
            };
            Ok(crate::setup_run::TakeoverStepOutcome::Continued {
                plan: done_plan,
            })
        }
        Err(failure) => Err(failure),
    };
}

/// What:
///     `before_start` builds a failure report for something that failed before the take-over ran.
/// Why:
///     The older version stays as it was,
///     and the lookup still reports truthfully what runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeStart(detail: string): TakeoverStepFailure {
///   return { kind: 'failed', report: { detail, going_back_failed: false, older: lookUpOlderVersion() } };
/// }
/// ```
fn before_start(
    detail: &str,
    fingerprint: &FileFingerprint,
) -> TakeoverStepFailure {
    // `TakeoverFailureReport { ... }` carries the plain detail and the looked-up older state.
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail: detail.to_string(),
        reason: None,
        going_back_failed: false,
        older: look_up_older_version(fingerprint),
        going_back_reason: None,
    };
    // `TakeoverStepFailure::Failed { report }` is the failure ending the console shows.
    return TakeoverStepFailure::Failed {
        report,
    };
}

/// What:
///     `check_plan_again` runs `takeover-plan` with the checked program and compares it with the seen plan.
/// Why:
///     The raised part refuses when what takeover-plan says changed since the person saw it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPlanAgain(program: LockedProgram, seen: OlderTakeover): TakeoverStepFailure | undefined
/// ```
fn check_plan_again(
    program: &LockedProgram,
    seen: &OlderTakeover,
    fingerprint: &FileFingerprint,
) -> Result<(), TakeoverStepFailure> {
    // `Command::new` starts only the locked wfwc-svc.exe at its fixed path.
    let output = Command::new(program.path.as_path())
        .arg("takeover-plan")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();
    let plan_output = match output {
        Ok(value) => value,
        Err(_) => {
            return Err(before_start(
                takeover_reading_plan_phrase().as_str(),
                fingerprint,
            ));
        }
    };
    // `String::from_utf8_lossy` turns the plan JSON bytes into text.
    let text: String = String::from_utf8_lossy(plan_output.stdout.as_slice()).into_owned();
    // `parse_takeover_plan` reads the JSON or reports a plain error.
    let current_plan: TakeoverPlan = match parse_takeover_plan(text.as_str()) {
        Ok(value) => value,
        Err(_) => {
            return Err(before_start(
                takeover_reading_plan_phrase().as_str(),
                fingerprint,
            ));
        }
    };
    // `to_older_takeover` keeps the same counts and refusal fields the offer showed.
    let current: OlderTakeover = to_older_takeover(&current_plan);
    if !plan_matches_seen(seen, &current) {
        // `PlanChanged` is the refusal ending for a plan that differs from the seen one.
        return Err(TakeoverStepFailure::PlanChanged);
    }
    // `Ok(())` says the plan still matches what the person confirmed.
    return Ok(());
}

/// What:
///     `run_takeover_process` starts the service program's takeover and forwards its progress lines.
/// Why:
///     The console counts on while the child does all phases and reports done or failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTakeoverProcess(program: LockedProgram, fingerprint: FileFingerprint, progress: (event: SetupProgressEvent) => void, puttingBack: boolean): Result<OlderVersionState | undefined, TakeoverStepFailure>
/// ```
fn run_takeover_process(
    program: &LockedProgram,
    fingerprint: &FileFingerprint,
    progress: &mut dyn FnMut(SetupProgressEvent),
    plan: &OlderTakeover,
) -> Result<Option<OlderVersionState>, TakeoverStepFailure> {
    // `ChildJob::create` makes the job that kills the child when the raised part dies.
    let Some(job) = ChildJob::create() else {
        // `before_start` reports that no safe child could be started and changes nothing.
        return Err(before_start(takeover_safely_phrase().as_str(), fingerprint));
    };
    // `Command::new` starts the checked service program with the fixed takeover arguments.
    let spawned = Command::new(program.path.as_path())
        .arg("takeover")
        .arg("--yes")
        .arg("--progress")
        .arg("json")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(value) => value,
        Err(_) => {
            return Err(before_start(
                takeover_unfinished_phrase().as_str(),
                fingerprint,
            ));
        }
    };
    if !job.assign(&child) {
        // `child.kill` ends the child when Windows refuses to put it in the job.
        let _ = child.kill();
        return Err(before_start(takeover_safely_phrase().as_str(), fingerprint));
    }
    // `child.stderr.take()` drains error text so the child never blocks on a full pipe.
    let stderr_thread = match child.stderr.take() {
        Some(mut stderr) => std::thread::Builder::new()
            .name("wfwc-takeover-stderr".to_string())
            .spawn(move || {
                let mut sink = std::io::sink();
                let _ = std::io::copy(&mut stderr, &mut sink);
            })
            .ok(),
        None => None,
    };
    // `tracking` remembers the forward failed step and the last line for the failure phrase.
    let mut tracking: TakeoverRunTracking = TakeoverRunTracking::new();
    // `ending` is the structured ending details the service printed,
    // or `None` when it printed none.
    let mut ending: Option<TakeoverEndingDetails> = None;
    if let Some(stdout) = child.stdout.take() {
        // `BufReader::new` reads the child's standard output one line at a time.
        let reader: BufReader<_> = BufReader::new(stdout);
        for line_result in reader.lines() {
            let line_text: String = match line_result {
                Ok(value) => value,
                Err(_) => break,
            };
            // `parse_takeover_ending_details` recognizes the one structured ending line.
            if let Some(parsed_ending) = parse_takeover_ending_details(line_text.as_str()) {
                ending = Some(parsed_ending);
                continue;
            }
            // `parse_takeover_progress_line` turns one progress JSON line into the progress value.
            let Some(parsed) = parse_takeover_progress_line(line_text.as_str()) else {
                continue;
            };
            // `.clone()` hands a copy to the tracker before the event takes the line.
            tracking.observe(parsed.clone());
            progress(SetupProgressEvent::TakeoverLine(parsed));
        }
    }
    // `child.wait()` waits for the service program to end;
    // its exit code decides nothing because the ending line does.
    let _ = child.wait();
    // `join()` waits for the stderr drain thread when it started.
    if let Some(handle) = stderr_thread {
        let _ = handle.join();
    }
    // `ending_reason` and `ending_going_back_reason` keep both reasons before the details are consumed.
    let ending_reason: Option<TakeoverFailureReason> = ending
        .as_ref()
        .and_then(|details| return details.reason.clone());
    let ending_going_back_reason: Option<TakeoverFailureReason> = ending
        .as_ref()
        .and_then(|details| return details.going_back_reason.clone());
    let ending_kind: Option<TakeoverEnding> = ending.as_ref().map(|details| return details.ending);
    // `ending_direction` is the started direction the service put in its ending line.
    let ending_direction: Option<bool> = ending
        .as_ref()
        .and_then(|details| return details.putting_back);
    // `putting_back` follows the plan or, without a plan, the started direction the service sent.
    let putting_back: bool = crate::takeover_direction::ending_putting_back(
        plan.plan_unknown,
        plan.rolling_back,
        ending_direction,
    );
    let old_service_was_running: Option<bool> = ending
        .as_ref()
        .and_then(|details| return details.old_service_was_running);
    // `older` is looked up only when the ending may need its looked-up state.
    let older: OlderVersionState = match ending_kind {
        Some(TakeoverEnding::Done)
        | Some(TakeoverEnding::Declined)
        | Some(TakeoverEnding::PlanChanged) => OlderVersionState::CouldNotCheck,
        _ => look_up_older_version(fingerprint),
    };
    // `takeover_step_result` turns the ending line into the console result or an unknown ending.
    return crate::setup_run::takeover_step_result(
        ending_kind,
        tracking.failure_line().or(tracking.last_line()),
        ending_reason,
        ending_going_back_reason,
        older,
        putting_back,
        old_service_was_running,
    );
}

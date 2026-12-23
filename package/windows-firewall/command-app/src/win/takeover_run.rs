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
///     `std::io::{ BufRead, BufReader, Read }` read progress lines and the child's error text.
/// Why:
///     The service prints one JSON progress object per line and plain error text on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import readline from 'node:readline';
/// ```
use std::io::{
    BufRead,
    BufReader,
    Read,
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
use std::path::{
    Path,
    PathBuf,
};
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
///     `crate::win::setup_system::{ service_probe, source_program_folder }` read the service and program folder.
/// Why:
///     The lookup reads the installed service and the path is the folder beside wfwc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceProbe, sourceProgramFolder } from './setup_system.ts';
/// ```
use crate::win::setup_system::{
    ServiceProbe,
    service_probe,
    source_program_folder,
};
/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, OlderVersionState, TakeoverFailureReport, ... }`
///     are the plan,
///     lookup states,
///     failure report and plain phrases.
/// Why:
///     The screen values and every person-facing phrase come from rule-core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, OlderVersionState, TakeoverFailureReport, takeoverFailurePhrase, ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    OlderVersionState,
    TakeoverFailureReport,
    takeover_failure_phrase,
    takeover_reading_plan_phrase,
    takeover_reading_service_program_phrase,
    takeover_rolled_back_detail,
    takeover_unfinished_phrase,
};
/// What:
///     `wfwc_rule_core::{ FileFingerprint, TakeoverProgressLine, parse_takeover_progress_line }`
///     are the expected bytes,
///     a progress line and its reader.
/// Why:
///     The child's lines are parsed by the Linux-tested reader before forwarding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, TakeoverProgressLine, parseTakeoverProgressLine } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    TakeoverProgressLine,
    parse_takeover_progress_line,
};

/// What:
///     `SERVICE_PROGRAM_FILE` is the service program name inside the install folder.
/// Why:
///     Both the start path and the lookup name the same file.
const SERVICE_PROGRAM_FILE: &str = "wfwc-svc.exe";

/// What:
///     `service_program_path` returns the wfwc-svc.exe beside the raised wfwc.exe.
/// Why:
///     The raised part derives the path itself and never takes one from message data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceProgramPath(): string { return path.join(sourceProgramFolder(), 'wfwc-svc.exe'); }
/// ```
fn service_program_path() -> Result<PathBuf, String> {
    // `source_program_folder` reads the folder holding this running wfwc.exe.
    let folder: PathBuf = source_program_folder()?;
    // `Ok(...)` wraps the fixed service program path beside wfwc.
    return Ok(folder.join(SERVICE_PROGRAM_FILE));
}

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
) -> Result<(), TakeoverStepFailure> {
    // `service_program_path` gives the fixed program beside wfwc.
    let program_path: PathBuf = match service_program_path() {
        Ok(value) => value,
        Err(_) => {
            return Err(before_start(
                takeover_reading_service_program_phrase().as_str(),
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
                ));
            }
        };
    check_plan_again(&locked, plan)?;
    return run_takeover_process(&locked, progress);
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
fn before_start(detail: &str) -> TakeoverStepFailure {
    // `TakeoverFailureReport { ... }` carries the plain detail and the looked-up older state.
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail: detail.to_string(),
        going_back_failed: false,
        older: look_up_older_version(),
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
        Err(_) => return Err(before_start(takeover_reading_plan_phrase().as_str())),
    };
    // `String::from_utf8_lossy` turns the plan JSON bytes into text.
    let text: String = String::from_utf8_lossy(plan_output.stdout.as_slice()).into_owned();
    // `parse_takeover_plan` reads the JSON or reports a plain error.
    let current_plan: TakeoverPlan = match parse_takeover_plan(text.as_str()) {
        Ok(value) => value,
        Err(_) => return Err(before_start(takeover_reading_plan_phrase().as_str())),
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
/// function runTakeoverProcess(program: LockedProgram, progress: (event: SetupProgressEvent) => void): TakeoverStepFailure | undefined
/// ```
fn run_takeover_process(
    program: &LockedProgram,
    progress: &mut dyn FnMut(SetupProgressEvent),
) -> Result<(), TakeoverStepFailure> {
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
            return Err(before_start(takeover_unfinished_phrase().as_str()));
        }
    };
    // `ChildJob::create` makes the job that kills the child when the raised part dies.
    let maybe_job: Option<ChildJob> = ChildJob::create();
    if let Some(job) = maybe_job.as_ref() {
        // `job.assign` puts the child in the kill-on-close job best effort.
        let _ = job.assign(&child);
    }
    // `child.stderr.take()` gives the error pipe to a reader thread so neither pipe fills.
    let stderr_thread = match child.stderr.take() {
        Some(mut stderr) => std::thread::Builder::new()
            .name("wfwc-takeover-stderr".to_string())
            .spawn(move || -> String {
                let mut text: String = String::new();
                let _ = stderr.read_to_string(&mut text);
                return text;
            })
            .ok(),
        None => None,
    };
    // `last_line` remembers the step that was last shown for the failure phrase.
    let mut last_line: Option<TakeoverProgressLine> = None;
    // `outcome_word` remembers the service's final outcome line when it printed one.
    let mut outcome_word: Option<String> = None;
    if let Some(stdout) = child.stdout.take() {
        // `BufReader::new` reads the child's standard output one line at a time.
        let reader: BufReader<_> = BufReader::new(stdout);
        for line_result in reader.lines() {
            let line_text: String = match line_result {
                Ok(value) => value,
                Err(_) => break,
            };
            // `parse_takeover_progress_line` turns one JSON line into the progress value.
            let Some(parsed) = parse_takeover_progress_line(line_text.as_str()) else {
                continue;
            };
            if parsed.what == "done" || parsed.what == "rolled_back" || parsed.what == "declined" {
                // `.clone()` keeps the outcome word after the line moves into the callback.
                outcome_word = Some(parsed.what.clone());
            }
            // `.clone()` keeps a copy of the last progress line for the failure phrase.
            last_line = Some(parsed.clone());
            progress(SetupProgressEvent::TakeoverLine(parsed));
        }
    }
    // `child.wait()` waits for the service program to end.
    let status = child.wait();
    // `join()` collects the stderr reader thread's text when it started.
    let stderr_text: String = match stderr_thread {
        Some(handle) => {
            // What:
            //     `handle.join().unwrap_or_default()` waits for the reader thread and takes its text,
            //     or the empty `String` when the thread panicked.
            // Why:
            //     A failed reader thread must not lose the failure report.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = threadResult ?? '';
            // ```
            handle.join().unwrap_or_default()
        }
        None => String::new(),
    };
    // `exited_ok` is true only when the service program exited successfully.
    let exited_ok: bool = match status {
        Ok(value) => value.success(),
        Err(_) => false,
    };
    if exited_ok {
        // `match` reads the service's final outcome word on a successful exit.
        match outcome_word.as_deref() {
            Some("done") => {
                // `Ok(())` says the take-over finished and the new service runs.
                return Ok(());
            }
            Some("rolled_back") => {
                // `rolled_back` with success means a cut-off take-over was put back instead.
                let report: TakeoverFailureReport = TakeoverFailureReport {
                    detail: takeover_rolled_back_detail(),
                    going_back_failed: false,
                    older: look_up_older_version(),
                };
                // `TakeoverStepFailure::Failed { report }` reports the older version back.
                return Err(TakeoverStepFailure::Failed {
                    report,
                });
            }
            _ => {
                // `TakeoverStepFailure::Failed` reports that no done outcome was printed.
                return Err(TakeoverStepFailure::Failed {
                    report: TakeoverFailureReport {
                        detail: takeover_unfinished_phrase(),
                        going_back_failed: false,
                        older: look_up_older_version(),
                    },
                });
            }
        }
    }
    // `clean_service_error` strips the Rust main error wrapper from the child's stderr.
    let message: String = clean_service_error(stderr_text.as_str());
    if message.contains("changed after confirmation") {
        // `PlanChanged` maps both of the service's changed-after-confirmation refusals.
        return Err(TakeoverStepFailure::PlanChanged);
    }
    // `going_back_failed` reads whether the service said rollback also failed.
    let going_back_failed: bool = message.contains("rollback also failed");
    // `takeover_failure_phrase` names the last shown step in the person's words.
    let detail: String = takeover_failure_phrase(last_line.as_ref());
    // `TakeoverFailureReport { ... }` carries the looked-up state and failure facts.
    let report: TakeoverFailureReport = TakeoverFailureReport {
        detail,
        going_back_failed,
        older: look_up_older_version(),
    };
    // `TakeoverStepFailure::Failed { report }` is the ending the console shows.
    return Err(TakeoverStepFailure::Failed {
        report,
    });
}

/// What:
///     `clean_service_error` strips the error prefix Rust prints for a failed `main`.
/// Why:
///     The words a person reads come from rule-core,
///     and the raw wrapper is not one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanServiceError(text: string): string {
///   const trimmed = text.trim();
///   const body = trimmed.startsWith('Error: ') ? trimmed.slice(7) : trimmed;
///   if (body.startsWith('"')) { try { return JSON.parse(body); } catch {} }
///   return body;
/// }
/// ```
fn clean_service_error(text: &str) -> String {
    // `.trim()` drops the newline the child's error print adds.
    let trimmed: &str = text.trim();
    // `strip_prefix` removes the `Error: ` prefix when the child printed one.
    let body: &str = match trimmed.strip_prefix("Error: ") {
        Some(rest) => rest,
        None => trimmed,
    };
    if body.starts_with('"') {
        // `serde_json::from_str` reads the Debug-quoted message as a JSON string.
        let parsed: Result<String, _> = serde_json::from_str(body);
        if let Ok(message) = parsed {
            // `message` is the child's own error text without the Debug quotes.
            return message;
        }
    }
    // `to_string` gives the trimmed plain error text as an owned value.
    return body.to_string();
}

/// What:
///     `normalize_service_binary` reduces a service binary path to its executable text.
/// Why:
///     Quotes,
///     case and a long-path prefix must not change whether the old program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeServiceBinary(binary: string): string {
///   const trimmed = binary.trim();
///   const first = trimmed.startsWith('"') ? trimmed.slice(1).split('"')[0] : trimmed.split(/\s+/)[0];
///   return first.replace(/^\\\\\?\\/, '').replace(/\//g, '\\').toLowerCase();
/// }
/// ```
fn normalize_service_binary(binary: &str) -> String {
    // `.trim()` drops surrounding whitespace from the service configuration text.
    let trimmed: &str = binary.trim();
    // `match` strips one quoted program path or takes the unquoted program before its arguments.
    let first: &str = match trimmed.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(""),
        None => {
            // `lower` finds the `.exe` end without letter case assumptions.
            let lower: String = trimmed.to_ascii_lowercase();
            match lower.rfind(".exe") {
                Some(position) => &trimmed[..position + 4],
                None => trimmed.split_whitespace().next().unwrap_or(""),
            }
        }
    };
    // `.strip_prefix(...).unwrap_or(first)` drops the Windows long-path prefix when present.
    let plain: &str = first.strip_prefix(r"\\?\").unwrap_or(first);
    // `.replace(...)` turns slashes and `.to_ascii_lowercase` compares without letter case.
    return plain.replace('/', "\\").to_ascii_lowercase();
}

/// What:
///     `runs_from_install_folder` says whether the raised wfwc runs inside the fixed install folder.
/// Why:
///     A resumed take-over from that folder must be allowed to rename the program it holds open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runsFromInstallFolder(folder: string | undefined): boolean {
///   return folder !== undefined && normalizeFolder(folder) === normalizeFolder('C:\\Program Files\\wfwc');
/// }
/// ```
fn runs_from_install_folder(folder: Option<&Path>) -> bool {
    // `Some(parent)` gives the folder holding the service program.
    let Some(parent) = folder else {
        return false;
    };
    // `normalize_folder` lowercases slashes and drops a trailing separator.
    let actual: String = parent
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    // `expected` is the fixed install folder in the same normalized form.
    let expected: String = crate::win::INSTALL_FOLDER
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    return actual == expected;
}

/// What:
///     `look_up_older_version` reads the installed service and its program to see if the older one runs.
/// Why:
///     A failure screen says the older version runs again only after this lookup found it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookUpOlderVersion(): OlderVersionState {
///   const probe = serviceProbe();
///   if (!probe.installed || !probe.running) return 'not_running';
///   const expected = normalizeServiceBinary(path.join('C:\\Program Files\\wfwc', 'wfwc-svc.exe'));
///   if (normalizeServiceBinary(probe.binaryPath) !== expected) return 'another_program';
///   if (fs.existsSync(path.join('C:\\Program Files\\wfwc', 'wfwc-svc.exe.older-wfwc'))) return 'not_running';
///   return 'running_again';
/// }
/// ```
fn look_up_older_version() -> OlderVersionState {
    // `service_probe` reads the installed wfwc service state and program path.
    let probe: ServiceProbe = service_probe();
    if !probe.installed || !probe.running {
        // `NotRunning` says the wfwc service is absent or stopped.
        return OlderVersionState::NotRunning;
    }
    // `Path::new` names the fixed install folder both versions share.
    let folder: &Path = Path::new(crate::win::INSTALL_FOLDER);
    // `join` builds the expected service program path inside that folder.
    let expected_path: PathBuf = folder.join(SERVICE_PROGRAM_FILE);
    // `normalize_service_binary` compares the configured and expected program paths.
    let expected: String = normalize_service_binary(expected_path.to_string_lossy().as_ref());
    if normalize_service_binary(probe.binary_path.as_str()) != expected {
        // `AnotherProgram` says the service runs a different executable.
        return OlderVersionState::AnotherProgram;
    }
    // `KEPT_OLDER_SUFFIX` names the backup the take-over kept of the old service program.
    let kept: PathBuf = folder.join(format!(
        "{SERVICE_PROGRAM_FILE}{}",
        wfwc_rule_core::KEPT_OLDER_SUFFIX
    ));
    if kept.exists() {
        // `NotRunning` says the old program was not put back fully.
        return OlderVersionState::NotRunning;
    }
    // `RunningAgain` says the service runs the expected program with no kept backup left.
    return OlderVersionState::RunningAgain;
}

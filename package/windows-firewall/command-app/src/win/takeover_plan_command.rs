//! What:
//!     Running `wfwc-svc.exe takeover-plan` and reading its JSON report.
//! Why:
//!     Every command met by an older wfwc needs the plan's counts and refusal reasons first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTakeoverPlan(): TakeoverPlan
//! ```

/// What:
///     `crate::takeover_plan::{ TakeoverPlan, parse_takeover_plan }` are the report type and JSON reader.
/// Why:
///     The service program prints the plan as JSON and this file turns it into one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, parseTakeoverPlan } from '../takeover_plan.ts';
/// ```
use crate::takeover_plan::{
    TakeoverPlan,
    parse_takeover_plan,
};
/// What:
///     `crate::win::setup_system::source_program_folder` finds the folder holding the new programs.
/// Why:
///     `wfwc-svc.exe` sits beside this `wfwc.exe` and is the program that knows the takeover plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceProgramFolder } from './setup_system.ts';
/// ```
use crate::win::setup_system::source_program_folder;
/// What:
///     `wfwc_rule_core::FileFingerprint` is the checked bytes of one program file.
/// Why:
///     The console sends these bytes so the raised part starts only that wfwc-svc.exe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::FileFingerprint;

/// What:
///     `service_program_fingerprint` reads the fingerprint of wfwc-svc.exe beside this wfwc.
/// Why:
///     The confirmed take-over step carries it so the raised part can refuse a swapped program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceProgramFingerprint(): FileFingerprint {
///   const exe = path.join(sourceProgramFolder(), 'wfwc-svc.exe');
///   return fingerprintFile(exe);
/// }
/// ```
pub fn service_program_fingerprint() -> Result<FileFingerprint, String> {
    // `source_program_folder` finds the folder holding wfwc-svc.exe beside this wfwc.
    let folder: std::path::PathBuf = source_program_folder()?;
    // `join` names the service program inside that folder.
    let exe: std::path::PathBuf = folder.join("wfwc-svc.exe");
    return wfwc_rule_core::fingerprint_file(exe.as_path());
}

/// What:
///     `read_takeover_plan` runs the service program's plan command and parses its output.
/// Why:
///     The plan command only reads,
///     also for an ordinary person,
///     and its JSON carries counts and refusal reasons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTakeoverPlan(): TakeoverPlan {
///   const exe = path.join(sourceProgramFolder(), 'wfwc-svc.exe');
///   const result = spawnSync(exe, ['takeover-plan'], { encoding: 'utf8' });
///   return parseTakeoverPlan(result.stdout);
/// }
/// ```
pub fn read_takeover_plan() -> Result<TakeoverPlan, String> {
    let folder: std::path::PathBuf = source_program_folder()?;
    let exe: std::path::PathBuf = folder.join("wfwc-svc.exe");
    let output = std::process::Command::new(exe.as_path())
        .arg("takeover-plan")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|error| return format!("cannot run the plan command: {error}"))?;
    // `String::from_utf8_lossy` returns the standard output text even with non-UTF-8 bytes replaced.
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    // `match` returns a parsed plan or the child's own error text.
    return match parse_takeover_plan(stdout.as_str()) {
        Ok(plan) => Ok(plan),
        Err(parse_error) => {
            let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
            let trimmed: String = stderr.trim().to_string();
            if trimmed.is_empty() {
                return Err(parse_error);
            }
            return Err(trimmed);
        }
    };
}

/// What:
///     `read_done_plan_from_journal` reads the finished take-over's real numbers from the journal.
/// Why:
///     `takeover-plan` after completion may describe an empty PC,
///     and the journal keeps the plan the take-over actually ran with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDonePlanFromJournal(): OlderTakeover | undefined
/// ```
pub(crate) fn read_done_plan_from_journal() -> Option<wfwc_rule_core::screen::OlderTakeover> {
    // `journal` is the finish-time record under Windows' ProgramData folder.
    let journal: std::path::PathBuf = crate::win::program_data_folder()
        .join("wfwc")
        .join("takeover-state.json");
    // `text` is the journal file text or a read failure makes the numbers unknown.
    let text: String = match std::fs::read_to_string(journal.as_path()) {
        Ok(value) => value,
        Err(_) => return None,
    };
    return crate::takeover_plan::done_plan_from_journal_text(text.as_str());
}

//! What:
//! The build program `chromapm use --program` keeps inside the tool version's own folder,
//! the record of one switch beside the program link,
//! the UTC moment the switch happened
//! and what the build says about itself when it is asked `--version`.
//! Why:
//! The machine's rule for the Git wrapper allows a program only inside the tool's own version folder,
//! under a folder whose name starts with the program's name,
//! and names it from the version folder's program link by a relative path:
//! `<version folder>/<program link>` points at
//! `<program>-<version>-from-main-<moment>-<process id>/<program>`.
//! The copy must also live there rather than in a scratch folder,
//! because a cleared scratch folder must not take the running program away,
//! a later `chromapm install` of the same version leaves the complete version folder as it is,
//! and removing an old version removes the build copy with its version folder.
//! The record holds the released link target that `--released` restores,
//! the build folder's name,
//! the moment of the switch and the build's own version line,
//! and `list` reads the same record after it has checked the link still points at that copy.
//! The copy is written under a temporary name inside its own folder and renamed to the program's name,
//! and the record is written atomically,
//! so a kill at any instruction leaves either the old link or the new one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-build-copy.ts
//! export type BuildUseRecord = { tool: string; version: string; program: string; releasedTarget: string; buildFolder: string; switchedAt: string; selfDescription: string };
//! export function formatUtcTimestamp(seconds: number): string
//! export function compactStamp(timestamp: string): string
//! export function recordPath(versionDir: string, program: string): string
//! export function copyTheProgram(versionDir: string, program: string, version: string, source: string, stamp: string): [string, string]
//! export function whatTheBuildSaysAboutItself(runner: Runner, build: string): string
//! export function renderRecord(record: BuildUseRecord): string
//! export function parseRecord(text: string): BuildUseRecord | undefined
//! export function readRecord(path: string): BuildUseRecord | undefined
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Map` and `Value` from `serde_json`.
use serde_json::{
    Map,
    Value,
};

/// Imports the toolchain error type.
use super::super::error::ToolchainError;
/// Imports the marking of a program executable.
use super::super::install_support::make_executable;
/// Imports what this module uses from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
};

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The prefix of the switch record's file name inside the version folder.
const RECORD_FILE_PREFIX: &str = ".chromapm-use-";
/// The suffix of the switch record's file name inside the version folder.
const RECORD_SUFFIX: &str = ".json";
/// The words in a build folder's name between the version and the moment.
const FROM_MAIN_MARKER: &str = "from-main";
/// The seconds in one day.
const SECONDS_IN_A_DAY: u64 = 86_400;
/// The seconds in one hour.
const SECONDS_IN_AN_HOUR: u64 = 3_600;
/// The seconds in one minute.
const SECONDS_IN_A_MINUTE: u64 = 60;

/// What:
/// The record of one switch,
/// written inside the version folder beside its program link.
/// Why:
/// `--released` restores the exact link target the version folder had,
/// and `list` names the moment of the switch and the build's own version line without starting the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildUseRecord = { tool: string; version: string; program: string; releasedTarget: string; buildFolder: string; switchedAt: string; selfDescription: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct BuildUseRecord {
    /// The tool's id in the lock.
    pub(super) tool: String,
    /// The version directory the program link sits in.
    pub(super) version: String,
    /// The program the link is named.
    pub(super) program: String,
    /// The target the released link named before the switch,
    /// which `--released` writes back.
    pub(super) released_target: String,
    /// The build folder's name inside the version directory.
    pub(super) build_folder: String,
    /// The UTC moment the switch happened,
    /// as `YYYY-MM-DDTHH:MM:SSZ`.
    pub(super) switched_at: String,
    /// What the build printed for `--version`,
    /// its first line of standard output and of standard error.
    pub(super) self_description: String,
}

/// What:
/// The switch record's path for one version folder and program.
/// Why:
/// `--released` and `list` find the record from the version folder without listing a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recordPath(versionDir: string, program: string): string
/// ```
pub(super) fn record_path(
    version_dir: &Path,
    program: &str,
) -> PathBuf {
    return version_dir.join(format!("{RECORD_FILE_PREFIX}{program}{RECORD_SUFFIX}"));
}

/// What:
/// The record as JSON text.
/// Why:
/// The fields are the whole state of a switch,
/// and written one by one because the `json!` macro unwraps a conversion the crate's Clippy configuration disallows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function renderRecord(record: BuildUseRecord): string
/// ```
pub(super) fn render_record(record: &BuildUseRecord) -> String {
    let mut fields: Map<String, Value> = Map::new();
    fields.insert("tool".to_string(), Value::String(record.tool.clone()));
    fields.insert(
        "version".to_string(),
        Value::String(record.version.clone()),
    );
    fields.insert(
        "program".to_string(),
        Value::String(record.program.clone()),
    );
    fields.insert(
        "releasedTarget".to_string(),
        Value::String(record.released_target.clone()),
    );
    fields.insert(
        "buildFolder".to_string(),
        Value::String(record.build_folder.clone()),
    );
    fields.insert(
        "switchedAt".to_string(),
        Value::String(record.switched_at.clone()),
    );
    fields.insert(
        "selfDescription".to_string(),
        Value::String(record.self_description.clone()),
    );
    return Value::Object(fields).to_string();
}

/// What:
/// The record `text` holds,
/// or `None` when it is not one.
/// Why:
/// A record a person edited or a killed run left half written is one no switch reads,
/// and reading nothing is the safe answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseRecord(text: string): BuildUseRecord | undefined
/// ```
pub(super) fn parse_record(text: &str) -> Option<BuildUseRecord> {
    let value: Value = serde_json::from_str(text).ok()?;
    return Some(BuildUseRecord {
        tool: value.get("tool")?.as_str()?.to_string(),
        version: value.get("version")?.as_str()?.to_string(),
        program: value.get("program")?.as_str()?.to_string(),
        released_target: value.get("releasedTarget")?.as_str()?.to_string(),
        build_folder: value.get("buildFolder")?.as_str()?.to_string(),
        switched_at: value.get("switchedAt")?.as_str()?.to_string(),
        self_description: value.get("selfDescription")?.as_str()?.to_string(),
    });
}

/// What:
/// The record at `path`,
/// or `None` when it is absent or unreadable.
/// Why:
/// `list` asks for every tool of the lock,
/// and a tool that was never switched has no record and is not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readRecord(path: string): BuildUseRecord | undefined
/// ```
pub(super) fn read_record(path: &Path) -> Option<BuildUseRecord> {
    let text: String = fs::read_to_string(path).ok()?;
    return parse_record(&text);
}

/// What:
/// The UTC moment `seconds` after the Unix epoch as `YYYY-MM-DDTHH:MM:SSZ`.
/// Why:
/// The record and `list` name the moment with the ISO 8601 form the repository's records use,
/// computed without a date library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function formatUtcTimestamp(seconds: number): string
/// ```
pub(super) fn format_utc_timestamp(seconds: u64) -> String {
    let days: i64 = (seconds / SECONDS_IN_A_DAY) as i64;
    let time_of_day: u64 = seconds % SECONDS_IN_A_DAY;
    let (year, month, day) = civil_date_from_days(days);
    let hour: u64 = time_of_day / SECONDS_IN_AN_HOUR;
    let minute: u64 = (time_of_day % SECONDS_IN_AN_HOUR) / SECONDS_IN_A_MINUTE;
    let second: u64 = time_of_day % SECONDS_IN_A_MINUTE;
    return format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z");
}

/// What:
/// The year,
/// month and day of the day count since 1970-01-01,
/// by Howard Hinnant's civil-from-days algorithm.
/// Why:
/// The crate has no date library,
/// and the algorithm is a handful of arithmetic steps that cover every day the clock reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function civilDateFromDays(days: number): [number, number, number]
/// ```
fn civil_date_from_days(days: i64) -> (i64, u32, u32) {
    let shifted: i64 = days + 719_468;
    let era: i64 = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era: i64 = shifted - era * 146_097;
    let year_of_era: i64 =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year: i64 = year_of_era + era * 400;
    let day_of_year: i64 = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_position: i64 = (5 * day_of_year + 2) / 153;
    let day: i64 = day_of_year - (153 * month_position + 2) / 5 + 1;
    let month: i64 = if month_position < 10 {
        month_position + 3
    } else {
        month_position - 9
    };
    let civil_year: i64 = if month <= 2 { year + 1 } else { year };
    return (civil_year, month as u32, day as u32);
}

/// What:
/// `timestamp` as a file name:
/// letters and digits alone.
/// Why:
/// A colon in a file name is refused on some file systems the toolchain roots live on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compactStamp(timestamp: string): string
/// ```
pub(super) fn compact_stamp(timestamp: &str) -> String {
    let mut compact: String = String::new();
    for character in timestamp.chars() {
        if character.is_ascii_alphanumeric() {
            compact.push(character);
        }
    }
    return compact;
}

/// What:
/// The build folder's name inside a version directory:
/// `<program>-<version>-from-main-<moment>-<process id>`.
/// Why:
/// The machine's rule for the Git wrapper allows only a folder whose name starts with the program's name
/// inside the tool's own version folder,
/// and the process id keeps two switches in one second from writing into one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildFolderName(program: string, version: string, stamp: string): string
/// ```
pub(super) fn build_folder_name(
    program: &str,
    version: &str,
    stamp: &str,
) -> String {
    return format!(
        "{program}-{version}-{FROM_MAIN_MARKER}-{stamp}-{}",
        std::process::id()
    );
}

/// What:
/// Copies `source` into a new build folder inside `version_dir`,
/// names the copied program after the tool's program inside that folder,
/// marks it executable and answers the folder's name and the copied program's path.
/// Why:
/// The program the link starts must lie inside the tool's version folder,
/// where the machine's rule allows it and where removing the version removes it,
/// and the copy takes its final name only after its bytes and mode are whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function copyTheProgram(versionDir: string, program: string, version: string, source: string, stamp: string): [string, string]
/// ```
pub(super) fn copy_the_program(
    version_dir: &Path,
    program: &str,
    version: &str,
    source: &Path,
    stamp: &str,
) -> Result<(String, PathBuf), ToolchainError> {
    let folder_name: String = build_folder_name(program, version, stamp);
    let folder: PathBuf = version_dir.join(&folder_name);
    if let Err(error) = fs::create_dir_all(&folder) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&folder)
        )));
    }
    let build_path: PathBuf = folder.join(program);
    let temporary: PathBuf = folder.join(format!(".{program}.copy"));
    let _ = fs::remove_file(&temporary);
    if let Err(error) = fs::copy(source, &temporary) {
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "cannot copy {} to {}: {error}",
            shown_in_a_sentence(source),
            shown_in_a_sentence(&temporary)
        )));
    }
    if let Err(error) = make_executable(&temporary) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temporary, &build_path) {
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "cannot place {}: {error}",
            shown_in_a_sentence(&build_path)
        )));
    }
    return Ok((folder_name, build_path));
}

/// What:
/// What the copied build prints for `--version`:
/// the first non-empty line of standard output and of standard error,
/// joined with `; ` when both are there and differ.
/// Why:
/// A build's own version line is what a person reads to tell it from the released program,
/// and the git wrapper prints its own banner on standard error beside the git version it forwards on standard output.
/// A program that prints no line is recorded as an empty text and `list` says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function whatTheBuildSaysAboutItself(runner: Runner, build: string): string
/// ```
pub(super) fn what_the_build_says_about_itself(
    runner: &dyn Runner,
    build: &Path,
) -> String {
    let command: String = build.to_string_lossy().to_string();
    let outcome: RunOutcome = runner.run(&RunRequest::new(&command, &["--version"]));
    let from_stdout: Option<&str> = first_nonempty_line(&outcome.stdout);
    let from_stderr: Option<&str> = first_nonempty_line(&outcome.stderr);
    return match (from_stdout, from_stderr) {
        (Some(out), Some(error)) if out != error => format!("{out}; {error}"),
        (Some(out), _) => out.to_string(),
        (None, Some(error)) => error.to_string(),
        (None, None) => String::new(),
    };
}

/// What:
/// The first line of `text` that holds a character other than whitespace,
/// trimmed.
/// Why:
/// A version line is the first thing a program prints,
/// and a leading blank line is not what it says about itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstNonemptyLine(text: string): string | undefined
/// ```
fn first_nonempty_line(text: &str) -> Option<&str> {
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    return None;
}

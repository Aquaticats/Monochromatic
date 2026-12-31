//! What:
//! The build program `chromapm use --program` keeps inside the tool version's own folder,
//! the record of one switch beside the program link,
//! the UTC moment the switch happened
//! and what the build says about itself when it is asked `--version`.
//! Why:
//! The machine's rule for the Git wrapper allows a program only inside the tool's own version folder,
//! under a folder whose name starts with the program's name,
//! and names it from the version folder's program link by a relative path:
//! the version folder's program link points at `<program>-<version>-built-<seconds>-<process id>/<program>`.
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
//! export function recordPath(versionDir: string, program: string): string
//! export function releasedRecordPath(versionDir: string, program: string): string
//! export function copyTheProgram(versionDir: string, program: string, version: string, source: string, seconds: number): [string, string]
//! export function whatTheBuildSaysAboutItself(runner: Runner, build: string): string | undefined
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
/// Imports the layout check of an executable regular file.
use super::super::layout::is_executable;
/// Imports what this module uses from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
};
/// Imports the atomic write the released record uses.
use super::super::util::write_atomically;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The prefix of the switch record's file name inside the version folder.
const RECORD_FILE_PREFIX: &str = ".chromapm-use-";
/// The suffix of the switch record's file name inside the version folder.
const RECORD_SUFFIX: &str = ".json";
/// The words in a build folder's name between the version and the seconds.
const BUILT_MARKER: &str = "built";
/// The prefix of the install's record of the released program target.
const RELEASED_RECORD_PREFIX: &str = ".chromapm-released-";
/// The format the switch moment writes:
/// the date and time to the second in UTC with `Z`.
const UTC_SECOND_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";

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
/// The install's record of the released program target for `program` in `version_dir`.
/// Why:
/// The install writes the target it placed before any switch can happen,
/// so a link a person placed by hand is never mistaken for the released program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function releasedRecordPath(versionDir: string, program: string): string
/// ```
pub(super) fn released_record_path(
    version_dir: &Path,
    program: &str,
) -> PathBuf {
    return version_dir.join(format!("{RELEASED_RECORD_PREFIX}{program}"));
}

/// What:
/// Writes the relative target `target` that the install placed for `program`.
/// Why:
/// `chromapm use` and `--released` read the released program from this record,
/// not from a link a hand may have moved.
///
pub(super) fn write_released_program_record(
    version_dir: &Path,
    program: &str,
    target: &Path,
) -> Result<(), ToolchainError> {
    let Some(text) = target.to_str() else {
        return Err(ToolchainError::failure(format!(
            "cannot record the released program of {program} in {}: its target is not text",
            shown_in_a_sentence(version_dir)
        )));
    };
    if text.contains('\n') || text.is_empty() {
        return Err(ToolchainError::failure(format!(
            "cannot record the released program of {program} in {}: its target is empty or holds a line end",
            shown_in_a_sentence(version_dir)
        )));
    }
    let path: PathBuf = released_record_path(version_dir, program);
    return write_atomically(&path, format!("{text}\n").as_bytes());
}

/// What:
/// The relative target the install recorded for `program`,
/// when the file it names is still executable.
/// Why:
/// A record without that file cannot name the released program,
/// so `use` refuses with one line instead of pointing a link nowhere.
///
pub(super) fn the_recorded_released_target(
    version_dir: &Path,
    program: &str,
) -> Option<PathBuf> {
    let text: String = fs::read_to_string(released_record_path(version_dir, program)).ok()?;
    let written: &str = text.trim_end_matches(['\r', '\n']);
    if written.is_empty() || written.contains(['\r', '\n']) {
        return None;
    }
    let recorded: PathBuf = PathBuf::from(written);
    let full_path: PathBuf = if recorded.is_absolute() {
        recorded.clone()
    } else {
        version_dir.join(&recorded)
    };
    if !is_executable(&full_path) {
        return None;
    }
    return Some(recorded);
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
    fields.insert("version".to_string(), Value::String(record.version.clone()));
    fields.insert("program".to_string(), Value::String(record.program.clone()));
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
/// formatted by the published `jiff` crate the repository chose for timestamps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function formatUtcTimestamp(seconds: number): string
/// ```
pub(super) fn format_utc_timestamp(seconds: u64) -> String {
    let second: i64 = if seconds > i64::MAX as u64 {
        i64::MAX
    } else {
        seconds as i64
    };
    let stamp: jiff::Timestamp =
        jiff::Timestamp::from_second(second).unwrap_or(jiff::Timestamp::MAX);
    return stamp.strftime(UTC_SECOND_FORMAT).to_string();
}

/// What:
/// The build folder's name inside a version directory:
/// `<program>-<version>-built-<seconds>-<process id>`.
/// Why:
/// The machine's rule for the Git wrapper allows only a folder whose name starts with the program's name
/// inside the tool's own version folder,
/// the seconds are the moment the available clock names,
/// and the process id keeps two switches in one second from writing into one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildFolderName(program: string, version: string, seconds: number): string
/// ```
pub(super) fn build_folder_name(
    program: &str,
    version: &str,
    seconds: u64,
) -> String {
    return format!(
        "{program}-{version}-{BUILT_MARKER}-{seconds}-{}",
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
/// export function copyTheProgram(versionDir: string, program: string, version: string, source: string, seconds: number): [string, string]
/// ```
pub(super) fn copy_the_program(
    version_dir: &Path,
    program: &str,
    version: &str,
    source: &Path,
    seconds: u64,
) -> Result<(String, PathBuf), ToolchainError> {
    let folder_name: String = build_folder_name(program, version, seconds);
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
/// export function whatTheBuildSaysAboutItself(runner: Runner, build: string): string | undefined
/// ```
pub(super) fn what_the_build_says_about_itself(
    runner: &dyn Runner,
    build: &Path,
) -> Result<String, String> {
    let command: String = build.to_string_lossy().to_string();
    let outcome: RunOutcome = runner.run(&RunRequest::new(&command, &["--version"]));
    if outcome.could_not_start() {
        return Err(outcome.failure_text());
    }
    let from_stdout: Option<&str> = first_nonempty_line(&outcome.stdout);
    let from_stderr: Option<&str> = first_nonempty_line(&outcome.stderr);
    return Ok(match (from_stdout, from_stderr) {
        (Some(out), Some(error)) if out != error => format!("{out}; {error}"),
        (Some(out), _) => out.to_string(),
        (None, Some(error)) => error.to_string(),
        (None, None) => String::new(),
    });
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

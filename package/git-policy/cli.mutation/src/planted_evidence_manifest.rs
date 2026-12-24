//! Manifested obligations and evidence of a started run in a campaign directory.
//!
//! What:
//!  Reads the presented manifest state,
//!  checks files,
//!  and classifies start evidence from markers,
//!  outcome lists and per-attempt protocol records.
//! Why:
//!  A missing manifest beside evidence of a run must be invalid,
//!  not absent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-manifest.ts: exists, startEvidenceOf, manifested
//! ```

/// What:
/// `PlantedEvidenceError` is this crate's typed refusal for evidence inspection,
/// filesystem and parse failures;
/// its sibling a plain `String` would lose the error class name.
/// Why:
/// the manifest reader answers its refusals in this error type.
use crate::planted_evidence_error::PlantedEvidenceError;
/// What:
/// `object_of` takes the object out of a parsed JSON value or answers none;
/// its sibling a downstream match would repeat the same arm at every call.
/// Why:
/// the manifest reader needs the object of each parsed record before it reads fields.
use crate::planted_evidence_manifest_obligations::object_of;
/// What:
/// `OBLIGATION_FIELD`,
/// `PlantedObligation`,
/// `obligation_identity`,
/// `obligation_of` and `obligation_of_into`
/// are the manifest field name,
/// the typed obligation record and the readers that build and identify one;
/// their sibling the raw manifest JSON would keep untyped fields.
/// Why:
/// this module re-exports the obligation helpers beside its manifest readers and reads the obligation field through them.
pub use crate::planted_evidence_manifest_obligations::{
    OBLIGATION_FIELD,
    PlantedObligation,
    obligation_identity,
    obligation_of,
    obligation_of_into,
};
/// What:
/// `ATTEMPT_PROTOCOL_FILE_NAME`,
/// `REPORT_DIRECTORY_NAME`,
/// `SCORED_LIST_NAMES` and `STARTED_MARKER_PROTOCOL_VERSION`
/// are the shared record constants naming the attempt protocol file,
/// the report folder,
/// the scored lists and the marker version;
/// their sibling literals here would drift from the record writer.
/// Why:
/// the manifest reader looks up these exact names when it classifies start evidence.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_constants::{
    ATTEMPT_PROTOCOL_FILE_NAME,
    REPORT_DIRECTORY_NAME,
    SCORED_LIST_NAMES,
    STARTED_MARKER_PROTOCOL_VERSION,
};
/// What:
/// `read_text_lossy` reads a file's text and replaces invalid bytes;
/// its sibling `std::fs::read_to_string` would refuse a file with one invalid byte.
/// Why:
/// the manifest reader reads each record with the same lossy decoding the TypeScript reader used.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_files::read_text_lossy;
/// What:
/// `JsObject` and `JsValue` are the shared JSON object and value types the manifest and records are read from;
/// their sibling `serde_json::Value` is not the type the shared record crate exposes.
/// Why:
/// the manifest reader walks the JavaScript-shaped JSON records with these types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
/// `parse_json` parses a record file's text into the shared JSON value type and answers the shared parse error;
/// its sibling `serde_json::from_str` would carry a different error shape.
/// Why:
/// the manifest reader parses each manifest and protocol record through it.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_parse::parse_json;
/// What:
/// `join_path` joins two path parts the way the captured JavaScript code spells them;
/// its sibling `Path::join` would use the platform separator.
/// Why:
/// the manifest reader builds attempt and report paths with the captured separator.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// What:
/// `std::fs` gives plain functions to check a manifest file's metadata and list a directory;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the manifest reader checks whether files exist and lists attempt directories with it.
use std::fs;
/// What:
/// `Write` is the trait that lets a diagnostic writer take rendered refusal lines;
/// its sibling a plain return value would make every caller print itself.
/// Why:
/// the manifest reader writes its refusal detail into the caller's stream.
use std::io::Write;

/// Directory below a campaign's evidence directory that holds pass one.
///
/// What:
///  A static borrowed name shared with the shared campaign pass naming.
/// Why:
///  Validation checks the campaign directory and its pass-one directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passOneDirectoryName = 'pass-1';
/// ```
pub const PASS_ONE_DIRECTORY_NAME: &str = "pass-1";

/// Name of the marker that says a container start was attempted.
///
/// What:
///  A static borrowed file name.
/// Why:
///  Its presence makes a manifest-less directory invalid as started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerStartedFile = 'container-started.json';
/// ```
pub const CONTAINER_STARTED_FILE_NAME: &str = "container-started.json";

/// What a campaign directory shows about whether a run was started in it.
///
/// What:
///  Three explicit states rather than strings,
///  so callers cannot invent a fourth answer.
/// Why:
///  A missing marker proves no start only where every attempt records the protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartEvidence = 'started' | 'not-started' | 'unknown';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartEvidence {
    /// Any marker,
    /// outcome list or single-pass exit record shows a run.
    Started,
    /// Its absence proves no run started.
    NotStarted,
    /// An attempt does not record the marker protocol,
    /// so absence proves nothing.
    Unknown,
}

/// What a directory's manifest says about its obligation.
///
/// What:
///  Absent,
///  an obligation list of zero or one,
///  or invalid with one reason sentence.
/// Why:
///  A malformed obligation never becomes an empty list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Manifested =
///   | { kind: 'absent' }
///   | { kind: 'obligations'; list: readonly PlantedObligation[] }
///   | { kind: 'invalid'; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Manifested {
    /// The directory has no manifest.
    Absent,
    /// The manifest is readable and holds zero or one obligation.
    Obligations {
        /// The parsed obligations.
        list: Vec<PlantedObligation>,
    },
    /// The manifest or its obligation field is unusable.
    Invalid {
        /// The sentence naming the file and refusal.
        reason: String,
    },
}

/// Read one text file and return nothing only when it does not exist.
///
/// What:
///  Uses the shared lossy UTF-8 reader and maps every other failure.
/// Why:
///  Unreadable evidence is never taken for absent evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return [await readFile(file, 'utf8')] } catch (e) { if (isMissing(e)) return []; throw e; }
/// ```
fn read_text(file: &str) -> Result<Option<String>, PlantedEvidenceError> {
    match read_text_lossy(file) {
        Ok(text) => return Ok(Some(text)),
        Err(error) => {
            if error.is_missing() {
                return Ok(None);
            }
            return Err(PlantedEvidenceError::from_campaign_record(&error));
        }
    }
}

/// Tell whether a path exists and raise any failure other than absence.
///
/// What:
///  Uses metadata so a directory counts as existing and only `ENOENT` answers false.
/// Why:
///  A file where a directory is expected must not hide behind absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await stat(file); return true } catch (e) { if (isMissing(e)) return false; throw e; }
/// ```
pub fn exists(file: &str) -> Result<bool, PlantedEvidenceError> {
    match fs::metadata(file) {
        Ok(_metadata) => return Ok(true),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(false);
            }
            return Err(PlantedEvidenceError::from_io(&error));
        }
    }
}

/// List one directory's entry names and return none when it does not exist.
///
/// What:
///  Reads every entry name and propagates any failure other than absence.
/// Why:
///  Attempt directories are found by name prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await readdir(directory) } catch (e) { if (isMissing(e)) return []; throw e; }
/// ```
fn list_names(directory: &str) -> Result<Vec<String>, PlantedEvidenceError> {
    let entries = match fs::read_dir(directory) {
        Ok(read) => read,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            return Err(PlantedEvidenceError::from_io(&error));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    return Ok(names);
}

/// Tell whether one attempt records the started-marker protocol.
///
/// What:
///  Reads `attempt-protocol.json` and requires a JSON object whose version equals the protocol version.
/// Why:
///  A missing,
///  torn or foreign record vouches for no start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordsStartedMarkerProtocol(attemptDirectory): Promise<boolean>
/// ```
fn records_started_marker_protocol(attempt_directory: &str) -> Result<bool, PlantedEvidenceError> {
    let file: String = join_path(attempt_directory, ATTEMPT_PROTOCOL_FILE_NAME);
    let text: String = match read_text(file.as_str())? {
        Some(found) => found,
        None => return Ok(false),
    };
    let value: JsValue = match parse_json(text.as_str()) {
        Ok(parsed) => parsed,
        Err(_error) => return Ok(false),
    };
    let object: &JsObject = match object_of(&value) {
        Some(found) => found,
        None => return Ok(false),
    };
    let version_value: &JsValue = match object.get("version") {
        Some(found) => found,
        None => return Ok(false),
    };
    match version_value {
        JsValue::Number(number) => {
            return Ok(number.equals_number(f64::from(STARTED_MARKER_PROTOCOL_VERSION)));
        }
        _other => return Ok(false),
    }
}

/// Tell what a campaign directory shows about whether a run started in it.
///
/// What:
///  Checks started markers,
///  single-pass exit records,
///  outcome lists and per-attempt protocol records in that order.
/// Why:
///  A manifest that is gone can be told from one that was never written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startEvidenceOf(directory): Promise<StartEvidence>
/// ```
pub fn start_evidence_of(directory: &str) -> Result<StartEvidence, PlantedEvidenceError> {
    let started_marker: String = join_path(directory, CONTAINER_STARTED_FILE_NAME);
    if exists(started_marker.as_str())? {
        return Ok(StartEvidence::Started);
    }
    let exit_file: String = join_path(directory, "exit.json");
    let pass_one: String = join_path(directory, PASS_ONE_DIRECTORY_NAME);
    if exists(exit_file.as_str())? && !exists(pass_one.as_str())? {
        return Ok(StartEvidence::Started);
    }
    let names: Vec<String> = list_names(directory)?;
    let mut attempts: Vec<String> = Vec::new();
    for name in names.iter() {
        if name.starts_with("attempt-") {
            attempts.push(name.clone());
        }
    }
    let mut scored: bool = false;
    for attempt in attempts.iter() {
        let attempt_directory: String = join_path(directory, attempt.as_str());
        let report_directory: String = join_path(attempt_directory.as_str(), REPORT_DIRECTORY_NAME);
        for list_name in SCORED_LIST_NAMES.iter() {
            let list_path: String = join_path(report_directory.as_str(), list_name);
            if exists(list_path.as_str())? {
                scored = true;
            }
        }
    }
    if scored {
        return Ok(StartEvidence::Started);
    }
    if attempts.is_empty() {
        return Ok(StartEvidence::NotStarted);
    }
    for attempt in attempts.iter() {
        let attempt_directory: String = join_path(directory, attempt.as_str());
        if !records_started_marker_protocol(attempt_directory.as_str())? {
            return Ok(StartEvidence::Unknown);
        }
    }
    return Ok(StartEvidence::NotStarted);
}

/// Read the obligation a directory's manifest holds and write diagnostics to a sink.
///
/// What:
///  Returns absent,
///  a list of zero or one obligation,
///  or invalid with the reference reason sentence.
/// Why:
///  The validation layer needs a sink for fixtures while production writes standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// manifested(directory): Promise<Manifested>
/// ```
pub fn manifested_into(
    directory: &str,
    stderr: &mut dyn Write,
) -> Result<Manifested, PlantedEvidenceError> {
    let file: String = join_path(directory, "manifest.json");
    let text: String = match read_text(file.as_str())? {
        Some(found) => found,
        None => return Ok(Manifested::Absent),
    };
    let value: JsValue = match parse_json(text.as_str()) {
        Ok(parsed) => parsed,
        Err(error) => {
            let mapped: PlantedEvidenceError = PlantedEvidenceError::from_campaign_record(&error);
            return Ok(Manifested::Invalid {
                reason: format!(
                    "{file} cannot be read as a JSON object ({})",
                    mapped.js_string()
                ),
            });
        }
    };
    let object: &JsObject = match object_of(&value) {
        Some(found) => found,
        None => {
            return Ok(Manifested::Invalid {
                reason: format!("{file} cannot be read as a JSON object ()"),
            });
        }
    };
    let field: &JsValue = match object.get(OBLIGATION_FIELD) {
        Some(found) => found,
        None => {
            return Ok(Manifested::Obligations {
                list: Vec::new(),
            });
        }
    };
    match obligation_of_into(field, stderr) {
        Some(obligation) => {
            return Ok(Manifested::Obligations {
                list: vec![obligation],
            });
        }
        None => {
            return Ok(Manifested::Invalid {
                reason: format!(
                    "{file} holds a {OBLIGATION_FIELD} that is not a complete obligation (image, unit, log, invocation, limits, controls, harness)"
                ),
            });
        }
    }
}

/// Read the obligation a directory's manifest holds and write diagnostics to standard error.
///
/// What:
///  Calls `manifested_into` with the process standard error sink.
/// Why:
///  Production callers see the manifest reader's diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// manifested(directory): Promise<Manifested>
/// ```
pub fn manifested(directory: &str) -> Result<Manifested, PlantedEvidenceError> {
    let stderr_handle: std::io::Stderr = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    return manifested_into(directory, &mut stderr);
}

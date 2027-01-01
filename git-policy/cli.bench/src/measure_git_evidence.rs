//! What:
//!  The evidence a latency run keeps beyond timings:
//!  per-scenario commit timing records and the commit service's landing lines.
//! Why:
//!  a paired delta names a slow commit,
//!  and these records split its time before the scratch tree is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { collectEvidence, parseRecords, SERVICE_LOG_NAME } from './native-perf-evidence.ts';
//! ```

/// What:
///  `MeasureGitError` is the shared failure returned when evidence files cannot be read.
/// Why:
///  callers propagate file and JSON failures through one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `JsonValue` is one parsed JSON value from a timing line with member order kept.
/// Why:
///  the output document keeps timing records in their original JSON shape and key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(line)
/// ```
use crate::measure_git_json::JsonValue;
/// What:
///  `Serialize` is serde's trait:
///  a type that implements it describes itself as JSON.
///  Its sibling `Deserialize` rebuilds a value from JSON text.
/// Why:
///  the evidence document writes itself through `Serialize`,
///  because its keys are inserted in a computed order the derive macro would not keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Serialize { serialize(serializer: Serializer): void }
/// ```
use serde::Serialize;
/// What:
///  `Serialize`,
///  `SerializeMap` and `Serializer` write the ordered evidence map.
///  Their sibling `Deserialize` is not needed because evidence is only produced here.
/// Why:
///  the document's `commitTiming` keys preserve scenario insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize } from 'serde';
/// ```
use serde::ser::{
    SerializeMap,
    Serializer,
};
/// What:
///  `Path` and `PathBuf` name the scratch root and each wrapped repository.
/// Why:
///  evidence reads files under directories passed by the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `SERVICE_LOG_NAME` is the file in the scratch root that receives every service's standard error.
/// Why:
///  the service is not under a service manager and writes its landing lines there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SERVICE_LOG_NAME = 'service.log';
/// ```
pub const SERVICE_LOG_NAME: &str = "service.log";

/// What:
///  `TIMING_FILE` is the commit timing file inside a wrapped repository's Git directory.
/// Why:
///  each wrapped commit appends one timing record there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIMING_FILE = 'monochromatic-git-policy-cli-commit-timing.jsonl';
/// ```
const TIMING_FILE: &str = "monochromatic-git-policy-cli-commit-timing.jsonl";

/// What:
///  `Evidence` holds each scenario's parsed timing records and the service landing lines.
///       Both lists own their records (siblings borrowed slices) because the evidence outlives the read.
/// Why:
///  the output document stores both fields under their recorded names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Evidence = { commitTiming: Readonly<Record<string, readonly unknown[]>>; serviceLandings: readonly string[] };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Evidence {
    /// Timing records of each commit scenario in the repository map's order.
    pub commit_timing: Vec<(String, Vec<JsonValue>)>,
    /// Service log lines containing `answered request=`,
    /// in file order.
    pub service_landings: Vec<String>,
}

/// What:
///  `CommitTimingMap` borrows the scenario-name and record pairs for JSON serialization.
/// Why:
///  serializing a map from the ordered list keeps insertion order in the document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries)
/// ```
struct CommitTimingMap<'a>(
    /// The scenario name and its timing records,
    /// in the order the scenarios ran,
    /// which becomes the member order of `commitTiming`.
    &'a [(String, Vec<JsonValue>)],
);

/// What:
///  `impl Serialize for CommitTimingMap` writes a JSON object with the entries' order.
/// Why:
///  `commitTiming` appears as an object keyed by scenario name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(Object.fromEntries(entries))
/// ```
impl Serialize for CommitTimingMap<'_> {
    /// What:
    ///  Serialize each scenario name and its record list into the map.
    /// Why:
    ///  `serializer` writes one JSON object in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(Object.fromEntries(entries));
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `map` is the JSON object serializer.
        // Why:  every scenario becomes one key of `commitTiming`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object: Record<string, unknown[]> = {};
        // ```
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (scenario, records) in self.0 {
            // What: Write one scenario key with its parsed records.
            // Why:  the output document keeps each scenario's record array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // object[scenario] = records;
            // ```
            map.serialize_entry(scenario, records)?;
        }
        // What: Close the map after all entries.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return object;
        // ```
        return map.end();
    }
}

/// What:
///  `impl Serialize for Evidence` writes `commitTiming` then `serviceLandings`.
/// Why:
///  the output document's field order matches the reference JSON byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ commitTiming, serviceLandings })
/// ```
impl Serialize for Evidence {
    /// What:
    ///  Serialize the evidence object with its two fields in order.
    /// Why:
    ///  the report document embeds the same shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(evidence);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `map` writes the two-field evidence object.
        // Why:  the object shape is part of the captured report contract.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const evidence = { commitTiming: {}, serviceLandings: [] };
        // ```
        let mut map = serializer.serialize_map(Some(2))?;
        // What: Write the ordered scenario records under `commitTiming`.
        // Why:  the field name and map order match the reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // map.set('commitTiming', commitTiming);
        // ```
        map.serialize_entry(
            "commitTiming",
            &CommitTimingMap(self.commit_timing.as_slice()),
        )?;
        // What: Write the landing lines under `serviceLandings`.
        // Why:  readers see the service's own account of each landing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // map.set('serviceLandings', serviceLandings);
        // ```
        map.serialize_entry("serviceLandings", &self.service_landings)?;
        // What: Close the evidence object.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return evidence;
        // ```
        return map.end();
    }
}

/// What:
///  Parse the nonempty lines of a JSON-lines file,
///  skipping lines that are not JSON records.
/// Why:
///  a torn or foreign line is not evidence while the other lines remain readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseRecords(text: string): readonly unknown[]
/// ```
pub fn parse_records(text: &str) -> Vec<JsonValue> {
    // What: `records` collects each parsed line in file order.
    // Why:  the evidence keeps the order the commits wrote their timing lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records: unknown[] = [];
    // ```
    let mut records: Vec<JsonValue> = Vec::new();
    for line in text.split('\n') {
        if line.trim().is_empty() {
            continue;
        }
        // What: Parse one nonempty line as JSON.
        // Why:  a torn line is skipped with the reference diagnostic while others stay evidence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { records.push(JSON.parse(line)); } catch (error) { console.error(`Skipping a line that is not a record: ${String(error)}`); }
        // ```
        match serde_json::from_str::<JsonValue>(line) {
            Ok(record) => records.push(record),
            Err(error) => {
                // What: Print the parse diagnostic to standard error.
                // Why:  a malformed line is visible without failing the run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(`Skipping a line that is not a record: ${String(error)}`);
                // ```
                eprintln!("Skipping a line that is not a record: SyntaxError: {error}");
            }
        }
    }
    return records;
}

/// What:
///  Read a file's text,
///  returning an empty string when the file does not exist.
/// Why:
///  a scenario that never ran leaves no file while other read failures are reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readOrEmpty(path: string): Promise<string>
/// ```
async fn read_or_empty(path: &Path) -> String {
    // What: Read the file asynchronously as bytes.
    // Why:  evidence files may be absent or partially written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readFile(path, 'utf8');
    // ```
    return match std::fs::read(path) {
        Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                // What: Report an unexpected read failure on standard error.
                // Why:  only a missing file is the ordinary absent-scenario case.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(`Reading ${path} failed: ${String(error)}`);
                // ```
                eprintln!("Reading {} failed: {error}", path.to_string_lossy());
            }
            String::new()
        }
    };
}

/// What:
///  Collect each commit scenario's timing records and the service's landing lines.
/// Why:
///  the program stores them beside the report before removing the scratch tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function collectEvidence({ root, repositories }): Promise<Evidence>
/// ```
pub async fn collect_evidence(
    root: &Path,
    repositories: &[(String, PathBuf)],
) -> Result<Evidence, MeasureGitError> {
    // What: `entries` collects one scenario's timing records in repository order.
    // Why:  the output document keeps the map insertion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: [string, unknown[]][] = [];
    // ```
    let mut entries: Vec<(String, Vec<JsonValue>)> = Vec::new();
    for (scenario, directory) in repositories {
        // What: Build the timing file path inside this repository's Git directory.
        // Why:  each wrapped commit writes its phase record there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(directory, '.git', TIMING_FILE);
        // ```
        let timing_path: PathBuf = directory.join(".git").join(TIMING_FILE);
        // What: Read the timing file text.
        // Why:  a missing file becomes an empty record list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parseRecords(await readOrEmpty(path));
        // ```
        let timing_text: String = read_or_empty(timing_path.as_path()).await;
        entries.push((scenario.clone(), parse_records(timing_text.as_str())));
    }
    // What: Read the service log from the scratch root.
    // Why:  the service's landing lines explain where a slow commit spent time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = await readOrEmpty(join(root, SERVICE_LOG_NAME));
    // ```
    let log_path: PathBuf = root.join(SERVICE_LOG_NAME);
    let log_text: String = read_or_empty(log_path.as_path()).await;
    // What: Collect lines that contain the service's landing marker.
    // Why:  the reference evidence keeps those lines unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const serviceLandings = log.split('\n').filter((line) => line.includes('answered request='));
    // ```
    let service_landings: Vec<String> = log_text
        .split('\n')
        .filter(|line| {
            return line.contains("answered request=");
        })
        .map(String::from)
        .collect::<Vec<String>>();
    // What: Assemble the evidence record.
    // Why:  the program serializes it into the report document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { commitTiming: Object.fromEntries(entries), serviceLandings };
    // ```
    return Ok(Evidence {
        commit_timing: entries,
        service_landings,
    });
}

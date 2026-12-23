//! Reading gate evidence JSON records and building the passed record shape.
//!
//! What:
//!  Reads one JSON object evidence file and treats absent,
//!  torn and non-object files as no record;
//!  writes the passed record the gate leaves beside its manifest.
//! Why:
//!  The gate writes `manifest.json` before its run and `passed.json` only after tests and Clippy succeed;
//!  a killed or malformed write is never proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-proof.ts: gatePassedRecord, readGateRecord
//! ```

/// What:
///  `use std::fs` imports the file-system calls that read an evidence file.
/// Why:
///  The record reader reads the exact bytes a gate wrote on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `use std::io::Write` imports the trait used to write the reader's diagnostic line.
/// Why:
///  A torn or unreadable record reports one line on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(message);
/// ```
use std::io::Write;

/// What:
///  `use std::path::Path` imports the borrowed file-system path type.
/// Why:
///  The reader takes a record path without taking ownership of its spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // file: string
/// ```
use std::path::Path;

/// What:
///  `use serde::Serialize` imports the derive macro that writes a struct as a JSON object.
/// Why:
///  The passed record keeps the reference's field order when a writer serializes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify({ tests: true, clippy: true, image })
/// ```
use serde::Serialize;

/// What:
///  `use serde_json::{Map, Value}` imports the parsed object map and JSON value types.
/// Why:
///  Evidence records are objects whose fields are validated one by one at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Record<string, unknown>
/// ```
use serde_json::{
    Map,
    Value,
};

/// What:
///  `type GateRecord` is one parsed JSON object with string keys.
/// Why:
///  It mirrors the reference's `Readonly<Record<string, unknown>>` record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRecord = Readonly<Record<string, unknown>>;
/// ```
pub type GateRecord = Map<String, Value>;

/// What:
///  `struct GatePassedRecord` is the record a passing gate writes as `passed.json`.
/// Why:
///  It names the image so the file proves the pass even without the manifest beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GatePassedRecord = { tests: true; clippy: true; image: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GatePassedRecord {
    /// What:
    ///  `tests: bool` says the gate's whole test suite exited zero.
    /// Why:
    ///  Passing tests is the first requirement of the proof.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tests: true;
    /// ```
    pub tests: bool,
    /// What:
    ///  `clippy: bool` says the gate's Clippy check exited zero.
    /// Why:
    ///  A passing test run alone is not the gate's passing state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clippy: true;
    /// ```
    pub clippy: bool,
    /// What:
    ///  `image: String` is the full content-addressed ID of the tested image;
    ///  its sibling `&str` cannot be stored in the owned record.
    /// Why:
    ///  A rebuilt snapshot has another ID and this record must not prove it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// image: string;
    /// ```
    pub image: String,
}

/// What:
///  `gate_passed_record(image)` builds the passed record shape for one image ID.
/// Why:
///  The gate writer and the fixture oracle both build the record without a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gatePassedRecord(image) => ({ tests: true, clippy: true, image });
/// ```
pub fn gate_passed_record(image: &str) -> GatePassedRecord {
    return GatePassedRecord {
        tests: true,
        clippy: true,
        image: image.to_string(),
    };
}

/// What:
///  `read_gate_record(file)` reads one evidence record and writes diagnostics to standard error.
/// Why:
///  Gate evidence and planted controls both call this record reader directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readGateRecord(file);
/// ```
pub fn read_gate_record(file: &Path) -> Option<GateRecord> {
    let stderr_handle = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    return read_gate_record_into(file, &mut stderr);
}

/// What:
///  `read_gate_record_into(file, stderr)` is the record reader with a chosen diagnostic sink.
/// Why:
///  Tests capture the exact lines while production writes them to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readGateRecord(file: string): Promise<readonly Readonly<Record<string, unknown>>[]>
/// ```
pub(crate) fn read_gate_record_into(
    file: &Path,
    stderr: &mut dyn Write,
) -> Option<GateRecord> {
    let bytes: Vec<u8> = match fs::read(file) {
        Ok(read) => read,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return None;
            }
            let _written: std::io::Result<()> = writeln!(
                stderr,
                "Evidence record {} is not usable as proof: {}",
                file.display(),
                error
            );
            return None;
        }
    };
    match parse_gate_record(&bytes) {
        Ok(record) => return record,
        Err(error) => {
            let _written: std::io::Result<()> = writeln!(
                stderr,
                "Evidence record {} is not usable as proof: {}",
                file.display(),
                error
            );
            // What: `None` is the absent variant, meaning no usable record.
            // Why:  A torn file parses to nothing and must not count as proof.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return None;
        }
    }
}

/// Read the same bytes as the gate runner without accessing a file.
/// A JSON object can carry evidence.
/// Other values cannot.
/// Keep invalid JSON separate so the file reader can identify an unreadable record.
pub fn parse_gate_record(bytes: &[u8]) -> Result<Option<GateRecord>, serde_json::Error> {
    let text = String::from_utf8_lossy(bytes);
    return match serde_json::from_str::<Value>(text.as_ref())? {
        Value::Object(record) => Ok(Some(record)),
        _ => Ok(None),
    };
}

//! What:
//!     Reads and removes the provider record today's wrapper removes after a confirmed destroy.
//! Why:
//!     Only a valid record whose provider is the destroyed backend's is removed,
//!     and its temporary files go after it in today's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/provider-records.ts: read and remove
//! ```

/// Import the JSON value type read from a provider record.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses every unknown shape.
/// Why:
///     Today's record check reads each field by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the provider-record reader shared with the listing command.
/// What:
///     `record_of_value` validates one parsed record and reads the fields destroy needs,
///     and `RecordReading` says whether the value is a record,
/// no record,
/// or a record this reader will not judge.
///     Their sibling is the record writer that stays in TypeScript.
/// Why:
///     Only a record today's `isProviderRecord` accepts can be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isProviderRecord } from './backend/provider-record-types.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::{
    RecordReading,
    record_of_value,
};

/// Import the filesystem calls that read and remove the record and its temporary files.
/// What:
///     `std::fs` reads one file and removes entries from a folder.
///     Its sibling `std::path` joins and names paths.
/// Why:
///     The record file and its temporary files are read and removed from disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readdir, unlink } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the error kind that reports an absent path.
/// What:
///     `ErrorKind::NotFound` names a missing path.
///     Its sibling `ErrorKind::PermissionDenied` is a path the process may not touch.
/// Why:
///     An absent record or temporary file is ignored as today's `remove` ignores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAbsent = (error) => error.code === 'ENOENT';
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The record path is joined from the record folder and the machine's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Whether the provider record standing under one machine name is one today's wrapper removes for a backend.
/// What:
///     `pub(crate) fn record_wants_removal(records_dir: &Path, name: &str, provider: &str) -> bool` reads `<records_dir>/<name>.json`,
///     parses it and answers whether today's `isProviderRecord` accepts it and its provider is `provider`.
///     Its sibling is `records.read` and the provider check in `end-with-process.ts:302-304`.
/// Why:
///     The wrapper removes a valid record of the destroyed backend after a confirmed destroy and leaves every other file alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordWantsRemoval(recordsDir: string, name: string, provider: string): boolean { try { const value = JSON.parse(readFileSync(join(recordsDir, `${name}.json`), 'utf8')); return isProviderRecord(value) && value.provider === provider; } catch { return false; } }
/// ```
pub(crate) fn record_wants_removal(
    records_dir: &Path,
    name: &str,
    provider: &str,
) -> bool {
    // What: the record file's path.
    // Why:  the record's name is the machine's name with `.json`.
    let path: PathBuf = records_dir.join(format!("{name}.json"));
    // What: the file's bytes, or no record when it cannot be read.
    // Why:  today's read turns every read failure into "no record".
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(found) => found,
        Err(_) => return false,
    };
    // What: the file's text, decoded as Node decodes it with replacement.
    // Why:  JSON.parse sees the same text today's program parses.
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: the parsed JSON value, or no record when it is not JSON.
    // Why:  today's read catches a parse failure as no record.
    let value: Value = match serde_json::from_str(text.as_str()) {
        Ok(parsed) => parsed,
        Err(_) => return false,
    };
    return match record_of_value(&value) {
        // A plain valid record: only the destroyed backend's record is removed.
        RecordReading::Plain {
            record,
        } => record.provider == provider,
        // A value today's `isProviderRecord` refuses is no record.
        RecordReading::NotARecord => false,
        // A valid record in a shape the listing reader will not judge keeps its provider word for this check.
        RecordReading::Uncertain => value.get("provider").and_then(Value::as_str) == Some(provider),
    };
}

/// Remove one machine's provider record and its temporary files as today's store does.
/// What:
///     `pub(crate) fn remove_record(records_dir: &Path, name: &str) -> Result<(), std::io::Error>`
///     unlinks `<name>.json`,
/// ignoring an absent file,
///     then unlinks every `.name.*.tmp` file in the folder and ignores an absent folder or file.
///     Its sibling is `records.remove` in `provider-records.ts:312-330` and `removeTemps` at `:93-109`.
/// Why:
///     The wrapper leaves no record of the machine it just destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeRecord(recordsDir: string, name: string): Promise<void> { try { await unlink(join(recordsDir, `${name}.json`)); } catch (error) { if (error.code === 'ENOENT') return; throw error; } ... removeTemps(name); }
/// ```
pub(crate) fn remove_record(
    records_dir: &Path,
    name: &str,
) -> Result<(), std::io::Error> {
    // What: the record file's path.
    // Why:  this is the file today's remove unlinks first.
    let path: PathBuf = records_dir.join(format!("{name}.json"));
    match fs::remove_file(path.as_path()) {
        Ok(()) => {}
        // An already absent record ends today's remove before its temporary files are looked for.
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    return remove_temporary_files(records_dir, name);
}

/// Remove dot temporary files one machine name may have left.
/// What:
///     `pub(crate) fn remove_temporary_files(records_dir: &Path, name: &str) -> Result<(), std::io::Error>`
///     unlinks every `.name.*.tmp` entry of the folder and ignores an absent folder or file.
///     Its sibling `remove_record` unlinks the record first and then calls this.
/// Why:
///     A crash between a temporary write and its rename leaves one,
///     and the next write or removal clears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeTemps(name: string): Promise<void> { try { for (const entry of await io.readdir(dir)) if (entry.startsWith(`.${name}.`) && entry.endsWith('.tmp')) await io.unlink(join(dir, entry)); } catch (error) { if (error.code !== 'ENOENT') throw error; } }
/// ```
pub(crate) fn remove_temporary_files(
    records_dir: &Path,
    name: &str,
) -> Result<(), std::io::Error> {
    // What: the record folder's entries.
    // Why:  a crash before a rename may have left temporary files to remove.
    let entries = match fs::read_dir(records_dir) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    // What: the beginning of a temporary file for this machine.
    // Why:  only this machine's temporary files are removed.
    let prefix: String = format!(".{name}.");
    for entry in entries {
        // What: one folder entry, or its read failure.
        // Why:  a folder read failure is reported as today's loop reports it.
        let item = entry?;
        // What: the entry's file name as text.
        // Why:  the prefix and suffix patterns are text.
        let file_name = item.file_name();
        let text = file_name.to_string_lossy();
        if text.starts_with(prefix.as_str()) && text.ends_with(".tmp") {
            match fs::remove_file(item.path()) {
                Ok(()) => {}
                // An already absent temporary file is swallowed and ends today's loop.
                Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                Err(error) => return Err(error),
            }
        }
    }
    return Ok(());
}

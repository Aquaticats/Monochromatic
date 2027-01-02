//! What:
//!     Reads this computer's local AWS machine records,
//!     checking every plain record before Amazon is asked.
//! Why:
//!     A row prints the memory of the record that names its very machine,
//!     and a malformed record hands the call over before any request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/kept-on-this-computer.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     The AWS data folder comes from who asked's override and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the filesystem calls that read machine records.
/// What:
///     `std::fs::read` reads a file's whole bytes and `read_dir` lists a folder.
///     Their sibling `read_to_string` refuses bytes outside UTF-8.
/// Why:
///     Local machine records are JSON files under the AWS data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the owned path type.
/// What:
///     `PathBuf` owns a filesystem path.
///     Its sibling `Path` borrows one.
/// Why:
///     The record folder sits under the AWS data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the map that holds records by machine name.
/// What:
///     `HashMap` looks up a record by the name Amazon listed.
///     Its sibling `BTreeMap` keeps keys sorted instead of hashed.
/// Why:
///     Each row reads its machine's local record once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = new Map<string, LocalRecord>();
/// ```
use std::collections::HashMap;

/// Import the JSON value type local records parse into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling a struct deriving `Deserialize` refuses an unknown shape with its own error.
/// Why:
///     Each record's fields are checked before its memory is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Environment variable moving the AWS backend's data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_DATA_DIR_ENV = 'MVM_AWS_DATA_DIR';
/// ```
const AWS_DATA_DIR_ENV: &str = "MVM_AWS_DATA_DIR";

/// What this computer keeps of one machine's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LocalRecord = { instanceId?: unknown; memoryGiB?: number };
/// ```
pub(crate) struct LocalRecord {
    /// Amazon's id the record names,
    /// when it is text.
    pub(crate) instance_id: Option<String>,
    /// Memory in GiB,
    /// when the record carries a number.
    pub(crate) memory_gib: Option<f64>,
}

/// Find the AWS backend's data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsDataDir(): string { const override = process.env.MVM_AWS_DATA_DIR ?? ''; return override === '' ? join(DATA_DIR, 'aws') : override; }
/// ```
pub(crate) fn aws_data_dir(who: &WhoAsked) -> Option<PathBuf> {
    let override_text: &str = who.environment_text(AWS_DATA_DIR_ENV).unwrap_or_default();
    if !override_text.is_empty() {
        return Some(PathBuf::from(override_text));
    }
    let home_path: &Path = who.home()?;
    let home: &str = home_path.to_str()?;
    if home.is_empty() {
        return None;
    }
    return Some(
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("mvm")
            .join("aws"),
    );
}

/// Read every plain machine record under the AWS data folder,
/// or nothing when a record cannot be read plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function machineRecords(): Promise<Map<string, LocalRecord> | undefined> { ... }
/// ```
pub(crate) fn read_machine_records(who: &WhoAsked) -> Option<HashMap<String, LocalRecord>> {
    let folder: PathBuf = aws_data_dir(who)?.join("machines");
    let entries = match fs::read_dir(folder.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Some(HashMap::new());
        }
        Err(_) => return None,
    };
    let mut records: HashMap<String, LocalRecord> = HashMap::new();
    for entry in entries {
        let Ok(item) = entry else {
            return None;
        };
        let file_name = item.file_name();
        let text = file_name.to_str()?;
        let Some(stem) = text.strip_suffix(".json") else {
            continue;
        };
        let bytes: Vec<u8> = match fs::read(item.path()) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        let Ok(value) = serde_json::from_slice::<Value>(bytes.as_slice()) else {
            return None;
        };
        let object = value.as_object()?;
        let plain_record: bool = object.get("name").map(Value::is_string).unwrap_or(false)
            && object.get("region").map(Value::is_string).unwrap_or(false)
            && object.get("endsAt").map(Value::is_string).unwrap_or(false);
        if !plain_record {
            return None;
        }
        let instance_id: Option<String> = object
            .get("instanceId")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let memory_gib: Option<f64> = match object.get("memoryGiB") {
            Some(found) => match found.as_f64() {
                Some(number) if number.is_finite() => Some(number),
                _ => return None,
            },
            None => None,
        };
        records.insert(
            stem.to_owned(),
            LocalRecord {
                instance_id,
                memory_gib,
            },
        );
    }
    return Some(records);
}

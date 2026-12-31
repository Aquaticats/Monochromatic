//! What:
//!  The small steps every stand-in program takes:
//!  reading a value of the case config,
//!  sleeping for a scripted delay,
//!  writing a file and taking the base name of a path.
//! Why:
//!  Each stand-in answer is made of these,
//!  so the file of the answers reads as the programs it acts as.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { configValue, stringField, integerField, statusOf, sleepMilliseconds, writeFile, basenameOf };
//! ```

/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  The stand-in keys files and its own role by the path's last component as Node spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path'; posix.basename(value);
/// ```
use monochromatic_fs_path::basename;
/// Import the parsed JSON value the case config is.
///
/// What:
///     `Value` is a parsed JSON value of any shape;
///     its sibling a typed struct would refuse the keys other cases add.
/// Why:
///     each reader takes one field out of the case config.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const config: unknown = JSON.parse(text);
/// ```
use serde_json::Value;
/// Import the filesystem module a scripted file is written with.
///
/// What:
///     `std::fs` is Rust's filesystem module;
///     its sibling `std::io` holds streams rather than files.
/// Why:
///     a stand-in leaves the files its case names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling.
/// Why:
///     the parent folder of a written file is made first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// ```
use std::path::Path;
/// Import the span of time a scripted delay sleeps.
///
/// What:
///     `Duration` is a span of time;
///     its sibling `Instant` is a point on the monotonic clock.
/// Why:
///     a case may make a stand-in wait before it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
use std::time::Duration;

/// Read one optional object from the case config.
pub(super) fn config_value<'value>(
    config: &'value Value,
    key: &str,
) -> Option<&'value Value> {
    return config.get(key);
}

/// Read one optional string field from a config object.
pub(super) fn string_field<'value>(
    value: Option<&'value Value>,
    key: &str,
) -> Option<&'value str> {
    return value
        .and_then(|object| return object.get(key))
        .and_then(Value::as_str);
}

/// Read one optional integer field from a config object.
pub(super) fn integer_field(
    value: Option<&Value>,
    key: &str,
) -> Option<i64> {
    return value
        .and_then(|object| return object.get(key))
        .and_then(Value::as_i64);
}

/// Read one status value with a default.
pub(super) fn status_of(
    value: Option<&Value>,
    key: &str,
    fallback: i32,
) -> i32 {
    return match integer_field(value, key) {
        Some(found) => found as i32,
        None => fallback,
    };
}

/// Sleep for a configured duration when positive.
pub(super) fn sleep_milliseconds(milliseconds: i64) {
    if milliseconds > 0 {
        std::thread::sleep(Duration::from_millis(milliseconds as u64));
    }
}

/// Write one text to a file after making its parent folder.
pub(super) fn write_file(
    path: &str,
    text: &str,
) -> Result<(), String> {
    let target: &Path = Path::new(path);
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| return error.to_string())?;
    }
    fs::write(target, text.as_bytes()).map_err(|error| return error.to_string())?;
    return Ok(());
}

/// The base name of one path.
pub(super) fn basename_of(value: &str) -> String {
    return basename(value).to_owned();
}

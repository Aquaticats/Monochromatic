//! What:
//!  The native Cargo stand-in fixture writer and invocation reader.
//! Why:
//!  Snapshot cases replay fixed Cargo outcomes through the existing Rust probe binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { symlink, writeFile } from 'node:fs/promises';
//! ```

/// What:
///  `Value` builds the outcome document and reads the invocation record.
/// Why:
///  The shared probe binary reads JSON and writes JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(outcome)
/// ```
use serde_json::Value;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  The program directory and symlink path are joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

use super::source_snapshot_fixture_json::{
    normalize_value,
    object,
};
use super::source_snapshot_fixture_tree::mkdir_mode;

/// Write an outcome file and a Cargo stand-in symlink in one folder.
pub fn write_fake_cargo(
    program_dir: &Path,
    stdout: &str,
    stderr: &str,
    status: u8,
) -> PathBuf {
    // Build the outcome record the shared probe binary reads.
    mkdir_mode(program_dir, 0o755);
    let outcome: Value = object(vec![
        ("stdout", Value::String(String::from(stdout))),
        ("stderr", Value::String(String::from(stderr))),
        ("status", Value::from(status)),
    ]);
    std::fs::write(
        program_dir.join("outcome.json"),
        serde_json::to_string(&outcome).expect("outcome serializes"),
    )
    .expect("outcome file is written");
    let program: PathBuf = program_dir.join("cargo");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_respond_to_cargo_probe"), &program)
        .expect("Cargo stand-in link is made");
    return program;
}

/// Read and normalize the invocation record a Cargo stand-in wrote.
pub fn invocation_of(
    program_dir: &Path,
    root: &Path,
) -> Value {
    // An absent invocation record is recorded as null.
    let path: PathBuf = program_dir.join("invocation.json");
    let text: String = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Value::Null,
        Err(error) => panic!("invocation record is readable: {error}"),
    };
    let value: Value = serde_json::from_str(text.as_str()).expect("invocation record is JSON");
    return normalize_value(&value, root);
}

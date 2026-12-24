//! Native stand-in links,
//! recording sinks and scenario helpers for the remote verification program tests.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verification_program_command::ProgramCommandOutput;
use serde_json::Value;

use crate::fixture_support::{
    normalize_string,
    object_value,
};

/// Link the compiled native stand-in under one program name in a case bin folder.
pub fn link_stand_in(
    bin_dir: &Path,
    name: &str,
) {
    fs::create_dir_all(bin_dir).expect("case bin directory is made");
    let program: String = env!("CARGO_BIN_EXE_remote_verification_program_stand_in").to_string();
    let target = bin_dir.join(name);
    if fs::symlink_metadata(target.as_path()).is_ok() {
        return;
    }
    symlink(program.as_str(), target.as_path()).expect("stand-in link is made");
}

/// Write the scripted answers one case's stand-in programs read.
pub fn write_scenario(
    path: &Path,
    scenario: &Value,
) {
    let text: String = serde_json::to_string(scenario).expect("scenario serializes");
    fs::write(path, text).expect("scenario is written");
}

/// Build the child environment pairs pointing the stand-in at one case folder.
pub fn environment_pairs(
    case_root: &Path,
    bin_dir: &Path,
    log_cwd: bool,
) -> Vec<(String, String)> {
    let state_dir: std::path::PathBuf = case_root.join("state");
    fs::create_dir_all(state_dir.as_path()).expect("state directory is made");
    let path_value: String = format!("{}:/usr/bin:/bin", bin_dir.to_string_lossy());
    let mut pairs: Vec<(String, String)> = vec![
        (String::from("PATH"), path_value),
        (
            String::from("RV_SCENARIO"),
            case_root
                .join("scenario.json")
                .to_string_lossy()
                .into_owned(),
        ),
        (
            String::from("RV_CALLS"),
            case_root.join("calls.jsonl").to_string_lossy().into_owned(),
        ),
        (
            String::from("RV_STATE"),
            state_dir.to_string_lossy().into_owned(),
        ),
        (String::from("LANG"), String::from("C.UTF-8")),
    ];
    if log_cwd {
        pairs.push((String::from("RV_LOG_CWD"), String::from("1")));
    }
    return pairs;
}

/// Convert child environment pairs into the ordered map the Clippy layer takes.
pub fn environment_map(pairs: &[(String, String)]) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in pairs {
        map.insert(name.clone(), value.clone());
    }
    return map;
}

/// Build a recording line printer and its shared line buffer.
pub fn recording_lines() -> (Box<dyn FnMut(&str)>, Rc<RefCell<Vec<String>>>) {
    let lines: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&lines);
    let printer: Box<dyn FnMut(&str)> = Box::new(move |line: &str| {
        captured.borrow_mut().push(line.to_string());
    });
    return (printer, lines);
}

/// A writer that keeps every warning byte in shared memory.
struct SharedWarnings {
    bytes: Rc<RefCell<Vec<u8>>>,
}

impl Write for SharedWarnings {
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        self.bytes.borrow_mut().extend_from_slice(buffer);
        return Ok(buffer.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Build a recording warning sink and its shared byte buffer.
pub fn recording_warnings() -> (Box<dyn Write>, Rc<RefCell<Vec<u8>>>) {
    let bytes: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(Vec::new()));
    let writer: Box<dyn Write> = Box::new(SharedWarnings {
        bytes: Rc::clone(&bytes),
    });
    return (writer, bytes);
}

/// A command output sink that keeps streamed bytes in memory.
#[derive(Debug, Default)]
pub struct RecordingProgramOutput {
    /// Bytes forwarded to standard output.
    pub stdout: Vec<u8>,
    /// Bytes forwarded to standard error.
    pub stderr: Vec<u8>,
}

impl ProgramCommandOutput for RecordingProgramOutput {
    fn streamed(
        &mut self,
        standard_output: bool,
        bytes: &[u8],
    ) {
        if standard_output {
            self.stdout.extend_from_slice(bytes);
            return;
        }
        self.stderr.extend_from_slice(bytes);
    }
}

/// Collect the string items of one JSON array.
pub fn strings(value: &Value) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for item in value.as_array().expect("string list") {
        output.push(item.as_str().expect("string item").to_string());
    }
    return output;
}

/// Build one scripted static stand-in answer.
pub fn static_answer(
    status: i32,
    stdout: &str,
    stderr: &str,
) -> Value {
    return object_value(vec![
        ("kind", Value::String(String::from("static"))),
        ("status", Value::from(status)),
        ("stdout", Value::String(stdout.to_string())),
        ("stderr", Value::String(stderr.to_string())),
    ]);
}

/// Build one typed error result value with the normalized message.
pub fn error_value(
    error: &RemoteVerdictError,
    roots: &[(PathBuf, &'static str)],
) -> Value {
    return object_value(vec![
        ("kind", Value::String(String::from("error"))),
        ("name", Value::String(String::from(error.name()))),
        (
            "message",
            Value::String(normalize_string(error.message(), roots)),
        ),
    ]);
}

/// Join printed lines as the captured standard output string.
pub fn printed_of(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    return format!("{}\n", lines.join("\n"));
}

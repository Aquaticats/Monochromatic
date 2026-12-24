//! Shared fixture helpers,
//! recording console and re-exported inert backends
//! for the remote verdict tests.

#[path = "remote_verdict_fake_machine.rs"]
mod fake_machine;
#[path = "remote_verdict_fake_machine_records.rs"]
mod fake_machine_records;
#[path = "remote_verdict_fake_program.rs"]
mod fake_program;

pub use fake_machine::{
    FakeChecks,
    FakeMachine,
};
pub use fake_program::{
    FakeProgram,
    StageScript,
    answered,
};

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

use git_policy_cli_container_tests::remote_verdict_console::RemoteGateConsole;
use serde_json::Map;
use serde_json::Value;
use tempfile::TempDir;

/// Root folder of the committed remote verdict fixtures.
pub fn fixture_root() -> PathBuf {
    return std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/remote-verdict");
}

/// Read and parse the committed corpus.
pub fn load_corpus() -> Value {
    let path: PathBuf = fixture_root().join("cases.json");
    let text: String = fs::read_to_string(path).expect("corpus is readable");
    return serde_json::from_str(text.as_str()).expect("corpus is JSON");
}

/// Make one disposable scratch folder under the crate target folder.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remote-verdict-tests");
    fs::create_dir_all(&base).expect("scratch base is made");
    let safe: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe.as_str())
        .tempdir_in(base)
        .expect("scratch folder is made");
}

/// Build a JSON object from named values.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Read a JSON array of strings.
pub fn strings(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("string list");
    let mut output: Vec<String> = Vec::new();
    for item in items {
        output.push(item.as_str().expect("string item").to_string());
    }
    return output;
}

/// A recording console with a scripted clock.
#[derive(Default)]
pub struct RecordingConsole {
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    clock: VecDeque<i64>,
    fallback: i64,
    /// Told every standard output line as it is printed,
    /// so a stand-in stage can wait for one.
    pub on_line: Option<Box<dyn FnMut(&str)>>,
}

impl RecordingConsole {
    /// Build a console with scripted clock readings and a fallback.
    pub fn new(
        clock: Vec<i64>,
        fallback: i64,
    ) -> Self {
        return Self {
            stdout: Vec::new(),
            stderr: Vec::new(),
            clock: VecDeque::from(clock),
            fallback,
            on_line: None,
        };
    }
}

impl RemoteGateConsole for RecordingConsole {
    fn stdout_line(
        &mut self,
        line: &str,
    ) {
        self.stdout.push(line.to_string());
        if let Some(told) = self.on_line.as_mut() {
            told(line);
        }
    }

    fn stderr_line(
        &mut self,
        line: &str,
    ) {
        self.stderr.push(line.to_string());
    }

    fn now_milliseconds(&mut self) -> i64 {
        return self.clock.pop_front().unwrap_or(self.fallback);
    }
}

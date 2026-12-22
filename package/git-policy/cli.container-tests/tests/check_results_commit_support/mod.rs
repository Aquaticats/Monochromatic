//! Fixture probes and recorded runners for the commit line tests.

use crate::check_results_tree_support::text_value;
use git_policy_cli_container_tests::check_results_commit_line::{
    CheckoutMarkerProbe,
    CommitCommandRequest,
    CommitCommandRunner,
};
use git_policy_cli_container_tests::check_results_paths::{
    PathKind,
    path_kind_of,
};
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;
use git_policy_cli_container_tests::scope_accounting_command_outcome::ScopeCommandOutcome;
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::Path;

/// Build a JSON number value from a whole number.
pub fn number_value(value: i64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

/// Build a JSON object value from ordered field pairs.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// A probe that reads the real filesystem inside the case root and treats ancestors as marker-free.
pub struct BoundedProbe {
    /// The disposable case root string.
    pub root: String,
}

impl CheckoutMarkerProbe for BoundedProbe {
    fn kind_of(
        &self,
        path: &Path,
    ) -> Result<PathKind, NativeGateError> {
        let folder: String = path
            .parent()
            .map(|parent| return parent.to_string_lossy().into_owned())
            .unwrap_or_default();
        let inside: bool =
            folder == self.root || folder.starts_with(format!("{}/", self.root).as_str());
        if inside {
            return path_kind_of(path);
        }
        return Ok(PathKind::Missing);
    }
}

/// A runner that records one request and returns the fixture's scripted outcome.
pub struct FixtureRunner<'a> {
    /// The fixture's scripted Git answer.
    pub git: &'a Value,
    /// The disposable case root string normalized in recorded arguments.
    pub root: String,
    /// The last request recorded as fixture JSON.
    pub recorded: RefCell<Option<Value>>,
}

impl CommitCommandRunner for FixtureRunner<'_> {
    fn run(
        &self,
        request: &CommitCommandRequest<'_>,
    ) -> ScopeCommandOutcome {
        let args: Vec<Value> = request
            .args
            .iter()
            .map(|argument| {
                return text_value(argument.replace(self.root.as_str(), "<case>").as_str());
            })
            .collect();
        let askpass: Value = match request.environment.get("GIT_ASKPASS") {
            Some(value) => text_value(value.as_str()),
            None => Value::Null,
        };
        let prompt: Value = match request.environment.get("GIT_TERMINAL_PROMPT") {
            Some(value) => text_value(value.as_str()),
            None => Value::Null,
        };
        let recorded = object_value(vec![
            ("program", text_value(request.program)),
            ("args", Value::Array(args)),
            ("askpass", askpass),
            ("prompt", prompt),
            (
                "deadlineMilliseconds",
                number_value(request.deadline_milliseconds as i64),
            ),
        ]);
        let mode: &str = self.git["mode"].as_str().expect("git mode is text");
        if mode != "missing" {
            self.recorded.replace(Some(recorded));
        }
        if mode == "missing" {
            return ScopeCommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: Some(String::from("spawn git ENOENT")),
            };
        }
        if mode == "timed-out" {
            return ScopeCommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: true,
                problem: None,
            };
        }
        return ScopeCommandOutcome {
            status: self.git["status"].as_i64().expect("status is a number") as i32,
            stdout: self.git["stdout"]
                .as_str()
                .expect("stdout is text")
                .to_owned(),
            stderr: self.git["stderr"]
                .as_str()
                .expect("stderr is text")
                .to_owned(),
            timed_out: false,
            problem: None,
        };
    }
}

/// Replace whatever start problem the runner produced with the fixture placeholder.
pub fn normalize_start_problem(
    line: &str,
    missing_program: bool,
) -> String {
    if !missing_program {
        return line.to_owned();
    }
    match line.split_once("could not be run: ") {
        Some((prefix, _rest)) => return format!("{prefix}could not be run: <start-error>"),
        None => return line.to_owned(),
    }
}

/// A probe that reports a folder at every marker path.
pub struct AlwaysFolderProbe;

impl CheckoutMarkerProbe for AlwaysFolderProbe {
    fn kind_of(
        &self,
        _path: &Path,
    ) -> Result<PathKind, NativeGateError> {
        return Ok(PathKind::Folder);
    }
}

/// A runner that returns one fixed outcome.
pub struct FixedOutcomeRunner {
    /// The outcome every request receives.
    pub outcome: ScopeCommandOutcome,
}

impl CommitCommandRunner for FixedOutcomeRunner {
    fn run(
        &self,
        _request: &CommitCommandRequest<'_>,
    ) -> ScopeCommandOutcome {
        return self.outcome.clone();
    }
}

/// A probe that refuses one marker path with a gate error.
pub struct RefusingProbe;

impl CheckoutMarkerProbe for RefusingProbe {
    fn kind_of(
        &self,
        path: &Path,
    ) -> Result<PathKind, NativeGateError> {
        return Err(NativeGateError::new(format!(
            "the path {} could not be looked at, so what it is stays unknown: Permission denied",
            path.display()
        )));
    }
}

/// Write one recorded outcome for the existing native probe test binary.
pub fn write_probe_outcome(
    directory: &Path,
    stdout: &str,
    stderr: &str,
    status: i64,
) {
    let value = object_value(vec![
        ("stdout", text_value(stdout)),
        ("stderr", text_value(stderr)),
        ("status", number_value(status)),
        ("signal", Value::Null),
    ]);
    fs::write(directory.join("outcome.json"), format!("{value}\n"))
        .expect("probe outcome file is written");
}

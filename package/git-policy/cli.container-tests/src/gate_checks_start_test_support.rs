//! What:
//!  Scripted command layer and path normalizers for the start-checks controls.
//! Why:
//!  Each captured start case configures one stand-in systemd-run outcome,
//!  records its arguments,
//!  and normalizes the disposable case root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A GateCommandLayer returning one configured CommandOutcome and recording argv.
//! ```

use std::cell::RefCell;
use std::path::PathBuf;

use serde_json::Value;

use crate::gate_checks_caps::ScopeCaps;
use crate::gate_checks_command::{
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
};
use crate::gate_checks_start::{
    StartChecksError,
    StartChecksInput,
    StartedChecks,
    start_checks_beside_gate,
};
use crate::gate_verdict_check_answer_names::answers_directory_of;

/// A command layer that returns one scripted outcome and records calls.
pub(crate) struct FakeCommandLayer {
    /// The outcome every call answers.
    pub response: GateCommandOutcome,
    /// The argument arrays of calls whose program started.
    pub invocations: RefCell<Vec<Vec<String>>>,
}

impl GateCommandLayer for FakeCommandLayer {
    fn run(
        &self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        if self.response.problem.is_none() {
            self.invocations.borrow_mut().push(request.args.to_vec());
        }
        return self.response.clone();
    }
}

/// Read one caps object from fixture JSON.
pub(crate) fn caps_from_json(value: &Value) -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: value["unitCpuQuota"]
            .as_str()
            .expect("unitCpuQuota is a string")
            .to_string(),
        unit_memory_max: value["unitMemoryMax"]
            .as_str()
            .expect("unitMemoryMax is a string")
            .to_string(),
        unit_tasks_max: value["unitTasksMax"]
            .as_f64()
            .expect("unitTasksMax is a number"),
        unit_io_weight: value["unitIoWeight"]
            .as_f64()
            .expect("unitIoWeight is a number"),
    };
}

/// Replace the `<root>` placeholder with one scratch path.
pub(crate) fn replace_root(
    text: &str,
    root: &str,
) -> String {
    return text.split("<root>").collect::<Vec<&str>>().join(root);
}

/// Replace one scratch path with the `<root>` placeholder.
pub(crate) fn normalize_root(
    text: &str,
    root: &str,
) -> String {
    return text.split(root).collect::<Vec<&str>>().join("<root>");
}

/// What one captured start case answered and recorded.
pub(crate) struct StartCaseRun {
    /// The start answer or refusal.
    pub result: Result<StartedChecks, StartChecksError>,
    /// The normalized printed lines.
    pub printed: Vec<String>,
    /// The scripted layer that recorded invocations.
    pub layer: FakeCommandLayer,
    /// The answers folder path under the case root.
    pub answers_directory: PathBuf,
}

/// Run one captured start case under one disposable root.
pub(crate) fn run_start_case(
    case: &Value,
    root: &str,
) -> StartCaseRun {
    let name: &str = case["name"].as_str().expect("case name");
    let input: &Value = &case["input"];
    let gate_log: String = replace_root(
        input["gateLog"].as_str().expect("gateLog is a string"),
        root,
    );
    let worktree_path: String = replace_root(
        input["worktreePath"]
            .as_str()
            .expect("worktreePath is a string"),
        root,
    );
    let caps: Option<ScopeCaps> = input.get("caps").map(|value| return caps_from_json(value));
    let response: GateCommandOutcome = match name {
        "accepted-default-caps-and-fake-runner" => GateCommandOutcome {
            status: 0,
            stdout: String::from("Running as unit: fixture.service\n\n"),
            stderr: String::from("\n started error line \n"),
            timed_out: false,
            problem: None,
        },
        "accepted-custom-caps-and-log-without-extension" => GateCommandOutcome {
            status: 0,
            stdout: String::from("queued\n"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        },
        "rejected-runner-exit-three" => GateCommandOutcome {
            status: 3,
            stdout: String::from("partial out\n"),
            stderr: String::from("\n systemd-run: refused fixture \n"),
            timed_out: false,
            problem: None,
        },
        "rejected-runner-missing" => GateCommandOutcome {
            status: -1,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: Some(String::from("spawn fixture ENOENT")),
        },
        "rejected-invalid-caps" => GateCommandOutcome {
            status: 0,
            stdout: String::from("should not run\n"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        },
        other => panic!("unhandled start case {other}"),
    };
    let layer = FakeCommandLayer {
        response,
        invocations: RefCell::new(Vec::new()),
    };
    let start_input = StartChecksInput {
        gate_unit: input["gateUnit"].as_str().expect("gateUnit is a string"),
        gate_log: gate_log.as_str(),
        commit: input["commit"].as_str().expect("commit is a string"),
        worktree_path: worktree_path.as_str(),
        caps: caps.as_ref(),
    };
    let printed_cell = RefCell::new(Vec::<String>::new());
    let mut print = |line: &str| {
        printed_cell.borrow_mut().push(line.to_string());
    };
    let result = start_checks_beside_gate(&start_input, &layer, &mut print);
    let answers_directory: PathBuf = PathBuf::from(answers_directory_of(gate_log.as_str()));
    let printed: Vec<String> = printed_cell
        .into_inner()
        .into_iter()
        .map(|line| return normalize_root(line.as_str(), root))
        .collect();
    return StartCaseRun {
        result,
        printed,
        layer,
        answers_directory,
    };
}

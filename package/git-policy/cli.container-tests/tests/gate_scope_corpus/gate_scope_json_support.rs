//! JSON value builders for the gate scope fixture comparisons.

use serde_json::Map;
use serde_json::Value;

use git_policy_cli_container_tests::gate_scope_caps::GateCaps;
use git_policy_cli_container_tests::gate_scope_checks_start::ScopeCaps;
use git_policy_cli_container_tests::gate_scope_paths::GatePathEnvironment;
use git_policy_cli_container_tests::gate_verdict_check_answer_types::{
    AnswersEnd,
    CheckAnswer,
    GateCheckAnswers,
};
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;

/// One JSON string value.
pub fn text(value: &str) -> Value {
    return Value::String(value.to_string());
}

/// One JSON number value with whole numbers kept as integers.
pub fn number(value: f64) -> Value {
    if value.is_finite()
        && value.fract() == 0.0
        && value >= i64::MIN as f64
        && value <= i64::MAX as f64
    {
        return Value::Number(serde_json::Number::from(value as i64));
    }
    return serde_json::Number::from_f64(value)
        .map(Value::Number)
        .unwrap_or(Value::Null);
}

/// One JSON object built from named entries.
pub fn object(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (name, value) in entries {
        map.insert(name.to_string(), value);
    }
    return Value::Object(map);
}

/// A JSON array of strings.
pub fn text_list(values: &[String]) -> Value {
    return Value::Array(
        values
            .iter()
            .map(|value| return text(value.as_str()))
            .collect(),
    );
}

/// Convert one JSON string array into an array of vectors for comparisons.
pub fn nested_string_lists(value: &Value) -> Vec<Vec<String>> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    return items
        .iter()
        .map(|item| return crate::gate_scope_fixture_support::string_list(item))
        .collect();
}

/// Read a gate path environment from one fixture input object.
pub fn gate_path_environment(input: &Value) -> GatePathEnvironment {
    let environment = &input["environment"];
    return GatePathEnvironment {
        repository: environment
            .get("GIT_POLICY_GATE_REPOSITORY")
            .and_then(Value::as_str)
            .map(String::from),
        log_directory: environment
            .get("GIT_POLICY_GATE_LOG_DIRECTORY")
            .and_then(Value::as_str)
            .map(String::from),
        worktree: environment
            .get("GIT_POLICY_GATE_WORKTREE")
            .and_then(Value::as_str)
            .map(String::from),
    };
}

/// Read gate caps from one fixture value.
pub fn caps_from_value(value: &Value) -> GateCaps {
    return GateCaps {
        unit_cpu_quota: value["unitCpuQuota"]
            .as_str()
            .expect("unitCpuQuota text")
            .to_string(),
        unit_memory_max: value["unitMemoryMax"]
            .as_str()
            .expect("unitMemoryMax text")
            .to_string(),
        unit_tasks_max: value["unitTasksMax"].as_f64().expect("unitTasksMax number"),
        unit_io_weight: value["unitIoWeight"].as_f64().expect("unitIoWeight number"),
        container_pids_limit: value["containerPidsLimit"]
            .as_f64()
            .expect("containerPidsLimit number"),
        container_memory: value
            .get("containerMemory")
            .and_then(Value::as_str)
            .map(String::from),
    };
}

/// Render gate caps in the captured camel-case JSON shape.
pub fn caps_json(caps: &GateCaps) -> Value {
    let mut entries: Vec<(&str, Value)> = vec![
        ("unitCpuQuota", text(caps.unit_cpu_quota.as_str())),
        ("unitMemoryMax", text(caps.unit_memory_max.as_str())),
        ("unitTasksMax", number(caps.unit_tasks_max)),
        ("unitIoWeight", number(caps.unit_io_weight)),
        ("containerPidsLimit", number(caps.container_pids_limit)),
    ];
    if let Some(memory) = &caps.container_memory {
        entries.push(("containerMemory", text(memory.as_str())));
    }
    return object(entries);
}

/// Read scope caps from one fixture value.
pub fn scope_caps_from_value(value: &Value) -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: value["unitCpuQuota"]
            .as_str()
            .expect("unitCpuQuota text")
            .to_string(),
        unit_memory_max: value["unitMemoryMax"]
            .as_str()
            .expect("unitMemoryMax text")
            .to_string(),
        unit_tasks_max: value["unitTasksMax"].as_f64().expect("unitTasksMax number"),
        unit_io_weight: value["unitIoWeight"].as_f64().expect("unitIoWeight number"),
    };
}

/// Render scope caps in the captured camel-case JSON shape.
pub fn scope_caps_json(caps: &ScopeCaps) -> Value {
    return object(vec![
        ("unitCpuQuota", text(caps.unit_cpu_quota.as_str())),
        ("unitMemoryMax", text(caps.unit_memory_max.as_str())),
        ("unitTasksMax", number(caps.unit_tasks_max)),
        ("unitIoWeight", number(caps.unit_io_weight)),
    ]);
}

/// Capture one value or refusal as the fixture's `ok` object.
pub fn capture_json(result: Result<Value, NativeGateError>) -> Value {
    return match result {
        Ok(value) => object(vec![("ok", Value::Bool(true)), ("value", value)]),
        Err(error) => object(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object(vec![
                    ("name", text(error.name())),
                    ("message", text(error.message())),
                ]),
            ),
        ]),
    };
}

/// Render one check answer record as the fixture shows it.
fn check_answer_json(answer: &CheckAnswer) -> Value {
    return object(vec![
        ("task", text(answer.task.as_str())),
        ("scope", text(answer.scope.as_str())),
        ("passed", Value::Bool(answer.passed)),
        ("lines", text_list(answer.lines.as_slice())),
    ]);
}

/// Render read gate check answers in the captured JSON shape.
pub fn gate_check_answers_json(answers: &GateCheckAnswers) -> Value {
    return match answers {
        GateCheckAnswers::NotStarted => object(vec![("kind", text("not-started"))]),
        GateCheckAnswers::Started {
            gate,
            unit,
            commit,
            worktree,
            checks,
            end,
            answers: answer_map,
        } => {
            let checks_json: Vec<Value> = checks
                .iter()
                .map(|check| {
                    return object(vec![
                        ("task", text(check.task.as_str())),
                        ("label", text(check.label.as_str())),
                    ]);
                })
                .collect();
            let end_json: Value = match end {
                AnswersEnd::Running => object(vec![("kind", text("running"))]),
                AnswersEnd::Ended {
                    status,
                } => object(vec![
                    ("kind", text("ended")),
                    ("status", Value::Number(serde_json::Number::from(*status))),
                ]),
            };
            let mut answers_json = serde_json::Map::new();
            for check in checks {
                if let Some(answer) = answer_map.get(check.task.as_str()) {
                    answers_json.insert(check.task.clone(), check_answer_json(answer));
                }
            }
            object(vec![
                ("kind", text("started")),
                ("gate", text(gate.as_str())),
                ("unit", text(unit.as_str())),
                ("commit", text(commit.as_str())),
                ("worktree", text(worktree.as_str())),
                ("checks", Value::Array(checks_json)),
                ("end", end_json),
                ("answers", Value::Object(answers_json)),
            ])
        }
    };
}

/// Capture one started checks result as JSON.
pub fn started_checks_json(
    unit: &str,
    log: &str,
    answers_directory: &str,
) -> Value {
    return object(vec![
        ("unit", text(unit)),
        ("log", text(log)),
        ("answersDirectory", text(answers_directory)),
    ]);
}

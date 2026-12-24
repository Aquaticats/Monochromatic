//! What:
//!  Replays the captured peak poll state,
//!  carried log lines,
//!  evidence discovery and JSON sample lines against the Rust port.
//! Why:
//!  One poll is the deterministic core the recording loop and JSONL artifact rest on.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    array,
    json_object,
    normalize_case_dir,
    sample_to_json,
    strings,
    target_scratch,
    write_entries,
};
/// Import the evidence peak roles.
use git_policy_cli_container_tests::gate_measurements_evidence::GATE_PEAK_ROLES;
/// Import one poll step.
use git_policy_cli_container_tests::gate_measurements_peaks_reading::poll_once;
/// Import the peak types.
use git_policy_cli_container_tests::gate_measurements_peaks_types::{
    GatePeakRecording,
    PeakState,
};
/// Import the container role type.
use git_policy_cli_container_tests::gate_measurements_types::GateContainerRole;
/// Import serde's JSON value and map types.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem calls for the scripted steps.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// Read the step's role list,
/// falling back to both gate peak roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// step.roles ?? gatePeakRoles
/// ```
fn roles_of(step: &Value) -> Vec<GateContainerRole> {
    let maybe_roles: Option<&Value> = step.get("roles");
    return match maybe_roles {
        Some(value) => {
            let mut roles: Vec<GateContainerRole> = Vec::new();
            for name in strings(value) {
                roles.push(GateContainerRole::from_name(name.as_str()).expect("known role"));
            }
            roles
        }
        None => GATE_PEAK_ROLES.to_vec(),
    };
}

/// Build the recording one poll step names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { logPath, outPath, root, userId, intervalMilliseconds, processIntervalMilliseconds, deadlineMilliseconds }
/// ```
fn recording_of(
    step: &Value,
    case_dir: &Path,
) -> GatePeakRecording {
    let log_relative: &str = step["logPath"].as_str().unwrap_or("gate.log");
    let out_relative: &str = step["outPath"].as_str().unwrap_or("peaks.jsonl");
    let root_relative: &str = step["root"].as_str().unwrap_or("cgroup");
    let user_id: u32 =
        u32::try_from(step["userId"].as_u64().unwrap_or(1_000)).expect("userId fits u32");
    let interval: u64 = step["intervalMilliseconds"].as_u64().unwrap_or(0);
    let process_interval: u64 = step["processIntervalMilliseconds"]
        .as_u64()
        .unwrap_or(9_007_199_254_740_991);
    let deadline: u64 = step["deadlineMilliseconds"].as_u64().unwrap_or(1_000);
    return GatePeakRecording {
        log_path: case_dir.join(log_relative),
        out_path: case_dir.join(out_relative),
        root: Some(case_dir.join(root_relative)),
        user_id: Some(user_id),
        interval_milliseconds: Some(interval),
        process_interval_milliseconds: Some(process_interval),
        deadline_milliseconds: deadline,
        roles: None,
    };
}

/// Read the output file's JSON lines with paths and timestamps normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.map((line) => normalized(JSON.parse(line)))
/// ```
fn peak_lines_of(
    out_path: &Path,
    case_dir: &Path,
) -> Vec<Value> {
    let bytes: Vec<u8> = match fs::read(out_path) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    if text.trim().is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<Value> = Vec::new();
    for raw_line in text.trim().split('\n') {
        let parsed: Value = serde_json::from_str(raw_line).expect("peak output line is JSON");
        let mut object: Map<String, Value> =
            parsed.as_object().expect("peak line is an object").clone();
        if let Some(Value::String(cgroup_path)) = object.get("cgroupPath") {
            object.insert(
                String::from("cgroupPath"),
                Value::String(normalize_case_dir(cgroup_path.as_str(), case_dir)),
            );
        }
        if object.contains_key("readAt") {
            object.insert(
                String::from("readAt"),
                Value::String(String::from("<read-at>")),
            );
        }
        lines.push(Value::Object(object));
    }
    return lines;
}

/// Snapshot one poll state in the fixture's normalized shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { logRead, evidence, carried, ids, lastSamples, ended, samples, processesReadAtRoles }
/// ```
fn snapshot_state(
    state: &PeakState,
    recording: &GatePeakRecording,
    case_dir: &Path,
) -> Value {
    let root_text: String = case_dir.to_string_lossy().into_owned();
    let log_bytes: Vec<u8> = fs::read(&recording.log_path).unwrap_or_default();
    let log_text: String = String::from_utf8_lossy(&log_bytes).into_owned();
    let root_bytes: i128 = i128::try_from(root_text.len()).expect("root length fits i128");
    let state_bytes: i128 = i128::from(state.log_read);
    let log_read: i128 = if log_text.contains(root_text.as_str()) {
        state_bytes - root_bytes
    } else {
        state_bytes
    };
    let log_read_value: Value =
        Value::from(i64::try_from(log_read).expect("normalized log offset fits i64"));
    let evidence_value: Value = match &state.evidence {
        Some(found) => Value::String(normalize_case_dir(found.as_str(), case_dir)),
        None => Value::Null,
    };
    let mut ids_map: Map<String, Value> = Map::new();
    for (role, container) in &state.ids {
        ids_map.insert(role.as_str().to_string(), Value::String(container.clone()));
    }
    let mut samples_map: Map<String, Value> = Map::new();
    for (role, sample) in &state.last_samples {
        samples_map.insert(
            role.as_str().to_string(),
            json_object(vec![
                ("kind", Value::String(String::from("sample"))),
                ("sample", sample_to_json(sample, case_dir)),
            ]),
        );
    }
    let mut ended_words: Vec<Value> = Vec::new();
    for role in &state.ended {
        ended_words.push(Value::String(role.as_str().to_string()));
    }
    let mut read_roles: Vec<Value> = Vec::new();
    for role in state.processes_read_at.keys() {
        read_roles.push(Value::String(role.as_str().to_string()));
    }
    return json_object(vec![
        ("logRead", log_read_value),
        ("evidence", evidence_value),
        (
            "carried",
            Value::String(normalize_case_dir(state.carried.as_str(), case_dir)),
        ),
        ("ids", Value::Object(ids_map)),
        ("lastSamples", Value::Object(samples_map)),
        ("ended", Value::Array(ended_words)),
        ("samples", Value::from(state.samples)),
        ("processesReadAtRoles", Value::Array(read_roles)),
    ]);
}

/// Run one scripted step of a poll sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// step.kind === 'writeFile' ? ... : step.kind === 'pollOnce' ? ... : ...
/// ```
fn run_step(
    step: &Value,
    case_dir: &Path,
    root_text: &str,
    state: &mut PeakState,
    polls: &mut Vec<Value>,
) {
    let kind: &str = step["kind"].as_str().expect("step kind is a string");
    if kind == "writeFile" || kind == "appendFile" {
        let relative: &str = step["path"].as_str().expect("step path is a string");
        let path: PathBuf = case_dir.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("step parent directory is made");
        }
        let text: String = step["text"]
            .as_str()
            .expect("step text is a string")
            .replace("{{CASE_DIR}}", root_text);
        if kind == "appendFile" {
            let existing_bytes: Vec<u8> = fs::read(&path).unwrap_or_default();
            let existing: String = String::from_utf8_lossy(&existing_bytes).into_owned();
            fs::write(&path, format!("{existing}{text}")).expect("appended fixture file writes");
        } else {
            fs::write(&path, text).expect("fixture file writes");
        }
        return;
    }
    if kind == "removeFile" {
        let relative: &str = step["path"].as_str().expect("step path is a string");
        fs::remove_file(case_dir.join(relative)).expect("fixture file is removed");
        return;
    }
    if kind == "renamePath" {
        let from: &str = step["from"].as_str().expect("step from is a string");
        let to: &str = step["to"].as_str().expect("step to is a string");
        fs::rename(case_dir.join(from), case_dir.join(to)).expect("fixture path is renamed");
        return;
    }
    let recording: GatePeakRecording = recording_of(step, case_dir);
    let roles: Vec<GateContainerRole> = roles_of(step);
    poll_once(state, &recording, roles.as_slice()).expect("poll succeeds");
    let state_value: Value = snapshot_state(state, &recording, case_dir);
    let lines_value: Value = Value::Array(peak_lines_of(&recording.out_path, case_dir));
    polls.push(json_object(vec![
        ("state", state_value),
        ("outLines", lines_value),
    ]));
}

/// Replay one poll sequence case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const step of input.steps) await runStep(step);
/// ```
fn replay_poll_sequence(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("poll-");
    let root_text: String = tree.path().to_string_lossy().into_owned();
    let entries: &[Value] = input.get("entries").map(array).unwrap_or(&[]);
    write_entries(
        tree.path(),
        entries,
        &[("{{CASE_DIR}}", root_text.as_str())],
    );
    let mut state: PeakState = PeakState::new();
    let mut polls: Vec<Value> = Vec::new();
    for step in array(&input["steps"]) {
        run_step(
            step,
            tree.path(),
            root_text.as_str(),
            &mut state,
            &mut polls,
        );
    }
    let actual: Value = json_object(vec![("polls", Value::Array(polls))]);
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one peak poll operation,
/// answering whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// operation === 'pollOnceSequence'
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "pollOnceSequence" => replay_poll_sequence(input, expected, id),
        _ => return false,
    }
    return true;
}

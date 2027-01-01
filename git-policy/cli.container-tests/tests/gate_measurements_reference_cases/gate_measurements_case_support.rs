//! What:
//!  Shared JSON reading,
//!  sterile tree materialization and normalization for the gate resource fixtures.
//! Why:
//!  Every replay test builds the same disposable files and compares normalized readings.

/// Import the memory kill line type.
use git_policy_cli_container_tests::gate_measurements_memory::MemoryKillLine;
/// Import the normalized counter record.
use git_policy_cli_container_tests::gate_measurements_types::NamedCounters;
/// Import the normalized sample,
/// reading and counter record.
use git_policy_cli_container_tests::gate_measurements_types::{
    ContainerMemoryRead,
    ContainerMemorySample,
};
/// Import ordered map construction for expected records.
use serde_json::Map;
/// Import serde's parsed JSON document type.
use serde_json::Value;
/// Import filesystem helpers for disposable fixture trees.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// Build a JSON object from named fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(fields)
/// ```
pub fn json_object(fields: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (name, value) in fields {
        map.insert(name.to_string(), value);
    }
    return Value::Object(map);
}

/// Load every captured case from the committed corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/gate-resource-readings/cases.json'));
/// ```
pub fn corpus_cases() -> Vec<Value> {
    let path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-resource-readings/cases.json");
    let bytes: Vec<u8> = fs::read(&path).expect("gate resource cases fixture is readable");
    let document: Value =
        serde_json::from_slice(&bytes).expect("gate resource cases fixture is JSON");
    return document["cases"]
        .as_array()
        .expect("gate resource cases list exists")
        .clone();
}

/// Make a disposable directory under the package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(target, prefix))
/// ```
pub fn target_scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
    fs::create_dir_all(&base).expect("gate measurement scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("gate measurement scratch directory is made");
}

/// Write the fixture's file and directory entries under one disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of entries) { mkdir; writeFile(path, entry.text.replaceAll(...)); }
/// ```
pub fn write_entries(
    root: &Path,
    entries: &[Value],
    replacements: &[(&str, &str)],
) {
    for entry in entries {
        let relative: &str = entry["path"].as_str().expect("entry path is a string");
        let full: PathBuf = root.join(relative);
        if entry["kind"].as_str() == Some("directory") {
            fs::create_dir_all(&full).expect("fixture directory is made");
            continue;
        }
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("fixture file parent is made");
        }
        let mut text: String = entry["text"].as_str().unwrap_or("").to_string();
        for (token, replacement) in replacements {
            text = text.replace(*token, replacement);
        }
        fs::write(&full, text).expect("fixture file is written");
    }
}

/// Borrow a JSON array as a slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as unknown[]
/// ```
pub fn array(value: &Value) -> &[Value] {
    return value.as_array().expect("fixture value is an array");
}

/// Read a JSON array of strings into owned strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map(String)
/// ```
pub fn strings(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in array(value) {
        words.push(item.as_str().expect("fixture string item").to_string());
    }
    return words;
}

/// Replace the disposable case directory text in one recorded path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(caseDir, '<case-dir>')
/// ```
pub fn normalize_case_dir(
    text: &str,
    case_dir: &Path,
) -> String {
    let root_text: String = case_dir.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<case-dir>");
}

/// Build an ordered counter record from one JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(value).map(([name, number]) => [name, Number(number)])
/// ```
pub fn counters_from_json(value: &Value) -> NamedCounters {
    let mut counters: NamedCounters = NamedCounters::new();
    if let Some(object) = value.as_object() {
        for (name, number) in object {
            if let Some(whole) = number.as_u64() {
                counters.insert(name.clone(), whole);
            }
        }
    }
    return counters;
}

/// Build a counter JSON object from one ordered counter record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(counters.entries())
/// ```
pub fn counters_to_json(counters: &NamedCounters) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (name, number) in counters.entries() {
        map.insert(name.clone(), Value::from(*number));
    }
    return Value::Object(map);
}

/// Rebuild the sample record one fixture input names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sample = value as ContainerMemorySample;
/// ```
pub fn sample_from_json(value: &Value) -> ContainerMemorySample {
    let cgroup_path: String = value["cgroupPath"]
        .as_str()
        .expect("sample cgroupPath is a string")
        .to_string();
    let read_at: String = value["readAt"]
        .as_str()
        .expect("sample readAt is a string")
        .to_string();
    return ContainerMemorySample {
        cgroup_path: PathBuf::from(cgroup_path),
        read_at,
        current_bytes: value.get("currentBytes").and_then(Value::as_u64),
        peak_bytes: value.get("peakBytes").and_then(Value::as_u64),
        max_bytes: value.get("maxBytes").and_then(Value::as_u64),
        swap_current_bytes: value.get("swapCurrentBytes").and_then(Value::as_u64),
        swap_max_bytes: value.get("swapMaxBytes").and_then(Value::as_u64),
        pids_current: value.get("pidsCurrent").and_then(Value::as_u64),
        pids_peak: value.get("pidsPeak").and_then(Value::as_u64),
        stat: counters_from_json(&value["stat"]),
        events: counters_from_json(&value["events"]),
    };
}

/// Normalize one sample into the fixture's recorded shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...sample, cgroupPath: '<case-dir>/scope.scope', readAt: '<read-at>' }
/// ```
pub fn sample_to_json(
    sample: &ContainerMemorySample,
    case_dir: &Path,
) -> Value {
    let cgroup_text: String = sample.cgroup_path.to_string_lossy().into_owned();
    let mut fields: Vec<(&str, Value)> = vec![
        (
            "cgroupPath",
            Value::String(normalize_case_dir(cgroup_text.as_str(), case_dir)),
        ),
        ("readAt", Value::String(String::from("<read-at>"))),
        ("stat", counters_to_json(&sample.stat)),
        ("events", counters_to_json(&sample.events)),
    ];
    let optional_fields: [(&str, Option<u64>); 7] = [
        ("currentBytes", sample.current_bytes),
        ("peakBytes", sample.peak_bytes),
        ("maxBytes", sample.max_bytes),
        ("swapCurrentBytes", sample.swap_current_bytes),
        ("swapMaxBytes", sample.swap_max_bytes),
        ("pidsCurrent", sample.pids_current),
        ("pidsPeak", sample.pids_peak),
    ];
    for (name, maybe_value) in optional_fields {
        if let Some(number) = maybe_value {
            fields.push((name, Value::from(number)));
        }
    }
    return json_object(fields);
}

/// Normalize one container reading into the fixture's recorded shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// read === CGROUP_NOT_THERE ? { kind: 'cgroup-not-there' } : ...
/// ```
pub fn read_to_json(
    read: &ContainerMemoryRead,
    case_dir: &Path,
) -> Value {
    return match read {
        ContainerMemoryRead::CgroupNotThere => json_object(vec![(
            "kind",
            Value::String(String::from("cgroup-not-there")),
        )]),
        ContainerMemoryRead::ReadingNotWhole => json_object(vec![(
            "kind",
            Value::String(String::from("reading-not-whole")),
        )]),
        ContainerMemoryRead::Sample(sample) => json_object(vec![
            ("kind", Value::String(String::from("sample"))),
            ("sample", sample_to_json(sample.as_ref(), case_dir)),
        ]),
    };
}

/// Normalize a successful reading outcome into the fixture's `ok` record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, read: normalizeRead(read, caseDir) }
/// ```
pub fn read_outcome(
    read: &ContainerMemoryRead,
    case_dir: &Path,
) -> Value {
    return json_object(vec![
        ("ok", Value::Bool(true)),
        ("read", read_to_json(read, case_dir)),
    ]);
}

/// Normalize a rejected filesystem reading into the fixture's error record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { code: error.code ?? null, name: error.name } }
/// ```
pub fn error_outcome(error: &std::io::Error) -> Value {
    let code_name: Option<&'static str> =
        git_policy_cli_container_tests::scope_accounting_file_error_codes::error_code_name(error);
    let code_value: Value = match code_name {
        Some(name) => Value::String(name.to_string()),
        None => Value::Null,
    };
    return json_object(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            json_object(vec![
                ("code", code_value),
                ("name", Value::String(String::from("Error"))),
            ]),
        ),
    ]);
}

/// Write one file inside a fixture control group,
/// creating its parent directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(dirname(path), { recursive: true }); writeFile(path, text);
/// ```
pub fn write_scope_file(
    scope: &Path,
    name: &str,
    text: &str,
) {
    let path: PathBuf = scope.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("scope file parent is made");
    }
    fs::write(&path, text).expect("scope file is written");
}

/// Write a fixture control group holding the bounded figures the tests use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await boundedScope({ root, scope })
/// ```
pub fn write_bounded_scope(
    root: &Path,
    relative: &str,
) -> PathBuf {
    let scope: PathBuf = root.join(relative);
    let files: [(&str, &str); 9] = [
        ("memory.current", "629145600\n"),
        ("memory.peak", "1589641216\n"),
        ("memory.max", "3221225472\n"),
        ("memory.swap.current", "11534336\n"),
        ("memory.swap.max", "0\n"),
        ("pids.current", "23\n"),
        ("pids.peak", "133\n"),
        (
            "memory.stat",
            "anon 71093452\nfile 481349632\nshmem 860160\nkernel 25894912\n",
        ),
        (
            "memory.events",
            "low 0\nhigh 0\nmax 0\noom 0\noom_kill 0\noom_group_kill 0\n",
        ),
    ];
    for (name, text) in files {
        write_scope_file(&scope, name, text);
    }
    return scope;
}

/// Write one running container's fixture scope,
/// with an optional process list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeRunningScope({ path, peakBytes })
/// ```
pub fn write_running_scope(
    scope: &Path,
    peak_bytes: u64,
) {
    write_scope_file(scope, "memory.current", "629145600\n");
    write_scope_file(scope, "memory.peak", format!("{peak_bytes}\n").as_str());
    write_scope_file(scope, "memory.max", "2147483648\n");
    write_scope_file(
        scope,
        "memory.stat",
        "anon 71093452\nfile 481349632\nshmem 860160\n",
    );
    write_scope_file(scope, "memory.events", "max 0\noom 0\noom_kill 0\n");
    write_scope_file(scope, "pids.current", "23\n");
    write_scope_file(scope, "pids.peak", "133\n");
}

/// The fixture control group path for one container ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, 'user.slice', 'user-1000.slice', 'user@1000.service', 'user.slice', `libpod-${id}.scope`)
/// ```
pub fn scope_path_of(
    root: &Path,
    id: &str,
) -> PathBuf {
    return root
        .join("user.slice")
        .join("user-1000.slice")
        .join("user@1000.service")
        .join("user.slice")
        .join(format!("libpod-{id}.scope"));
}

/// Write a gate log and both container ID files into one fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await fixtureRun({ tree })
/// ```
pub fn write_fixture_run(tree: &Path) -> PathBuf {
    let evidence: PathBuf = tree.join("evidence/native-HZPg8O");
    fs::create_dir_all(&evidence).expect("fixture evidence directory is made");
    fs::write(evidence.join("suite.cid"), format!("{}\n", container_id()))
        .expect("suite cid file writes");
    fs::write(evidence.join("clippy.cid"), format!("{}\n", clippy_id()))
        .expect("clippy cid file writes");
    let log_path: PathBuf = tree.join("gate.log");
    fs::write(
        &log_path,
        format!(
            "Native wrapper verification evidence: {}\n",
            evidence.to_string_lossy()
        ),
    )
    .expect("fixture gate log writes");
    return log_path;
}

/// Normalize a memory kill line into the fixture's recorded shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line === NO_MEMORY_KILL ? { kind: 'no-kill' } : { kind: 'line', line }
/// ```
pub fn killed_line_to_json(line: &MemoryKillLine) -> Value {
    return match line {
        MemoryKillLine::NoKill => {
            json_object(vec![("kind", Value::String(String::from("no-kill")))])
        }
        MemoryKillLine::Line(text) => json_object(vec![
            ("kind", Value::String(String::from("line"))),
            ("line", Value::String(text.clone())),
        ]),
    };
}

/// The fixture container ID in the shape podman writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '3f2a9c1e'.repeat(8)
/// ```
pub fn container_id() -> String {
    return "3f2a9c1e".repeat(8);
}

/// The second fixture container ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '7b1d4e2f'.repeat(8)
/// ```
pub fn clippy_id() -> String {
    return "7b1d4e2f".repeat(8);
}

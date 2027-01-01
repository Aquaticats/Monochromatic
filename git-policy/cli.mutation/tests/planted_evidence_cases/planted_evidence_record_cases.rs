//! Replay the captured planted-controls record and sync cases.
//!
//! What:
//!  Checks digest and key ordering,
//!  passed record shape and field order,
//!  atomic writes,
//!  temporary cleanup and sync refusals.
//! Why:
//!  Records must stay byte-compatible and rejection paths must leave no partial file.

use crate::planted_evidence_support::{
    assert_json_matches,
    controls_of_value,
    error_value,
    fixture_cases,
    load_fixture,
    materialize,
    scratch,
    string_field,
    string_list,
};
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_record::{
    PLANTED_CONTROLS_RECORD_NAME,
    controls_key_of,
    planted_controls_digest,
    planted_controls_passed_record,
};
use git_policy_cli_mutation::planted_evidence_record_write::{
    SYNC_DEADLINE_MILLISECONDS,
    run_default_sync,
    sync_command_for,
    write_file_atomically_with_sync,
    write_planted_controls_record,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

/// Build a compact JSON text of a fixture value.
///
/// What:
///  Renders a serde JSON value compactly for ordered field comparison.
/// Why:
///  Expected record fields keep their TypeScript insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
fn compact_value(value: &Value) -> String {
    return serde_json::to_string(value).expect("value serializes compactly");
}

/// Build the ordered record value from one fixture input record.
///
/// What:
///  Reads known fields in the passed record insertion order.
/// Why:
///  The writer must preserve the record's field order in its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record as Record<string, unknown>
/// ```
fn record_js_value(record: &Value) -> JsValue {
    let object: &Map<String, Value> = match record.as_object() {
        Some(found) => found,
        None => return JsValue::object(JsObject::new()),
    };
    if object.is_empty() {
        return JsValue::object(JsObject::new());
    }
    let mut built: JsObject = JsObject::new();
    if let Some(flag) = object.get("plantedControls").and_then(Value::as_bool) {
        built.set("plantedControls".to_string(), JsValue::Bool(flag));
    }
    if let Some(image) = object.get("image").and_then(Value::as_str) {
        built.set("image".to_string(), JsValue::string(image));
    }
    if let Some(limits) = object.get("limits").and_then(Value::as_array) {
        let texts: Vec<String> = string_list(&Value::Array(limits.clone()));
        built.set("limits".to_string(), JsValue::strings(texts.as_slice()));
    }
    if let Some(controls) = object.get("controls").and_then(Value::as_array) {
        let texts: Vec<String> = string_list(&Value::Array(controls.clone()));
        built.set("controls".to_string(), JsValue::strings(texts.as_slice()));
    }
    if let Some(digest) = object.get("controlsSha256").and_then(Value::as_str) {
        built.set("controlsSha256".to_string(), JsValue::string(digest));
    }
    if let Some(harness) = object.get("harnessId").and_then(Value::as_str) {
        built.set("harnessId".to_string(), JsValue::string(harness));
    }
    return JsValue::object(built);
}

#[test]
fn record_constants_match_the_captured_values() {
    let fixture: Value = load_fixture("record");
    assert_eq!(
        fixture["constants"]["plantedControlsRecordName"],
        Value::String(PLANTED_CONTROLS_RECORD_NAME.to_string())
    );
    assert_eq!(
        fixture["constants"]["syncDeadlineMilliseconds"],
        Value::Number(serde_json::Number::from(SYNC_DEADLINE_MILLISECONDS))
    );
}

#[test]
fn record_fixture_matches_digest_key_shape_writer_and_sync_rejections() {
    let fixture: Value = load_fixture("record");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "record fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation.as_str() {
            "planted-controls-digest" => {
                let controls = controls_of_value(&input["controls"]);
                let actual: Value = Value::String(planted_controls_digest(controls.as_slice()));
                let empty_root: &Path = Path::new("");
                assert_json_matches(name.as_str(), empty_root, &actual, expected);
            }
            "controls-key" => {
                let controls = controls_of_value(&input["controls"]);
                let key = controls_key_of(controls.as_slice());
                let value = controls_key_value(&key);
                let empty_root: &Path = Path::new("");
                assert_json_matches(name.as_str(), empty_root, &value, expected);
            }
            "planted-controls-passed-record" => {
                let controls = controls_of_value(&input["controls"]);
                let limits: Vec<String> = string_list(&input["limits"]);
                let image: String = string_field(input, "image");
                let harness: String = string_field(input, "harness");
                let record: JsValue = planted_controls_passed_record(
                    image.as_str(),
                    limits.as_slice(),
                    controls.as_slice(),
                    harness.as_str(),
                );
                let expected_text: String = format!(
                    "{{\"plantedControls\":{},\"image\":{},\"limits\":{},\"controls\":{},\"controlsSha256\":{},\"harnessId\":{}}}",
                    compact_value(&expected["plantedControls"]),
                    compact_value(&expected["image"]),
                    compact_value(&expected["limits"]),
                    compact_value(&expected["controls"]),
                    compact_value(&expected["controlsSha256"]),
                    compact_value(&expected["harnessId"]),
                );
                assert_eq!(
                    stringify_compact(&record),
                    expected_text,
                    "case {name}: passed record field order or values differ"
                );
            }
            "write-planted-controls-record" => {
                let root = scratch("record-write-");
                materialize(root.path(), input);
                let evidence_relative: String = string_field(input, "evidence");
                let evidence: PathBuf = root.path().join(evidence_relative.as_str());
                let record: JsValue = record_js_value(&input["record"]);
                match write_planted_controls_record(evidence.as_path(), &record) {
                    Ok(path) => {
                        let text: String =
                            fs::read_to_string(path.as_path()).expect("written record is readable");
                        let mut actual: Map<String, Value> = Map::new();
                        actual.insert(
                            "path".to_string(),
                            Value::String(path.to_string_lossy().into_owned()),
                        );
                        actual.insert("text".to_string(), Value::String(text));
                        actual.insert(
                            "entries".to_string(),
                            listing_value(root.path(), "evidence"),
                        );
                        assert_json_matches(
                            name.as_str(),
                            root.path(),
                            &Value::Object(actual),
                            expected,
                        );
                    }
                    Err(error) => {
                        let mut actual: Map<String, Value> = Map::new();
                        actual.insert("error".to_string(), error_value(&error));
                        actual.insert("entries".to_string(), listing_value(root.path(), ""));
                        assert_json_matches(
                            name.as_str(),
                            root.path(),
                            &Value::Object(actual),
                            expected,
                        );
                    }
                }
            }
            "write-file-atomically" => {
                run_atomic_case(&name, input, expected);
            }
            other => panic!("record fixture operation {other} is not known"),
        }
    }
}

/// Build the fixture JSON shape of a controls key.
///
/// What:
///  Uses names from the key and digest text.
/// Why:
///  The captured key object has `sha256` and sorted `names`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { sha256: key.sha256, names: key.names }
/// ```
fn controls_key_value(
    key: &git_policy_cli_mutation::planted_evidence_record::ControlsKey
) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("sha256".to_string(), Value::String(key.sha256.clone()));
    let mut names: Vec<Value> = Vec::new();
    for name in key.names.iter() {
        names.push(Value::String(name.clone()));
    }
    object.insert("names".to_string(), Value::Array(names));
    return Value::Object(object);
}

/// Build a fixture listing value for one relative directory,
/// absent directory becoming an empty list.
///
/// What:
///  Converts the listing helper result to JSON.
/// Why:
///  Error and write cases record the entries left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readdir(dir)
/// ```
fn listing_value(
    root: &Path,
    relative: &str,
) -> Value {
    let names: Vec<String> =
        crate::planted_evidence_support::listing_or_absent(root, relative).unwrap_or_default();
    let mut items: Vec<Value> = Vec::new();
    for name in names.iter() {
        items.push(Value::String(name.clone()));
    }
    return Value::Array(items);
}

/// Run one captured atomic write case with its injected sync behavior.
///
/// What:
///  Materializes inputs,
///  records the sync callback arguments and compares the resulting file or refusal.
/// Why:
///  Makes the temporary path,
///  `--data --` arguments and cleanup observable without shell programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileAtomically({ file, text, runSync })
/// ```
fn run_atomic_case(
    name: &str,
    input: &Value,
    expected: &Value,
) {
    let root = scratch("record-atomic-");
    materialize(root.path(), input);
    let relative: String = string_field(input, "fileRelative");
    let file: PathBuf = root.path().join(relative.as_str());
    let text: String = string_field(input, "text");
    let sync_mode: String = string_field(input, "syncMode");
    let mut sync_path: Option<PathBuf> = None;
    let mut sync_deadline: Option<u64> = None;
    let result: Result<(), PlantedEvidenceError> = if sync_mode == "inspect" {
        let mut callback = |path: &Path, deadline: u64| {
            sync_path = Some(path.to_path_buf());
            sync_deadline = Some(deadline);
            return Ok(());
        };
        write_file_atomically_with_sync(file.as_path(), text.as_str(), &mut callback)
    } else {
        let detail: String = string_field(input, "syncDetail");
        let mut callback = |_path: &Path, _deadline: u64| {
            return Err(PlantedEvidenceError::verification(detail.clone()));
        };
        write_file_atomically_with_sync(file.as_path(), text.as_str(), &mut callback)
    };
    let mut actual: Map<String, Value> = Map::new();
    match result {
        Ok(()) => {
            let written: String =
                fs::read_to_string(file.as_path()).expect("atomic destination is readable");
            actual.insert(
                "entries".to_string(),
                listing_value(root.path(), parent_relative(relative.as_str()).as_str()),
            );
            actual.insert("text".to_string(), Value::String(written));
            if expected.get("invocation").is_some() {
                let captured_path: PathBuf =
                    sync_path.expect("sync callback received the temporary path");
                let deadline: u64 = sync_deadline.expect("sync callback received the deadline");
                let command = sync_command_for(captured_path.as_path());
                let program: String = command.get_program().to_string_lossy().into_owned();
                let mut args: Vec<Value> = Vec::new();
                for argument in command.get_args() {
                    args.push(Value::String(argument.to_string_lossy().into_owned()));
                }
                let mut invocation: Map<String, Value> = Map::new();
                invocation.insert("command".to_string(), Value::String(program));
                invocation.insert("args".to_string(), Value::Array(args));
                invocation.insert("capture".to_string(), Value::Bool(true));
                invocation.insert(
                    "deadlineMilliseconds".to_string(),
                    Value::Number(serde_json::Number::from(deadline)),
                );
                actual.insert("invocation".to_string(), Value::Object(invocation));
            }
        }
        Err(error) => {
            actual.insert("error".to_string(), error_value(&error));
            actual.insert(
                "entries".to_string(),
                listing_value(root.path(), parent_relative(relative.as_str()).as_str()),
            );
            if expected.get("priorText").is_some() {
                let prior: String =
                    fs::read_to_string(file.as_path()).expect("prior destination is readable");
                actual.insert("priorText".to_string(), Value::String(prior));
            }
        }
    }
    assert_json_matches(name, root.path(), &Value::Object(actual), expected);
}

/// Return the parent directory spelling of one relative fixture path.
///
/// What:
///  Splits at the last slash and leaves the text before it.
/// Why:
///  Fixture listings are relative to the disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative.slice(0, relative.lastIndexOf('/'))
/// ```
fn parent_relative(relative: &str) -> String {
    return match relative.rfind('/') {
        Some(position) => relative[..position].to_string(),
        None => String::new(),
    };
}

/// Selector naming which production-sync child scenario runs.
const SYNC_PROBE_SCENARIO: &str = "GIT_POLICY_MUTATION_SYNC_PROBE";
/// Selector naming the evidence path the production-sync child writes into.
const SYNC_PROBE_EVIDENCE: &str = "GIT_POLICY_MUTATION_SYNC_EVIDENCE";
/// Selector naming the file where the sync stand-in records its arguments.
const SYNC_PROBE_LOG: &str = "GIT_POLICY_MUTATION_SYNC_LOG";
/// Line the child prints only after its selected scenario passed.
const SYNC_PROBE_MARKER: &str = "GIT MUTATION SYNC PROBE RAN";
/// Exact nextest name of the child probe in this test binary.
const SYNC_CHILD_TEST: &str = "planted_evidence_record_cases::record_production_sync_child_probe";

/// Bound the stalled scenario hands the production sync.
///
/// What:
///  `u64` milliseconds,
///  the type the production bound has.
/// Why:
///  The stand-in sync never ends by itself,
///  so the test takes exactly as long as the bound,
///  and the minute the production writer allows would be waited out in every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STALLED_SYNC_BOUND_MILLISECONDS: number = 200;
/// ```
const STALLED_SYNC_BOUND_MILLISECONDS: u64 = 200;

/// Build the prior record a failed sync must leave untouched.
///
/// What:
///  Returns an ordered JSON object holding only `prior: true`.
/// Why:
///  The parent writes it before isolating `PATH` and compares its text afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { prior: true }
/// ```
fn sync_prior_record() -> JsValue {
    let mut object: JsObject = JsObject::new();
    object.set("prior".to_string(), JsValue::Bool(true));
    return JsValue::object(object);
}

/// Build the replacement record a failed sync must not publish.
///
/// What:
///  Returns an ordered JSON object holding only `replacement: true`.
/// Why:
///  The production writer is asked to replace the prior record through the isolated sync.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { replacement: true }
/// ```
fn sync_replacement_record() -> JsValue {
    let mut object: JsObject = JsObject::new();
    object.set("replacement".to_string(), JsValue::Bool(true));
    return JsValue::object(object);
}

/// Write one executable shell stand-in at a path.
///
/// What:
///  Writes the script text and sets mode `0700` explicitly.
/// Why:
///  A spawned command needs an executable file whose mode does not depend on the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(path, text, { mode: 0o700 })
/// ```
fn install_sync_stand_in(
    path: &Path,
    script: &str,
) {
    fs::write(path, script.as_bytes()).expect("sync stand-in is written");
    let mut permissions = fs::metadata(path)
        .expect("sync stand-in metadata reads")
        .permissions();
    permissions.set_mode(0o700);
    fs::set_permissions(path, permissions).expect("sync stand-in is executable");
}

/// Run the production-sync child probe with only one directory on `PATH`.
///
/// What:
///  Starts this test binary again with the selected scenario and evidence path.
/// Why:
///  A test must not change the process-wide `PATH` its sibling tests share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(currentExe, ['--exact', childTest], { env: { PATH: fakeBin, ... } })
/// ```
fn run_sync_probe(
    root: &Path,
    fake_bin: &Path,
    scenario: &str,
    evidence: &str,
    log: Option<&Path>,
) -> std::process::Output {
    let mut command: Command =
        Command::new(std::env::current_exe().expect("test executable path reads"));
    command.args(["--exact", SYNC_CHILD_TEST, "--nocapture"]);
    command.current_dir(root);
    command.env_clear();
    command.env("PATH", fake_bin);
    command.env(SYNC_PROBE_SCENARIO, scenario);
    command.env(SYNC_PROBE_EVIDENCE, evidence);
    if let Some(log_path) = log {
        command.env(SYNC_PROBE_LOG, log_path);
    }
    return command.output().expect("sync child probe starts");
}

/// Check that the selected child probe ran and passed.
///
/// What:
///  Asserts a zero exit status and the scenario marker in the child output.
/// Why:
///  A killed or filtered child must fail the parent rather than pass silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(result.status, 0); assert.match(result.stdout, marker)
/// ```
fn assert_sync_probe_passed(
    output: &std::process::Output,
    scenario: &str,
) {
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "sync probe {scenario} failed: stdout {stdout} stderr {stderr}"
    );
    let marker: String = format!("{SYNC_PROBE_MARKER}: {scenario}");
    assert!(
        stdout.contains(marker.as_str()) || stderr.contains(marker.as_str()),
        "sync probe {scenario} printed its marker: stdout {stdout} stderr {stderr}"
    );
}

/// Child body that exercises the production GNU coreutils sync against a sealed `PATH`.
#[test]
fn record_production_sync_child_probe() {
    let scenario: String = match std::env::var(SYNC_PROBE_SCENARIO) {
        Ok(found) => found,
        Err(_other) => return,
    };
    let evidence_text: String =
        std::env::var(SYNC_PROBE_EVIDENCE).expect("probe evidence path is set");
    let evidence = PathBuf::from(evidence_text.as_str());
    let record: JsValue = sync_replacement_record();
    match scenario.as_str() {
        "missing" | "status1" | "stalled" => {
            let target: PathBuf = evidence.join(PLANTED_CONTROLS_RECORD_NAME);
            let target_text: String = target.to_string_lossy().into_owned();
            let error: PlantedEvidenceError = if scenario == "stalled" {
                write_file_atomically_with_sync(
                    target.as_path(),
                    "{}\n",
                    &mut |temporary: &Path, given: u64| {
                        assert_eq!(
                            given, SYNC_DEADLINE_MILLISECONDS,
                            "the writer hands the sync the bound it documents"
                        );
                        return run_default_sync(temporary, STALLED_SYNC_BOUND_MILLISECONDS);
                    },
                )
                .expect_err("the stalled production sync fails the write")
            } else {
                write_planted_controls_record(evidence.as_path(), &record)
                    .expect_err("the production sync refusal fails the write")
            };
            assert_eq!(error.name(), "NativeVerificationError");
            let message: &str = error.message();
            assert!(
                message.contains(target_text.as_str()),
                "error names the record path in {message}"
            );
            assert!(
                message.contains("sync --data"),
                "error names the sync invocation in {message}"
            );
            match scenario.as_str() {
                "missing" => assert!(
                    message.contains("spawn sync ENOENT"),
                    "missing sync error names ENOENT in {message}"
                ),
                "status1" => assert!(
                    message.contains("status 1"),
                    "failing sync error names status 1 in {message}"
                ),
                "stalled" => {
                    let deadline: String =
                        format!("still running after {STALLED_SYNC_BOUND_MILLISECONDS} ms");
                    assert!(
                        message.contains(deadline.as_str()),
                        "stalled sync error names its deadline in {message}"
                    );
                }
                _other => unreachable!(),
            }
        }
        "hostile" => {
            let target: PathBuf = evidence.join(PLANTED_CONTROLS_RECORD_NAME);
            let returned: PathBuf = write_planted_controls_record(evidence.as_path(), &record)
                .expect("the production writer succeeds with the logging sync");
            assert_eq!(returned, target, "writer returns the joined record path");
            let log_text: String =
                std::env::var(SYNC_PROBE_LOG).expect("sync stand-in log path is set");
            let log_bytes: Vec<u8> = fs::read(Path::new(log_text.as_str()))
                .expect("the sync stand-in wrote its argument log");
            let mut words: Vec<String> = Vec::new();
            for part in log_bytes.split(|byte| return *byte == 0) {
                if part.is_empty() {
                    continue;
                }
                words.push(String::from_utf8(part.to_vec()).expect("sync argument is UTF-8"));
            }
            assert_eq!(
                words.len(),
                3,
                "sync receives one option pair and one operand: {words:?}"
            );
            assert_eq!(words[0], "--data");
            assert_eq!(words[1], "--");
            let target_text: String = target.to_string_lossy().into_owned();
            let expected_prefix: String = format!("{target_text}.");
            assert!(
                words[2].starts_with(expected_prefix.as_str()),
                "temporary operand starts with the target path: {}",
                words[2]
            );
            let entries: Vec<String> = crate::planted_evidence_support::listing_or_absent(
                Path::new("."),
                evidence_text.as_str(),
            )
            .unwrap_or_default();
            assert_eq!(
                entries,
                vec![String::from(PLANTED_CONTROLS_RECORD_NAME)],
                "only the record remains in the evidence directory"
            );
        }
        other => panic!("unknown sync probe scenario {other}"),
    }
    eprintln!("{SYNC_PROBE_MARKER}: {scenario}");
}

/// Check that production sync rejects a missing or failing command and keeps the prior record.
#[test]
fn record_production_sync_rejects_missing_and_failing_sync_and_keeps_prior_record() {
    for scenario in ["missing", "status1"] {
        let root = scratch("record-sync-refusal-");
        let evidence = root.path().join("evidence");
        fs::create_dir_all(evidence.as_path()).expect("evidence directory is made");
        let fake_bin = root.path().join("bin");
        fs::create_dir_all(fake_bin.as_path()).expect("fake PATH directory is made");
        let prior: JsValue = sync_prior_record();
        write_planted_controls_record(evidence.as_path(), &prior)
            .expect("the prior record writes with the available sync");
        let target: PathBuf = evidence.join(PLANTED_CONTROLS_RECORD_NAME);
        let prior_text: String =
            fs::read_to_string(target.as_path()).expect("prior record is readable");
        if scenario == "status1" {
            install_sync_stand_in(fake_bin.join("sync").as_path(), "#!/bin/sh\nexit 1\n");
        }
        let evidence_text: String = evidence.to_string_lossy().into_owned();
        let output: std::process::Output = run_sync_probe(
            root.path(),
            fake_bin.as_path(),
            scenario,
            evidence_text.as_str(),
            None,
        );
        assert_sync_probe_passed(&output, scenario);
        let entries: Vec<String> =
            crate::planted_evidence_support::listing_or_absent(root.path(), "evidence")
                .unwrap_or_default();
        assert_eq!(
            entries,
            vec![String::from(PLANTED_CONTROLS_RECORD_NAME)],
            "scenario {scenario}: only the prior record remains"
        );
        let after_text: String =
            fs::read_to_string(target.as_path()).expect("prior record stays readable");
        assert_eq!(
            after_text, prior_text,
            "scenario {scenario}: prior record text is unchanged"
        );
    }
}

/// Check that production sync stops a stalled command at its deadline and keeps the prior record.
#[test]
fn record_production_sync_stops_stalled_sync_at_deadline_and_keeps_prior_record() {
    let root = scratch("record-sync-stalled-");
    let evidence = root.path().join("evidence");
    fs::create_dir_all(evidence.as_path()).expect("evidence directory is made");
    let fake_bin = root.path().join("bin");
    fs::create_dir_all(fake_bin.as_path()).expect("fake PATH directory is made");
    let prior: JsValue = sync_prior_record();
    write_planted_controls_record(evidence.as_path(), &prior)
        .expect("the prior record writes with the available sync");
    let target: PathBuf = evidence.join(PLANTED_CONTROLS_RECORD_NAME);
    let prior_text: String =
        fs::read_to_string(target.as_path()).expect("prior record is readable");
    install_sync_stand_in(
        fake_bin.join("sync").as_path(),
        "#!/bin/sh\nexec /bin/sleep 300\n",
    );
    let evidence_text: String = evidence.to_string_lossy().into_owned();
    let output: std::process::Output = run_sync_probe(
        root.path(),
        fake_bin.as_path(),
        "stalled",
        evidence_text.as_str(),
        None,
    );
    assert_sync_probe_passed(&output, "stalled");
    let entries: Vec<String> =
        crate::planted_evidence_support::listing_or_absent(root.path(), "evidence")
            .unwrap_or_default();
    assert_eq!(
        entries,
        vec![String::from(PLANTED_CONTROLS_RECORD_NAME)],
        "only the prior record remains after a stalled sync"
    );
    let after_text: String =
        fs::read_to_string(target.as_path()).expect("prior record stays readable");
    assert_eq!(after_text, prior_text, "prior record text is unchanged");
}

/// Check that production sync passes one hostile temporary path after `--` and leaves only the record.
#[test]
fn record_production_sync_passes_hostile_path_after_double_dash_and_leaves_only_record() {
    let root = scratch("record-sync-hostile-");
    let evidence_relative: &str = "-evidence 'one' \"two\"\nnext";
    let evidence = root.path().join(evidence_relative);
    fs::create_dir_all(evidence.as_path()).expect("hostile evidence directory is made");
    let fake_bin = root.path().join("bin");
    fs::create_dir_all(fake_bin.as_path()).expect("fake PATH directory is made");
    install_sync_stand_in(
        fake_bin.join("sync").as_path(),
        "#!/bin/sh\nprintf '%s\\0' \"$@\" > \"$GIT_POLICY_MUTATION_SYNC_LOG\"\n",
    );
    let log = root.path().join("argv.log");
    let output: std::process::Output = run_sync_probe(
        root.path(),
        fake_bin.as_path(),
        "hostile",
        evidence_relative,
        Some(log.as_path()),
    );
    assert_sync_probe_passed(&output, "hostile");
    let entries: Vec<String> =
        crate::planted_evidence_support::listing_or_absent(root.path(), evidence_relative)
            .unwrap_or_default();
    assert_eq!(
        entries,
        vec![String::from(PLANTED_CONTROLS_RECORD_NAME)],
        "only the record remains in the hostile evidence directory"
    );
}

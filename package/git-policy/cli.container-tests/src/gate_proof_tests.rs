//! What:
//!  Controls for the gate proof fixtures in `fixtures/gate-verdicts/proof` and
//!  for the branches the captured cases do not distinguish.
//! Why:
//!  The fixtures are the durable oracle captured from the TypeScript reference;
//!  each test reads every case of its fixture and compares records,
//!  decisions and captured diagnostics with only the fixture's documented normalizations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-gate-proof.unit.test.ts plus the branch guards for the ported reader
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use serde_json::{
    Map,
    Value,
};

use crate::gate_proof::{
    CAMPAIGN_PREFIX,
    ExecutionLimits,
    GateProofError,
    container_limits_of,
    gate_passed_record,
    limits_at_least,
    passing_gate_evidence,
    read_gate_record,
};
use crate::gate_proof_evidence::passing_gate_evidence_into;
use crate::gate_proof_limits::container_limits_of_into;
use crate::gate_proof_records::read_gate_record_into;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;

/// Scratch under the package build directory,
/// never under `/tmp`.
fn scratch() -> tempfile::TempDir {
    let executable: PathBuf = std::env::current_exe().expect("the test executable path");
    let target: PathBuf = executable
        .ancestors()
        .nth(3)
        .expect("the build directory above the test executable")
        .to_path_buf();
    let root: PathBuf = target.join("test-scratch");
    fs::create_dir_all(&root).expect("make the test scratch root");
    return tempfile::tempdir_in(&root).expect("make a scratch directory");
}

/// Reads one committed fixture from the original package fixture path.
fn load_fixture(name: &str) -> Value {
    let text: &str = match name {
        "limits" => include_str!("../fixtures/gate-verdicts/proof/limits.json"),
        "read-gate-record" => {
            include_str!("../fixtures/gate-verdicts/proof/read-gate-record.json")
        }
        "passing-gate-evidence" => {
            include_str!("../fixtures/gate-verdicts/proof/passing-gate-evidence.json")
        }
        other => panic!("unknown fixture {other}"),
    };
    return serde_json::from_str(text).expect("the fixture is JSON");
}

/// Materializes the `files` map of one fixture input under `root`.
fn materialize_files(
    root: &Path,
    files: &Value,
) {
    let map = files.as_object().expect("fixture files is an object");
    for (relative, text_value) in map.iter() {
        let text: &str = text_value.as_str().expect("fixture file text is a string");
        let path: PathBuf = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make the fixture parent folder");
        }
        fs::write(&path, text).expect("write the fixture file");
    }
}

/// Reads the expected line list of one fixture expectation.
fn expected_lines(value: &Value) -> Vec<String> {
    let array = value.as_array().expect("expected lines is an array");
    let mut lines: Vec<String> = Vec::new();
    for item in array.iter() {
        lines.push(
            item.as_str()
                .expect("expected line is a string")
                .to_string(),
        );
    }
    return lines;
}

/// Turns captured output into lines,
/// applying only the fixture's `<root>` normalization.
fn actual_lines(
    output: &[u8],
    root: Option<&Path>,
) -> Vec<String> {
    let root_text: String = match root {
        Some(path) => path.to_string_lossy().into_owned(),
        None => String::new(),
    };
    let mut lines: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(output).lines() {
        if root_text.is_empty() {
            lines.push(line.to_string());
        } else {
            lines.push(line.replace(root_text.as_str(), "<root>"));
        }
    }
    return lines;
}

/// Compares captured output with a fixture expectation,
/// honoring its documented placeholders.
fn assert_expected_lines(
    output: &[u8],
    expected: &Value,
    root: Option<&Path>,
    sorted: bool,
    case_name: &str,
) {
    let mut actual: Vec<String> = actual_lines(output, root);
    let mut wanted: Vec<String> = expected_lines(expected);
    if sorted {
        actual.sort();
        wanted.sort();
    }
    assert_eq!(
        actual.len(),
        wanted.len(),
        "case {case_name}: actual lines {actual:?} do not have the expected count {wanted:?}"
    );
    for (actual_line, expected_line) in actual.iter().zip(wanted.iter()) {
        if let Some(prefix) = expected_line.strip_suffix("<runtime-error>") {
            assert!(
                actual_line.starts_with(prefix),
                "case {case_name}: line {actual_line:?} does not start with {prefix:?}"
            );
            assert!(
                actual_line.len() > prefix.len(),
                "case {case_name}: line {actual_line:?} has no runtime error text"
            );
        } else {
            assert_eq!(
                actual_line, expected_line,
                "case {case_name}: diagnostic line differs"
            );
        }
    }
}

/// Builds the Rust limit value from one fixture limit object.
fn execution_limits_of(value: &Value) -> ExecutionLimits {
    let object = value.as_object().expect("limits is an object");
    let memory: String = object
        .get("memory")
        .and_then(Value::as_str)
        .expect("limits memory is a string")
        .to_string();
    let pids_limit: u64 = object
        .get("pidsLimit")
        .and_then(Value::as_u64)
        .expect("limits pidsLimit is a whole number");
    return ExecutionLimits {
        memory,
        pids_limit,
    };
}

/// Builds the JSON fixture shape of one accepted limit record.
fn limits_to_accepted_value(limits: Option<ExecutionLimits>) -> Value {
    match limits {
        None => return Value::Array(Vec::new()),
        Some(limit) => {
            let mut object = serde_json::Map::new();
            object.insert("memory".to_string(), Value::String(limit.memory));
            object.insert(
                "pidsLimit".to_string(),
                Value::Number(serde_json::Number::from(limit.pids_limit)),
            );
            return Value::Array(vec![Value::Object(object)]);
        }
    }
}

/// Writes one passing gate evidence directory with the captured full argument list.
fn write_passing_gate(
    directory: &Path,
    image: &str,
) {
    fs::create_dir_all(directory).expect("make the gate evidence directory");
    let mut manifest_object = Map::new();
    manifest_object.insert("image".to_string(), Value::String(image.to_string()));
    manifest_object.insert(
        "limits".to_string(),
        Value::Array(
            vec![
                "--rm",
                "--init",
                "--network=none",
                "--memory=4g",
                "--cpus=4",
                "--pids-limit=1024",
                "--blkio-weight=10",
                "--cgroup-conf=io.weight=10",
            ]
            .into_iter()
            .map(Value::from)
            .collect(),
        ),
    );
    let manifest = Value::Object(manifest_object);
    let mut passed_object = Map::new();
    passed_object.insert("tests".to_string(), Value::Bool(true));
    passed_object.insert("clippy".to_string(), Value::Bool(true));
    passed_object.insert("image".to_string(), Value::String(image.to_string()));
    let passed = Value::Object(passed_object);
    fs::write(
        directory.join("manifest.json"),
        serde_json::to_string(&manifest).expect("serialize the manifest"),
    )
    .expect("write the manifest");
    fs::write(
        directory.join("passed.json"),
        serde_json::to_string(&passed).expect("serialize the passed record"),
    )
    .expect("write the passed record");
}

/// The campaign limits the captured proof cases use at least as large as the gate's.
fn campaign_limits() -> ExecutionLimits {
    return ExecutionLimits {
        memory: "4g".to_string(),
        pids_limit: 1024,
    };
}

#[test]
fn limits_fixture_matches_limit_reading_comparison_and_passed_record() {
    let fixture: Value = load_fixture("limits");
    let cases = fixture["cases"].as_array().expect("limits fixture cases");
    for case in cases.iter() {
        let name: &str = case["name"].as_str().expect("case name");
        let operation: &str = case["operation"].as_str().expect("case operation");
        let input = &case["input"];
        let expected = &case["expected"];
        if operation == "container-limits-of" {
            let mut stderr: Vec<u8> = Vec::new();
            let got = container_limits_of_into(&input["limits"], &mut stderr);
            let accepted: Value = limits_to_accepted_value(got);
            assert_eq!(
                &accepted, &expected["accepted"],
                "case {name}: accepted limits"
            );
            assert_eq!(
                &expected["stdout"],
                &Value::Array(Vec::new()),
                "case {name}: containerLimitsOf writes no stdout"
            );
            assert_expected_lines(&stderr, &expected["stderr"], None, true, name);
        } else if operation == "limits-at-least" {
            let campaign: ExecutionLimits = execution_limits_of(&input["campaign"]);
            let recorded: ExecutionLimits = execution_limits_of(&input["recorded"]);
            let outcome = limits_at_least(&campaign, &recorded);
            match expected.get("result").and_then(Value::as_bool) {
                Some(wanted) => match outcome {
                    Ok(value) => assert_eq!(value, wanted, "case {name}: comparison result"),
                    Err(error) => panic!("case {name}: unexpected refusal {error}"),
                },
                None => {
                    assert_eq!(
                        expected["kind"].as_str(),
                        Some("refused"),
                        "case {name}: refusal kind"
                    );
                    match outcome {
                        Ok(value) => panic!("case {name}: expected refusal, got {value}"),
                        Err(error) => {
                            assert_eq!(
                                Some(error.name()),
                                expected["errorName"].as_str(),
                                "case {name}: error name"
                            );
                            let expected_error_name: &str = expected["errorName"]
                                .as_str()
                                .expect("errorName is a string");
                            let expected_message: &str =
                                expected["message"].as_str().expect("message is a string");
                            assert_eq!(
                                error.to_string(),
                                format!("{expected_error_name}: {expected_message}"),
                                "case {name}: error message"
                            );
                        }
                    }
                }
            }
        } else if operation == "gate-passed-record" {
            let image: &str = input["image"].as_str().expect("image");
            let record = gate_passed_record(image);
            let produced: Value =
                serde_json::to_value(&record).expect("serialize the passed record");
            assert_eq!(
                &produced, &expected["record"],
                "case {name}: passed record fields"
            );
            assert_eq!(
                serde_json::to_string(&record).expect("serialize the passed record"),
                format!("{{\"tests\":true,\"clippy\":true,\"image\":\"{image}\"}}"),
                "case {name}: passed record field order"
            );
        } else {
            panic!("unknown limits fixture operation {operation}");
        }
    }
}

#[test]
fn read_gate_record_fixture_matches_record_and_rejection_oracles() {
    let fixture: Value = load_fixture("read-gate-record");
    let cases = fixture["cases"].as_array().expect("record fixture cases");
    for case in cases.iter() {
        let name: &str = case["name"].as_str().expect("case name");
        assert_eq!(
            case["operation"].as_str(),
            Some("read-gate-record"),
            "case {name}: operation"
        );
        let input = &case["input"];
        let expected = &case["expected"];
        let scratch_dir = scratch();
        let root: &Path = scratch_dir.path();
        materialize_files(root, &input["files"]);
        let record_path: PathBuf = root.join(
            input["recordPath"]
                .as_str()
                .expect("case recordPath is a string"),
        );
        let mut stderr: Vec<u8> = Vec::new();
        let got = read_gate_record_into(&record_path, &mut stderr);
        let actual_record: Value = match got {
            Some(record) => Value::Object(record),
            None => Value::Null,
        };
        assert_eq!(
            actual_record, expected["record"],
            "case {name}: parsed record"
        );
        assert_eq!(
            &expected["stdout"],
            &Value::Array(Vec::new()),
            "case {name}: no stdout"
        );
        assert_expected_lines(&stderr, &expected["stderr"], Some(root), false, name);
    }
}

#[test]
fn passing_gate_evidence_fixture_matches_acceptance_and_refusal_oracles() {
    let fixture: Value = load_fixture("passing-gate-evidence");
    let cases = fixture["cases"].as_array().expect("evidence fixture cases");
    for case in cases.iter() {
        let name: &str = case["name"].as_str().expect("case name");
        assert_eq!(
            case["operation"].as_str(),
            Some("passing-gate-evidence"),
            "case {name}: operation"
        );
        let input = &case["input"];
        let expected = &case["expected"];
        let scratch_dir = scratch();
        let root: &Path = scratch_dir.path();
        materialize_files(root, &input["files"]);
        let evidence_root: PathBuf = match input.get("evidenceRoot").and_then(Value::as_str) {
            Some(relative) => root.join(relative),
            None => root.to_path_buf(),
        };
        let image: &str = input["image"].as_str().expect("case image");
        let limits: ExecutionLimits = execution_limits_of(&input["limits"]);
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let outcome =
            passing_gate_evidence_into(&evidence_root, image, &limits, &mut stdout, &mut stderr);
        let proved: Option<PathBuf> = match outcome {
            Ok(value) => value,
            Err(error) => panic!("case {name}: unexpected query error {error}"),
        };
        match (proved, expected["provedDirectory"].as_str()) {
            (Some(path), Some(directory)) => assert_eq!(
                path,
                evidence_root.join(directory),
                "case {name}: proved directory"
            ),
            (None, None) => {}
            (Some(path), None) => panic!("case {name}: expected no proof, got {}", path.display()),
            (None, Some(directory)) => panic!("case {name}: expected proof {directory}"),
        }
        assert_expected_lines(&stdout, &expected["stdout"], Some(root), true, name);
        assert_expected_lines(&stderr, &expected["stderr"], Some(root), true, name);
    }
}

#[test]
fn only_gate_directories_are_considered_and_campaign_directories_are_ignored() {
    let scratch_dir = scratch();
    let root: &Path = scratch_dir.path();
    let image: String = "a".repeat(64);
    let limits: ExecutionLimits = campaign_limits();
    write_passing_gate(&root.join("native-mutation-aaa"), image.as_str());
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let only_campaign =
        passing_gate_evidence_into(root, image.as_str(), &limits, &mut stdout, &mut stderr)
            .expect("the evidence root is readable");
    assert_eq!(
        only_campaign, None,
        "a campaign directory is not gate evidence"
    );
    write_passing_gate(&root.join("native-z-run"), image.as_str());
    let proved =
        passing_gate_evidence_into(root, image.as_str(), &limits, &mut stdout, &mut stderr)
            .expect("the evidence root is readable");
    assert_eq!(
        proved,
        Some(root.join("native-z-run")),
        "the gate directory wins over the earlier-sorting campaign name"
    );
    assert!(stdout.is_empty(), "no refusal line was printed");
    assert!(stderr.is_empty(), "no diagnostic line was printed");
}

#[test]
fn evidence_root_that_is_a_file_rejects_the_query() {
    let scratch_dir = scratch();
    let file_path: PathBuf = scratch_dir.path().join("not-a-directory");
    fs::write(&file_path, "x").expect("write a file at the evidence root");
    let image: String = "a".repeat(64);
    let limits: ExecutionLimits = campaign_limits();
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let outcome = passing_gate_evidence_into(
        &file_path,
        image.as_str(),
        &limits,
        &mut stdout,
        &mut stderr,
    );
    assert!(
        matches!(outcome, Err(GateProofError::EvidenceRoot { .. })),
        "a non-directory evidence root is an evidence root error"
    );
}

#[test]
fn unparseable_campaign_memory_rejects_the_evidence_query() {
    let scratch_dir = scratch();
    let root: &Path = scratch_dir.path();
    let image: String = "a".repeat(64);
    write_passing_gate(&root.join("native-passed"), image.as_str());
    let limits = ExecutionLimits {
        memory: "lots".to_string(),
        pids_limit: 1024,
    };
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let outcome =
        passing_gate_evidence_into(root, image.as_str(), &limits, &mut stdout, &mut stderr);
    match outcome {
        Err(GateProofError::ContainerLimits {
            error,
        }) => {
            assert_eq!(error.name(), "CargoMutantsToolingError");
            assert_eq!(
                error.to_string(),
                "CargoMutantsToolingError: lots is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
            );
        }
        other => panic!("expected a container limits refusal, got {other:?}"),
    }
    assert!(stdout.is_empty());
    assert!(stderr.is_empty());
}

#[test]
fn later_gate_directories_are_read_even_after_an_earlier_proof() {
    let scratch_dir = scratch();
    let root: &Path = scratch_dir.path();
    let image: String = "a".repeat(64);
    write_passing_gate(&root.join("native-a-passed"), image.as_str());
    let later: PathBuf = root.join("native-b-torn");
    fs::create_dir_all(&later).expect("make the torn directory");
    fs::write(later.join("manifest.json"), "{\"image\": \"x").expect("write manifest");
    fs::write(later.join("passed.json"), "{\"tests\": true").expect("write passed");
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let props = campaign_limits();
    let proved = passing_gate_evidence_into(root, image.as_str(), &props, &mut stdout, &mut stderr)
        .expect("the evidence root is readable");
    assert_eq!(proved, Some(root.join("native-a-passed")));
    let diagnostic: String = String::from_utf8(stderr).expect("diagnostic is UTF-8");
    assert!(
        diagnostic.starts_with("Evidence record "),
        "the later torn record is read and reported: {diagnostic:?}"
    );
    assert!(diagnostic.contains("is not usable as proof:"));
}

#[test]
fn process_limit_parsing_follows_javascript_number_conversion() {
    let cases: [(&str, Option<u64>, bool); 12] = [
        (" 512", Some(512), false),
        ("512.0", Some(512), false),
        ("1e3", Some(1000), false),
        ("0x200", Some(512), false),
        ("0b1000000000", Some(512), false),
        ("0o2000", Some(1024), false),
        ("-1", None, true),
        ("0", None, true),
        ("many", None, false),
        ("", None, false),
        ("Infinity", None, false),
        ("5 12", None, false),
    ];
    for (text, wanted, diagnostic_expected) in cases {
        let limits = Value::Array(vec![
            Value::String("--memory=2g".to_string()),
            Value::String(format!("--pids-limit={text}")),
        ]);
        let mut stderr: Vec<u8> = Vec::new();
        let got = container_limits_of_into(&limits, &mut stderr);
        match wanted {
            Some(pids_limit) => {
                let record = got.expect("the process bound is accepted");
                assert_eq!(record.pids_limit, pids_limit, "pids text {text:?}");
                assert!(stderr.is_empty(), "accepted bound {text:?} prints nothing");
            }
            None => {
                assert!(got.is_none(), "pids text {text:?} is refused");
                assert_eq!(
                    !stderr.is_empty(),
                    diagnostic_expected,
                    "pids text {text:?} diagnostic presence"
                );
            }
        }
    }
}

#[test]
fn memory_size_units_and_leading_zero_rules_match_the_reference() {
    assert_eq!(memory_bytes("1b").expect("1b bytes"), 1u64);
    assert_eq!(memory_bytes("2k").expect("2k bytes"), 2_048u64);
    assert_eq!(memory_bytes("3m").expect("3m bytes"), 3u64 * 1_048_576);
    assert_eq!(memory_bytes("4g").expect("4g bytes"), 4u64 * 1_073_741_824);
    assert_eq!(memory_bytes("512").expect("512 bytes"), 512u64);
    let bad_sizes: [&str; 5] = ["0", "01g", "1.5g", "lots", ""];
    for bad in bad_sizes {
        match memory_bytes(bad) {
            Ok(value) => panic!("memory size {bad:?} must be refused, got {value}"),
            Err(error) => {
                assert_eq!(error.name(), "CargoMutantsToolingError");
                assert_eq!(
                    error.to_string(),
                    format!(
                        "CargoMutantsToolingError: {bad} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
                    )
                );
            }
        }
    }
}

#[test]
fn read_gate_record_reports_a_non_missing_read_error_and_mentions_the_path() {
    let scratch_dir = scratch();
    let directory: PathBuf = scratch_dir.path().join("e").join("passed.json");
    fs::create_dir_all(&directory).expect("make a directory at the record path");
    let mut stderr: Vec<u8> = Vec::new();
    let got = read_gate_record_into(&directory, &mut stderr);
    assert_eq!(got, None, "a directory is not a JSON record");
    let diagnostic: String = String::from_utf8(stderr).expect("diagnostic is UTF-8");
    assert!(
        diagnostic.starts_with(
            format!(
                "Evidence record {} is not usable as proof: ",
                directory.display()
            )
            .as_str()
        ),
        "diagnostic names the path: {diagnostic:?}"
    );
}

#[test]
fn public_api_wrappers_match_the_ported_contract() {
    let image: String = "a".repeat(64);
    let limits = ExecutionLimits {
        memory: "4g".to_string(),
        pids_limit: 1024,
    };
    let parsed = container_limits_of(&Value::Array(vec![
        Value::String("--memory=4g".to_string()),
        Value::String("--pids-limit=1024".to_string()),
    ]));
    assert_eq!(parsed, Some(limits.clone()));
    assert_eq!(limits_at_least(&limits, &limits), Ok(true));
    let record = gate_passed_record(image.as_str());
    assert!(record.tests);
    assert!(record.clippy);
    assert_eq!(record.image, image);
    let scratch_dir = scratch();
    let file: PathBuf = scratch_dir.path().join("passed.json");
    fs::write(
        &file,
        serde_json::to_string(&record).expect("serialize the passed record"),
    )
    .expect("write the passed record");
    let read = read_gate_record(&file).expect("the record reads");
    assert_eq!(
        read.get("image").and_then(Value::as_str),
        Some(image.as_str())
    );
    assert_eq!(read.get("tests").and_then(Value::as_bool), Some(true));
    assert_eq!(read.get("clippy").and_then(Value::as_bool), Some(true));
    let empty_root: PathBuf = scratch_dir.path().join("empty");
    fs::create_dir_all(&empty_root).expect("make the empty evidence root");
    let proved = passing_gate_evidence(&empty_root, image.as_str(), &limits)
        .expect("the empty evidence root is readable");
    assert_eq!(proved, None);
    assert_eq!(CAMPAIGN_PREFIX, "native-mutation-");
    let refusal = GateProofError::ContainerLimits {
        error: memory_bytes("0").expect_err("zero is refused"),
    };
    assert_eq!(
        refusal.to_string(),
        "CargoMutantsToolingError: 0 is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
    );
}

/// What:
///  `overflowing_memory_size_is_refused_when_comparing_limits` checks that a memory size whose
///  byte product does not fit `u64` is refused when comparing campaign limits with recorded limits.
/// Why:
///  The kept memory-size reader refuses what does not fit,
///  so a caller must not compare an overflowing size as a floating-point number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overflowing = `${BigInt(2 ** 64 - 1)}g`;
/// expect(() => limitsAtLeast({ memory: overflowing, pidsLimit: 1024 }, recorded)).toThrow();
/// ```
#[test]
fn overflowing_memory_size_is_refused_when_comparing_limits() {
    let overflowing_memory_size: String = format!("{}g", u64::MAX);
    let campaign = ExecutionLimits {
        memory: overflowing_memory_size.clone(),
        pids_limit: 1024,
    };
    let recorded = campaign_limits();
    let outcome = limits_at_least(&campaign, &recorded);
    let error = outcome.expect_err("a size whose unit product overflows u64 is refused");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert_eq!(
        error.to_string(),
        format!(
            "CargoMutantsToolingError: {overflowing_memory_size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
        )
    );
}

/// What:
///  `overflowing_recorded_memory_is_refused` checks that a manifest whose recorded memory size
///  overflows `u64` is refused with a diagnostic naming the reader's error.
/// Why:
///  A recorded limit that cannot be turned into bytes cannot establish the bounds the gate ran under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = [`--memory=${2 ** 64 - 1}g`, '--pids-limit=1024'];
/// expect(containerLimitsOf(args)).toBeUndefined();
/// ```
#[test]
fn overflowing_recorded_memory_is_refused() {
    let overflowing_memory_size: String = format!("{}g", u64::MAX);
    let limits = Value::Array(vec![
        Value::String(format!("--memory={overflowing_memory_size}")),
        Value::String("--pids-limit=1024".to_string()),
    ]);
    let mut stderr: Vec<u8> = Vec::new();
    let got = container_limits_of_into(&limits, &mut stderr);
    assert!(
        got.is_none(),
        "an overflowing recorded memory size must be refused"
    );
    let diagnostic: String = String::from_utf8(stderr).expect("diagnostic is UTF-8");
    assert!(diagnostic.contains("CargoMutantsToolingError"));
    assert!(diagnostic.contains(overflowing_memory_size.as_str()));
}

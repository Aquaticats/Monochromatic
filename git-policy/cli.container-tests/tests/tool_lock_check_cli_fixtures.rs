//! What:
//!  Fixture tests for the tool lock check command line,
//!  its report lines and its recorded cargo invocations.
//! Why:
//!  The committed corpus freezes the deployed TypeScript behavior,
//!  including rejected command lines,
//!  per-manifest refresh,
//!  start failures and signal-ended cargo.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-lock-check.unit.test.ts cases run through node bin/native-lock-check.ts
//! ```

use monochromatic_empty_home as _;

/// Import the shared supervisor layer for the metadata deadline control.
use git_policy_cli_container_tests::gate_checks_command::DefaultGateCommandLayer;
/// Import the metadata query seam and its outcome record.
use git_policy_cli_container_tests::tool_lock_check_command::{
    CargoMetadataOutcome,
    cargo_metadata_with,
};
/// Import JSON values for the captured fixture records.
use serde_json::Value;
/// Import filesystem helpers for the disposable fixture materialization.
use std::fs::{
    create_dir_all,
    read_to_string,
};
/// Import path types for fixture and program locations.
use std::path::{
    Path,
    PathBuf,
};
/// Import process command construction for the real binary runs.
use std::process::Command;

/// What:
///  The committed fixture folder of this group.
/// Why:
///  Every case reads its inputs and expected outputs from one corpus root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureRoot = join(import.meta.dirname, '../fixtures/tool-lock-check');
/// ```
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/tool-lock-check");
}

/// What:
///  Creates one fresh directory under the crate's target folder.
/// Why:
///  State-changing checks use a disposable folder and never the repository tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = await mkdtemp(join(target, prefix));
/// ```
fn make_scratch(prefix: &str) -> tempfile::TempDir {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    create_dir_all(&target).expect("target folder exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&target)
        .expect("scratch folder is created");
}

/// What:
///  Replaces every `<fixture>` placeholder with the disposable root.
/// Why:
///  The committed corpus records paths relative to a fixture root that lives elsewhere on each run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('<fixture>', root);
/// ```
fn with_root(
    text: &str,
    root: &str,
) -> String {
    return text.replace("<fixture>", root);
}

/// What:
///  The text array of one JSON array field.
/// Why:
///  Command arguments and invocation arguments are both string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringsOf(value: unknown): string[] { return value.map(String); }
/// ```
fn strings_of(value: &Value) -> Vec<String> {
    let Some(items) = value.as_array() else {
        panic!("expected a JSON string array");
    };
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(item.as_str().expect("array item is a string").to_string());
    }
    return strings;
}

/// What:
///  Materializes one CLI case's tree and stand-in cargo program.
/// Why:
///  Each run checks a fresh disposable checkout,
///  stand-in PATH and invocation log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(join(fixtureRoot, directory), { recursive: true });
/// await copyFile(join(fixtureRootRecord, file.from), join(fixtureRoot, file.to));
/// await symlink(standInBinary, join(programDir, 'cargo'));
/// ```
fn materialize_case(
    case: &Value,
    case_root: &Path,
) -> (PathBuf, PathBuf) {
    let fixture: PathBuf = case_root.join("fixture");
    create_dir_all(&fixture).expect("fixture root exists");
    for directory in strings_of(case.get("directories").expect("case holds directories")) {
        create_dir_all(fixture.join(directory)).expect("case directory exists");
    }
    if let Some(files) = case.get("files").and_then(Value::as_array) {
        for file in files {
            let from: &str = file
                .get("from")
                .and_then(Value::as_str)
                .expect("file source is text");
            let to: &str = file
                .get("to")
                .and_then(Value::as_str)
                .expect("file destination is text");
            let destination: PathBuf = fixture.join(to);
            if let Some(parent) = destination.parent() {
                create_dir_all(parent).expect("fixture file parent exists");
            }
            std::fs::copy(fixture_root().join(from), destination)
                .expect("fixture source file copies");
        }
    }
    let program_dir: PathBuf = case_root.join("path");
    create_dir_all(&program_dir).expect("stand-in program folder exists");
    let cargo: &Value = case.get("cargo").expect("case holds cargo setup");
    let mode: &str = cargo
        .get("mode")
        .and_then(Value::as_str)
        .expect("cargo mode is text");
    if mode == "standin" {
        let outcomes: &Value = cargo.get("outcomes").expect("cargo outcomes exist");
        std::fs::write(
            program_dir.join("outcomes.json"),
            serde_json::to_vec(outcomes).expect("cargo outcomes serialize"),
        )
        .expect("cargo outcomes file writes");
        std::os::unix::fs::symlink(
            env!("CARGO_BIN_EXE_tool_lock_check_cargo_stand_in"),
            program_dir.join("cargo"),
        )
        .expect("stand-in cargo link exists");
    }
    return (fixture, program_dir);
}

/// What:
///  Normalizes a fixture root path in one captured text.
/// Why:
///  The committed expectations replace the disposable root with `<fixture>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(fixtureRoot, '<fixture>');
/// ```
fn normalized_text(
    text: &str,
    root: &str,
) -> String {
    return text.replace(root, "<fixture>");
}

/// What:
///  Reads the recorded invocations of one case as normalized JSON.
/// Why:
///  The assertion compares argument arrays and working directories with the captured calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const invocations = lines.map((line) => JSON.parse(line.replaceAll(root, '<fixture>')));
/// ```
fn normalized_invocations(
    program_dir: &Path,
    root: &str,
) -> Value {
    let path: PathBuf = program_dir.join("invocations.jsonl");
    if !path.exists() {
        return Value::Array(Vec::new());
    }
    let text: String = read_to_string(path).expect("invocation log is readable");
    let mut invocations: Vec<Value> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let mut invocation: Value = serde_json::from_str(line).expect("invocation line is JSON");
        if let Some(object) = invocation.as_object_mut()
            && let Some(cwd) = object.get_mut("cwd")
            && let Some(cwd_text) = cwd.as_str()
        {
            *cwd = Value::from(normalized_text(cwd_text, root));
        }
        invocations.push(invocation);
    }
    return Value::Array(invocations);
}

/// What:
///  Runs the recorded tool lock check binary for one captured case.
/// Why:
///  The process contract compares exit status,
///  both output streams and the cargo calls the stand-in recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(process.execPath, ['native-lock-check.ts', ...args], { cwd, env: { PATH: programs } });
/// ```
fn run_case(
    case: &Value,
    case_root: &Path,
) {
    let id: &str = case
        .get("id")
        .and_then(Value::as_str)
        .expect("case holds an id");
    let (fixture, program_dir) = materialize_case(case, case_root);
    let root_text: String = fixture.to_string_lossy().into_owned();
    let arguments: Vec<String> = strings_of(case.get("args").expect("case holds args"))
        .iter()
        .map(|argument| -> String {
            return with_root(argument.as_str(), root_text.as_str());
        })
        .collect();
    let working_directory_template: &str = case
        .get("workingDirectory")
        .and_then(Value::as_str)
        .unwrap_or("<fixture>");
    let working_directory: PathBuf =
        PathBuf::from(with_root(working_directory_template, root_text.as_str()));
    let output: std::process::Output = Command::new(env!("CARGO_BIN_EXE_check_tool_locks"))
        .args(arguments.as_slice())
        .current_dir(working_directory)
        .env_clear()
        .env("PATH", program_dir.as_os_str())
        .env("TOOL_LOCK_CHECK_STAND_IN_DIR", program_dir.as_os_str())
        .output()
        .expect("tool lock check binary runs");
    let expected: &Value = case.get("expected").expect("case holds expected output");
    let status: i32 = output.status.code().unwrap_or(-1);
    assert_eq!(
        i64::from(status),
        expected["status"]
            .as_i64()
            .expect("expected status is a number"),
        "{id}: exit status"
    );
    let stdout: String = normalized_text(
        String::from_utf8_lossy(&output.stdout).as_ref(),
        root_text.as_str(),
    );
    let original: &str = expected["stdout"]
        .as_str()
        .expect("expected stdout is text");
    // TypeScript lost the operating system's reason in these reports.
    // Keep its recorded lines intact and require just the missing detail on the failed one.
    let expected_stdout: String = if let Some(directory) = match id {
        "reports-start-failure-for-missing-directory" => Some("missingdir"),
        "reports-start-failure-when-cargo-is-absent" => Some("a"),
        _ => None,
    } {
        let problem: std::io::Error =
            std::fs::metadata(fixture.join("missingdir")).expect_err("missing directory control");
        let detail: String = format!(
            "Could not run cargo metadata in <fixture>/repo/{directory} ({problem}). Check the directory and cargo on PATH."
        );
        original.replace(
            &format!("-1 {directory} \n"),
            &format!("-1 {directory} {detail}\n"),
        )
    } else {
        original.to_owned()
    };
    assert_eq!(stdout, expected_stdout, "{id}: stdout");
    let stderr: String = normalized_text(
        String::from_utf8_lossy(&output.stderr).as_ref(),
        root_text.as_str(),
    );
    assert_eq!(
        stderr,
        expected["stderr"]
            .as_str()
            .expect("expected stderr is text"),
        "{id}: stderr"
    );
    let invocations: Value = normalized_invocations(program_dir.as_path(), root_text.as_str());
    assert_eq!(
        &invocations, &expected["invocations"],
        "{id}: cargo invocations"
    );
}

/// Matches every captured command-line case.
#[test]
fn cli_cases_match_captured_status_streams_and_invocations() {
    let bytes: Vec<u8> =
        std::fs::read(fixture_root().join("cli-cases.json")).expect("CLI fixture is readable");
    let fixture: Value = serde_json::from_slice(&bytes).expect("CLI fixture is JSON");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("CLI fixture holds a cases array");
    };
    let scratch: tempfile::TempDir = make_scratch("tool-lock-check-cli-");
    for case in cases {
        let id: &str = case
            .get("id")
            .and_then(Value::as_str)
            .expect("case holds an id");
        let case_root: PathBuf = scratch.path().join(id);
        create_dir_all(&case_root).expect("case root exists");
        run_case(case, case_root.as_path());
    }
}

/// Checks the deadline sentence and status of a timed-out cargo metadata query.
#[test]
fn metadata_deadline_reports_the_deadline_sentence() {
    let scratch: tempfile::TempDir = make_scratch("tool-lock-check-deadline-");
    let program_dir: PathBuf = scratch.path().join("path");
    create_dir_all(&program_dir).expect("stand-in program folder exists");
    let mut outcome: serde_json::Map<String, Value> = serde_json::Map::new();
    outcome.insert(String::from("sleepMilliseconds"), Value::from(5_000));
    outcome.insert(String::from("status"), Value::from(0));
    outcome.insert(String::from("stdout"), Value::from("{\"packages\":[]}\n"));
    outcome.insert(String::from("stderr"), Value::from(""));
    let outcomes: Value = Value::Array(vec![Value::Object(outcome)]);
    std::fs::write(
        program_dir.join("outcomes.json"),
        serde_json::to_vec(&outcomes).expect("deadline outcomes serialize"),
    )
    .expect("deadline outcomes file writes");
    let program: PathBuf = program_dir.join("cargo");
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_tool_lock_check_cargo_stand_in"),
        program.as_path(),
    )
    .expect("deadline stand-in link exists");
    let working_directory: PathBuf = scratch.path().join("cwd");
    create_dir_all(&working_directory).expect("working directory exists");
    let program_text: String = program.to_string_lossy().into_owned();
    let layer: DefaultGateCommandLayer = DefaultGateCommandLayer;
    let result: CargoMetadataOutcome = cargo_metadata_with(
        working_directory.as_path(),
        true,
        program_text.as_str(),
        200,
        &layer,
    );
    assert_eq!(result.status, -1);
    assert_eq!(result.detail, "the run was still going at its deadline");
}

/// A Pants invocation with no checkout argument must find the same paths as the recorded list.
#[test]
fn lock_task_starts_in_the_checkout_containing_the_listed_manifests() {
    // The formatter puts each item of a long list on its own line; this puts the list back on one.
    let build: String = include_str!("../../cli/BUILD")
        .replace(",\n    ]", "]")
        .replace("\n    ]", "]")
        .replace("\n        \"", " \"")
        .replace("\n        '", " '");
    let task: &str = build
        .split_once("name=\"native.lock.check\",")
        .expect("lock check task")
        .1
        .split_once("\n)")
        .expect("end of the task")
        .0;
    assert!(
        task.lines()
            .any(|line| return line.trim() == "workdir=\"/\","),
        "{task}"
    );
    assert!(
        task.contains("\"--manifest-path\", \"package/git-policy/cli.container-tests/Cargo.toml\""),
        "{task}"
    );
    assert!(task.contains("\"--bin\", \"check_tool_locks\""), "{task}");
}

/// A missing manifest must explain its failure and leave the next cargo invocation intact.
#[test]
fn lock_check_names_the_failed_directory_then_checks_the_next_manifest() {
    let scratch: tempfile::TempDir = make_scratch("tool-lock-check-recovery-");
    let missing: &str = "absent";
    let control: Value = serde_json::from_str(
        r#"{
            "directories": ["ready"],
            "cargo": {"mode": "standin", "outcomes": [{"status": 0, "stdout": "", "stderr": ""}]}
        }"#,
    )
    .expect("working cargo directory");
    let ready: &str = control["directories"][0]
        .as_str()
        .expect("working directory name");
    let (fixture, program_dir) = materialize_case(&control, scratch.path());
    let output: std::process::Output = Command::new(env!("CARGO_BIN_EXE_check_tool_locks"))
        .args([missing, ready])
        .current_dir(&fixture)
        .env_clear()
        .env("PATH", &program_dir)
        .env("TOOL_LOCK_CHECK_STAND_IN_DIR", &program_dir)
        .output()
        .expect("lock check binary runs");
    let report: String = String::from_utf8(output.stdout).expect("text report");
    assert_eq!(output.status.code(), Some(1), "{report}");
    assert!(report.ends_with(&format!("\n0 {ready} \n")), "{report}");
    assert!(report.contains("cargo metadata"), "{report}");
    assert!(
        report.contains(fixture.join(missing).to_str().expect("test path")),
        "{report}"
    );
    assert!(report.contains("PATH"), "{report}");
}

//! What:
//!  Captured-fixture controls for the marker and optional text helpers.
//! Why:
//!  The TypeScript cases pin missing paths,
//!  optional text,
//!  wait order,
//!  a marker written while a process runs and rejected filesystem paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // marker_cases.json rows through pathExists, readOptionalText and waitForMarker
//! ```

use monochromatic_empty_home as _;

/// Import the marker fixture helpers.
/// What:
///     Materialization,
///     normalization,
///     fixture reading and the runner lock live in the support module.
/// Why:
///     Every marker case uses the same disposable root and comparison helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './concurrent_process_marker_support/mod.rs';
/// ```
mod concurrent_process_marker_support;

/// Import the public marker helpers under test.
/// What:
///     `MarkerWait`,
/// `path_exists`,
/// `read_optional_text`,
/// `wait_for_marker` and `start_process`.
/// Why:
///     The captured rows call exactly these boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathExists, readOptionalText, waitForMarker } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_process::{
    CommandSpec,
    MarkerWait,
    kill_active_groups,
    path_exists,
    read_optional_text,
    start_process,
    wait_for_marker,
};

/// Import the support helpers used by the marker controls.
/// What:
///     The support module builds roots,
///     normalizes error text and compares words.
/// Why:
///     Marker paths and error messages share one normalization rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fresh_root, helper_binary, lock_runner, marker_fixture, normalize_text, spec_from_input } from './concurrent_process_marker_support/mod.rs';
/// ```
use self::concurrent_process_marker_support::{
    fresh_root,
    helper_binary,
    lock_runner,
    marker_fixture,
    materialize,
    normalize_text,
    spec_from_input,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  Materialize the marker filesystem used by the captured rows.
/// Why:
///  The captures cover missing paths,
///  present text,
///  invalid bytes,
///  a directory and a path below a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(present, 'present-text\n'); await writeFile(invalid, Buffer.from([...]));
/// ```
fn prepare_markers(root: &Path) {
    let markers: PathBuf = root.join("markers");
    fs::create_dir_all(markers.join("directory").as_path()).expect("the marker directory is made");
    fs::write(markers.join("present"), "present-text\n").expect("present marker is written");
    fs::write(
        markers.join("invalid-utf8"),
        [0x62_u8, 0x61, 0x64, 0xff, 0x0a],
    )
    .expect("invalid UTF-8 marker is written");
    fs::write(markers.join("file"), "x").expect("file marker is written");
}

/// What:
///  Run one captured marker row and assert its expected value or error message.
/// Why:
///  The rows map one to one onto the TypeScript cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (row.name) { case 'path-exists-missing': ...; }
/// ```
async fn run_marker_case(
    case: &Value,
    root: &Path,
    program: &Path,
) -> Result<(), String> {
    let case_name: &str = case["name"]
        .as_str()
        .expect("the marker case name is a string");
    let expected: &Value = &case["expected"];
    let markers: PathBuf = root.join("markers");
    let result_word: Option<&str> = match case_name {
        "path-exists-missing" => {
            let exists: bool = path_exists(markers.join("missing").as_path())?;
            assert_eq!(
                exists,
                expected
                    .as_bool()
                    .expect("the expected existence is a boolean"),
                "case {case_name} existence"
            );
            None
        }
        "path-exists-present" => {
            let exists: bool = path_exists(markers.join("present").as_path())?;
            assert_eq!(
                exists,
                expected
                    .as_bool()
                    .expect("the expected existence is a boolean"),
                "case {case_name} existence"
            );
            None
        }
        "read-optional-text-missing-is-empty" => {
            let text: String = read_optional_text(markers.join("missing").as_path())?;
            assert_eq!(
                text.as_str(),
                expected.as_str().expect("the expected text is a string"),
                "case {case_name} text"
            );
            None
        }
        "read-optional-text-present" => {
            let text: String = read_optional_text(markers.join("present").as_path())?;
            assert_eq!(
                text.as_str(),
                expected.as_str().expect("the expected text is a string"),
                "case {case_name} text"
            );
            None
        }
        "read-optional-text-invalid-utf8-is-replaced" => {
            let text: String = read_optional_text(markers.join("invalid-utf8").as_path())?;
            assert_eq!(
                text.as_str(),
                expected.as_str().expect("the expected text is a string"),
                "case {case_name} text"
            );
            None
        }
        "wait-for-marker-present" => {
            let waited: MarkerWait = wait_for_marker(
                markers.join("present").as_path(),
                Duration::from_millis(50),
                None,
            )
            .await?;
            Some(waited.as_str())
        }
        "wait-for-marker-precedence-marker-before-settled" => {
            let never_settled = || return true;
            let waited: MarkerWait = wait_for_marker(
                markers.join("present").as_path(),
                Duration::from_millis(50),
                Some(&never_settled),
            )
            .await?;
            Some(waited.as_str())
        }
        "wait-for-marker-settled" => {
            let already_settled = || return true;
            let waited: MarkerWait = wait_for_marker(
                markers.join("missing").as_path(),
                Duration::from_millis(500),
                Some(&already_settled),
            )
            .await?;
            Some(waited.as_str())
        }
        "wait-for-marker-timeout" => {
            let waited: MarkerWait = wait_for_marker(
                markers.join("missing").as_path(),
                Duration::from_millis(20),
                None,
            )
            .await?;
            Some(waited.as_str())
        }
        "wait-for-marker-observed-while-process-runs" => {
            let touched: PathBuf = markers.join("touched-later");
            let mut environment: BTreeMap<String, String> = BTreeMap::new();
            environment.insert(String::from("FIXED"), String::from("value"));
            let spec = CommandSpec {
                command: program.to_path_buf(),
                args: vec![
                    String::from("touch-after"),
                    touched.to_string_lossy().into_owned(),
                    String::from("40"),
                ],
                cwd: root.to_path_buf(),
                env: environment,
                input: None,
            };
            let running = start_process(spec)?;
            let settled_probe = || return running.is_settled();
            let wait_result = wait_for_marker(
                touched.as_path(),
                Duration::from_millis(5000),
                Some(&settled_probe),
            )
            .await;
            let _killed: Result<(), String> = running.kill_group();
            let _outcome = running.outcome().await;
            let waited: MarkerWait = wait_result?;
            Some(waited.as_str())
        }
        "read-optional-text-directory-error" => {
            let error: String = match read_optional_text(markers.join("directory").as_path()) {
                Ok(_unexpected) => return Err(format!("case {case_name} must reject a directory")),
                Err(message) => message,
            };
            assert_marker_error(error.as_str(), expected, root, program, case_name);
            None
        }
        "path-exists-under-file-error" => {
            let error: String = match path_exists(markers.join("file").join("child").as_path()) {
                Ok(_unexpected) => {
                    return Err(format!("case {case_name} must reject a path below a file"));
                }
                Err(message) => message,
            };
            assert_marker_error(error.as_str(), expected, root, program, case_name);
            None
        }
        "read-optional-text-under-file-error" => {
            let error: String =
                match read_optional_text(markers.join("file").join("child").as_path()) {
                    Ok(_unexpected) => {
                        return Err(format!("case {case_name} must reject a path below a file"));
                    }
                    Err(message) => message,
                };
            assert_marker_error(error.as_str(), expected, root, program, case_name);
            None
        }
        _other => return Err(format!("marker case {case_name} has no Rust control")),
    };
    if let Some(word) = result_word {
        assert_eq!(
            word,
            expected.as_str().expect("the expected word is a string"),
            "case {case_name} result"
        );
    }
    return Ok(());
}

/// What:
///  Compare one marker filesystem error message with its captured text.
/// Why:
///  The TypeScript error message stores the case root,
///  which is normalized to `<root>` in the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalizeText(error.message)).toBe(expected.error.message);
/// ```
fn assert_marker_error(
    actual: &str,
    expected: &Value,
    root: &Path,
    program: &Path,
    case_name: &str,
) {
    let expected_message: &str = expected["error"]["message"]
        .as_str()
        .expect("the captured marker error has a message");
    assert_eq!(
        normalize_text(actual, root, program),
        expected_message,
        "case {case_name} marker error message"
    );
    let expected_code: &str = expected["error"]["code"]
        .as_str()
        .expect("the captured marker error has a code");
    assert!(
        expected_message.starts_with(expected_code),
        "case {case_name} error message starts with its captured code"
    );
}

/// What:
///  Run every captured marker case against the real helpers.
/// Why:
///  The committed corpus pins values,
///  order of outcomes and rejection text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const markerCase of markerFixture().cases) await runMarkerCase(markerCase);
/// ```
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn captured_marker_cases_match_type_script_behavior() {
    let _guard = lock_runner().await;
    let fixture: Value = marker_fixture();
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a JSON array");
    let program = helper_binary();
    for case in cases {
        let root = fresh_root("concurrent-process-markers-");
        prepare_markers(root.path());
        run_marker_case(case, root.path(), program.as_path())
            .await
            .expect("the captured marker case matches");
    }
    let remaining: usize = kill_active_groups().expect("no active group remains");
    assert_eq!(remaining, 0, "the marker suite leaves no active group");
}

/// What:
///  Check that a path placeholder materializes into the disposable root.
/// Why:
///  The marker error rows carry `<root>` paths that must resolve to the same temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(materialize('<root>/markers/file')).toBe(join(root, 'markers/file'));
/// ```
#[test]
fn marker_placeholders_materialize_under_the_case_root() {
    let root = fresh_root("concurrent-process-placeholder-");
    let program = helper_binary();
    let resolved: String = materialize("<root>/markers/file", root.path(), program.as_path());
    assert_eq!(
        resolved,
        root.path().join("markers").join("file").to_string_lossy()
    );
    let spec_input: Value = serde_json::from_str(
        "{\"command\": \"<program>\", \"args\": [\"<root>\"], \"cwd\": \"<root>\", \"env\": {}, \"input\": null}",
    )
    .expect("the inline placeholder object is JSON");
    let spec: CommandSpec = spec_from_input(&spec_input, root.path(), program.as_path());
    assert_eq!(spec.command, program);
    assert_eq!(spec.cwd, root.path().to_path_buf());
    assert_eq!(spec.args, vec![root.path().to_string_lossy().into_owned()]);
}

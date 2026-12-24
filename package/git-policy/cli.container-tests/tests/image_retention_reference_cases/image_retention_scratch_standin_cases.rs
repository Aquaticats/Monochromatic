//! What:
//!  Replays the local image listing and scratch context ownership cases of the committed corpus.
//! Why:
//!  The listing uses a native stand-in Podman through the shared supervisor,
//!  and scratch contexts own only their uniquely named child under a disposable parent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay localImageNames stand-in cases and createNativeContext ownership cases
//! ```

use crate::image_retention_corpus_values::{
    assert_error,
    assert_ok,
    disposable_parent,
    field,
    group_cases,
    object,
    strings_value,
    text,
};
/// Import the image name JSON shape builder shared with the names replay.
use crate::image_retention_names_identity_cases::image_names_value;
/// Import the repository root helper for the normalized scratch base path.
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import the listing and scratch functions under test.
use git_policy_cli_container_tests::image_retention_image_names::{
    PODMAN_LISTING_DEADLINE_MILLISECONDS,
    PodmanListing,
    local_image_names_with,
};
use git_policy_cli_container_tests::image_retention_scratch::{
    create_native_context_in,
    native_scratch_base,
};
/// Import the JSON value type and the shared corpus helpers.
use serde_json::Value;
/// Import filesystem,
/// path and time types for disposable fixtures.
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

/// The environment variable the native stand-in reads for its fixture directory.
///
/// What:
///     names the disposable folder holding `outcome.json` and `invocations.jsonl`.
/// Why:
///     the test sets it on the child only rather than changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variable = 'IMAGE_RETENTION_PODMAN_STAND_IN_DIR';
/// ```
const STAND_IN_DIRECTORY_VARIABLE: &str = "IMAGE_RETENTION_PODMAN_STAND_IN_DIR";

/// Read directory entry names with context basenames replaced by placeholders.
///
/// What:
///     maps the basename of `first` to `<first>`,
///     the basename of `second` to `<second>` and sorts the mapped names.
/// Why:
///     random `mkdtemp` suffixes cannot be committed,
///     while presence and absence can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(base)).map((name) => name === first ? '<first>' : name === second ? '<second>' : name).toSorted();
/// ```
fn entries_with_placeholders(
    base: &Path,
    first: &Path,
    second: &Path,
) -> Vec<String> {
    // What: `first_name` and `second_name` are the random basenames to map.
    // Why:  the fixture records placeholders instead of random suffixes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstName = basename(first);
    // const secondName = basename(second);
    // ```
    let first_name: String = first
        .file_name()
        .and_then(|name| return name.to_str())
        .unwrap_or("")
        .to_owned();
    let second_name: String = second
        .file_name()
        .and_then(|name| return name.to_str())
        .unwrap_or("")
        .to_owned();
    // What: `mapped` collects normalized names in directory order.
    // Why:  sorting after mapping makes the result independent of random suffixes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mapped: string[] = [];
    // ```
    let mut mapped: Vec<String> = Vec::new();
    let entries = fs::read_dir(base).expect("disposable scratch base is readable");
    for entry_result in entries {
        let entry = entry_result.expect("disposable scratch entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name == first_name {
            mapped.push(String::from("<first>"));
        } else if name == second_name {
            mapped.push(String::from("<second>"));
        } else {
            mapped.push(name);
        }
    }
    mapped.sort();
    return mapped;
}

/// Read the argument arrays the stand-in Podman recorded.
///
/// What:
///     parses each non-empty line of `invocations.jsonl` as a JSON array.
/// Why:
///     the fixture compares exact argument order and count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').filter(Boolean).map((line) => JSON.parse(line));
/// ```
fn recorded_invocations(path: &Path) -> Vec<Value> {
    let text_content: String = fs::read_to_string(path).expect("invocation record is readable");
    let mut invocations: Vec<Value> = Vec::new();
    for line in text_content.split('\n') {
        if line.is_empty() {
            continue;
        }
        invocations.push(serde_json::from_str(line).expect("recorded invocation line is JSON"));
    }
    return invocations;
}

/// Replay every captured stand-in Podman listing case.
///
/// What:
///     runs the listing through a native stand-in or a missing program path and compares outcomes.
/// Why:
///     both accepted listings and refused starts are part of the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of groupCases('local-image-names')) replay(testCase);
/// ```
#[test]
fn replays_local_image_names_with_standin_podman() {
    let cases: Vec<Value> = group_cases("local-image-names");
    let mut processed: usize = 0;
    for case in &cases {
        let id: &str = text(field(case, "id"));
        let input: &Value = field(case, "input");
        let expected: &Value = field(case, "expected");
        let parent: PathBuf = disposable_parent();
        let case_dir = tempfile::tempdir_in(parent.as_path()).expect("listing case folder is made");
        let start_failure: bool = input
            .get("startFailure")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if start_failure {
            let missing_program: PathBuf = case_dir.path().join("missing-podman");
            let listing = PodmanListing {
                program: missing_program,
                environment: Vec::new(),
                deadline: Duration::from_millis(PODMAN_LISTING_DEADLINE_MILLISECONDS),
            };
            let outcome = local_image_names_with(&listing);
            match outcome {
                Ok(_) => panic!("case {id}: a missing Podman program is refused"),
                Err(error) => {
                    assert_error(id, expected, error.name(), error.to_string().as_str());
                }
            }
            assert!(
                !case_dir.path().join("invocations.jsonl").exists(),
                "case {id}: a missing program records no invocation"
            );
        } else {
            let outcome_value: &Value = field(input, "outcome");
            let encoded: Vec<u8> =
                serde_json::to_vec(outcome_value).expect("stand-in outcome serializes");
            fs::write(case_dir.path().join("outcome.json"), encoded)
                .expect("stand-in outcome file is written");
            let listing = PodmanListing {
                program: PathBuf::from(env!("CARGO_BIN_EXE_image_retention_podman_stand_in")),
                environment: vec![(
                    String::from(STAND_IN_DIRECTORY_VARIABLE),
                    case_dir.path().to_string_lossy().into_owned(),
                )],
                deadline: Duration::from_millis(PODMAN_LISTING_DEADLINE_MILLISECONDS),
            };
            let names = local_image_names_with(&listing).expect("stand-in Podman listing succeeds");
            let invocation_path: PathBuf = case_dir.path().join("invocations.jsonl");
            let invocations: Vec<Value> = recorded_invocations(invocation_path.as_path());
            let actual: Value = object(vec![
                ("names", image_names_value(names.as_slice())),
                ("invocations", Value::Array(invocations)),
            ]);
            assert_ok(id, expected, actual);
        }
        processed += 1;
    }
    assert_eq!(processed, cases.len(), "every listing case replays");
}

/// Replay every captured scratch base and context ownership case.
///
/// What:
///     checks the normalized base path,
///     runs overlapping contexts and proves cleanup of each own directory,
///     and refuses a regular file as the base.
/// Why:
///     disposable ownership and cleanup are the resource contract of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of groupCases('scratch')) replay(testCase);
/// ```
#[test]
fn replays_scratch_base_and_context_ownership_cases() {
    let cases: Vec<Value> = group_cases("scratch");
    let mut processed: usize = 0;
    for case in &cases {
        let id: &str = text(field(case, "id"));
        let input: &Value = field(case, "input");
        let expected: &Value = field(case, "expected");
        let operation: &str = text(field(case, "operation"));
        if operation == "nativeScratchBase" {
            let absolute: PathBuf = native_scratch_base();
            let relative: &Path = absolute
                .strip_prefix(repository_root().as_path())
                .expect("the scratch base is below the repository root");
            let actual: Value = Value::String(relative.to_string_lossy().replace('\\', "/"));
            assert_ok(id, expected, actual);
            processed += 1;
            continue;
        }
        assert_eq!(operation, "createNativeContext", "case {id} operation");
        let scenario: &str = text(field(input, "scenario"));
        let prefix: &str = text(field(input, "prefix"));
        let parent: PathBuf = disposable_parent();
        let fixture =
            tempfile::tempdir_in(parent.as_path()).expect("scratch fixture folder is made");
        let base: PathBuf = fixture.path().join(text(field(input, "base")));
        if scenario == "overlapping" {
            let keep_file: &str = text(field(input, "keepFile"));
            let base_absent_before: bool = !base.exists();
            let first_handle = create_native_context_in(prefix, base.as_path())
                .expect("first scratch context is made");
            let first_path: PathBuf = first_handle.path().to_path_buf();
            let first_parent_is_base: bool = first_path.parent() == Some(base.as_path());
            let first_has_prefix: bool = first_path
                .file_name()
                .and_then(|name| return name.to_str())
                .is_some_and(|name| return name.starts_with(prefix));
            fs::write(base.join(keep_file), "earlier run").expect("sibling keep log is written");
            let second_handle = create_native_context_in(prefix, base.as_path())
                .expect("second scratch context is made");
            let second_path: PathBuf = second_handle.path().to_path_buf();
            let second_parent_is_base: bool = second_path.parent() == Some(base.as_path());
            let second_has_prefix: bool = second_path
                .file_name()
                .and_then(|name| return name.to_str())
                .is_some_and(|name| return name.starts_with(prefix));
            let contexts_distinct: bool = second_path != first_path;
            fs::write(second_path.join("Containerfile"), "FROM scratch")
                .expect("second context file is written");
            let entries_while_both: Vec<String> = entries_with_placeholders(
                base.as_path(),
                first_path.as_path(),
                second_path.as_path(),
            );
            drop(second_handle);
            let second_removed: bool = !second_path.exists();
            let entries_after_second: Vec<String> = entries_with_placeholders(
                base.as_path(),
                first_path.as_path(),
                second_path.as_path(),
            );
            drop(first_handle);
            let entries_after_all: Vec<String> = entries_with_placeholders(
                base.as_path(),
                first_path.as_path(),
                second_path.as_path(),
            );
            let first_removed: bool = !first_path.exists();
            let base_remains: bool = base.exists();
            assert_eq!(
                fs::read_to_string(base.join(keep_file)).expect("keep log remains readable"),
                "earlier run",
                "case {id}: sibling keep log content"
            );
            let observation: Value = object(vec![
                ("baseAbsentBefore", Value::Bool(base_absent_before)),
                ("firstParentIsBase", Value::Bool(first_parent_is_base)),
                ("secondParentIsBase", Value::Bool(second_parent_is_base)),
                ("firstHasPrefix", Value::Bool(first_has_prefix)),
                ("secondHasPrefix", Value::Bool(second_has_prefix)),
                ("contextsDistinct", Value::Bool(contexts_distinct)),
                (
                    "entriesWhileBoth",
                    strings_value(entries_while_both.as_slice()),
                ),
                (
                    "entriesAfterSecond",
                    strings_value(entries_after_second.as_slice()),
                ),
                (
                    "entriesAfterAll",
                    strings_value(entries_after_all.as_slice()),
                ),
                ("firstRemoved", Value::Bool(first_removed)),
                ("secondRemoved", Value::Bool(second_removed)),
                ("baseRemains", Value::Bool(base_remains)),
            ]);
            assert_ok(id, expected, observation);
        } else if scenario == "base-is-file" {
            fs::write(base.as_path(), "not a directory\n").expect("blocked base file is written");
            let outcome = create_native_context_in(prefix, base.as_path());
            let error = match outcome {
                Ok(_) => panic!("case {id}: a regular file base is refused"),
                Err(error) => error,
            };
            let code: &str = match error.kind() {
                io::ErrorKind::AlreadyExists => "EEXIST",
                other => panic!("case {id}: unexpected base refusal kind {other:?}"),
            };
            let actual: Value = object(vec![
                ("kind", Value::String(String::from("error"))),
                ("name", Value::String(String::from("Error"))),
                ("code", Value::String(code.to_owned())),
            ]);
            assert_eq!(actual, *field(case, "expected"), "case {id}");
            assert_eq!(
                fs::read_to_string(base.as_path()).expect("blocked base remains readable"),
                "not a directory\n",
                "case {id}: blocked base is untouched"
            );
        } else {
            panic!("case {id}: unknown scratch scenario {scenario}");
        }
        processed += 1;
    }
    assert_eq!(processed, cases.len(), "every scratch case replays");
}

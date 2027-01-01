//! What:
//!  Disposable repository mirrors and assertion helpers for the test base controls.
//! Why:
//!  Each captured test base case reads fixture inputs at mirror paths under a scratch root,
//!  and compares recorded invocations and refusals after replacing only those paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Materialize inputs under a scratch root and normalize <root> and <context>.
//! ```

/// Import filesystem helpers for mirror copies.
use std::fs;
/// Import path types for mirror and mirrored package paths.
use std::path::PathBuf;

/// Import JSON values for fixture comparisons.
use serde_json::Value;

/// Import fixture readers and scratch creation.
use crate::gate_checks_fixture_support::{
    read_fixture,
    scratch_case,
    string_list,
};
/// Import the scripted layer record types used by the assertion.
use crate::gate_checks_test_base_fixture_support::{
    RecordedInvocation,
    ScriptedTestBaseLayers,
};
/// Import the test base error and layout types.
use crate::gate_checks_test_base_layers::{
    TestBaseError,
    TestBaseLocations,
};

/// A disposable mirror of the repository paths the test base helpers read.
pub(crate) struct CaseMirror {
    /// The scratch root that owns the mirror.
    pub scratch: tempfile::TempDir,
    /// The root path text used for `<root>` normalization.
    pub root: String,
    /// The locations pointing at the mirror.
    pub locations: TestBaseLocations,
}

/// Materialize the fixture input copies under one scratch root.
pub(crate) fn make_mirror(
    case_name: &str,
    lock_mode: &str,
    omit_containerfile: bool,
) -> CaseMirror {
    let scratch = scratch_case(case_name);
    let root: String = scratch.path().to_string_lossy().into_owned();
    let mirror: PathBuf = scratch.path().join("mirror");
    let cli_dir: PathBuf = mirror.join("package/git-policy/cli");
    fs::create_dir_all(cli_dir.join("bin")).expect("mirror bin folder is made");
    fs::create_dir_all(cli_dir.join("e2e")).expect("mirror e2e folder is made");
    fs::create_dir_all(cli_dir.join("native-test-base"))
        .expect("mirror native-test-base folder is made");
    if !omit_containerfile {
        fs::write(
            cli_dir.join("native-test-base.Containerfile"),
            read_fixture("inputs/native-test-base.Containerfile"),
        )
        .expect("gate Containerfile copy is written");
    }
    fs::write(
        cli_dir.join("e2e/concurrent-commits.Containerfile"),
        read_fixture("inputs/concurrent-commits.Containerfile"),
    )
    .expect("end-to-end Containerfile copy is written");
    fs::write(
        mirror.join("browserslist-data.lock.json"),
        read_fixture("inputs/browserslist-data.lock.json"),
    )
    .expect("browserslist lock copy is written");
    fs::write(
        cli_dir.join("native-test-base/browserslist-data-download.py"),
        read_fixture("inputs/browserslist-data-download.py"),
    )
    .expect("download program copy is written");
    fs::write(
        cli_dir.join("native-test-base/control.Containerfile"),
        read_fixture("inputs/control.Containerfile"),
    )
    .expect("control Containerfile copy is written");
    fs::write(
        cli_dir.join("native-test-base/browserslist-data-download-control.py"),
        read_fixture("inputs/browserslist-data-download-control.py"),
    )
    .expect("download control copy is written");
    match lock_mode {
        "fixture" => {
            fs::write(
                mirror.join("chromapm.lock.json"),
                read_fixture("inputs/chromapm.lock.json"),
            )
            .expect("toolchain lock copy is written");
        }
        "malformed" => {
            fs::write(mirror.join("chromapm.lock.json"), "{\"tools\":")
                .expect("malformed lock is written");
        }
        "empty-toolchain" => {
            fs::write(
                mirror.join("chromapm.lock.json"),
                "{\"tools\":{\"rust\":{\"version\":\"\"}}}\n",
            )
            .expect("empty toolchain lock is written");
        }
        "missing" => {}
        other => panic!("unknown lock mode {other}"),
    }
    let locations = TestBaseLocations {
        package_directory: cli_dir,
        repository_root: mirror,
    };
    return CaseMirror {
        scratch,
        root,
        locations,
    };
}

/// Replace one temporary context path and the case root in one text.
pub(crate) fn normalize_text(
    text: &str,
    root: &str,
    context_paths: &[String],
) -> String {
    let mut normalized: String = String::from(text);
    for context_path in context_paths {
        normalized = normalized
            .split(context_path.as_str())
            .collect::<Vec<&str>>()
            .join("<context>");
    }
    return normalized.split(root).collect::<Vec<&str>>().join("<root>");
}

/// Compare the recorded invocations of one layer with the fixture records.
pub(crate) fn assert_records_match(
    layer: &ScriptedTestBaseLayers,
    expected_records: &Value,
    root: &str,
    case_name: &str,
) {
    let expected: &Vec<Value> = expected_records
        .as_array()
        .expect("recordedInvocations is a list");
    let actual = layer.records.borrow();
    let contexts = layer.context_paths.borrow();
    assert_eq!(
        actual.len(),
        expected.len(),
        "{case_name}: invocation count"
    );
    for (index, expected_invocation) in expected.iter().enumerate() {
        let actual_invocation: &RecordedInvocation = &actual[index];
        assert_eq!(
            actual_invocation.program,
            expected_invocation["program"]
                .as_str()
                .expect("program is a string"),
            "{case_name}: invocation {index} program"
        );
        let actual_args: Vec<String> = actual_invocation
            .args
            .iter()
            .map(|word| return normalize_text(word.as_str(), root, contexts.as_slice()))
            .collect();
        assert_eq!(
            actual_args,
            string_list(&expected_invocation["args"]),
            "{case_name}: invocation {index} args"
        );
        assert_eq!(
            actual_invocation.tmpdir,
            expected_invocation["tmpdir"]
                .as_str()
                .expect("tmpdir is a string"),
            "{case_name}: invocation {index} tmpdir"
        );
    }
}

/// Compare one test base error with its fixture record,
/// honoring the placeholder normalizations.
pub(crate) fn assert_error_matches(
    actual: &TestBaseError,
    expected: &Value,
    root: &str,
    case_name: &str,
) {
    assert_eq!(
        actual.name(),
        expected["name"].as_str().expect("error name"),
        "{case_name}: error name"
    );
    if let Some(expected_code) = expected.get("code").and_then(Value::as_str) {
        assert_eq!(
            actual.code(),
            Some(expected_code),
            "{case_name}: error code"
        );
    }
    let expected_message: &str = expected["message"].as_str().expect("error message");
    let actual_message: String = normalize_text(actual.message().as_str(), root, &[]);
    if expected_message.contains("<JSON.parse error>") {
        let (prefix, suffix_with_placeholder) = expected_message
            .split_once("<JSON.parse error>")
            .expect("placeholder splits once");
        assert!(
            actual_message.starts_with(prefix),
            "{case_name}: {actual_message:?} starts with {prefix:?}"
        );
        let rest: &str = &actual_message[prefix.len()..];
        let suffix_index: Option<usize> = rest.find(suffix_with_placeholder);
        let detail_end: usize = match suffix_index {
            Some(index) => prefix.len() + index,
            None => panic!("{case_name}: message lacks {suffix_with_placeholder:?}"),
        };
        assert!(
            detail_end > prefix.len(),
            "{case_name}: parser detail is present"
        );
        let normalized: String = format!(
            "{prefix}<JSON.parse error>{}",
            &actual_message[detail_end..]
        );
        assert_eq!(normalized, expected_message, "{case_name}: message");
    } else if expected_message.contains("<runtime error: Error ENOENT>") {
        assert_eq!(actual.code(), Some("ENOENT"), "{case_name}: ENOENT code");
    } else {
        assert_eq!(actual_message, expected_message, "{case_name}: message");
    }
}

//! What:
//!  Test support for replaying the captured gate syscall profile fixture corpus.
//! Why:
//!  Each case materializes disposable inputs,
//!  compares normalized outputs and refusal names,
//!  and shares one fixture path and scratch arrangement across the test modules.

/// Declare the pure fixture case runner.
pub mod gate_profile_case_runs;
/// Declare the container profile fixture case runner.
pub mod gate_profile_container_cases;
/// Declare the shortened podman query refusal controls.
pub mod gate_profile_podman_command_cases;

/// Import the refusal type whose name and sentence the rejection cases compare.
use git_policy_cli_container_tests::gate_profile_error::GateProfileError;
/// Import the JSON value type every fixture file parses into.
use serde_json::Value;
/// Import file reading for fixture files and profile inputs.
use std::fs;
/// Import the path types used to locate fixtures and disposable roots.
use std::path::{
    Path,
    PathBuf,
};

/// The fixture directory relative to the crate root.
const FIXTURE_DIRECTORY: &str = "fixtures/gate-syscall-profile";

/// Return the absolute fixture directory of this crate.
///
/// What:
///     returns `PathBuf` built from the crate manifest directory and fixture subpath.
/// Why:
///     tests run from the crate root in one environment and from a sandbox in another.
pub fn fixture_directory() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_DIRECTORY);
}

/// Read one fixture text file by its path relative to the fixture directory.
///
/// What:
///     returns the file's UTF-8 text.
/// Why:
///     profile inputs and expected texts are kept byte-identical in fixture files.
pub fn read_fixture_text(relative_path: &str) -> String {
    let path: PathBuf = fixture_directory().join(relative_path);
    return fs::read_to_string(path.as_path()).expect("fixture text file is readable");
}

/// Read and parse `cases.json` into its JSON value.
///
/// What:
///     returns the document holding `cases`.
/// Why:
///     all replay tests read one deterministic case list.
pub fn read_cases_document() -> Value {
    // Only the source file a refusal points at is translated.
    // The recorded text stays as the TypeScript printed it.
    let text: String = read_fixture_text("cases.json").replace(
        "bin/native-gate-syscall-profile.ts",
        "package/git-policy/cli.container-tests/src/gate_profile_syscall_profile.rs",
    );
    return serde_json::from_str(text.as_str()).expect("cases.json is JSON");
}

/// Return the case list from `cases.json`.
///
/// What:
///     returns owned case values in fixture order.
/// Why:
///     the runner iterates every case once.
pub fn fixture_cases() -> Vec<Value> {
    let document: Value = read_cases_document();
    return document["cases"]
        .as_array()
        .expect("cases is an array")
        .to_vec();
}

/// Convert one JSON string array into owned Rust strings.
///
/// What:
///     returns each element as an owned `String`.
/// Why:
///     expected lists and input lists compare as `Vec<String>`.
pub fn strings(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected string array");
    let mut result: Vec<String> = Vec::new();
    for entry in entries {
        // What: `to_string` owns a copy of the borrowed JSON string.
        // Why:  the returned list outlives the parsed fixture value.
        result.push(entry.as_str().expect("string element").to_string());
    }
    return result;
}

/// Resolve a pure case's profile text from its inline text or profile file.
///
/// What:
///     reads `profileFile` from the fixture directory when present,
///     otherwise `profileText`.
/// Why:
///     captured profiles stay separate files while small validation inputs stay inline.
pub fn profile_text_of(input: &Value) -> String {
    if let Some(file_name) = input["profileFile"].as_str() {
        return read_fixture_text(file_name);
    }
    return input["profileText"]
        .as_str()
        .expect("case has profileFile or profileText")
        .to_string();
}

/// Make a disposable scratch directory under the package target folder.
///
/// What:
///     creates a uniquely named `TempDir` under `target/gate-profile-fixture-tests`.
/// Why:
///     every case writes its own host profile and evidence files without sharing paths.
pub fn scratch_directory(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-profile-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// Replace the disposable root text in an actual output with `<root>`.
///
/// What:
///     returns the text with every occurrence of the root path replaced.
/// Why:
///     fixtures freeze logical paths rather than a capture-time scratch path.
pub fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Compare one refusal name and sentence or mentioned paths against a fixture expectation.
///
/// What:
///     checks `errorName`,
///     then compares a frozen message with the `<json-error>` wildcard,
///     or checks every frozen path mention appears in the normalized message.
/// Why:
///     native and TypeScript JSON parser and filesystem error texts differ while their
///     names and named paths remain the compatibility contract.
pub fn assert_profile_error(
    error: &GateProfileError,
    expected: &Value,
    root: Option<&Path>,
) {
    let expected_name: &str = expected["errorName"]
        .as_str()
        .expect("errorName expectation");
    assert_eq!(error.name(), expected_name, "refusal error name");
    let actual_message: String = error.to_string();
    let normalized_message: String = match root {
        Some(found) => normalize_root(actual_message.as_str(), found),
        None => actual_message,
    };
    if let Some(expected_message) = expected["message"].as_str() {
        assert_profile_message(normalized_message.as_str(), expected_message);
        return;
    }
    let mentions: &Vec<Value> = expected["messageMentions"]
        .as_array()
        .expect("message or messageMentions expectation");
    for mention in mentions {
        let token: &str = mention.as_str().expect("mention is text");
        assert!(
            normalized_message.contains(token),
            "message {normalized_message:?} must mention {token:?}"
        );
    }
}

/// Compare one refusal message allowing `<json-error>` to stand for parser text.
///
/// What:
///     checks the prefix,
///     suffix and that the wildcard part is non-empty.
/// Why:
///     Rust and Node JSON parsers word parse errors differently.
pub fn assert_profile_message(
    actual: &str,
    expected: &str,
) {
    match expected.split_once("<json-error>") {
        Some((prefix, suffix)) => {
            assert!(
                actual.starts_with(prefix),
                "message {actual:?} must start with {prefix:?}"
            );
            let rest: &str = &actual[prefix.len()..];
            if suffix.is_empty() {
                assert!(
                    !rest.is_empty(),
                    "message {actual:?} must carry parser text after {prefix:?}"
                );
                return;
            }
            assert!(
                rest.ends_with(suffix),
                "message {actual:?} must end with {suffix:?}"
            );
            let middle: &str = &rest[..rest.len() - suffix.len()];
            assert!(
                !middle.is_empty(),
                "message {actual:?} must carry parser text between {prefix:?} and {suffix:?}"
            );
        }
        None => {
            assert_eq!(actual, expected);
        }
    }
}

/// Run one fixture case through its operation runner.
///
/// What:
///     dispatches container profile cases to the container runner and others to the pure runner.
/// Why:
///     the fixture list mixes pure derivations with file-writing container cases.
pub fn run_fixture_case(case: &Value) {
    let operation: &str = case["operation"].as_str().expect("case operation");
    if operation == "syscall-profile-for-containers" {
        gate_profile_container_cases::run_container_case(case);
        return;
    }
    gate_profile_case_runs::run_pure_case(case);
}

/// Run every captured fixture case in file order.
///
/// What:
///     iterates `cases.json` and asserts each case matches.
/// Why:
///     one replay covers every captured outcome and rejection branch.
pub fn run_all_fixture_cases() {
    for case in fixture_cases() {
        run_fixture_case(&case);
    }
}

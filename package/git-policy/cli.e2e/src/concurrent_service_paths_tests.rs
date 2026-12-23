//! What:
//!  Captured-fixture controls for deterministic service paths and instance names.
//! Why:
//!  The model fixture pins Node path spelling,
//!  FNV instance names and the non-ENOENT diagnostic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // service-launch.unit.test.ts and captured service model cases
//! ```

/// Import the parent module helpers under test.
/// What:
///     `super::*` imports the path functions,
/// the private resolver and the byte helpers.
/// Why:
///     Both public behavior and the diagnostic forming the stderr line are covered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as paths from './service-fixture.ts';
/// ```
use super::*;

/// Import the shipped mode words for the fixture comparison.
/// What:
///     `SERVICE_MODE_WORDS` is the `&[&str]` slice of service mode words.
/// Why:
///     The captured fixture pins the exact three words passed first to every launch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_MODE_WORDS } from './service-launch-fixture.ts';
/// ```
use crate::concurrent_service_model::SERVICE_MODE_WORDS;

/// Import the fixture JSON value type.
/// What:
///     `serde_json::Value` is a dynamic JSON tree (siblings typed structs and raw JSON text).
/// Why:
///     Each captured row is read by name from one JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;

/// Import the wrapper FNV digest for the symlink-loop case.
/// What:
///     `digest_of_bytes` hashes arbitrary bytes with FNV-1a to 32 hexadecimal digits.
/// Why:
///     A symlink loop hashes the given link path bytes,
/// and the expected name must use the same helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fnv1a128(Buffer.from(link));
/// ```
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::digest_of_bytes;

/// Import disposable filesystem setup calls.
/// What:
///     `symlink` creates the loop and `create_dir_all` makes the build scratch parent.
/// Why:
///     The realpath failure path needs one disposable symlink loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlinkSync('loop', join(root, 'loop'));
/// ```
use std::fs;
use std::os::unix::fs::symlink;

/// Import owned path buffers.
/// What:
///     `PathBuf` owns the build scratch root and the disposable loop path (siblings `Path` borrowed).
/// Why:
///     The temporary directory handle keeps the fixture root alive for the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = await mkdtemp(...);
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read the committed service model reference fixture.
/// Why:
///  Pure path and instance cases are compared against the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('service_model_cases.json', 'utf8'))
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-service/service_model_cases.json"
    ))
    .expect("the service model fixture is JSON");
}

/// What:
///  The package build directory used for disposable non-socket fixtures.
/// Why:
///  A failed assertion keeps scratch under the build tree and never under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(manifestDir, 'target'), { recursive: true }); return join(manifestDir, 'target');
/// ```
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the build directory is created");
    return parent;
}

/// What:
///  The three service mode words match the captured fixture.
/// Why:
///  A changed dispatch word would leave the launcher starting nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([...SERVICE_MODE_WORDS]).toEqual(captured.serviceModeWords);
/// ```
#[test]
fn service_mode_words_match_captured_reference() {
    let reference: Value = fixture();
    let expected: Vec<String> = reference["serviceModeWords"]
        .as_array()
        .expect("serviceModeWords is an array")
        .iter()
        .map(|word| {
            return word
                .as_str()
                .expect("a mode word is text")
                .to_owned();
        })
        .collect();
    let actual: Vec<String> = SERVICE_MODE_WORDS
        .iter()
        .map(|word| {
            return (*word).to_owned();
        })
        .collect();
    assert_eq!(actual, expected);
}

/// What:
///  Every captured runtime directory matches Node's `dirname` and `join` result.
/// Why:
///  Trailing slashes,
///  relative roots,
///  dot segments and Unicode roots must name the same deterministic path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.runtimeCases) expect(scenarioRuntimeDirectory(row.root)).toBe(row.runtime);
/// ```
#[test]
fn runtime_directory_cases_match_captured_reference() {
    let reference: Value = fixture();
    let cases: &Vec<Value> = reference["runtimeCases"]
        .as_array()
        .expect("runtimeCases is an array");
    for case in cases {
        let root: &str = case["root"]
            .as_str()
            .expect("a runtime case root is text");
        let expected: &str = case["runtime"]
            .as_str()
            .expect("a runtime case expected path is text");
        let actual: PathBuf = scenario_runtime_directory(Path::new(root));
        assert_eq!(
            actual.to_string_lossy(),
            expected,
            "runtime directory for {root:?}"
        );
    }
}

/// What:
///  Every captured instance name matches the real-path FNV-1a hash.
/// Why:
///  The fixture starts each worktree's service under the name the wrapper computes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.instanceCases) expect(await instanceOf(row.path)).toBe(row.instance);
/// ```
#[test]
fn instance_cases_match_captured_reference() {
    let reference: Value = fixture();
    let cases: &Vec<Value> = reference["instanceCases"]
        .as_array()
        .expect("instanceCases is an array");
    for case in cases {
        let path: &str = case["path"]
            .as_str()
            .expect("an instance case path is text");
        let expected: &str = case["instance"]
            .as_str()
            .expect("an instance case name is text");
        assert_eq!(
            instance_of(Path::new(path)),
            expected,
            "instance name for {path:?}"
        );
    }
}

/// What:
///  A symlink loop hashes the given path text and produces the captured diagnostic prefix.
/// Why:
///  The TypeScript resolver hashes the path as given for every failure and logs only for a non-ENOENT code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = await instanceOf(link); // hash of given link path
/// console.error(`Cannot resolve ${link}: ${error}`);
/// ```
#[test]
fn symlink_loop_hashes_the_given_path_and_logs() {
    let reference: Value = fixture();
    let error_case: &Value = &reference["instanceErrorCase"];
    let expected_instance: &str = error_case["expectedInstance"]
        .as_str()
        .expect("the loop case has expectedInstance");
    let expected_stderr: &str = error_case["expectedStderr"]
        .as_str()
        .expect("the loop case has expectedStderr");
    let relative_text: &str = error_case["path"]
        .as_str()
        .expect("the loop case path is text");
    assert_eq!(
        digest_of_bytes(relative_text.as_bytes()),
        expected_instance,
        "captured loop instance is FNV-1a of its given text"
    );
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let link: PathBuf = scratch.path().join("loop");
    symlink("loop", link.as_path()).expect("the symlink loop is created");
    let given_bytes: Vec<u8> = link.as_os_str().as_encoded_bytes().to_vec();
    assert_eq!(
        instance_of(link.as_path()),
        digest_of_bytes(given_bytes.as_slice()),
        "a failed resolution hashes the given path bytes"
    );
    let (resolved, diagnostic): (PathBuf, Option<String>) = resolve_for_instance(link.as_path());
    assert_eq!(resolved, link);
    let line: String = diagnostic.expect("a non-ENOENT failure produces a diagnostic");
    let link_text: String = link.to_string_lossy().into_owned();
    let renamed: String = line.replace(link_text.as_str(), relative_text);
    // What: `split_once(": ")` splits the message at the first separator after the path prefix.
    // Why:  Node and Rust format the operating system's reason differently, so the fixture normalizes that detail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normalized = renamed.replace(/: .*$/, ': <OS error>');
    // ```
    let normalized: String = match renamed.split_once(": ") {
        Some((prefix, _reason)) => format!("{prefix}: <OS error>"),
        None => renamed,
    };
    assert_eq!(normalized, expected_stderr);
}

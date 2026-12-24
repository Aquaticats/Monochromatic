//! What:
//! Typed comparison of repository options against captured JSON.
//! Why:
//! The captured cases pin every field,
//! optional field presence,
//! hook event order and exact seed bytes.

/// Import the captured-bytes reader from the test support sidecar.
///
/// What:
///     `expected_bytes` reads one captured byte column and turns it into bytes;
///     its sibling decoding the JSON inline here would drift from the other checks.
/// Why:
///     `compare_options` compares each seed file's bytes with the captured bytes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedBytes } from './workload-foreign-and-hooked-test-support.ts';
/// ```
use super::test_support::expected_bytes;
/// Import the repository option records the comparison reads.
///
/// What:
///     `RepositoryOptions` holds a scenario's worktree,
///     hooks,
///     signing and seed-file choices,
///     and `SeedFile` is one seeded file path and its bytes;
///     their sibling raw JSON would not say which field is meant.
/// Why:
///     `compare_options` compares each option field and seed row of these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RepositoryOptions, SeedFile } from './concurrent-repository-model.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    SeedFile,
};
/// Import the parsed JSON value type of the captured options object.
///
/// What:
///     `serde_json::Value` is Rust's generic JSON value whose sibling a typed-deserialized struct would
///     fail to state which captured field is missing;
///     its sibling `serde_json::Map` is one object's fields only.
/// Why:
///     `compare_options` reads each captured field out of the generic value so a missing field is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: unknown, narrowed field by field
/// ```
use serde_json::Value;

/// Compare every repository option field against one captured options object.
pub(super) fn compare_options(
    actual: &RepositoryOptions,
    expected: &Value,
    name: &str,
) {
    assert_eq!(
        actual.worktree.as_str(),
        expected["worktree"]
            .as_str()
            .expect("expected worktree word"),
        "{name} worktree"
    );
    assert_eq!(
        actual.hooks.as_str(),
        expected["hooks"].as_str().expect("expected hooks word"),
        "{name} hooks"
    );
    let actual_events: Vec<&str> = actual
        .hook_events
        .iter()
        .map(|event| return event.word())
        .collect();
    let expected_events: Vec<&str> = expected["hookEvents"]
        .as_array()
        .expect("expected hook events are a list")
        .iter()
        .map(|event| return event.as_str().expect("hook event word"))
        .collect();
    assert_eq!(actual_events, expected_events, "{name} hookEvents");
    assert_eq!(
        actual.hook_mode.map(|mode| return mode.as_str()),
        expected["hookMode"].as_str(),
        "{name} hookMode"
    );
    assert_eq!(
        actual.signing,
        expected["signing"]
            .as_bool()
            .expect("expected signing flag"),
        "{name} signing"
    );
    assert_eq!(
        actual.editor_trailer,
        expected.get("editorTrailer").and_then(Value::as_bool),
        "{name} editorTrailer"
    );
    assert_eq!(
        actual.after_commit_records,
        expected.get("afterCommitRecords").and_then(Value::as_bool),
        "{name} afterCommitRecords"
    );
    let expected_seed_rows = expected["seedFiles"]
        .as_array()
        .expect("expected seed files are a list");
    assert_eq!(
        actual.seed_files.len(),
        expected_seed_rows.len(),
        "{name} seed count"
    );
    for (index, expected_file) in expected_seed_rows.iter().enumerate() {
        let actual_file: &SeedFile = &actual.seed_files[index];
        assert_eq!(
            actual_file.path,
            expected_file["path"].as_str().expect("seed path"),
            "{name} seed path {index}"
        );
        assert_eq!(
            actual_file.bytes,
            expected_bytes(&expected_file["bytes"]),
            "{name} seed bytes for {}",
            actual_file.path
        );
    }
}

//! What:
//!  Replays `fixtures/fuzz-plan-inputs/wrapper-snapshot.json` against the snapshot entry builder.
//! Why:
//!  Every wrapper crate and entry list must match the captured TypeScript snapshot table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepEqual(wrapperSnapshotEntries({ context }), fixture.entries);
//! ```

/// What:
///  `fuzz_options_snapshot` holds the crate table and entry builder under replay.
/// Why:
///  The fixture compares the crate lists and every rendered source and destination pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PATH_CRATES, SUBJECT_CRATE, WRAPPER_CRATES, wrapper_snapshot_entries } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::{
    PATH_CRATES,
    SUBJECT_CRATE,
    WRAPPER_CRATES,
    wrapper_snapshot_entries,
};
/// What:
///  `Value` is the parsed JSON fixture document.
/// Why:
///  The captured crate lists and entries are JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The entry builder takes synthetic package and context paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  Bring the shared fixture helpers into this test module.
/// Why:
///  `fuzz_options_fixture_support` reads fixture fields and substitutes capture placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, field, load_fixture, path_text, placeholders, string } from './support';
/// ```
use crate::fuzz_options_support::{
    array,
    field,
    load_fixture,
    path_text,
    placeholders,
    string,
};

/// What:
///  The committed wrapper snapshot fixture document.
/// Why:
///  It holds the crate lists and all captured entry pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/fuzz-plan-inputs/wrapper-snapshot.json'));
/// ```
const SNAPSHOT_FIXTURE: &str = include_str!("../../fixtures/fuzz-plan-inputs/wrapper-snapshot.json");
/// What:
///  `SYNTHETIC_PACKAGE_ROOT` stands in for the host repository's package folder.
/// Why:
///  The captured entries replace the package root with `<packageRoot>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const syntheticPackageRoot = '/fixture-package';
/// ```
const SYNTHETIC_PACKAGE_ROOT: &str = "/fixture-package";
/// What:
///  `SYNTHETIC_ROOT` stands in for the capture run root.
/// Why:
///  The captured `to` paths replace that run root with `<root>` and keep a `snapshot-context` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const syntheticRoot = '/fixture-root';
/// ```
const SYNTHETIC_ROOT: &str = "/fixture-root";

/// What:
///  `crate_list_matches_captured_tables` checks subject,
///  path and wrapper crate orders.
/// Why:
///  The snapshot table and its entry order depend on the crate lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([subjectCrate, ...pathCrates]).toEqual(fixture.wrapperCrates);
/// ```
#[test]
fn crate_list_matches_captured_tables() {
    let fixture: Value = load_fixture(SNAPSHOT_FIXTURE);
    assert_eq!(SUBJECT_CRATE, string(field(&fixture, "subjectCrate")));
    let captured_path_crates: Vec<String> = array(field(&fixture, "pathCrates"))
        .iter()
        .map(|item| return String::from(string(item)))
        .collect();
    let actual_path_crates: Vec<String> = PATH_CRATES
        .iter()
        .map(|crate_name| return String::from(*crate_name))
        .collect();
    assert_eq!(actual_path_crates, captured_path_crates);
    let captured_wrapper_crates: Vec<String> = array(field(&fixture, "wrapperCrates"))
        .iter()
        .map(|item| return String::from(string(item)))
        .collect();
    let actual_wrapper_crates: Vec<String> = WRAPPER_CRATES
        .iter()
        .map(|crate_name| return String::from(*crate_name))
        .collect();
    assert_eq!(actual_wrapper_crates, captured_wrapper_crates);
}

/// What:
///  `snapshot_entries_match_captured_pairs` checks every source and destination path.
/// Why:
///  The copied repository layout must keep relative crate dependencies resolvable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(wrapperSnapshotEntries({ context })).toEqual(fixture.entries);
/// ```
#[test]
fn snapshot_entries_match_captured_pairs() {
    let fixture: Value = load_fixture(SNAPSHOT_FIXTURE);
    let package_root: &Path = Path::new(SYNTHETIC_PACKAGE_ROOT);
    let root: &Path = Path::new(SYNTHETIC_ROOT);
    let context: std::path::PathBuf = root.join("snapshot-context");
    let actual = wrapper_snapshot_entries(package_root, &context);
    let expected: &[Value] = array(field(&fixture, "entries"));
    assert_eq!(actual.len(), expected.len());
    for (index, entry) in actual.iter().enumerate() {
        // What: `row` is the captured entry at the same table position.
        // Why:  Order is part of the snapshot list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = expected[index];
        // ```
        let row: &Value = &expected[index];
        let expected_from: String = placeholders(
            string(field(row, "from")),
            root,
            Some(package_root),
        );
        let expected_to: String = placeholders(
            string(field(row, "to")),
            root,
            Some(package_root),
        );
        assert_eq!(path_text(&entry.from), expected_from, "from {index}");
        assert_eq!(path_text(&entry.to), expected_to, "to {index}");
    }
}

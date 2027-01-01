//! What:
//!  Replays the captured wrapper crate and snapshot entry table.
//! Why:
//!  Every crate and entry must keep its captured order and destination layout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-wrapper-snapshot.unit.test.ts';
//! ```

/// What:
///  The ported entry builder,
///  crate lists and entry record under replay.
/// Why:
///  The fixture compares crate orders and every source and destination pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { snapshotEntriesOf, wrapperCratesOf, subjectCrate } from './source_snapshot_wrapper.ts';
/// ```
use git_policy_cli_container_tests::crates_read_from_the_manifests::wrapper_crates_of;
use git_policy_cli_container_tests::fuzz_options_snapshot::{
    CRATE_ENTRIES,
    snapshot_entries_of,
};
use git_policy_cli_container_tests::source_snapshot_wrapper::{
    SUBJECT_CRATE,
    wrapper_snapshot_entries,
};
/// What:
///  `Value` is the parsed fixture document.
/// Why:
///  Expected entries and crate lists are JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

use crate::source_snapshot_support::{
    array,
    field,
    normalize_value,
    object,
    path_text,
    read_fixture,
    scratch_dir,
    string,
    strings,
};

/// What:
///  Check the crate lists and the entry pairs for one synthetic context.
/// Why:
///  The wrapper snapshot is the shared input of every container image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(wrapperSnapshotEntries({ context })).toEqual(fixture.result);
/// ```
#[test]
fn snapshot_entries_match_captured_table() {
    let fixture: Value = read_fixture("entries.json");
    assert_eq!(SUBJECT_CRATE, string(field(&fixture, "subjectCrate")));
    // The recorded crates are handed in: the capture is a record, and the builder reads its own from the manifests.
    let recorded: Vec<String> = CRATE_ENTRIES
        .iter()
        .map(|row| return row.crate_folder.to_string())
        .collect();
    assert_eq!(strings(field(&fixture, "wrapperCrates")), recorded);
    let mut with_subject: Vec<String> = vec![String::from(SUBJECT_CRATE)];
    with_subject.extend(strings(field(&fixture, "pathCrates")));
    assert_eq!(with_subject, recorded);
    let scratch = scratch_dir("source-snapshot-entries-");
    let root: std::path::PathBuf = scratch.path().to_path_buf();
    let package_root: std::path::PathBuf = root.join("package");
    let context: std::path::PathBuf = root.join("snapshot-context");
    let actual = snapshot_entries_of(CRATE_ENTRIES, package_root.as_path(), context.as_path());
    let some_case: &Value = &array(field(&fixture, "cases"))[0];
    let expected: &Vec<Value> = array(field(some_case, "result"));
    assert_eq!(actual.len(), expected.len());
    for (index, entry) in actual.iter().enumerate() {
        // Compare each source and destination after root normalization.
        let actual_row: Value = object(vec![
            ("from", Value::String(path_text(&entry.from))),
            ("to", Value::String(path_text(&entry.to))),
        ]);
        assert_eq!(
            normalize_value(&actual_row, root.as_path()),
            expected[index],
            "entry {index}"
        );
    }
}

/// Read one manifest line's path dependency crate folder as the TypeScript guard does.
fn path_dependency_of(line: &str) -> Option<String> {
    let marker: &str = " = { path = \"../../";
    let marker_at: usize = line.find(marker)?;
    if marker_at == 0 {
        return None;
    }
    if !line[..marker_at]
        .chars()
        .all(|character| return character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
    {
        return None;
    }
    let after: &str = &line[marker_at + marker.len()..];
    let quote_at: usize = after.find('"')?;
    if quote_at == 0 {
        return None;
    }
    return Some(after[..quote_at].to_string());
}

/// Walk the tested crate's path dependencies transitively.
fn linked_crates(package_root: &Path) -> BTreeSet<String> {
    let mut reached: BTreeSet<String> = BTreeSet::new();
    let mut pending: Vec<String> = vec![String::from(SUBJECT_CRATE)];
    while let Some(crate_folder) = pending.pop() {
        let manifest: PathBuf = package_root.join(&crate_folder).join("Cargo.toml");
        let text: String =
            std::fs::read_to_string(&manifest).expect("fixture crate manifest is readable");
        for line in text.split('\n') {
            if let Some(linked) = path_dependency_of(line)
                && reached.insert(linked.clone())
            {
                pending.push(linked);
            }
        }
    }
    return reached;
}

#[test]
fn snapshot_manifests_and_entries_match_live_repository() {
    let package_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let linked = linked_crates(package_root.as_path());
    // The line walk is a second reading of the manifests, apart from the parser the snapshot uses.
    let crates: Vec<String> = wrapper_crates_of(package_root.as_path());
    assert_eq!(crates[0], SUBJECT_CRATE);
    let mut path_crates: Vec<String> = crates[1..].to_vec();
    path_crates.sort();
    assert_eq!(path_crates, linked.into_iter().collect::<Vec<String>>());
    let scratch = scratch_dir("source-snapshot-live-entries-");
    let context: PathBuf = scratch.path().join("context");
    let entries = wrapper_snapshot_entries(package_root.as_path(), context.as_path());
    let destinations: BTreeSet<String> = entries
        .iter()
        .map(|entry| return path_text(&entry.to))
        .collect();
    for entry in &entries {
        assert!(
            entry.from.exists(),
            "existing source {}",
            path_text(&entry.from)
        );
    }
    for crate_folder in &crates {
        for name in ["Cargo.toml", "Cargo.lock"] {
            let destination: String =
                path_text(&context.join("package").join(crate_folder).join(name));
            assert!(destinations.contains(&destination), "missing {destination}");
        }
        let source: String = path_text(&context.join("package").join(crate_folder).join("src"));
        let native: String = format!("{source}/native");
        assert!(
            destinations.contains(&source) || destinations.contains(&native),
            "missing sources for {crate_folder}"
        );
    }
}

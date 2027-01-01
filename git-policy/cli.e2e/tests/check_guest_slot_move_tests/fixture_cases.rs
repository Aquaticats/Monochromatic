//! What:
//!  Replays every captured slot-state driver case through the Rust library.
//! Why:
//!  Outcome,
//!  streams,
//!  stand-in calls and logs must match the TypeScript reference corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of document.cases) expect(actual).toEqual(testCase.expected);
//! ```

use crate::check_guest_slot_move_support::case::fresh_case;
use crate::check_guest_slot_move_support::fixture_io::{
    field,
    fixture_driver,
    repo_root,
};
use crate::check_guest_slot_move_support::run_cases::run_driver_case;
use git_policy_cli_e2e::check_guest_slot_move_markers::EXPECTED_MARKERS;
use serde_json::Value;
use std::path::Path;

/// Every captured driver case matches the Rust library's normalized record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual, name).toEqual(testCase.expected);
/// ```
#[test]
fn driver_fixture_cases_match_captured_records() {
    let document: Value = fixture_driver();
    let repo: std::path::PathBuf = repo_root();
    let cases = document["cases"]
        .as_array()
        .expect("driver cases are a list");
    for test_case in cases {
        let name: &str = field(test_case, "name");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let scratch = fresh_case("slot-state-driver-");
        let actual: Value = run_driver_case(input, scratch.path(), repo.as_path());
        assert_eq!(actual, *expected, "driver case {name}");
    }
}

/// The driver module's marker list is the list the captured TypeScript driver declared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(EXPECTED_MARKERS.map(String)).toEqual(document.expectedMarkers);
/// ```
#[test]
fn driver_marker_list_matches_the_captured_typescript_list() {
    let document: Value = fixture_driver();
    let expected: Vec<String> = document["expectedMarkers"]
        .as_array()
        .expect("expected markers are a list")
        .iter()
        .map(|marker| {
            return marker.as_str().unwrap_or("").to_owned();
        })
        .collect();
    let actual: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    assert_eq!(actual, expected);
}

/// The captured index names every source file with its recorded digest format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(typeof entry.sha256).toBe('string');
/// ```
#[test]
fn captured_index_has_source_digests() {
    let index: Value =
        serde_json::from_str(include_str!("../../fixtures/guest-slot-state/index.json"))
            .expect("index is JSON");
    let sources = index["sources"].as_array().expect("sources are a list");
    assert!(!sources.is_empty());
    for entry in sources {
        assert!(entry["path"].as_str().is_some());
        let digest: &str = entry["sha256"].as_str().expect("digest is text");
        assert_eq!(digest.len(), 64);
    }
    let _repo: &Path = Path::new(".");
}

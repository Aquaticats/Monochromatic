//! Replay the captured planted proof identity fixtures against the Rust port.
//!
//! What:
//!  Materializes each captured source case in a disposable folder,
//!  compares the Rust digest or rejection with the captured TypeScript answer,
//!  and proves the TypeScript literal still equals the digest of its live sources.
//! Why:
//!  The captured TypeScript behavior is the durable oracle for the bytewise identity calculation.
//!  No test modifies a source file or reads a live planted controls record.

use monochromatic_empty_home as _;

/// Import the fixture support helpers shared by the three replay tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture, materialize, scratch } from './support.ts';
/// ```
#[path = "planted_proof_identity_cases/planted_proof_identity_support.rs"]
mod planted_proof_identity_support;

/// Import the shared fixture loader,
///  materializers and answer readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './planted_proof_identity_support.ts';
/// ```
use crate::planted_proof_identity_support::{
    changed_first_character,
    expected_digest_for_case,
    fixture_root,
    load_fixture,
    materialize,
    materialize_sample,
    result_value,
    scratch,
    string_field,
    string_list,
};
/// Import the reusable supplied-source identity operation under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plantedHarnessDigest } from './native-planted-controls-harness.ts';
/// ```
use git_policy_cli_mutation::planted_proof_identity::{
    PlantedHarnessSources,
    planted_harness_digest,
    planted_harness_identity_matches,
};
/// Import the JSON value type for captured case comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// Import the path type of the fixture folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the disposable temporary folder type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(...)
/// ```
use tempfile::TempDir;

#[test]
fn captured_identity_cases_match_the_rust_calculation() {
    let fixture: Value = load_fixture();
    let fixture_folder: PathBuf = fixture_root();
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("identity fixture holds cases array");
    assert!(!cases.is_empty(), "identity fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        assert_eq!(
            operation, "planted-harness-digest",
            "case {name}: operation is the captured digest operation"
        );
        let input: &Value = &case["input"];
        let root: TempDir = scratch("case-");
        materialize(root.path(), fixture_folder.as_path(), input);
        let selected: Vec<String> = string_list(&input["selectedFiles"]);
        let sources: PlantedHarnessSources<'_> = PlantedHarnessSources {
            files: selected.as_slice(),
            directory: root.path(),
        };
        let actual: Value = result_value(planted_harness_digest(&sources));
        let expected: &Value = &case["expected"];
        assert_eq!(&actual, expected, "case {name}: digest or refusal differs");
        if let Some(digest) = expected["digest"].as_str() {
            assert_eq!(
                digest.len(),
                64,
                "case {name}: digest is 64 hexadecimal characters"
            );
            let mut hex_ok: bool = true;
            for character in digest.chars() {
                if !character.is_ascii_hexdigit() {
                    hex_ok = false;
                }
            }
            assert!(hex_ok, "case {name}: digest uses lowercase hex characters");
        }
    }
}

#[test]
fn supplied_rust_harness_files_bind_identity_and_reject_a_changed_literal() {
    let root: TempDir = scratch("rust-samples-");
    materialize_sample(
        root.path(),
        "native_planted_controls_runner.rs",
        "sample-harness/native_planted_controls_runner.rs.fixture",
    );
    materialize_sample(
        root.path(),
        "native_planted_controls_outcome.rs",
        "sample-harness/native_planted_controls_outcome.rs.fixture",
    );
    let files: Vec<String> = vec![
        String::from("native_planted_controls_runner.rs"),
        String::from("native_planted_controls_outcome.rs"),
    ];
    let sources: PlantedHarnessSources<'_> = PlantedHarnessSources {
        files: files.as_slice(),
        directory: root.path(),
    };
    let fixture: Value = load_fixture();
    let identity: String =
        planted_harness_digest(&sources).expect("sample Rust files are readable");
    assert_eq!(
        identity,
        expected_digest_for_case(
            &fixture,
            "supplied Rust harness files use the same bytewise calculation"
        ),
        "supplied Rust harness files use the captured bytewise identity"
    );
    let bound: bool = planted_harness_identity_matches(identity.as_str(), &sources)
        .expect("sample Rust files are readable");
    assert!(bound, "the final binding accepts the computed identity");
    let changed_literal: String = changed_first_character(identity.as_str());
    let changed: bool = planted_harness_identity_matches(changed_literal.as_str(), &sources)
        .expect("sample Rust files are readable for a changed literal");
    assert!(
        !changed,
        "the final binding rejects a one-character changed literal"
    );
    let reversed_files: Vec<String> = vec![
        String::from("native_planted_controls_outcome.rs"),
        String::from("native_planted_controls_runner.rs"),
    ];
    let reversed_sources: PlantedHarnessSources<'_> = PlantedHarnessSources {
        files: reversed_files.as_slice(),
        directory: root.path(),
    };
    let reversed_identity: String =
        planted_harness_digest(&reversed_sources).expect("reversed sample Rust files are readable");
    assert_eq!(
        reversed_identity,
        expected_digest_for_case(
            &fixture,
            "reversed supplied Rust harness order changes the digest"
        ),
        "reversed supplied Rust harness files use the captured reversed identity"
    );
    assert!(
        reversed_identity != identity,
        "source order changes the identity"
    );
}

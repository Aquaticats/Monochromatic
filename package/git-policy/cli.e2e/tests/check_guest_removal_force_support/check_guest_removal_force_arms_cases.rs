//! What:
//!  Replays the captured removal-force arm catalog,
//!  selection,
//!  filterset and marker cases against the Rust port.
//! Why:
//!  These values decide which guest tests run and which lines a run requires,
//!  so the TypeScript answers are the durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(selectedArms({ word })).toEqual(expected.arms);
//! ```

/// Import the arm catalog and helpers under test.
/// What:
///     `REMOVAL_FORCE_ARMS`,
/// `RemovalForceArm`,
/// `filterset_of`,
/// `markers_of` and `selected_arms` are the ported arm module surface.
/// Why:
///     The integration test compares every captured arm answer with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMOVAL_FORCE_ARMS, filtersetOf, markersOf, selectedArms } from './removal-force-guest-arms.ts';
/// ```
use git_policy_cli_e2e::check_guest_removal_force_arms::{
    REMOVAL_FORCE_ARMS,
    RemovalForceArm,
    filterset_of,
    markers_of,
    selected_arms,
};

/// Import fixture readers and JSON builders.
/// What:
///     `field`,
/// `fixture`,
/// `object_of` and `string_list` read one case's input
///     and expected records.
/// Why:
///     The captured JSON document is parsed and compared without bespoke
///     deserializers for every nested selection shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/guest-removal-force/arms_cases.json', 'utf8'));
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_fixture_support::{
    field,
    fixture,
    object_of,
    string_list,
};

/// Import the JSON value type.
/// What:
///     `Value` holds one captured or produced JSON record.
/// Why:
///     The cases compare whole JSON objects directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// The captured arms fixture embedded at compile time.
const ARMS_FIXTURE: &str = include_str!("../../fixtures/guest-removal-force/arms_cases.json");

/// Look up catalog arms by the captured `only` words.
fn arms_by_names(names: &[String]) -> Vec<&'static RemovalForceArm> {
    let mut arms: Vec<&'static RemovalForceArm> = Vec::new();
    for name in names {
        let mut found: Option<&'static RemovalForceArm> = None;
        for arm in REMOVAL_FORCE_ARMS {
            if arm.only == *name {
                found = Some(arm);
            }
        }
        arms.push(found.expect("captured arm name is in the catalog"));
    }
    return arms;
}

/// Replay every captured arm document section.
pub fn run_arms_cases() {
    let document: Value = fixture(ARMS_FIXTURE);
    let catalog: &Vec<Value> = document["catalog"].as_array().expect("catalog is a list");
    assert_eq!(catalog.len(), REMOVAL_FORCE_ARMS.len(), "catalog length");
    for (index, expected_arm) in catalog.iter().enumerate() {
        let actual_arm: &RemovalForceArm = &REMOVAL_FORCE_ARMS[index];
        assert_eq!(
            field(expected_arm, "only"),
            actual_arm.only,
            "arm {index} only"
        );
        assert_eq!(
            field(expected_arm, "test"),
            actual_arm.test,
            "arm {index} test"
        );
        let expected_markers: Vec<String> = string_list(&expected_arm["markers"]);
        let actual_markers: Vec<String> = actual_arm
            .markers
            .iter()
            .map(|marker| return (*marker).to_owned())
            .collect();
        assert_eq!(actual_markers, expected_markers, "arm {index} markers");
    }
    for test_case in document["selectionCases"]
        .as_array()
        .expect("selection cases are a list")
    {
        let case_name: &str = field(test_case, "name");
        let word: &str = field(&test_case["input"], "word");
        let actual: Value = match selected_arms(word) {
            Ok(arms) => {
                let mut names: Vec<Value> = Vec::new();
                for arm in arms {
                    names.push(Value::String(arm.only.to_owned()));
                }
                object_of(vec![
                    ("ok", Value::Bool(true)),
                    ("arms", Value::Array(names)),
                ])
            }
            Err(refusal) => object_of(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_of(vec![
                        ("name", Value::String(refusal.name().to_owned())),
                        ("message", Value::String(refusal.message().to_owned())),
                    ]),
                ),
            ]),
        };
        assert_eq!(actual, test_case["expected"], "{case_name} selection");
    }
    for test_case in document["filtersetCases"]
        .as_array()
        .expect("filterset cases are a list")
    {
        let case_name: &str = field(test_case, "name");
        let names: Vec<String> = string_list(&test_case["input"]["arms"]);
        let arms: Vec<&RemovalForceArm> = arms_by_names(names.as_slice());
        let actual: Value = Value::String(filterset_of(arms.as_slice()));
        assert_eq!(actual, test_case["expected"], "{case_name} filterset");
    }
    for test_case in document["markerCases"]
        .as_array()
        .expect("marker cases are a list")
    {
        let case_name: &str = field(test_case, "name");
        let names: Vec<String> = string_list(&test_case["input"]["arms"]);
        let arms: Vec<&RemovalForceArm> = arms_by_names(names.as_slice());
        let mut markers: Vec<Value> = Vec::new();
        for marker in markers_of(arms.as_slice()) {
            markers.push(Value::String(marker));
        }
        assert_eq!(
            Value::Array(markers),
            test_case["expected"],
            "{case_name} markers"
        );
    }
}

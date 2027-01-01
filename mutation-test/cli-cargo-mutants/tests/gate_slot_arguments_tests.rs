//! What:
//!  Replays the captured gate slot option and naming cases against the Rust port.
//! Why:
//!  Every accepted and rejected TypeScript option row is the durable oracle for the parser.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(parseGateSlotArguments({ argv, environment, home })).toEqual(expected);
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_fixture_load.rs"]
mod fixture_io;
#[path = "gate_slot_support/gate_slot_fixture_strings.rs"]
mod gate_slot_fixture_strings;

use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::{
    GateSlotOptions,
    GateSlotParseInput,
    parse_gate_slot_arguments,
    slot_claim_prefix,
    slot_lock_path,
    split_gate_slot_arguments,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_usage::GATE_SLOT_USAGE;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::Environment;
use serde_json::Value;
use std::collections::BTreeMap;

/// Reads the fixture environment object into the parser's map.
fn environment_of(value: &Value) -> Environment {
    let mut environment: Environment = BTreeMap::new();
    let entries = value.as_object().expect("environment is an object");
    for (name, entry) in entries {
        environment.insert(
            String::from(name.as_str()),
            String::from(entry.as_str().expect("environment value is text")),
        );
    }
    return environment;
}

/// Checks one rejected outcome's name and message.
fn check_error(
    id: &str,
    actual: &GateSlotError,
    expected: &Value,
) {
    assert_eq!(
        actual.name(),
        fixture_io::text(expected, "name"),
        "{id}: error name"
    );
    assert_eq!(
        actual.message(),
        fixture_io::text(expected, "message"),
        "{id}: error message"
    );
    assert_eq!(
        actual.name(),
        "CargoMutantsToolingError",
        "{id}: refusal class"
    );
}

/// Replays one captured argument fixture row.
fn check_row(row: &Value) {
    let id: &str = fixture_io::text(row, "id");
    let operation: &str = fixture_io::text(row, "operation");
    let expected: &Value = row.get("expected").expect("row expected");
    match operation {
        "parseGateSlotArguments" => {
            let argv: Vec<String> = gate_slot_fixture_strings::strings(&row["argv"]);
            let environment: Environment = environment_of(&row["environment"]);
            let home: &str = fixture_io::text(row, "home");
            let working: &str = fixture_io::text(row, "workingDirectory");
            let input: GateSlotParseInput<'_> = GateSlotParseInput {
                argv: argv.as_slice(),
                environment: &environment,
                home,
                working_directory: working,
            };
            let actual: Result<GateSlotOptions, GateSlotError> = parse_gate_slot_arguments(&input);
            if expected["ok"].as_bool() == Some(true) {
                let options: GateSlotOptions = match actual {
                    Ok(found) => found,
                    Err(error) => panic!("{id}: expected acceptance, got {error}"),
                };
                let value: Value = serde_json::to_value(&options).expect("options serialize");
                assert_eq!(value, expected["value"], "{id}: options differ");
            } else {
                let error: GateSlotError = match actual {
                    Ok(_) => panic!("{id}: expected rejection, got acceptance"),
                    Err(found) => found,
                };
                check_error(id, &error, expected);
            }
        }
        "splitGateSlotArguments" => {
            let argv: Vec<String> = gate_slot_fixture_strings::strings(&row["argv"]);
            let actual = split_gate_slot_arguments(argv.as_slice());
            if expected["ok"].as_bool() == Some(true) {
                let split = match actual {
                    Ok(found) => found,
                    Err(error) => panic!("{id}: expected split, got {error}"),
                };
                let value: Value = serde_json::to_value(&split).expect("split serialize");
                assert_eq!(value, expected["value"], "{id}: split differs");
            } else {
                let error: GateSlotError = match actual {
                    Ok(_) => panic!("{id}: expected split rejection"),
                    Err(found) => found,
                };
                check_error(id, &error, expected);
            }
        }
        "slotLockPath" => {
            let directory: &str = fixture_io::text(row, "lockDirectory");
            let slot: u64 = row["slot"].as_u64().expect("slot number");
            let path: String = slot_lock_path(directory, slot);
            assert_eq!(Value::String(path), expected["value"], "{id}: lock path");
        }
        "slotClaimPrefix" => {
            let slot: u64 = row["slot"].as_u64().expect("slot number");
            let prefix: String = slot_claim_prefix(slot);
            assert_eq!(
                Value::String(prefix),
                expected["value"],
                "{id}: claim prefix"
            );
        }
        other => panic!("{id}: unknown operation {other}"),
    }
}

/// The usage text matches the exact captured bytes.
#[test]
fn captured_usage_text_matches() {
    let fixture: Value = fixture_io::load_fixture("gate-slot-usage.json");
    assert_eq!(
        root_commit(&fixture),
        "392d0f685a746ea3fcd5407dd1d0f78d623cc1c1"
    );
    assert_eq!(fixture_io::text(&fixture, "usage"), GATE_SLOT_USAGE);
    assert!(GATE_SLOT_USAGE.ends_with("<home>/temp/agent/gate-slots."));
}

/// Reads the recorded source commit from a fixture root.
fn root_commit(fixture: &Value) -> &str {
    return fixture_io::text(fixture, "sourceCommit");
}

/// Every captured option row matches the Rust parser.
#[test]
fn captured_argument_cases_match() {
    let fixture: Value = fixture_io::load_fixture("gate-slot-arguments.json");
    assert_eq!(
        root_commit(&fixture),
        "392d0f685a746ea3fcd5407dd1d0f78d623cc1c1"
    );
    assert_eq!(fixture_io::text(&fixture, "workingDirectory"), "/");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("argument fixture cases");
    for row in cases {
        check_row(row);
    }
}

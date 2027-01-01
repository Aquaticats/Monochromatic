//! What:
//!  Replay the committed claim record corpus.
//! Why:
//!  Claim text encoding,
//!  decoding,
//!  paths and generations must match the captured TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import shared replay helpers.
use crate::comparison::{
    json_string,
    json_u64,
    replay_fixture,
    symbol_value,
};
/// Import the prepared case helper.
use crate::support::PreparedCase;
/// Import the shared error type for system failures.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::ClaimIdentityError;
/// Import the claim record functions and input records under test.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    ClaimRecordLookup,
    ListGenerationsInput,
    claim_path,
    decode_claim_record,
    encode_claim_record,
    list_generations_with,
};
/// Import the record deserializer.
use serde_json::Value;

/// Runs one claim record fixture operation.
fn evaluate(
    prepared: &PreparedCase,
    operation: &str,
    input: &Value,
) -> Result<Value, ClaimIdentityError> {
    if operation == "encodeClaimRecord" {
        let record_value: &Value = input.get("record").expect("input holds record");
        let record: ClaimRecord = serde_json::from_value(record_value.clone())
            .expect("fixture record has the claim record shape");
        return Ok(json_string(encode_claim_record(&record).as_str()));
    }
    if operation == "decodeClaimRecord" {
        let text: &str = input["text"].as_str().expect("input holds text");
        return Ok(match decode_claim_record(text) {
            ClaimRecordLookup::Record {
                record,
            } => serde_json::to_value(&record).expect("claim record serializes"),
            ClaimRecordLookup::NotAClaim => symbol_value("notAClaim"),
        });
    }
    if operation == "claimPath" {
        let directory: &str = input["directory"].as_str().expect("directory is text");
        let prefix: &str = input["prefix"].as_str().expect("prefix is text");
        let generation: u64 = input["generation"]
            .as_u64()
            .expect("generation is a number");
        return Ok(json_string(
            claim_path(&ClaimPathInput {
                directory,
                prefix,
                generation,
            })
            .as_str(),
        ));
    }
    if operation == "listGenerations" {
        let directory: &str = input["directory"].as_str().expect("directory is text");
        let prefix: &str = input["prefix"].as_str().expect("prefix is text");
        let input_record: ListGenerationsInput<'_> = ListGenerationsInput {
            directory,
            prefix,
        };
        let found = list_generations_with(&input_record, prepared.files())?;
        let mut values: Vec<Value> = Vec::<Value>::new();
        for generation in found {
            values.push(json_u64(generation));
        }
        return Ok(Value::Array(values));
    }
    panic!("unknown claim-record fixture operation {operation}");
}

/// Every captured claim record case matches the Rust port.
#[test]
fn replays_claim_record_fixture() {
    replay_fixture("claim-record.json", evaluate);
}

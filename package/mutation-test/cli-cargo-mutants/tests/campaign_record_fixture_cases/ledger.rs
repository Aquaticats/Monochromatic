//! What:
//!  Replay of the committed campaign ledger fixture cases.
//! Why:
//!  Every captured key,
//!  list read,
//!  attempt directory,
//!  identity refusal and seed is compared against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of ledgerFixture.cases) await replay(testCase);
//! ```

/// What:
///  `JsObject` and `JsValue` build the JSON values fixtures compare.
/// Why:
///  Ledger operations return strings,
///  lists,
///  counts and records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return { number, path };
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  The ledger functions under replay.
/// Why:
///  Each fixture operation calls one production ledger function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as ledger from './campaign-ledger.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_ledger::{
    attempt_directories,
    campaign_key,
    create_attempt_directory,
    read_scored_list,
    read_scored_names,
    record_campaign_identity,
    seed_scored_names,
};
/// What:
///  `merge_scored_names` and `ScoredNames` are the typed scored-name helper and record.
/// Why:
///  Union and count cases build records from fixture JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mergeScoredNames(parts)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
/// What:
///  `ScoredNames` and `merge_scored_names` are the typed scored-name record and union helper.
/// Why:
///  Union and count cases build records from fixture JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mergeScoredNames(parts)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_scored_names::{
    ScoredNames,
    merge_scored_names,
    scored_count,
};
/// What:
///  The constants are checked against the captured constants case.
/// Why:
///  Record names and protocol version must stay identical to TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reportDirectoryName, scoredListNames, campaignKeyLength, ...
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_constants::{
    ATTEMPT_PROTOCOL_FILE_NAME,
    CAMPAIGN_KEY_LENGTH,
    REPORT_DIRECTORY_NAME,
    SCORED_LIST_NAMES,
    STARTED_MARKER_PROTOCOL_VERSION,
};
/// What:
///  Input helpers read string fields,
///  string arrays and scored-name records from fixture input JSON.
/// Why:
///  The handlers stay typed while fixture JSON stores plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input[name] ?? defaultValue
/// ```
use super::input_fields::{
    input_scored_names,
    parse_scored_names,
    input_string,
    input_string_array,
    optional_string_array,
    scored_names_value,
    string_list_value,
};
/// What:
///  `OperationOutcome` and `replay_fixture` drive cases and compare outcomes.
/// Why:
///  Every ledger case shares setup,
///  result,
///  error and filesystem comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(ledgerFixture, operations)
/// ```
use super::replay_support::{
    OperationOutcome,
    replay_fixture,
};
/// What:
///  `Path` names the disposable case root.
/// Why:
///  Path inputs replace their `<root>` token with this directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::Path;

/// What:
///  `replay()` runs every committed ledger fixture case.
/// Why:
///  The fixture test calls one entry point for this record kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/mutation-records/campaign-ledger.json"),
        &[
            ("constants", constants),
            ("campaignKey", key),
            ("readScoredList", list),
            ("attemptDirectories", directories),
            ("createAttemptDirectory", create_directory),
            ("readScoredNames", names),
            ("scoredCount", count),
            ("seedScoredNames", seed),
            ("mergeScoredNames", merge),
            ("recordCampaignIdentity", identity),
        ],
    );
}

/// What:
///  `constants` returns the exported ledger constants as one JSON object.
/// Why:
///  One fixture case freezes those names and numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return { reportDirectoryName, scoredListNames, campaignKeyLength, attemptProtocolFile, startedMarkerProtocolVersion };
/// ```
fn constants(
    _input: &serde_json::Value,
    _root: &Path,
) -> OperationOutcome {
    // What: Build an empty ordered JSON object for the constants record.
    // Why:  The fixture compares field names and values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = {};
    // ```
    let mut record = JsObject::new();
    record.set(
        "reportDirectoryName".to_string(),
        JsValue::string(REPORT_DIRECTORY_NAME),
    );
    let mut list_names: Vec<String> = Vec::new();
    for name in SCORED_LIST_NAMES {
        list_names.push(name.to_owned());
    }
    record.set(
        "scoredListNames".to_string(),
        string_list_value(&list_names),
    );
    record.set(
        "campaignKeyLength".to_string(),
        JsValue::number_from_integer(CAMPAIGN_KEY_LENGTH as i64),
    );
    record.set(
        "attemptProtocolFile".to_string(),
        JsValue::string(ATTEMPT_PROTOCOL_FILE_NAME),
    );
    record.set(
        "startedMarkerProtocolVersion".to_string(),
        JsValue::number_from_integer(i64::from(STARTED_MARKER_PROTOCOL_VERSION)),
    );
    return OperationOutcome::Value(JsValue::object(record));
}

/// What:
///  `key(input, root)` replays one `campaignKey` case.
/// Why:
///  The key hashes JSON text that must match JavaScript byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // campaignKey({ baseImage, command, keyParts });
/// ```
fn key(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let base_image = input_string(input, "baseImage", root);
    let command = input_string_array(input, "command", root);
    let key_parts = optional_string_array(input, "keyParts", root).unwrap_or_default();
    let value = campaign_key(&base_image, &command, &key_parts);
    return OperationOutcome::Value(JsValue::string(&value));
}

/// What:
///  `list(input, root)` replays one `readScoredList` case.
/// Why:
///  Torn lines and absent lists are part of the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readScoredList(input.file);
/// ```
fn list(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let file = input_string(input, "file", root);
    match read_scored_list(&file) {
        Ok(names) => {
            return OperationOutcome::Value(string_list_value(&names));
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}

/// What:
///  `directories(input, root)` replays one `attemptDirectories` case.
/// Why:
///  Sorted attempt listing and rejection of a missing directory are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // attemptDirectories(input.evidence);
/// ```
fn directories(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    match attempt_directories(&evidence) {
        Ok(paths) => {
            return OperationOutcome::Value(string_list_value(&paths));
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}

/// What:
///  `create_directory(input, root)` replays one `createAttemptDirectory` case.
/// Why:
///  Numbering,
///  permissions and existing-target rejection are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // createAttemptDirectory(input.evidence);
/// ```
fn create_directory(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    match create_attempt_directory(&evidence) {
        Ok(attempt) => {
            let mut record = JsObject::new();
            record.set(
                "number".to_string(),
                JsValue::number_from_integer(attempt.number as i64),
            );
            record.set("path".to_string(), JsValue::string(&attempt.path));
            return OperationOutcome::Value(JsValue::object(record));
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}

/// What:
///  `names(input, root)` replays one `readScoredNames` case.
/// Why:
///  Union across attempts and stale-list rejection are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readScoredNames(input.evidence);
/// ```
fn names(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    match read_scored_names(&evidence) {
        Ok(scored) => {
            return OperationOutcome::Value(scored_names_value(&scored));
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}

/// What:
///  `count(input, root)` replays one `scoredCount` case.
/// Why:
///  Count over all four lists and duplicate handling are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoredCount(input.names);
/// ```
fn count(
    input: &serde_json::Value,
    _root: &Path,
) -> OperationOutcome {
    let scored = input_scored_names(input, "names");
    let total = scored_count(&scored);
    return OperationOutcome::Value(JsValue::number_from_integer(total as i64));
}

/// What:
///  `seed(input, root)` replays one `seedScoredNames` case.
/// Why:
///  Seed contents,
///  directory permissions and existing-directory rejection are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // seedScoredNames({ attemptDirectory, names });
/// ```
fn seed(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let attempt_directory = input_string(input, "attemptDirectory", root);
    let scored = input_scored_names(input, "names");
    match seed_scored_names(&attempt_directory, &scored) {
        Ok(()) => {
            return OperationOutcome::Value(JsValue::Null);
        }
        Err(error) => {
            return OperationOutcome::Error(error);
        }
    }
}

/// What:
///  `merge(input, root)` replays one `mergeScoredNames` case.
/// Why:
///  First-seen union order across parts is captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mergeScoredNames(input.parts);
/// ```
fn merge(
    input: &serde_json::Value,
    _root: &Path,
) -> OperationOutcome {
    let parts_json = input
        .get("parts")
        .and_then(serde_json::Value::as_array)
        .expect("merge input holds parts");
    let mut parts: Vec<ScoredNames> = Vec::new();
    for part in parts_json {
        parts.push(parse_scored_names(part));
    }
    let merged = merge_scored_names(&parts);
    return OperationOutcome::Value(scored_names_value(&merged));
}

/// What:
///  `identity(input, root)` replays one `recordCampaignIdentity` case.
/// Why:
///  Identity writes,
///  modes and every refusal sentence are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recordCampaignIdentity({ evidence, baseImage, command, keyParts, passes });
/// ```
fn identity(
    input: &serde_json::Value,
    root: &Path,
) -> OperationOutcome {
    let evidence = input_string(input, "evidence", root);
    let base_image = input_string(input, "baseImage", root);
    let command = input_string_array(input, "command", root);
    let key_parts = optional_string_array(input, "keyParts", root).unwrap_or_default();
    let passes = match input.get("passes").and_then(serde_json::Value::as_u64) {
        Some(2) => CampaignPasses::Two,
        Some(other) => panic!("fixture pass count {other} is unsupported"),
        None => CampaignPasses::One,
    };
    let repeat = input
        .get("repeat")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(1);
    let mut index: u64 = 0;
    while index < repeat {
        match record_campaign_identity(
            &evidence,
            &base_image,
            &command,
            &key_parts,
            passes,
        ) {
            Ok(()) => {}
            Err(error) => {
                return OperationOutcome::Error(error);
            }
        }
        index += 1;
    }
    return OperationOutcome::Value(JsValue::Null);
}

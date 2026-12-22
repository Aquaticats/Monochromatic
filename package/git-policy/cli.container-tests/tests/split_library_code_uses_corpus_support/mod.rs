//! What:
//!  Replay one captured split library code use case against the Rust port.
//! Why:
//!  Every Rust test compares the public typed answers with the captured TypeScript answer,
//!  naming the differing case on failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepStrictEqual(await outcomeOf(request), expected);
//! ```

use git_policy_cli_container_tests::split_library_code_uses::{
    CountedPath,
    CountsByBeginning,
    CrateNamePath,
    LIBRARY_PATH_BEGINNINGS,
    LibraryPathBeginning,
    LiftedCrate,
    beginning_label_of,
    counted_by,
    counted_paths_of_a_crate_file,
    counted_paths_of_a_lifted_file,
    crate_of_package,
    crate_paths_in,
    is_above,
    is_the_program,
    module_named_by_a_path,
    no_paths_counted,
    no_uses_found,
    order_of,
    total_of,
    written_name_of,
};
use git_policy_cli_container_tests::split_rust_path_tokens_paths_in_text::PathInText as PathRecord;
use serde_json::Map;
use serde_json::Value;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed split library code use fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-library-code-uses");
}

/// Every string of one JSON array field.
fn string_list(value: &Value) -> Vec<String> {
    // The strings found so far.
    let mut out: Vec<String> = Vec::new();
    // The JSON array the field must hold.
    let items: &Vec<Value> = match value.as_array() {
        Some(found) => found,
        None => panic!("expected a JSON array, found {value}"),
    };
    for item in items {
        out.push(item.as_str().expect("array item is a string").to_string());
    }
    return out;
}

/// Read an ordered text map from an array of key and value pairs.
fn text_map(value: &Value) -> BTreeMap<String, String> {
    // The map built so far.
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    // The pair arrays the request field holds.
    let pairs: &Vec<Value> = value.as_array().expect("map pairs are an array");
    for pair in pairs {
        // The two items of one key and value pair.
        let items: &Vec<Value> = pair.as_array().expect("map pair is an array");
        let key: String = items[0].as_str().expect("map key is a string").to_string();
        let held: String = items[1]
            .as_str()
            .expect("map value is a string")
            .to_string();
        let _ = out.insert(key, held);
    }
    return out;
}

/// Read an ordered list map from an array of key and list pairs.
fn list_map(value: &Value) -> BTreeMap<String, Vec<String>> {
    // The map built so far.
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // The pair arrays the request field holds.
    let pairs: &Vec<Value> = value.as_array().expect("map pairs are an array");
    for pair in pairs {
        // The two items of one key and list pair.
        let items: &Vec<Value> = pair.as_array().expect("map pair is an array");
        let key: String = items[0].as_str().expect("map key is a string").to_string();
        let _ = out.insert(key, string_list(&items[1]));
    }
    return out;
}

/// Read an ordered set from one JSON string array.
fn string_set(value: &Value) -> BTreeSet<String> {
    return string_list(value).into_iter().collect();
}

/// Read one captured request's route path record.
fn path_record(value: &Value) -> PathRecord {
    return serde_json::from_value::<PathRecord>(value.clone()).expect("path record is valid");
}

/// Turn an optional module chain into the TypeScript `{ chain? }` object.
fn module_answer(chain: Option<Vec<String>>) -> Value {
    // The object shape the captured TypeScript answer records.
    let mut answer: Map<String, Value> = Map::new();
    if let Some(found) = chain {
        let _ = answer.insert(
            "chain".to_string(),
            serde_json::to_value(found).expect("chain serializes"),
        );
    }
    return Value::Object(answer);
}

/// Read a counts record from its captured object.
fn counts_of(value: &Value) -> CountsByBeginning {
    return serde_json::from_value::<CountsByBeginning>(value.clone())
        .expect("counts record is valid");
}

/// Run one captured request and build its TypeScript answer shape.
fn outcome_of(request: &Value) -> Value {
    // The public operation name the request names.
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    return match operation {
        "orderOf" => serde_json::to_value(order_of(
            string_list(&request["lifted"]).as_slice(),
            string_list(&request["folded"]).as_slice(),
        ))
        .expect("order serializes"),
        "writtenNameOf" => Value::String(written_name_of(
            request["crate"].as_str().expect("crate is a string"),
        )),
        "crateOfPackage" => Value::String(crate_of_package(
            request["packageName"]
                .as_str()
                .expect("package name is a string"),
        )),
        "isTheProgram" => Value::Bool(is_the_program(
            request["crate"].as_str().expect("crate is a string"),
            string_list(&request["folded"]).as_slice(),
        )),
        "isAbove" => Value::Bool(is_above(
            string_list(&request["order"]).as_slice(),
            request["user"].as_str().expect("user is a string"),
            request["named"].as_str().expect("named is a string"),
        )),
        "moduleNamedByAPath" => module_answer(module_named_by_a_path(
            &path_record(&request["path"]),
            string_list(&request["ownChain"]).as_slice(),
            &list_map(&request["chainsByName"]),
            &text_map(&request["moduleChains"]),
            &string_set(&request["treeChains"]),
        )),
        "cratePathsIn" => {
            // The crate-name paths the text writes.
            let paths: Vec<CrateNamePath> = crate_paths_in(
                request["text"].as_str().expect("text is a string"),
                string_list(&request["crates"]).as_slice(),
            );
            serde_json::to_value(paths).expect("crate paths serialize")
        }
        "beginningLabelOf" => {
            // The typed beginning the request names.
            let beginning: LibraryPathBeginning =
                serde_json::from_value(request["beginning"].clone())
                    .expect("beginning is a known library path beginning");
            Value::String(beginning_label_of(beginning))
        }
        "noPathsCounted" => serde_json::to_value(no_paths_counted()).expect("counts serialize"),
        "noUsesFound" => serde_json::to_value(no_uses_found()).expect("uses serialize"),
        "countedBy" => Value::String(counted_by(&counts_of(&request["counts"]))),
        "totalOf" => serde_json::to_value(total_of(&counts_of(&request["counts"])))
            .expect("total serializes"),
        "countedPathsOfACrateFile" => {
            // The counted paths of the crate file.
            let counted: Vec<CountedPath> = counted_paths_of_a_crate_file(
                request["text"].as_str().expect("text is a string"),
                string_list(&request["ownChain"]).as_slice(),
                &list_map(&request["chainsByName"]),
                &text_map(&request["moduleChains"]),
                &string_set(&request["treeChains"]),
                request["own"].as_str().expect("own crate is a string"),
                string_list(&request["order"]).as_slice(),
                string_list(&request["folded"]).as_slice(),
            );
            serde_json::to_value(counted).expect("counted paths serialize")
        }
        "countedPathsOfALiftedFile" => {
            // The lifted crate record the request supplies.
            let lifted: LiftedCrate = serde_json::from_value(request["crate"].clone())
                .expect("lifted crate record is valid");
            // The counted paths of the lifted file.
            let counted: Vec<CountedPath> = counted_paths_of_a_lifted_file(
                request["text"].as_str().expect("text is a string"),
                string_list(&request["ownChain"]).as_slice(),
                &lifted,
                request["own"].as_str().expect("own crate is a string"),
                string_list(&request["order"]).as_slice(),
                string_list(&request["folded"]).as_slice(),
            );
            serde_json::to_value(counted).expect("counted paths serialize")
        }
        "libraryPathBeginnings" => {
            serde_json::to_value(LIBRARY_PATH_BEGINNINGS).expect("path beginnings serialize")
        }
        other => panic!("unknown operation {other}"),
    };
}

/// Run one captured case from the committed corpus.
pub fn run_case(case_name: &str) {
    // The committed case file's path.
    let case_path: PathBuf = fixture_root()
        .join("cases")
        .join(format!("{case_name}.json"));
    let case_text: String = fs::read_to_string(case_path).expect("case file is readable");
    let case: Value = serde_json::from_str(case_text.as_str()).expect("case file is valid JSON");
    // The actual answer computed by the Rust port.
    let actual: Value = outcome_of(&case["request"]);
    // The captured TypeScript answer.
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

/// Run each named case from the committed corpus in order.
pub fn run_cases(case_names: &[&str]) {
    for case_name in case_names {
        run_case(case_name);
    }
}

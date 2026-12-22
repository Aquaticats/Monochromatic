//! What:
//!  Outcome building,
//!  normalization and comparison for the split dependency
//!  uses corpus.
//! Why:
//!  Each case compares the public Rust port's typed answer with the captured
//!  TypeScript envelope,
//!  normalizing only the disposable root and unordered map pair order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.deepEqual(outcomeOf(request, root), case.expected);
//! ```

/// Import the reference corpus materialization helpers.
use super::split_dependency_uses_fixture_tree::{
    materialize_case,
    restore_unreadable,
    string_list,
};
/// Import the public facade of the split dependency uses group.
use git_policy_cli_container_tests::split_dependency_uses::{
    library_manifest_of,
    library_manifest_uses_of,
    lifted_crates_of,
    named_in_tree,
};
/// Import the existing lifted library source reader.
use git_policy_cli_container_tests::split_library_source_rounds_lifted_sources::read_lifted_library_sources;
/// Import the reading context and typed refusal.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    SplitPlacementInputsError,
};
/// Import JSON values and maps for compared envelopes.
use serde_json::{
    Map,
    Value,
};
/// Import ordered sets for program root names.
use std::collections::BTreeSet;
/// Import borrowed path input for pure helper cases.
use std::path::Path;

/// Replace every occurrence of the disposable root in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>');
/// ```
fn replace_root(
    text: &str,
    root: &str,
) -> String {
    if root.is_empty() {
        return text.to_string();
    }
    return text.replace(root, "<root>");
}

/// Replace the root inside every string of one JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeRoot(value: unknown, root: string): unknown
/// ```
fn normalize_root_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(replace_root(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_root_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            // What: The normalized object's members.
            // Why:  Every nested string path is normalized consistently.
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_root_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// Build a success envelope with the disposable root normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value: normalizeRootValue(value, root) }
/// ```
fn success_envelope(
    value: Value,
    root: &str,
) -> Value {
    // What: The success envelope's members.
    // Why:  Every success outcome uses one shape.
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_string(), Value::Bool(true));
    let _ = envelope.insert("value".to_string(), normalize_root_value(&value, root));
    return Value::Object(envelope);
}

/// Build a refusal envelope matching the captured TypeScript error record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message, code?, path? } }
/// ```
fn error_envelope(
    error: &SplitPlacementInputsError,
    root: &str,
) -> Value {
    // What: The inner error record.
    // Why:  Its fields match the Node error properties the capture recorded.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert("name".to_string(), Value::String(error.name().to_string()));
    match error {
        SplitPlacementInputsError::Read {
            path,
            ..
        } => {
            let _ = record.insert(
                "message".to_string(),
                Value::String("<os-error>".to_string()),
            );
            if let Some(code) = error.code() {
                let _ = record.insert("code".to_string(), Value::String(code.to_string()));
            }
            let _ = record.insert(
                "path".to_string(),
                Value::String(replace_root(&path.to_string_lossy(), root)),
            );
        }
        SplitPlacementInputsError::Parse {
            ..
        } => {
            let _ = record.insert(
                "message".to_string(),
                Value::String("<json-parse-error>".to_string()),
            );
        }
        SplitPlacementInputsError::NotObject {
            ..
        } => {
            let _ = record.insert("message".to_string(), Value::String(error.message()));
        }
    }
    // What: The outer refusal envelope.
    // Why:  Every rejected outcome uses one shape.
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_string(), Value::Bool(false));
    let _ = envelope.insert("error".to_string(), Value::Object(record));
    return Value::Object(envelope);
}

// Build the captured JSON shape of one lifted crates record.
//
// In TS you'd write (pseudocode):
// ```ts
// {
//   crates: [...held.crates.entries()],
//   chainsOfFiles: [...held.chainsOfFiles.entries()],
// }
// ```
fn lifted_value(held: &git_policy_cli_container_tests::split_dependency_uses::LiftedCrates) -> Value {
    // What: The crate map's key and value pairs.
    // Why:  Pair arrays keep keys and crate records explicit.
    let mut crates: Vec<Value> = Vec::new();
    for (name, crate_record) in &held.crates {
        // What: One crate record as its serialized JSON shape.
        // Why:  The record's sets serialize as sorted arrays.
        let crate_value = serde_json::to_value(crate_record).expect("lifted crate serializes");
        crates.push(Value::Array(vec![
            Value::String(name.clone()),
            crate_value,
        ]));
    }
    // What: The file chain map's key and value pairs.
    // Why:  Pair arrays keep each absolute file and its module chain explicit.
    let mut chains: Vec<Value> = Vec::new();
    for (file, chain) in &held.chains_of_files {
        // What: The file's path as text.
        // Why:  The captured map key is a path string.
        let path_text: String = file.to_string_lossy().into_owned();
        // What: One module chain as serialized JSON.
        // Why:  The chain keeps file-derived module order.
        let chain_value = serde_json::to_value(chain).expect("module chain serializes");
        chains.push(Value::Array(vec![
            Value::String(path_text),
            chain_value,
        ]));
    }
    // What: The lifted crates record's members.
    // Why:  Both maps are compared under their captured names.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert("crates".to_string(), Value::Array(crates));
    let _ = record.insert("chainsOfFiles".to_string(), Value::Array(chains));
    return Value::Object(record);
}

// Sort one map pair array by its key so map iteration order does not decide comparison.
//
// In TS you'd write (pseudocode):
// ```ts
// pairs.sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0);
// ```
fn sort_pair_array(value: &Value) -> Value {
    // What: The pairs to compare.
    // Why:  A map's key order is unordered, so both sides sort by key.
    let mut items: Vec<Value> = match value.as_array() {
        Some(found) => found.clone(),
        None => return value.clone(),
    };
    items.sort_by(|left, right| {
        // What: The left pair's string key.
        // Why:  Only its key orders the pair in the map.
        let left_key: &str = left
            .get(0)
            .and_then(Value::as_str)
            .unwrap_or("");
        // What: The right pair's string key.
        // Why:  Only its key orders the pair in the map.
        let right_key: &str = right
            .get(0)
            .and_then(Value::as_str)
            .unwrap_or("");
        return left_key.cmp(right_key);
    });
    return Value::Array(items);
}

// Canonicalize unordered map pairs for a lifted crates outcome.
//
// In TS you'd write (pseudocode):
// ```ts
// if (operation === 'liftedCratesOf' && value.ok) sortMapPairs(value.value);
// ```
fn canonical_lifted_outcome(
    operation: &str,
    value: Value,
) -> Value {
    if operation != "liftedCratesOf" {
        return value;
    }
    if let Value::Object(mut envelope) = value {
        if envelope.get("ok") == Some(&Value::Bool(true))
            && let Some(Value::Object(mut inner)) = envelope.remove("value")
        {
            for key in ["crates", "chainsOfFiles"] {
                if let Some(field) = inner.remove(key) {
                    let _ = inner.insert(key.to_string(), sort_pair_array(&field));
                }
            }
            let _ = envelope.insert("value".to_string(), Value::Object(inner));
        }
        return Value::Object(envelope);
    }
    return value;
}

/// Run one captured case from the committed corpus.
///
/// What:
///  materializes the case tree,
///  runs the assigned public function,
///  normalizes only the disposable root and map key order,
///  and asserts the captured TypeScript envelope.
/// Why:
///  Every captured case and every named TypeScript case replays one exact
///  oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(await outcomeOf(case.request), case.expected);
/// ```
pub fn run_case(case_name: &str) {
    // What: The disposable tree and the committed case record.
    // Why:  Both stay alive until the outcome is compared.
    let (_temporary, root, case) = materialize_case(case_name);
    // What: The operation the case names.
    // Why:  It selects the public function and output shape.
    let operation: &str = case["operation"]
        .as_str()
        .expect("operation is a string");
    let request: &Value = &case["request"];
    // What: The disposable root as text for normalization.
    // Why:  Every path under it becomes `<root>` in the compared envelope.
    let root_text: String = root.to_string_lossy().into_owned();
    // What: The actual normalized outcome envelope.
    // Why:  It is compared with the captured expected envelope.
    let actual: Value = match operation {
        "libraryManifestOf" => {
            // What: The pure input root text.
            // Why:  This helper is pure and reads no fixture file.
            let input_root: &str = request["root"].as_str().expect("root is a string");
            // What: The pure input library name.
            // Why:  The helper joins this name into the manifest path.
            let library: &str = request["library"]
                .as_str()
                .expect("library is a string");
            // What: The manifest path the helper returns.
            // Why:  It is compared as a plain string value.
            let path = library_manifest_of(Path::new(input_root), library);
            success_envelope(Value::String(path.to_string_lossy().into_owned()), "")
        }
        "namedInTree" => {
            // What: The pure input root text.
            // Why:  The helper computes a relative name from it.
            let input_root: &str = request["root"].as_str().expect("root is a string");
            // What: The pure input absolute path text.
            // Why:  The helper names it relative to the input root.
            let input_path: &str = request["path"].as_str().expect("path is a string");
            // What: The tree-relative path name.
            // Why:  It is compared as a plain string value.
            let named: String = named_in_tree(Path::new(input_root), Path::new(input_path));
            success_envelope(Value::String(named), "")
        }
        "libraryManifestUsesOf" => {
            // What: The lifted libraries in requested order.
            // Why:  Their manifests are read in this order.
            let lifted: Vec<String> = string_list(&request["lifted"]);
            // What: The folded crate names.
            // Why:  A folded crate is counted as the program before order is asked.
            let folded: Vec<String> = string_list(&request["folded"]);
            // What: The crate order.
            // Why:  It ranks a named library above or below its user.
            let order: Vec<String> = string_list(&request["order"]);
            match library_manifest_uses_of(
                root.as_path(),
                lifted.as_slice(),
                folded.as_slice(),
                order.as_slice(),
            ) {
                Ok(uses) => {
                    // What: The manifest uses as their captured JSON shape.
                    // Why:  Fields and order match the TypeScript answer.
                    let value = serde_json::to_value(uses).expect("manifest uses serialize");
                    success_envelope(value, root_text.as_str())
                }
                Err(error) => error_envelope(&error, root_text.as_str()),
            }
        }
        "liftedCratesOf" => {
            // What: The reading context for the disposable root.
            // Why:  The existing lifted source reader takes a context.
            let context: ReadingContext = ReadingContext::new(root.clone());
            match read_lifted_library_sources(&context) {
                Ok(libraries) => {
                    // What: The program root names the caller supplies.
                    // Why:  They are copied into each lifted crate record.
                    let mut program_roots: BTreeSet<String> = BTreeSet::new();
                    for name in string_list(&request["programRoots"]) {
                        let _ = program_roots.insert(name);
                    }
                    // What: The lifted crates and per-file chains.
                    // Why:  This is the public reading under test.
                    let held = lifted_crates_of(libraries.as_slice(), &program_roots);
                    // What: The captured JSON shape of that reading.
                    // Why:  Maps are canonicalized as key-sorted pairs.
                    let value: Value = lifted_value(&held);
                    success_envelope(value, root_text.as_str())
                }
                Err(error) => error_envelope(&error, root_text.as_str()),
            }
        }
        other => panic!("unknown operation {other}"),
    };
    restore_unreadable(&case, root.as_path());
    // What: The captured TypeScript answer.
    // Why:  It is the durable oracle for this case.
    let expected: Value = canonical_lifted_outcome(operation, case["expected"].clone());
    // What: The actual answer with unordered map pairs canonicalized.
    // Why:  Both sides compare equal when key sets match regardless of map iteration order.
    let compared_actual: Value = canonical_lifted_outcome(operation, actual);
    assert_eq!(
        &compared_actual,
        &expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&compared_actual).expect("actual serializes"),
        serde_json::to_string_pretty(&expected).expect("expected serializes")
    );
}

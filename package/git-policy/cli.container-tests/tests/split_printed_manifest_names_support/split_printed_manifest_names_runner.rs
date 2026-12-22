//! What:
//!  One committed reference case replayed against the Rust reading.
//! Why:
//!  Every case file holds the TypeScript request and expected outcome,
//!  and the runner compares the Rust answer with it after root normalization.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runCase(caseName)).toEqual(expected);
//! ```

/// Import the fixture materializer and normalizer.
use super::split_printed_manifest_names_fixture_tree::{
    MaterializedCase,
    materialize_case,
    normalize_value,
};
/// Import the existing crate-source reader and record.
use git_policy_cli_container_tests::source_layout_repair_placement::{
    RepairCrateSources,
    read_repair_crate_sources,
};
/// Import the existing code blanker.
use git_policy_cli_container_tests::source_placement_code_regions::code_in;
/// Import the byte-test code region readers.
use git_policy_cli_container_tests::split_printed_manifest_names_byte_test_code_regions::{
    body_closes_at,
    body_opens_at,
    call_of_body,
    is_one_signature,
    parameter_in,
};
/// Import the declaration reader.
use git_policy_cli_container_tests::split_printed_manifest_names_byte_test_declarations::byte_test_declarations_in;
/// Import the published-name readers.
use git_policy_cli_container_tests::split_printed_manifest_names_published_names::{
    module_names_of,
    module_path_of,
    module_root_of,
    published_key_of,
    published_names_of,
};
/// Import the lifted-library file filter.
use git_policy_cli_container_tests::split_printed_manifest_names_round_eight::round_eight;
/// Import the lifted-library reader.
use git_policy_cli_container_tests::split_printed_manifest_names_round_eight_libraries::libraries_of;
/// Import JSON values and ordered maps for compared outcomes.
use serde_json::{
    Map,
    Number,
    Value,
};
/// Import path types for the root and fixture paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One JSON object from key and value pairs.
/// Why:
///  Avoids an unwrapping macro while building compared values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// What:
///  One captured success outcome.
/// Why:
///  Every case file wraps its value with the same two fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value };
/// ```
fn success_value(value: Value) -> Value {
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// What:
///  One captured refusal outcome.
/// Why:
///  Rejection cases record the error name and message separately from values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message } };
/// ```
fn failure_value(
    name: &str,
    message: &str,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(name.to_string())),
                ("message", Value::String(message.to_string())),
            ]),
        ),
    ]);
}

/// What:
///  One list of JSON strings.
/// Why:
///  Every captured string list compares as one serde value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// items.map((item) => String(item));
/// ```
fn string_list(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

/// What:
///  The crate sources of one materialized tree,
///  or the refusal value.
/// Why:
///  Every tree operation reads the same source walk once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readCrateSources({ root });
/// ```
fn crate_sources_of(root: &Path) -> Result<RepairCrateSources, Value> {
    return match read_repair_crate_sources(root) {
        Ok(sources) => Ok(sources),
        Err(error) => Err(failure_value("Error", error.to_string().as_str())),
    };
}

/// What:
///  Evaluate one round-eight fixture case.
/// Why:
///  The round reading is the type the named TypeScript tests compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await roundEight({ root, sources });
/// ```
fn evaluate_round_eight(root: &Path) -> Value {
    let sources: RepairCrateSources = match crate_sources_of(root) {
        Ok(found) => found,
        Err(value) => return value,
    };
    return match round_eight(root, &sources) {
        Ok(reading) => {
            success_value(serde_json::to_value(&reading).expect("round reading serializes as JSON"))
        }
        Err(error) => failure_value("Error", error.message()),
    };
}

/// What:
///  Evaluate one published-name or module-path fixture case.
/// Why:
///  The named operations all share the crate sources and source root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// modulePathOf({ sources, sourceRoot, source });
/// ```
fn evaluate_published(
    operation: &str,
    request: &Value,
    root: &Path,
) -> Value {
    let sources: RepairCrateSources = match crate_sources_of(root) {
        Ok(found) => found,
        Err(value) => return value,
    };
    // The crate's source folder in this materialized tree.
    let source_root: PathBuf = root.join("package/git-policy/cli/src");
    // The file the request names, rooted in this tree.
    let source: PathBuf = root.join(request["source"].as_str().unwrap_or(""));
    return match operation {
        "moduleRootOf" => {
            let found: PathBuf = module_root_of(&sources, source_root.as_path());
            success_value(Value::String(found.to_string_lossy().into_owned()))
        }
        "moduleNamesOf" => success_value(string_list(&module_names_of(
            &sources,
            source_root.as_path(),
            source.as_path(),
        ))),
        "modulePathOf" => success_value(Value::String(module_path_of(
            &sources,
            source_root.as_path(),
            source.as_path(),
        ))),
        "publishedKeyOf" => success_value(Value::String(published_key_of(
            &sources,
            source_root.as_path(),
            source.as_path(),
            request["name"].as_str().expect("name is text"),
        ))),
        "publishedNamesOf" => {
            let names = published_names_of(root, &sources);
            let entries: Vec<String> = names.entries.iter().cloned().collect();
            let mut fields: Vec<(&str, Value)> = vec![("entries", string_list(&entries))];
            if let Some(problem) = names.problem {
                fields.push(("problem", Value::String(problem)));
            }
            success_value(object_of(fields))
        }
        _ => panic!("unknown published operation {operation}"),
    };
}

/// What:
///  Evaluate one lifted-libraries fixture case.
/// Why:
///  The case passes paths inside the materialized tree and compares the lifted set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await librariesOf({ root, sources, sourceRoot, paths });
/// ```
fn evaluate_libraries(
    request: &Value,
    root: &Path,
) -> Value {
    let sources: RepairCrateSources = match crate_sources_of(root) {
        Ok(found) => found,
        Err(value) => return value,
    };
    // The crate's source folder in this materialized tree.
    let source_root: PathBuf = root.join("package/git-policy/cli/src");
    // The absolute paths the case asks about.
    let paths: Vec<PathBuf> = request["paths"]
        .as_array()
        .expect("paths list is present")
        .iter()
        .map(|item| return root.join(item.as_str().expect("path is text")))
        .collect();
    return match libraries_of(root, &sources, source_root.as_path(), &paths[..]) {
        Ok(lifted) => {
            let mut names: Vec<String> = lifted
                .in_libraries
                .iter()
                .map(|path| return path.to_string_lossy().into_owned())
                .collect();
            names.sort();
            let mut fields: Vec<(&str, Value)> = vec![("inLibraries", string_list(&names))];
            if let Some(problem) = lifted.lifted_problem {
                fields.push(("liftedProblem", Value::String(problem)));
            }
            success_value(object_of(fields))
        }
        Err(error) => failure_value("Error", error.message()),
    };
}

/// What:
///  Evaluate one pure declaration-reading fixture case.
/// Why:
///  The code-region and declaration readers take text and return typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bodyClosesAt({ text, open });
/// ```
fn evaluate_declarations(
    operation: &str,
    request: &Value,
) -> Value {
    let text: &str = request["text"].as_str().unwrap_or("");
    return match operation {
        "codeIn" => success_value(Value::String(code_in(text))),
        "bodyOpensAt" => {
            let from: usize = request["from"].as_u64().expect("from is a number") as usize;
            let position: i64 = match body_opens_at(text, from) {
                Some(at) => at as i64,
                None => -1,
            };
            success_value(Value::Number(Number::from(position)))
        }
        "bodyClosesAt" => {
            let open: usize = request["open"].as_u64().expect("open is a number") as usize;
            let position: i64 = match body_closes_at(text, open) {
                Some(at) => at as i64,
                None => -1,
            };
            success_value(Value::Number(Number::from(position)))
        }
        "parameterIn" => success_value(Value::String(parameter_in(
            request["signature"].as_str().expect("signature is text"),
        ))),
        "isOneSignature" => success_value(Value::Bool(is_one_signature(
            request["signature"].as_str().expect("signature is text"),
        ))),
        "callOfBody" => {
            let call = call_of_body(
                request["body"].as_str().expect("body is text"),
                request["parameter"].as_str().expect("parameter is text"),
            );
            match call {
                Some(found) => {
                    success_value(serde_json::to_value(&found).expect("call serializes as JSON"))
                }
                None => success_value(Value::Null),
            }
        }
        "byteTestDeclarationsIn" => success_value(
            serde_json::to_value(byte_test_declarations_in(text))
                .expect("declarations serialize as JSON"),
        ),
        _ => panic!("unknown declaration operation {operation}"),
    };
}

/// What:
///  Replay one committed fixture case and compare its normalized outcome.
/// Why:
///  Each captured case is the durable oracle for one behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: caseName, fn() { expect(rustAnswer()).toEqual(expected); } });
/// ```
pub fn run_case(case_name: &str) {
    let materialized: MaterializedCase = materialize_case(case_name);
    let MaterializedCase {
        temporary: _temporary,
        root,
        case_json,
    } = materialized;
    let request: &Value = &case_json["request"];
    let operation: &str = request["operation"].as_str().expect("operation is text");
    let outcome: Value = match operation {
        "roundEight" => evaluate_round_eight(root.as_path()),
        "moduleRootOf" | "moduleNamesOf" | "modulePathOf" | "publishedKeyOf"
        | "publishedNamesOf" => evaluate_published(operation, request, root.as_path()),
        "librariesOf" => evaluate_libraries(request, root.as_path()),
        "codeIn"
        | "bodyOpensAt"
        | "bodyClosesAt"
        | "parameterIn"
        | "isOneSignature"
        | "callOfBody"
        | "byteTestDeclarationsIn" => evaluate_declarations(operation, request),
        _ => panic!("unknown operation {operation}"),
    };
    let normalized: Value = normalize_value(&outcome, root.as_path());
    let expected: &Value = &case_json["expected"];
    assert_eq!(&normalized, expected, "case {case_name}");
}

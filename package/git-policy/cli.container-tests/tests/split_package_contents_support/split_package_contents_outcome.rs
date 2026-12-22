//! What:
//!  Run one captured case through the Rust package contents readers and compare its
//!  normalized outcome.
//! Why:
//!  The corpus stores TypeScript outcomes with only the disposable root and operating-system
//!  error detail normalized.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(normalize(run(request))).toEqual(case.expected);
//! ```

/// Import the public package contents facade.
use git_policy_cli_container_tests::split_package_contents::{
    LiftedPackageHolds,
    PackageFacts,
    package_source_count_of,
    program_packages_in,
    what_a_lifted_package_holds,
    why_the_package_falls_short,
};
/// Import JSON value and object types for captured outcomes.
use serde_json::{
    Map,
    Value,
};
/// Import collection types for sorted source text maps.
use std::collections::BTreeMap;
/// Import filesystem operations for fixture reads.
use std::fs;
/// Import path types for roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

use super::error_outcome;
use super::make_readable;
use super::materialize_case;
use super::string_list;
use super::success_outcome;

// Whether text carries an operating-system read error detail.
fn has_os_error(text: &str) -> bool {
    return text.contains("(os error ")
        || text.contains("EACCES:")
        || text.contains("ENOENT:")
        || text.contains("EISDIR:")
        || text.contains("Permission denied");
}

// Normalize one sentence the corpus capture documented.
fn normalize_string(
    text: &str,
    root: &str
) -> String {
    // The sentence with its disposable root replaced.
    let mut out: String = if root.is_empty() {
        text.to_string()
    } else {
        text.replace(root, "<root>")
    };
    if has_os_error(out.as_str()) {
        out = "<os-error>".to_string();
    }
    return out;
}

// Normalize every string inside one outcome record.
fn normalize_value(
    value: &Value,
    root: &str
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_string(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

// Read one operation's outcome from the materialized tree.
fn outcome_of(
    operation: &str,
    request: &Value,
    root: &Path
) -> Value {
    return match operation {
        "programPackagesIn" => {
            let manifest_path: PathBuf = root.join(
                request["manifest"]
                    .as_str()
                    .expect("manifest path is a string"),
            );
            let text: String = fs::read_to_string(manifest_path.as_path())
                .expect("manifest fixture is readable");
            let folded: Vec<String> = string_list(&request["folded"]);
            let answer = program_packages_in(text.as_str(), folded.as_slice());
            success_outcome(serde_json::to_value(&answer).expect("program packages serialize"))
        }
        "whatALiftedPackageHolds" => {
            let manifest_path: PathBuf = root.join(
                request["manifest"]
                    .as_str()
                    .expect("manifest path is a string"),
            );
            let manifest_text: String = fs::read_to_string(manifest_path.as_path())
                .expect("manifest fixture is readable");
            // Each text fixture keyed by its absolute path in sorted order.
            let mut texts: BTreeMap<PathBuf, String> = BTreeMap::new();
            for rel in string_list(&request["texts"]) {
                let file: PathBuf = root.join(rel.as_str());
                let text: String = fs::read_to_string(file.as_path())
                    .expect("source fixture is readable");
                let _ = texts.insert(file, text);
            }
            let sibling_libraries: Vec<String> = string_list(&request["siblingLibraries"]);
            let program_packages: Vec<String> = string_list(&request["programPackages"]);
            let program_crate_path: Option<&str> = request["programCratePath"].as_str();
            let answer = what_a_lifted_package_holds(LiftedPackageHolds {
                root,
                library: request["library"]
                    .as_str()
                    .expect("library is a string"),
                manifest: manifest_text.as_str(),
                manifest_stands: request["manifestStands"]
                    .as_bool()
                    .expect("manifestStands is a boolean"),
                texts: &texts,
                sibling_libraries: &sibling_libraries,
                program_packages: &program_packages,
                program_crate_path,
            });
            success_outcome(serde_json::to_value(&answer).expect("package facts serialize"))
        }
        "packageSourceCountOf" => {
            let library: &str = request["library"]
                .as_str()
                .expect("library is a string");
            match package_source_count_of(root, library) {
                Ok(count) => success_outcome(Value::from(count as u64)),
                Err(error) => error_outcome(error.name(), error.message().as_str()),
            }
        }
        "whyThePackageFallsShort" => {
            let facts: PackageFacts = serde_json::from_value(request["packageFacts"].clone())
                .expect("package facts request is valid");
            let named: &str = request["named"].as_str().expect("named is a string");
            let said: Vec<String> = why_the_package_falls_short(&facts, named);
            success_outcome(serde_json::to_value(&said).expect("sentences serialize"))
        }
        other => panic!("unknown operation {other}"),
    };
}

/// What:
///  Run one captured case from the committed corpus against the Rust readers.
/// Why:
///  Every TypeScript success and rejection outcome compares as one normalized JSON value.
pub fn run_case(case_name: &str) {
    let (temp, root, case) = materialize_case(case_name);
    let request: &Value = &case["request"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let root_text: String = root.to_string_lossy().into_owned();
    let outcome: Value = outcome_of(operation, request, root.as_path());
    for rel in string_list(&request["unreadable"]) {
        let target: PathBuf = root.join(rel.as_str());
        if target.is_dir() {
            make_readable(target.as_path());
        }
    }
    let actual: Value = normalize_value(&outcome, root_text.as_str());
    let expected: &Value = &case["expected"];
    drop(temp);
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

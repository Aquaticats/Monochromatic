//! Operation dispatch for the committed split lifted crate names fixture cases.

use git_policy_cli_container_tests::split_lifted_crate_names_library_names::{
    crate_path_of,
    library_crate_name_of,
    library_manifest_path_of,
    library_package_folder_of,
};
use git_policy_cli_container_tests::split_lifted_crate_names_lifted_libraries::{
    lifted_libraries_in,
    lifted_libraries_of,
    lifted_libraries_reading_of,
};
use git_policy_cli_container_tests::split_lifted_crate_names_sentences::{
    SentenceReading,
    every_library_sentence_of,
    one_library_sentence_of,
};
use git_policy_cli_container_tests::split_lifted_crate_names_standing_packages::{
    StandingLiftedPackagesReading,
    standing_lifted_packages_of,
};
use serde_json::Map;
use serde_json::Value;
use std::path::Path;

use super::error_outcome;
use super::string_list;
use super::success_outcome;

// Serialize one sentence reading the case request holds.
fn reading_of(value: &Value) -> SentenceReading {
    return SentenceReading {
        library: value["library"]
            .as_str()
            .expect("library is a string")
            .to_string(),
        manifest: value["manifest"]
            .as_str()
            .expect("manifest is a string")
            .to_string(),
        package_sources: value["packageSources"]
            .as_u64()
            .expect("packageSources is a number") as usize,
        named_places: value["namedPlaces"]
            .as_u64()
            .expect("namedPlaces is a number") as usize,
        still_standing: string_list(&value["stillStanding"]),
        lifted: value["lifted"].as_bool().expect("lifted is a boolean"),
        why: string_list(&value["why"]),
    };
}

// Serialize one standing packages reading into the captured object shape.
fn standing_value(reading: &StandingLiftedPackagesReading) -> Value {
    // One JSON object per standing package.
    let mut package_values: Vec<Value> = Vec::new();
    for package in &reading.packages {
        let mut package_map: Map<String, Value> = Map::new();
        let _ = package_map.insert(
            "library".to_string(),
            Value::String(package.library.clone()),
        );
        let _ = package_map.insert(
            "fileRuleAllowList".to_string(),
            Value::String(package.file_rule_allow_list.to_string_lossy().into_owned()),
        );
        let _ = package_map.insert(
            "folderRuleAllowList".to_string(),
            Value::String(
                package
                    .folder_rule_allow_list
                    .to_string_lossy()
                    .into_owned(),
            ),
        );
        package_values.push(Value::Object(package_map));
    }
    // The reading's packages and optional problem.
    let mut reading_map: Map<String, Value> = Map::new();
    let _ = reading_map.insert("packages".to_string(), Value::Array(package_values));
    if let Some(problem) = &reading.problem {
        let _ = reading_map.insert("problem".to_string(), Value::String(problem.clone()));
    }
    return Value::Object(reading_map);
}

/// Run one captured case's operation and build its outcome object.
pub(super) fn outcome_of(
    operation: &str,
    request: &Value,
    root: &Path,
) -> Value {
    return match operation {
        "liftedLibrariesReadingOf" => {
            let reading = lifted_libraries_reading_of(root);
            success_outcome(serde_json::to_value(&reading).expect("reading serializes"))
        }
        "liftedLibrariesIn" => {
            let reading = lifted_libraries_in(root);
            success_outcome(serde_json::to_value(&reading).expect("reading serializes"))
        }
        "liftedLibrariesOf" => match lifted_libraries_of(root) {
            Ok(value) => success_outcome(serde_json::to_value(&value).expect("lists serialize")),
            Err(error) => error_outcome(error.name(), error.message()),
        },
        "libraryPackageFolderOf" => {
            let given_root: &str = request["root"].as_str().expect("root is a string");
            let library: &str = request["library"].as_str().expect("library is a string");
            let folder = library_package_folder_of(Path::new(given_root), library);
            success_outcome(Value::String(folder.to_string_lossy().into_owned()))
        }
        "libraryManifestPathOf" => {
            let given_root: &str = request["root"].as_str().expect("root is a string");
            let library: &str = request["library"].as_str().expect("library is a string");
            let manifest = library_manifest_path_of(Path::new(given_root), library);
            success_outcome(Value::String(manifest.to_string_lossy().into_owned()))
        }
        "libraryCrateNameOf" => {
            let library: &str = request["library"].as_str().expect("library is a string");
            success_outcome(Value::String(library_crate_name_of(library)))
        }
        "cratePathOf" => {
            let library: &str = request["library"].as_str().expect("library is a string");
            success_outcome(Value::String(crate_path_of(library)))
        }
        "oneLibrarySentenceOf" => {
            let reading: SentenceReading = reading_of(&request["reading"]);
            success_outcome(Value::String(one_library_sentence_of(&reading)))
        }
        "everyLibrarySentenceOf" => {
            let items = request["readings"].as_array().expect("readings are a list");
            let mut readings: Vec<SentenceReading> = Vec::new();
            for item in items {
                readings.push(reading_of(item));
            }
            success_outcome(Value::String(every_library_sentence_of(
                readings.as_slice(),
            )))
        }
        "standingLiftedPackagesOf" => match standing_lifted_packages_of(root) {
            Ok(reading) => success_outcome(standing_value(&reading)),
            Err(error) => error_outcome(error.name(), error.message()),
        },
        other => panic!("unknown operation {other}"),
    };
}

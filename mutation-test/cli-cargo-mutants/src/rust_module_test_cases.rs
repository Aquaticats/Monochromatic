//! One assertion helper per captured fixture suite for the Rust module scanner tests.

/// Import Cargo target parsing for the target fixture cases.
use crate::rust_module_cargo_targets::parse_cargo_targets;
/// Import module declaration scanning for the declaration fixture cases.
use crate::rust_module_declarations::module_declarations;
/// Import the excluded mutant kinds and argument builder fixture cases.
use crate::rust_module_excluded_mutants::{
    EXCLUDED_MUTANT_KINDS,
    exclusion_arguments,
};
/// Import referenced-name and root re-export scanning for their fixture cases.
use crate::rust_module_scan::{
    referenced_names,
    root_reexports,
};
/// Import the insertion-ordered name set used by referenced-name cases.
use crate::rust_module_string_set::StringSet;
/// Import the target module scanner for file-backed crate cases.
use crate::rust_module_target_scan::scan_target_modules;
/// Import the test-scope functions and result type for their fixture cases.
use crate::rust_module_test_scope::{
    TestScope,
    reaching_modules,
    scope_filterset,
    test_scope,
};
/// Import the shared fixture copy and assertion helpers.
use crate::rust_module_test_support::{
    FixtureCrate,
    assert_error_case,
    assert_outcome,
    assert_value_case,
    case_name,
    copy_fixture_crate,
    find_case,
    normalized_target_modules,
    read_fixture_json,
    string_list,
};
/// Import Rust tokenization for source-text fixture cases.
use crate::rust_module_tokens::tokenize_rust;
/// Import the generic JSON value type read from fixture files.
use serde_json::Value;
/// Import ordered maps for re-export fixture comparisons.
use std::collections::BTreeMap;
/// Import the path type for disposable crate directories.
use std::path::Path;

/// Assert one token fixture case.
pub(crate) fn assert_token_case(name: &str) {
    let document = read_fixture_json("tokenize-rust-cases.json");
    let case = find_case(&document, "cases", name);
    let text: &str = case["input"]["text"].as_str().expect("source text");
    assert_value_case(case, &tokenize_rust(text));
}

/// Assert one declaration fixture case.
pub(crate) fn assert_declaration_case(name: &str) {
    let document = read_fixture_json("module-declarations-cases.json");
    let case = find_case(&document, "cases", name);
    let text: &str = case["input"]["text"].as_str().expect("source text");
    let tokens = tokenize_rust(text);
    assert_value_case(case, &module_declarations(&tokens));
}

/// Assert one referenced-names fixture case.
pub(crate) fn assert_referenced_names_case(name: &str) {
    let document = read_fixture_json("module-scan-cases.json");
    let case = find_case(&document, "referencedNames", name);
    let input: &Value = &case["input"];
    let source: &str = input["source"].as_str().expect("source text");
    let mut roots: StringSet = StringSet::new();
    for root in string_list(&input["roots"]) {
        roots.insert(root);
    }
    let depth: usize = usize::try_from(input["depth"].as_u64().expect("depth is a number"))
        .expect("depth fits in usize");
    let tokens = tokenize_rust(source);
    let mut names: Vec<String> = referenced_names(&tokens, &roots, depth).into_entries();
    names.sort();
    assert_value_case(case, &names);
}

/// Assert one root-re-exports fixture case.
pub(crate) fn assert_root_reexports_case(name: &str) {
    let document = read_fixture_json("module-scan-cases.json");
    let case = find_case(&document, "rootReexports", name);
    let source: &str = case["input"]["source"].as_str().expect("source text");
    let tokens = tokenize_rust(source);
    assert_value_case(case, &root_reexports(&tokens));
}

/// Assert one Cargo target fixture case.
pub(crate) fn assert_parse_targets_case(name: &str) {
    let document = read_fixture_json("cargo-targets-cases.json");
    let case = find_case(&document, "cases", name);
    let input: &Value = &case["input"];
    let manifest: &str = input["manifest"].as_str().expect("manifest text");
    let directory: &str = input["directory"].as_str().expect("directory text");
    let result = parse_cargo_targets(manifest, directory);
    assert_outcome(case, result, None);
}

/// Assert one target module scan fixture case.
pub(crate) fn assert_scan_target_modules_case(name: &str) {
    let document = read_fixture_json("scan-target-modules-cases.json");
    let case = find_case(&document, "cases", name);
    let input: &Value = &case["input"];
    let crate_copy: FixtureCrate = copy_fixture_crate(input["crate"].as_str().expect("crate path"));
    let crate_directory: &Path = &crate_copy.directory;
    let crate_text: String = crate_directory.to_string_lossy().into_owned();
    let root: String = crate_directory
        .join(input["root"].as_str().expect("root path"))
        .to_string_lossy()
        .into_owned();
    let mut roots: StringSet = StringSet::new();
    for root_name in string_list(&input["roots"]) {
        roots.insert(root_name);
    }
    match scan_target_modules(&root, &roots) {
        Ok(scanned) => {
            assert_eq!(
                &normalized_target_modules(&scanned, crate_directory),
                &case["outcome"]["value"],
                "case {}",
                case_name(case)
            );
        }
        Err(error) => assert_error_case(case, &error, Some(&crate_text)),
    }
}

/// Assert one reaching-modules fixture case.
pub(crate) fn assert_reaching_modules_case(name: &str) {
    let document = read_fixture_json("test-scope-cases.json");
    let case = find_case(&document, "reachingModules", name);
    let input: &Value = &case["input"];
    let mut importers: BTreeMap<String, StringSet> = BTreeMap::new();
    for entry in input["importers"].as_array().expect("importers array") {
        let pair: &Vec<Value> = entry.as_array().expect("importer pair");
        let key: String = pair[0].as_str().expect("module name").to_string();
        let mut set: StringSet = StringSet::new();
        for importer in string_list(&pair[1]) {
            set.insert(importer);
        }
        importers.insert(key, set);
    }
    let start: Vec<String> = string_list(&input["start"]);
    let result = reaching_modules(&importers, &start);
    assert_value_case(case, &result);
}

/// Read one `TestScope` value from a fixture input.
fn scope_from_json(value: &Value) -> TestScope {
    return TestScope {
        library_modules: string_list(&value["libraryModules"]),
        library_module_count: usize::try_from(
            value["libraryModuleCount"].as_u64().expect("module count"),
        )
        .expect("module count fits in usize"),
        test_targets: string_list(&value["testTargets"]),
        mutated_modules: string_list(&value["mutatedModules"]),
    };
}

/// Assert one scope filterset fixture case.
pub(crate) fn assert_scope_filterset_case(name: &str) {
    let document = read_fixture_json("test-scope-cases.json");
    let case = find_case(&document, "scopeFilterset", name);
    let scope: TestScope = scope_from_json(&case["input"]["scope"]);
    let result = scope_filterset(&scope);
    assert_outcome(case, result, None);
}

/// Assert one test scope fixture case.
pub(crate) fn assert_test_scope_case(name: &str) {
    let document = read_fixture_json("test-scope-cases.json");
    let case = find_case(&document, "testScope", name);
    let input: &Value = &case["input"];
    let crate_copy: FixtureCrate = copy_fixture_crate(input["crate"].as_str().expect("crate path"));
    let crate_text: String = crate_copy.directory.to_string_lossy().into_owned();
    let mutated_files: Vec<String> = string_list(&input["mutatedFiles"]);
    let excluded: Vec<String> = string_list(&input["excludedTestTargets"]);
    let result = test_scope(&crate_text, &mutated_files, &excluded);
    assert_outcome(case, result, Some(&crate_text));
}

/// Assert one excluded-mutants fixture case.
pub(crate) fn assert_excluded_mutants_case(name: &str) {
    let document = read_fixture_json("excluded-mutants-cases.json");
    let case = find_case(&document, "cases", name);
    let input: &Value = &case["input"];
    match input["call"].as_str().expect("call name") {
        "excludedMutantKinds" => assert_value_case(case, &EXCLUDED_MUTANT_KINDS),
        "exclusionArguments" => {
            let arguments: Vec<String> = string_list(&input["arguments"]);
            assert_value_case(case, &exclusion_arguments(&arguments));
        }
        other => panic!("unknown excluded-mutants call {other}"),
    }
}

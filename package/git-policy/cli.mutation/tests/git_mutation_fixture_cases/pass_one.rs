//! What:
//!  Replay the captured pass-one cases against the Rust pass-one module.
//! Why:
//!  The selected modules,
//!  test targets,
//!  filterset and rejection sentences must match the TypeScript source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(await passOneFor(testCase.input), testCase.expected);
//! ```

/// Import the shared fixture field readers and rejection comparison.
use crate::support::{
    assert_tooling_rejection,
    materialize_fixture_crate,
    strings,
    text,
};
/// Import the shared glob-character rule the mutation pass-one reader uses.
use git_policy_cli_container_tests::gate_checks_pass_one::holds_glob_character;
/// Import the pass-one functions and constants under test.
use git_policy_cli_mutation::git_mutation_pass_one::{
    GitMutationPassOne,
    GitMutationPassOneError,
    GitMutationSelectTestsArguments,
    SLOW_TEST_TARGETS,
    pass_one_for,
    pass_one_for_with_shared_selection,
};
/// Import the shared mutation tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared Cargo target parser for the real crate's module tree.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_cargo_targets::parse_cargo_targets;
/// Import manifest reading and lexical path resolution for the real crate.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_paths::{
    read_manifest,
    resolve_path,
};
/// Import the ordered name set the module scanner takes for reference roots.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_string_set::StringSet;
/// Import the shared module scanner for the real crate.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_target_scan::scan_target_modules;
/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the ordered map that holds module names.
use std::collections::BTreeMap;
/// Import borrowed path values for relative source names.
use std::path::Path;

/// Selector that fails a rejected case if pass one calls it.
struct UncalledSelector;

/// Refuse to select tests for a case rejected before selection.
impl GitMutationSelectTestsArguments for UncalledSelector {
    /// Report that a rejected case reached the selector.
    fn select_tests_arguments(
        &self,
        _command: &[String],
        _filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return Err(CargoMutantsToolingError::new("selector must not run"));
    }
}

/// Selector that reports a shared helper failure.
struct FailingSelector;

/// Return one tooling error from the shared selector.
impl GitMutationSelectTestsArguments for FailingSelector {
    /// Refuse the shared command extension.
    fn select_tests_arguments(
        &self,
        _command: &[String],
        _filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return Err(CargoMutantsToolingError::new("shared selector refused"));
    }
}

/// Replay every captured pass-one case.
#[test]
fn git_mutation_pass_one_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/pass-one.json"
    ))
    .expect("the pass-one fixture is JSON");
    let constants: &Value = fixture
        .get("constants")
        .expect("the pass-one fixture holds constants");
    assert_eq!(
        serde_json::to_value(SLOW_TEST_TARGETS).expect("slow targets serialize to JSON"),
        constants["slowTestTargets"],
        "slow test targets differ"
    );
    let crate_folder = materialize_fixture_crate();
    let crate_directory: String = crate_folder
        .path()
        .join("fixture-crate")
        .to_string_lossy()
        .into_owned();
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the pass-one fixture holds cases");
    for test_case in cases {
        let id: &str = text(test_case, "id");
        let input: &Value = &test_case["input"];
        let scopes: Vec<String> = strings(&input["scopes"]);
        let command: Vec<String> = strings(&input["command"]);
        let expected: &Value = &test_case["expected"];
        if expected["ok"].as_bool() == Some(true) {
            let expected_value: &Value = &expected["value"];
            let actual: GitMutationPassOne = pass_one_for_with_shared_selection(
                crate_directory.as_str(),
                scopes.as_slice(),
                command.as_slice(),
            )
            .expect("an accepted pass-one case succeeds");
            let actual_value: Value =
                serde_json::to_value(actual).expect("pass one serializes to JSON");
            assert_eq!(&actual_value, expected_value, "{id}: pass one differs");
        } else {
            let error: GitMutationPassOneError = pass_one_for(
                crate_directory.as_str(),
                scopes.as_slice(),
                command.as_slice(),
                &UncalledSelector,
            )
            .expect_err("a rejected pass-one case fails");
            assert_tooling_rejection(id, error.name(), error.to_string().as_str(), expected);
        }
    }
}

/// Check that the shared glob rule agrees with every captured scope.
#[test]
fn the_shared_glob_character_rule_matches_every_captured_scope() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/pass-one.json"
    ))
    .expect("the pass-one fixture is JSON");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the pass-one fixture holds cases");
    let mut compared: usize = 0;
    for test_case in cases {
        let input: &Value = &test_case["input"];
        let scopes: Vec<String> = strings(&input["scopes"]);
        let refused_as_glob: bool = test_case["expected"]["error"]["message"]
            .as_str()
            .is_some_and(|message| return message.contains(" is a glob;"));
        for scope in scopes {
            assert_eq!(
                holds_glob_character(scope.as_str()),
                refused_as_glob,
                "glob answer for {scope}"
            );
            compared += 1;
        }
    }
    assert!(compared > 0, "the fixture holds at least one scope");
}

/// Check that the selector's own failure reaches the caller unchanged.
#[test]
fn git_mutation_pass_one_propagates_the_selector_error() {
    let crate_folder = materialize_fixture_crate();
    let crate_directory: String = crate_folder
        .path()
        .join("fixture-crate")
        .to_string_lossy()
        .into_owned();
    let scopes: Vec<String> = vec![String::from("src/alpha.rs")];
    let command: Vec<String> = vec![String::from("cargo"), String::from("mutants")];
    let error: GitMutationPassOneError = pass_one_for(
        crate_directory.as_str(),
        scopes.as_slice(),
        command.as_slice(),
        &FailingSelector,
    )
    .expect_err("the selector failure propagates");
    assert_eq!(error.name(), "CargoMutantsToolingError");
    assert_eq!(error.to_string(), "shared selector refused");
}

/// Build a table of the library module names and their source files.
///
/// What:
///  Scans the crate's declared library target once and maps each leaf module name to its
///  crate-relative file text and module path.
/// Why:
///  The old TypeScript test finds each file through module names so a source split moves no test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modules = await scanTargetModules({ root: libraryRoot, referenceRoots: new Set(['crate', 'super']) });
/// ```
fn library_module_table(crate_directory: &str) -> BTreeMap<String, Vec<(String, Vec<String>)>> {
    let manifest_path: String = resolve_path(Path::new(crate_directory), "Cargo.toml")
        .to_string_lossy()
        .into_owned();
    let manifest: String =
        read_manifest(manifest_path.as_str()).expect("the crate manifest is readable");
    let targets = parse_cargo_targets(manifest.as_str(), crate_directory)
        .expect("the crate targets are parsed");
    let mut roots = StringSet::new();
    roots.insert(String::from("crate"));
    roots.insert(String::from("super"));
    let scanned = scan_target_modules(targets.library_root.as_str(), &roots)
        .expect("the library module tree is scanned");
    let crate_root: &Path = Path::new(crate_directory);
    let mut table: BTreeMap<String, Vec<(String, Vec<String>)>> = BTreeMap::new();
    for entry in scanned.modules.iter() {
        let name: &String = match entry.path.last() {
            Some(found) => found,
            None => continue,
        };
        let file_path: &Path = Path::new(entry.file.as_str());
        let relative_path = file_path.strip_prefix(crate_root).unwrap_or(file_path);
        let relative_text: String = relative_path.to_string_lossy().into_owned();
        table
            .entry(name.clone())
            .or_default()
            .push((relative_text, entry.path.clone()));
    }
    return table;
}

/// Read the one declared module a name picks out.
///
/// What:
///  Returns the crate-relative file text and module path of the single file declaring that name.
/// Why:
///  A name declared by zero or several files must fail naming the module rather than be guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (found.length !== 1) throw new Error(`module ${name} has ${found.length} declarations`);
/// ```
fn unique_module(
    modules: &BTreeMap<String, Vec<(String, Vec<String>)>>,
    name: &str,
) -> (String, Vec<String>) {
    let found = modules
        .get(name)
        .unwrap_or_else(|| panic!("the crate declares module {name}"));
    assert_eq!(
        found.len(),
        1,
        "module {name} has one declaration, found {found:?}"
    );
    return found[0].clone();
}

/// Check that pass one selects the measured killer folders of three real library modules.
#[test]
fn real_crate_modules_select_their_measured_killer_folders() {
    let crate_directory: String = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the package folder exists")
        .join("cli")
        .to_string_lossy()
        .into_owned();
    let modules: BTreeMap<String, Vec<(String, Vec<String>)>> =
        library_module_table(crate_directory.as_str());
    let command: Vec<String> = vec![
        String::from("cargo"),
        String::from("mutants"),
        String::from("--"),
        String::from("--"),
        String::from("--skip"),
        String::from("x"),
    ];
    let cases: [(&str, &[&str]); 3] = [
        (
            "answers_to_the_wrappers_own_git_queries",
            &[
                "trying_in_process_answers_first",
                "content_the_parent_commit_already_has",
                "commit_convergence",
                "config_snapshot",
                "typed_configuration_values",
            ],
        ),
        (
            "short_object_names",
            &["short_object_names", "landed_summary"],
        ),
        (
            "repository_location_without_git",
            &[
                "repository_location_without_git",
                "git_system_config",
                "capture_invocation",
                "exact_large_files_a_push_introduces",
            ],
        ),
    ];
    for (module, killers) in cases {
        let (file, path) = unique_module(&modules, module);
        let mutated_folder: String = path
            .first()
            .unwrap_or_else(|| panic!("module {module} has a top-level folder"))
            .clone();
        let scopes: Vec<String> = vec![file];
        let pass_one = pass_one_for_with_shared_selection(
            crate_directory.as_str(),
            scopes.as_slice(),
            command.as_slice(),
        )
        .expect("an accepted pass-one selection succeeds");
        assert_eq!(
            pass_one.scope.mutated_modules,
            vec![mutated_folder],
            "module {module}: mutated folder differs"
        );
        for killer in killers.iter() {
            let (_, killer_path) = unique_module(&modules, killer);
            let killer_folder: String = killer_path
                .first()
                .unwrap_or_else(|| panic!("module {killer} has a top-level folder"))
                .clone();
            assert!(
                pass_one.scope.library_modules.contains(&killer_folder),
                "module {module}: killer {killer} folder {killer_folder} is selected"
            );
        }
        assert!(
            pass_one.filterset.contains("kind(lib) & test(/^(?:"),
            "module {module}: filterset selects library tests: {}",
            pass_one.filterset
        );
    }
}

//! What:
//!  Replays the captured fresh-build profile and workspace fixtures against the Rust port.
//! Why:
//!  every accepted and rejected TypeScript reader branch is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const item of fixture.cases) assertEqual(run(item), item.expected);
//! ```


/// Import the fresh-build profile and target guard operations.
///
/// What:
///     `Profile`,
///     `profile_of_words` and `refuse_a_foreign_target_directory`
///     are the step's pure option and guard functions;
///     their siblings are the workspace readers tested below.
/// Why:
///     the profile fixture pins words,
///     bounds and constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { profileOfWords, refuseAForeignTargetDirectory } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_error::FreshBuildError;
use git_policy_cli_container_tests::fresh_build_steps::{
    BUILD_DEADLINE_MILLISECONDS,
    DEFAULT_BIN_NAME,
    METADATA_DEADLINE_MILLISECONDS,
    Profile,
    profile_of_words,
    refuse_a_foreign_target_directory,
};

/// Import the workspace readers and their record types.
///
/// What:
///     `CargoMember`,
///     `CargoWorkspace`,
///     `member_of` and `workspace_of`
///     read Cargo's metadata answer and find this crate's member;
///     their siblings are the step that calls them.
/// Why:
///     the workspace fixture pins both accepted shapes and all refusal branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { memberOf, workspaceOf } from './native-build-fresh-workspace.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_workspace::{
    CargoMember,
    CargoWorkspace,
    member_of,
    workspace_of,
};

/// Import fixture helpers and JSON values.
///
/// What:
///     `read_fixture`,
///     `strings`,
///     `assert_fixed_message` and `error_record`
///     read and compare captured cases;
///     their siblings are the disposable-root helpers used by the build step test.
/// Why:
///     both fixture files share one replay shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFileSync(...))
/// ```
use crate::fresh_build_support::{
    assert_fixed_message,
    error_record,
    read_fixture,
    strings,
};
use serde_json::{
    Map,
    Value,
};

/// What:
///  `workspace_to_value` turns one parsed workspace record into the captured JSON shape.
/// Why:
///  the fixture records camelCase keys and omits an absent build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ workspaceRoot, targetDirectory, ...(buildDirectory ? { buildDirectory } : {}), members })
/// ```
fn workspace_to_value(workspace: &CargoWorkspace) -> Value {
    // `object` is the ordered JSON object for the workspace record.
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        String::from("workspaceRoot"),
        Value::String(workspace.workspace_root.clone()),
    );
    object.insert(
        String::from("targetDirectory"),
        Value::String(workspace.target_directory.clone()),
    );
    if let Some(directory) = workspace.build_directory.as_ref() {
        object.insert(
            String::from("buildDirectory"),
            Value::String(directory.clone()),
        );
    }
    // `members` lists each member with camelCase keys.
    let mut members: Vec<Value> = Vec::new();
    for member in &workspace.members {
        // `entry` is one member object.
        let mut entry: Map<String, Value> = Map::new();
        entry.insert(
            String::from("name"),
            Value::String(member.name.clone()),
        );
        entry.insert(
            String::from("manifestPath"),
            Value::String(member.manifest_path.clone()),
        );
        members.push(Value::Object(entry));
    }
    object.insert(String::from("members"), Value::Array(members));
    return Value::Object(object);
}

/// What:
///  `workspace_from_fixture` reads one captured workspace input object.
/// Why:
///  `memberOf` cases embed a workspace record in their input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const workspace: CargoWorkspace = input.workspace;
/// ```
fn workspace_from_fixture(value: &Value) -> CargoWorkspace {
    // `workspaceRoot` and `targetDirectory` are required input strings.
    let workspace_root: String = value["workspaceRoot"]
        .as_str()
        .expect("workspaceRoot input")
        .to_owned();
    let target_directory: String = value["targetDirectory"]
        .as_str()
        .expect("targetDirectory input")
        .to_owned();
    let build_directory: Option<String> = value
        .get("buildDirectory")
        .and_then(Value::as_str)
        .map(str::to_owned);
    // `members` collects each captured member input.
    let mut members: Vec<CargoMember> = Vec::new();
    for member in value["members"].as_array().expect("members input") {
        members.push(CargoMember {
            name: member["name"].as_str().expect("member name").to_owned(),
            manifest_path: member["manifestPath"]
                .as_str()
                .expect("member manifestPath")
                .to_owned(),
        });
    }
    return CargoWorkspace {
        workspace_root,
        target_directory,
        build_directory,
        members,
    };
}

/// What:
///  `assert_error_matches` compares one refusal record with a captured expected error.
/// Why:
///  rejected cases compare both the class name and the normalized sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(actual.error.name, expected.error.name);
/// assert.match(actual.error.message, expected.error.message);
/// ```
fn assert_error_matches(
    error: &FreshBuildError,
    expected: &Value,
) {
    // `actual_record` is the typed refusal in the fixture error shape.
    let actual_record: Value = error_record(error);
    assert_eq!(
        actual_record["name"], expected["name"],
        "refusal class name"
    );
    // `message` borrows the compared sentence.
    let actual_message: &str = actual_record["message"]
        .as_str()
        .expect("actual message is text");
    // `expected_message` borrows the captured pattern.
    let expected_message: &str = expected["message"]
        .as_str()
        .expect("expected message is text");
    assert_fixed_message(actual_message, expected_message);
}

/// Every captured profile word case and constant matches the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('profile', async () => { ... });
/// ```
#[test]
fn profile_words_and_constants_match_captured_cases() {
    // `fixture` is the committed profile document.
    let fixture: Value = read_fixture("profile.json");
    // `constants` holds the captured bounds and directory map.
    let constants: &Value = &fixture["constants"];
    assert_eq!(
        constants["metadataDeadlineMilliseconds"].as_u64(),
        Some(METADATA_DEADLINE_MILLISECONDS)
    );
    assert_eq!(
        constants["buildDeadlineMilliseconds"].as_u64(),
        Some(BUILD_DEADLINE_MILLISECONDS)
    );
    assert_eq!(
        constants["defaultBinName"].as_str(),
        Some(DEFAULT_BIN_NAME)
    );
    assert_eq!(
        constants["profileDirectories"]["dev"].as_str(),
        Some(Profile::Dev.directory())
    );
    assert_eq!(
        constants["profileDirectories"]["release"].as_str(),
        Some(Profile::Release.directory())
    );
    assert_eq!(Profile::Dev.as_str(), "dev");
    assert_eq!(Profile::Release.as_str(), "release");
    // `error_class` is the class name the exported error carries.
    let error_class: &str = FreshBuildError::ForeignTargetDirectory {
        target_directory: String::new(),
        own_target_directory: String::new(),
    }
    .class_name();
    assert_eq!(
        constants["nativeBuildFreshErrorName"].as_str(),
        Some(error_class)
    );
    for item in fixture["cases"].as_array().expect("profile cases") {
        // `name` identifies the case in failure text.
        let name: &str = item["name"].as_str().expect("case name");
        // `words` are the captured command-line words.
        let words: Vec<String> = strings(&item["input"]["words"]);
        // `expected` is the captured outcome.
        let expected: &Value = &item["expected"];
        match profile_of_words(words.as_slice()) {
            Ok(profile) => {
                assert_eq!(expected["ok"], Value::Bool(true), "profile case {name}");
                assert_eq!(
                    expected["value"].as_str(),
                    Some(profile.as_str()),
                    "profile case {name}"
                );
            }
            Err(error) => {
                assert_eq!(expected["ok"], Value::Bool(false), "profile case {name}");
                assert_error_matches(&error, &expected["error"]);
            }
        }
    }
}

/// Every captured workspace reader and target guard case matches the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('workspace', async () => { ... });
/// ```
#[test]
fn workspace_reader_and_target_guard_match_captured_cases() {
    // `fixture` is the committed workspace document.
    let fixture: Value = read_fixture("workspace.json");
    for item in fixture["cases"].as_array().expect("workspace cases") {
        // `name` identifies the case in failure text.
        let name: &str = item["name"].as_str().expect("case name");
        // `operation` selects the ported function.
        let operation: &str = item["operation"].as_str().expect("case operation");
        // `input` borrows the case input.
        let input: &Value = &item["input"];
        // `expected` is the captured outcome.
        let expected: &Value = &item["expected"];
        if operation == "workspace-of" {
            // `printed` is Cargo's captured metadata text.
            let printed: &str = input["printed"].as_str().expect("printed input");
            match workspace_of(printed) {
                Ok(workspace) => {
                    assert_eq!(expected["ok"], Value::Bool(true), "case {name}");
                    assert_eq!(
                        workspace_to_value(&workspace),
                        expected["value"],
                        "case {name}"
                    );
                }
                Err(error) => {
                    assert_eq!(expected["ok"], Value::Bool(false), "case {name}");
                    assert_error_matches(&error, &expected["error"]);
                }
            }
        } else if operation == "member-of" {
            // `workspace` is the captured input workspace record.
            let workspace: CargoWorkspace = workspace_from_fixture(&input["workspace"]);
            // `package_directory` is the directory the lookup names.
            let package_directory: &str = input["packageDirectory"]
                .as_str()
                .expect("packageDirectory input");
            match member_of(&workspace, package_directory) {
                Ok(member) => {
                    assert_eq!(expected["ok"], Value::Bool(true), "case {name}");
                    assert_eq!(
                        Value::String(member),
                        expected["value"],
                        "case {name}"
                    );
                }
                Err(error) => {
                    assert_eq!(expected["ok"], Value::Bool(false), "case {name}");
                    assert_error_matches(&error, &expected["error"]);
                }
            }
        } else {
            assert_eq!(
                operation,
                "refuse-a-foreign-target-directory",
                "known workspace operation"
            );
            // `package_directory` is the package input.
            let package_directory: &str = input["packageDirectory"]
                .as_str()
                .expect("packageDirectory input");
            // `target_directory` is the target input.
            let target_directory: &str = input["targetDirectory"]
                .as_str()
                .expect("targetDirectory input");
            match refuse_a_foreign_target_directory(package_directory, target_directory) {
                Ok(()) => {
                    assert_eq!(expected["ok"], Value::Bool(true), "case {name}");
                    assert_eq!(expected["value"], Value::Null, "case {name}");
                }
                Err(error) => {
                    assert_eq!(expected["ok"], Value::Bool(false), "case {name}");
                    assert_error_matches(&error, &expected["error"]);
                }
            }
        }
    }
}

//! Added behavioral controls for the TypeScript assertion gaps assigned to issue 6360.
//!
//! What:
//!  Covers pass-one selection on the real crate,
//!  obligation validation that writes nothing,
//!  direct later attempt-protocol rejection,
//!  real sync failures on a closed PATH and the unexpected launcher diagnostic.
//! Why:
//!  The earlier fixture replays compared synthetic inputs or injected sync details,
//!  so these controls establish the remaining TypeScript behaviors on real inputs first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('assertion controls', () => { it('...', async () => { ... }); });
//! ```

/// Import the shared fixture and tree helpers.
#[path = "assert_control_obligations_support/assert_control_obligations_support.rs"]
mod support;
/// Import the module-tree lookup for the real crate pass-one control.
#[path = "assert_control_obligations_support/pass_one_real_crate_support.rs"]
mod pass_one_support;
/// Import the materialization of the captured unexpected parallel case.
#[path = "assert_control_obligations_support/parallel_unexpected_case_support.rs"]
mod parallel_support;

/// Import JSON value and map types for fixture and child result writing.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem calls for disposable evidence and entries.
use std::fs;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder for the sync child probe.
use std::process::Command;
/// Import the sorted environment map the launcher input takes.
use std::collections::BTreeMap;

/// Import the pass-one records and functions under test.
use git_policy_cli_mutation::git_mutation_pass_one::{
    GitMutationPassOne,
    SLOW_TEST_TARGETS,
    pass_one_for_with_shared_selection,
};
/// Import the gate image record for the launcher input.
use git_policy_cli_mutation::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the parallel launcher records,
/// trait and error boundary under test.
use git_policy_cli_mutation::git_mutation_parallel_launch::{
    GitMutationLaunchOutcome,
    GitMutationLauncherError,
    GitMutationParallelInput,
    GitMutationParallelLauncher,
    GitMutationPlantedLaunch,
    launcher_exit_with,
    main_with,
};
/// Import the shared unit state record.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the planted evidence error type.
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import obligation validation functions and the validation record.
use git_policy_cli_mutation::planted_evidence_obligation::{
    Validation,
    describe_validation,
};
/// Import the public validation operations under test.
use git_policy_cli_mutation::planted_evidence_obligation_validation::validate_planted;
/// Import the passed-record writer under test.
use git_policy_cli_mutation::planted_evidence_record_write::write_planted_controls_record;
/// Import the JSON record types the writer takes.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};

/// Import the shared fixture and scratch helpers.
use crate::support::{
    load_fixture,
    materialize_input,
    normalize_root,
    normalize_temporary_suffix,
    scratch,
    snapshot_file_texts,
    snapshot_tree,
    string_field,
    string_list,
    write_shell_stand_in,
};
/// Import the real-crate module lookup.
use crate::pass_one_support::{
    declared_modules,
    module_named,
};
/// Import the captured parallel case helpers.
use crate::parallel_support::{
    materialize_parallel_case,
    run_parallel_case,
    unexpected_directory_case,
};

/// Environment variable naming the disposal root for the sync child probe.
const SYNC_PATH_HELPER_ROOT: &str = "GIT_MUTATION_SYNC_PATH_HELPER_ROOT";

/// Read one directory's sorted entry names.
///
/// What:
///  Lists the immediate names of a directory.
/// Why:
///  The sync control checks that only the previous record stays after a failed write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(evidence)).sort()
/// ```
fn entry_names(directory: &Path) -> Vec<String> {
    let read = fs::read_dir(directory).expect("evidence directory is readable");
    let mut names: Vec<String> = Vec::new();
    for entry_result in read {
        let entry = entry_result.expect("evidence entry is readable");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    return names;
}

/// Check that pass one selects the measured killer folders of the real crate.
///
/// What:
///  Resolves the three measured mutated modules and their killers in the real crate,
///  runs pass one and compares every result with the current TypeScript capture.
/// Why:
///  All earlier pass-one fixtures used synthetic crates and never proved this real selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [module, killers] of Object.entries(measuredKillers)) {
///   const passOne = await passOneFor({ crateDirectory, scopes: [fileOf(module)], command });
///   expect(passOne.scope.mutatedModules).toEqual([folderOf(module)]);
///   for (const killer of killers) expect(passOne.scope.libraryModules).toContain(folderOf(killer));
///   expect(passOne.filterset).toContain('kind(lib) & test(/^(?:');
/// }
/// ```
#[test]
fn pass_one_selects_the_measured_killer_folders_of_the_real_git_policy_cli_crate() {
    let fixture: Value = load_fixture("pass-one-real-crate");
    let crate_relative: String = string_field(&fixture, "crateDirectory");
    let repo_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
    let crate_directory: PathBuf =
        fs::canonicalize(repo_root.join(crate_relative.as_str()))
            .expect("the Git wrapper crate directory is canonical");
    let crate_text: String = crate_directory.to_string_lossy().into_owned();
    let command: Vec<String> = string_list(&fixture["command"]);
    let slow_targets: Vec<String> = string_list(&fixture["slowTestTargets"]);
    let modules = declared_modules(crate_directory.as_path());
    assert_eq!(
        serde_json::to_value(SLOW_TEST_TARGETS).expect("slow targets serialize to JSON"),
        fixture["slowTestTargets"],
        "the slow target constant differs from the capture"
    );
    let measured = fixture["measuredKillers"]
        .as_object()
        .expect("measured killers is an object");
    for (module_name, killers_value) in measured.iter() {
        let case: &Value = &fixture["cases"][module_name.as_str()];
        let module_entry = module_named(modules.as_slice(), module_name.as_str());
        let module_file: PathBuf = Path::new(module_entry.file.as_str())
            .strip_prefix(crate_directory.as_path())
            .expect("the module file is below the crate directory")
            .to_path_buf();
        let module_file_text: String = module_file.to_string_lossy().into_owned();
        assert_eq!(
            module_file_text,
            string_field(case, "file"),
            "{module_name}: module file path differs"
        );
        assert_eq!(
            module_entry
                .path
                .first()
                .expect("the module entry has a top-level folder"),
            &string_field(case, "folder"),
            "{module_name}: mutated folder differs"
        );
        let killers: Vec<String> = string_list(killers_value);
        let mut killer_folders: Vec<String> = Vec::new();
        for killer in killers.iter() {
            let killer_entry = module_named(modules.as_slice(), killer.as_str());
            let killer_file: PathBuf = Path::new(killer_entry.file.as_str())
                .strip_prefix(crate_directory.as_path())
                .expect("the killer file is below the crate directory")
                .to_path_buf();
            assert_eq!(
                killer_file.to_string_lossy().into_owned(),
                string_field(&case["killerFiles"], killer.as_str()),
                "{module_name}: killer {killer} file path differs"
            );
            let killer_folder: String = killer_entry
                .path
                .first()
                .expect("the killer entry has a top-level folder")
                .clone();
            assert_eq!(
                killer_folder,
                string_field(&case["killerFolders"], killer.as_str()),
                "{module_name}: killer {killer} folder differs"
            );
            killer_folders.push(killer_folder);
        }
        let scopes: Vec<String> = vec![module_file_text];
        let actual: GitMutationPassOne = pass_one_for_with_shared_selection(
            crate_text.as_str(),
            scopes.as_slice(),
            command.as_slice(),
        )
        .expect("real-crate pass one succeeds");
        assert_eq!(
            actual.scope.mutated_modules,
            vec![string_field(case, "folder")],
            "{module_name}: mutated modules differ"
        );
        for killer_folder in killer_folders.iter() {
            assert!(
                actual.scope.library_modules.contains(killer_folder),
                "{module_name}: library modules lack killer folder {killer_folder}"
            );
        }
        assert!(
            actual.filterset.contains("kind(lib) & test(/^(?:"),
            "{module_name}: filterset lacks the library test pattern: {}",
            actual.filterset
        );
        for slow_target in slow_targets.iter() {
            assert!(
                !actual.scope.test_targets.contains(slow_target),
                "{module_name}: slow target {slow_target} must be left out"
            );
            assert!(
                !actual.filterset.contains(format!("binary(={slow_target})").as_str()),
                "{module_name}: filterset names slow target {slow_target}"
            );
        }
        let actual_value: Value =
            serde_json::to_value(&actual).expect("pass one serializes to JSON");
        assert_eq!(
            &actual_value, &case["expected"],
            "{module_name}: full pass-one result differs from the TypeScript capture"
        );
    }
}

/// Check that obligation validation writes nothing for missing,
/// no-field and deferred manifests.
///
/// What:
///  Snapshots the whole evidence tree and file contents before and after `validate_planted`.
/// Why:
///  The earlier replay compared only validation states and descriptions and never checked the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = await snapshotTree(root);
/// const validations = await validatePlanted({ evidence, evidenceRoot: root, evidencePrefix, inspect });
/// expect(await snapshotTree(root)).toEqual(before);
/// ```
#[test]
fn validate_planted_writes_nothing_for_missing_no_field_and_deferred_manifests() {
    let fixture: Value = load_fixture("obligation-validation-writes-nothing");
    let prefix: String = string_field(&fixture, "evidencePrefix");
    let inspect_state: String = string_field(&fixture["inspect"], "state");
    let inspect_invocation: String = string_field(&fixture["inspect"], "invocation");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("write-nothing fixture holds cases");
    for case in cases.iter() {
        let kind: String = string_field(case, "kind");
        let root = scratch("obligation-writes-nothing-");
        let campaign: PathBuf = root.path().join("native-mutation-campaign");
        fs::create_dir_all(campaign.as_path()).expect("campaign folder is created");
        if kind == "no-field" {
            fs::write(campaign.join("manifest.json"), b"{\"baseImage\":\"x\"}")
                .expect("no-field manifest is written");
        }
        if kind == "deferred" {
            let obligation_text: String =
                serde_json::to_string(&fixture["obligation"]).expect("obligation serializes");
            let manifest_text: String =
                format!("{{\"plantedControlsDeferred\":{obligation_text}}}");
            fs::write(campaign.join("manifest.json"), manifest_text.as_bytes())
                .expect("deferred manifest is written");
        }
        let before_tree: Value = snapshot_tree(root.path());
        let before_files = snapshot_file_texts(root.path());
        let expected_before: &Value = &case["expected"]["before"];
        assert_eq!(
            &before_tree, expected_before,
            "{kind}: materialized tree differs from the capture"
        );
        let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
            return Ok(UnitState {
                state: inspect_state.clone(),
                invocation: inspect_invocation.clone(),
            });
        };
        let evidence_text: String = campaign.to_string_lossy().into_owned();
        let root_text: String = root.path().to_string_lossy().into_owned();
        let validations: Vec<Validation> = validate_planted(
            evidence_text.as_str(),
            root_text.as_str(),
            prefix.as_str(),
            &mut inspect,
        )
        .expect("validation returns entries");
        let expected_validations: &Vec<Value> = case["expected"]["validations"]
            .as_array()
            .expect("expected validations is an array");
        assert_eq!(
            validations.len(),
            expected_validations.len(),
            "{kind}: validation count differs"
        );
        for (validation, expected) in validations.iter().zip(expected_validations.iter()) {
            assert_eq!(
                normalize_root(root.path(), validation.directory()),
                string_field(expected, "directory"),
                "{kind}: validation directory differs"
            );
            assert_eq!(
                validation.state_name(),
                string_field(expected, "state"),
                "{kind}: validation state differs"
            );
        }
        let after_tree: Value = snapshot_tree(root.path());
        let after_files = snapshot_file_texts(root.path());
        assert_eq!(
            after_tree, before_tree,
            "{kind}: validation changed the evidence directory tree"
        );
        assert_eq!(
            after_files, before_files,
            "{kind}: validation changed evidence file contents"
        );
        assert_eq!(
            &after_tree, &case["expected"]["after"],
            "{kind}: evidence tree differs from the capture"
        );
    }
}

/// Check that a direct obligation with attempt-protocol version 2 is invalid.
///
/// What:
///  Feeds a layout with a later-routed attempt protocol through `validate_planted` directly.
/// Why:
///  The manifest fixture covered the same branch only by composing start-evidence unknown with the shared invalid branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordProtocol({ attempt, record: JSON.stringify({ version: 2 }) });
/// expect(statesOf(await validate({ root, inspect }))).toEqual(['invalid']);
/// ```
#[test]
fn validate_planted_rejects_an_attempt_recording_another_protocol_version() {
    let fixture: Value = load_fixture("obligation-attempt-protocol-v2");
    assert_eq!(
        fixture["currentVersion"].as_u64(),
        Some(1),
        "the captured current protocol version is one"
    );
    assert_eq!(
        fixture["feedVersion"].as_u64(),
        Some(2),
        "the direct fixture feeds the next protocol version"
    );
    let root = scratch("obligation-protocol-v2-");
    materialize_input(root.path(), &fixture);
    let prefix: String = string_field(&fixture, "evidencePrefix");
    let evidence_relative: String = string_field(&fixture, "evidence");
    let evidence: PathBuf = root.path().join(evidence_relative.as_str());
    let inspect_state: String = string_field(&fixture["inspect"], "state");
    let inspect_invocation: String = string_field(&fixture["inspect"], "invocation");
    let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        return Ok(UnitState {
            state: inspect_state.clone(),
            invocation: inspect_invocation.clone(),
        });
    };
    let evidence_text: String = evidence.to_string_lossy().into_owned();
    let root_text: String = root.path().to_string_lossy().into_owned();
    let validations: Vec<Validation> = validate_planted(
        evidence_text.as_str(),
        root_text.as_str(),
        prefix.as_str(),
        &mut inspect,
    )
    .expect("validation returns entries");
    let expected_validations: &Vec<Value> = fixture["expected"]["validations"]
        .as_array()
        .expect("expected validations is an array");
    assert_eq!(
        validations.len(),
        expected_validations.len(),
        "validation count differs"
    );
    let mut descriptions: Vec<String> = Vec::new();
    for (validation, expected) in validations.iter().zip(expected_validations.iter()) {
        assert_eq!(
            normalize_root(root.path(), validation.directory()),
            string_field(expected, "directory"),
            "validation directory differs"
        );
        assert_eq!(
            validation.state_name(),
            string_field(expected, "state"),
            "validation state differs"
        );
        assert_eq!(
            normalize_root(
                root.path(),
                validation
                    .reason()
                    .expect("an invalid validation carries its reason"),
            ),
            string_field(expected, "reason"),
            "validation reason differs"
        );
        descriptions.push(normalize_root(
            root.path(),
            describe_validation(validation).as_str(),
        ));
    }
    let expected_descriptions: Vec<String> = string_list(&fixture["expected"]["descriptions"]);
    assert_eq!(descriptions, expected_descriptions, "descriptions differ");
}

/// Child branch that runs the real record writer in its own closed PATH process.
///
/// What:
///  Runs only when the parent sets the helper root variable,
///  calls `write_planted_controls_record` and writes the caught refusal to `result.json`.
/// Why:
///  The sync search path is process state,
///  so each stand-in PATH belongs to a child process instead of the threaded run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await writePlantedControlsRecord(...); writeResult({ ok: true }); }
/// catch (error) { writeResult({ error: { name: error.name, message: error.message } }); }
/// ```
#[test]
fn planted_controls_record_sync_path_failure_child_probe() {
    let root_text: String = match std::env::var(SYNC_PATH_HELPER_ROOT) {
        Ok(found) => found,
        Err(_missing) => return,
    };
    let root: PathBuf = PathBuf::from(root_text);
    let evidence: PathBuf = root.join("evidence");
    let record: JsValue = JsValue::object(JsObject::new());
    let mut result: Map<String, Value> = Map::new();
    match write_planted_controls_record(evidence.as_path(), &record) {
        Ok(path) => {
            result.insert("ok".to_string(), Value::Bool(true));
            result.insert(
                "path".to_string(),
                Value::String(path.to_string_lossy().into_owned()),
            );
        }
        Err(error) => {
            let mut caught: Map<String, Value> = Map::new();
            caught.insert("name".to_string(), Value::String(error.name().to_string()));
            caught.insert(
                "message".to_string(),
                Value::String(error.message().to_string()),
            );
            result.insert("error".to_string(), Value::Object(caught));
        }
    }
    let result_text: String =
        serde_json::to_string(&Value::Object(result)).expect("child result serializes");
    fs::write(root.join("result.json"), result_text.as_bytes())
        .expect("child result file is written");
}

/// Check that missing and failing sync keep the prior record and remove the temporary record.
///
/// What:
///  Runs the public writer in child processes whose PATH holds no sync or a status-1 stand-in.
/// Why:
///  Earlier record fixtures injected preformatted sync details and never exercised the real ENOENT and status mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.PATH = bin;
/// await rejects(writePlantedControlsRecord({ evidence, record: { replacement: true } }), ...);
/// expect(await readdir(evidence)).toEqual([plantedControlsRecordName]);
/// expect(await readFile(target, 'utf8')).toBe(priorText);
/// ```
#[test]
fn planted_controls_record_sync_path_failures_keep_the_prior_record_and_remove_the_temporary() {
    let fixture: Value = load_fixture("planted-controls-record-sync-path");
    let record_name: String = string_field(&fixture, "recordName");
    let prior_text: String = string_field(&fixture, "priorText");
    let expected_entries: Vec<String> = string_list(&fixture["expectedEntries"]);
    let root = scratch("sync-path-failures-");
    let evidence: PathBuf = root.path().join("evidence");
    fs::create_dir_all(evidence.as_path()).expect("evidence folder is created");
    let target: PathBuf = evidence.join(record_name.as_str());
    fs::write(target.as_path(), prior_text.as_bytes()).expect("prior record is written");
    let empty_bin: PathBuf = root.path().join("bin-empty");
    fs::create_dir_all(empty_bin.as_path()).expect("empty bin folder is created");
    let fail_bin: PathBuf = root.path().join("bin-fail");
    write_shell_stand_in(fail_bin.join("sync").as_path(), "exit 1\n");
    let runtime: PathBuf = root.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("isolated runtime folder is created");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("sync path fixture holds cases");
    let mut seen: usize = 0;
    for case in cases.iter() {
        let operation: String = string_field(case, "operation");
        if operation != "write-planted-controls-record" {
            continue;
        }
        let name: String = string_field(case, "name");
        let bin: &Path = if name.starts_with("missing sync") {
            empty_bin.as_path()
        } else {
            fail_bin.as_path()
        };
        let result_path: PathBuf = root.path().join("result.json");
        if result_path.exists() {
            fs::remove_file(result_path.as_path()).expect("prior child result is removed");
        }
        let output = Command::new(std::env::current_exe().expect("test executable path reads"))
            .args([
                "--exact",
                "planted_controls_record_sync_path_failure_child_probe",
                "--nocapture",
            ])
            .env_clear()
            .env("PATH", bin)
            .env("HOME", root.path())
            .env("XDG_RUNTIME_DIR", runtime.as_path())
            .env(SYNC_PATH_HELPER_ROOT, root.path())
            .output()
            .expect("sync path child probe runs");
        assert!(
            output.status.success(),
            "{name}: child probe failed: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        let result_text: String = fs::read_to_string(result_path.as_path())
            .expect("child result file is readable");
        let result: Value =
            serde_json::from_str(result_text.as_str()).expect("child result is JSON");
        let caught: &Value = &result["error"];
        let actual_name: String = string_field(caught, "name");
        let actual_message: String =
            normalize_temporary_suffix(normalize_root(root.path(), string_field(caught, "message").as_str()).as_str());
        let expected: &Value = &case["expected"];
        assert_eq!(
            actual_name,
            string_field(expected, "name"),
            "{name}: error name differs"
        );
        assert_eq!(
            actual_message,
            string_field(expected, "message"),
            "{name}: error message differs"
        );
        assert_eq!(
            entry_names(evidence.as_path()),
            expected_entries,
            "{name}: evidence entries differ"
        );
        assert_eq!(
            fs::read_to_string(target.as_path()).expect("prior record is readable"),
            prior_text,
            "{name}: prior record changed"
        );
        seen += 1;
    }
    assert_eq!(seen, 2, "both missing and status-1 cases ran");
}

/// Stand-in launcher that fails while creating directories after printing one image line.
///
/// What:
///  Implements the launcher trait with an unexpected directory refusal.
/// Why:
///  The library control checks the exact Rust error classification and diagnostic path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const launcher = { planUnits: () => [], ensureUnitImages: async () => ['image line'], mkdirDirectories: async () => { throw new Error(message); } };
/// ```
struct UnexpectedMkdirLauncher {
    /// The directory-refusal sentence returned as an unexpected error.
    message: String,
}

/// Implement the launcher effects with the unexpected directory failure.
impl GitMutationParallelLauncher for UnexpectedMkdirLauncher {
    /// The opaque plans type is the unit because planning succeeds without units here.
    type UnitPlans = ();

    /// Plan no units before the image line is printed.
    fn plan_units(
        &self,
        _options: &monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions,
    ) -> Result<(), monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError> {
        return Ok(());
    }

    /// Return the captured image line.
    fn ensure_unit_images(
        &self,
        _options: &monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions,
        _plans: &(),
        _runtime_directory: Option<&str>,
    ) -> Result<Vec<String>, monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError> {
        return Ok(vec![String::from("image line")]);
    }

    /// Refuse directory creation with the captured unexpected error sentence.
    fn make_directories(
        &self,
        _options: &monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions,
    ) -> Result<(), String> {
        return Err(self.message.clone());
    }

    /// Start no planted controls because the launch stops at directory creation.
    fn start_planted_controls(
        &self,
        _options: &monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions,
        _plans: &(),
    ) -> Result<GitMutationPlantedLaunch, monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError> {
        return Ok(GitMutationPlantedLaunch {
            lines: Vec::new(),
            units: Vec::new(),
            environment: Vec::new(),
        });
    }

    /// Launch no units because the launch stops at directory creation.
    fn launch_units(
        &self,
        _plans: &(),
        _also_wait_for: &[String],
    ) -> Result<GitMutationLaunchOutcome, monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError> {
        return Ok(GitMutationLaunchOutcome {
            lines: Vec::new(),
            exit_code: 0,
        });
    }
}

/// Check that an unexpected launcher failure keeps its Rust error line and classification.
///
/// What:
///  Drives `main_with` with a directory refusal and checks the returned error,
///  its process report and the exit boundary.
/// Why:
///  The TypeScript assertion checked a Node stack frame;
///  the Rust equivalent is the preserved Error line and unexpected classification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const error = await mainWith(...).catch((caught) => caught);
/// expect(error).toBeInstanceOf(Error);
/// expect(`${error.name}: ${error.message}`).toBe('Error: EEXIST: file already exists, mkdir ...');
/// ```
#[test]
fn unexpected_parallel_error_keeps_its_error_line_without_node_stack_frames() {
    let case: Value = unexpected_directory_case();
    let expected_stderr: String =
        string_field(&case["expected"], "stderr");
    let expected_message: String = String::from(
        expected_stderr
            .trim_end_matches('\n')
            .strip_prefix("Error: ")
            .expect("the captured unexpected stderr has the Error prefix"),
    );
    let launcher: UnexpectedMkdirLauncher = UnexpectedMkdirLauncher {
        message: expected_message.clone(),
    };
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("HOME"), String::from("/work"));
    let gate_image: GitMutationGateImage<'_> = GitMutationGateImage {
        repository: "localhost/example",
        from_tag: "tag",
    };
    let user_argv: Vec<String> = vec![
        String::from("--task"),
        String::from("//p:t"),
        String::from("--tag-env"),
        String::from("IMG"),
        String::from("w"),
        String::from("a.rs"),
    ];
    let input: GitMutationParallelInput<'_> = GitMutationParallelInput {
        user_argv: user_argv.as_slice(),
        environment: &environment,
        gate_image: &gate_image,
        home: "/work",
        package_directory: "/repo",
        working_directory: "/work",
    };
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let result = main_with(&launcher, &input, &mut stdout, &mut stderr);
    let error: GitMutationLauncherError = match result {
        Err(GitMutationLauncherError::Unexpected {
            message,
        }) => {
            assert_eq!(
                message, expected_message,
                "the unexpected error message differs"
            );
            GitMutationLauncherError::Unexpected {
                message,
            }
        }
        other => panic!("expected an unexpected launcher error, got {other:?}"),
    };
    assert_eq!(
        String::from_utf8(stdout).expect("stdout is UTF-8"),
        "image line\n",
        "the earlier image line stays on stdout"
    );
    assert!(
        stderr.is_empty(),
        "the unexpected error is not printed as a tooling message"
    );
    let report: String = error.process_report();
    assert_eq!(
        format!("{report}\n"),
        expected_stderr,
        "the Rust process diagnostic keeps the captured Error line"
    );
    assert!(
        !report.contains("    at "),
        "the Rust diagnostic does not carry Node stack frames"
    );
    let mut boundary_stderr: Vec<u8> = Vec::new();
    let boundary = launcher_exit_with(Err(error), &mut boundary_stderr);
    assert!(
        matches!(boundary, Err(GitMutationLauncherError::Unexpected { .. })),
        "the executable boundary keeps unexpected failures out of the tooling exit path"
    );
    assert!(boundary_stderr.is_empty());
}

/// Check that the compiled launcher prints the Rust error line on the real directory refusal.
///
/// What:
///  Replays the captured unexpected directory refusal through `launch_git_workers`.
/// Why:
///  The executable path is the diagnostic users see and replaces the retired Node stack-frame assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = await launch({ fake, images, logDirectory: join(fake.directory, 'a-file') });
/// expect(run.status).not.toBe(0);
/// expect(run.stderr).toBe("Error: EEXIST: file already exists, mkdir '<root>/a-file'\n");
/// ```
#[test]
fn unexpected_parallel_directory_refusal_through_the_executable_prints_the_error_line() {
    let case: Value = unexpected_directory_case();
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let root = scratch("parallel-unexpected-");
    materialize_parallel_case(root.path(), input);
    let output = run_parallel_case(root.path(), input);
    assert_eq!(
        output.status.code(),
        Some(1),
        "an unexpected directory refusal exits one"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let root_text: String = fs::canonicalize(root.path())
        .expect("the case root is canonical")
        .to_string_lossy()
        .into_owned();
    let expected_stdout: String = string_field(expected, "stdout")
        .replace("<root>", root_text.as_str());
    assert_eq!(stdout, expected_stdout, "stdout differs");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let expected_stderr: String = string_field(expected, "stderr")
        .replace("<root>", root_text.as_str());
    assert_eq!(stderr, expected_stderr, "the Rust error line differs");
    assert!(
        !stderr.contains("    at "),
        "the retired Node stack-frame assertion cannot pass the Rust path"
    );
    assert!(
        !stderr.contains("CargoMutantsToolingError"),
        "the unexpected failure is not printed as a tooling class"
    );
    assert_eq!(
        stderr.lines().count(),
        1,
        "only the Error diagnostic line is printed"
    );
}

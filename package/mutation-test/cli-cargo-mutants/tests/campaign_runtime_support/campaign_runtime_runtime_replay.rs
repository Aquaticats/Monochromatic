//! What:
//!  Replays one committed campaign runtime scenario through the Rust runtime.
//! Why:
//!  Every captured run,
//!  call,
//!  progress file,
//!  hook context and error is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runCampaign(definition)
//! ```

use super::campaign_runtime_context_value::context_value;
use super::campaign_runtime_fake_podman::{
    FakePodmanRunner,
    FakePodmanState,
};
use super::campaign_runtime_scripted_adapters::{
    RecordingDiagnostics,
    SilentTerminationSignals,
};
use super::campaign_runtime_value_helpers::{
    assert_error,
    assert_value,
    environment_of,
    object,
    read_tree,
    text,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_build::campaign_command;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_environment::{
    CampaignRuntime,
    InstalledToolPathSource,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_runner::run_campaign_with;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::default_container_limits;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::{
    BeforeBuildContext,
    BoxFuture,
    CampaignDefinition,
    CampaignHooks,
    ManifestFacts,
    PassOneDefinition,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_pass_commands::select_tests_arguments;
use serde_json::Value;
/// Import filesystem creation and tool writing.
use std::fs;
/// Import path building.
use std::path::Path;
/// Import shared references for hooks and fake state.
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  `FAKE_TOOL_BYTES` is the stand-in cargo-mutants executable content.
/// Why:
///  Its SHA-256 is recorded in the captured manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'fake cargo-mutants executable\n'
/// ```
const FAKE_TOOL_BYTES: &[u8] = b"fake cargo-mutants executable\n";

/// What:
///  `FixtureHooks` records before-build contexts and after-report evidence.
/// Why:
///  The captured run objects include both hook outcomes for each run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { baselineProof, beforeBuild, manifest, afterReport }
/// ```
struct FixtureHooks {
    /// Captured baseline proof text when the environment supplies one.
    proof: Option<String>,
    /// Whether the product supplies an after-report hook.
    after_report_enabled: bool,
    /// Recorded before-build contexts in call order.
    before_build_log: Arc<Mutex<Vec<BeforeBuildContext>>>,
    /// Recorded after-report evidence paths in call order.
    after_report_log: Arc<Mutex<Vec<String>>>,
}

/// What:
///  `impl CampaignHooks for FixtureHooks` mirrors the TypeScript fixture adapter.
/// Why:
///  The runtime calls these hooks exactly as the captured adapter did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// baselineProof(); beforeBuild(context); manifest(facts); afterReport(evidence);
/// ```
impl CampaignHooks for FixtureHooks {
    /// What:
    ///  Returns the baseline proof when one is configured.
    /// Why:
    ///  An absent proof makes the baseline run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return proof === undefined ? [] : [proof];
    /// ```
    fn baseline_proof<'future>(
        &'future self,
        _base_image: &'future str,
    ) -> BoxFuture<'future, Vec<String>> {
        // What: Borrow the configured proof into the returned future.
        // Why:  The hook answer is a one-element list or empty.
        return Box::pin(async move {
            return match self.proof.as_ref() {
                Some(proof) => vec![proof.clone()],
                None => Vec::new(),
            };
        });
    }

    /// What:
    ///  Records one before-build context and succeeds.
    /// Why:
    ///  The captured run stores the context the executor handed the hook.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beforeBuildLog.push(context);
    /// ```
    fn before_build<'future>(
        &'future self,
        context: &'future BeforeBuildContext,
    ) -> BoxFuture<'future, Result<(), String>> {
        // What: Store a clone of the context in the shared log.
        // Why:  The caller compares it after the run ends.
        return Box::pin(async move {
            self.before_build_log
                .lock()
                .expect("before-build log lock")
                .push(context.clone());
            return Ok(());
        });
    }

    /// What:
    ///  Returns the manifest facts unchanged as the product manifest hook.
    /// Why:
    ///  The fixture adapter returns the facts object verbatim.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return facts;
    /// ```
    fn manifest(
        &self,
        facts: &ManifestFacts,
    ) -> JsValue {
        // What: Render the typed facts as the ordered JSON record.
        // Why:  Captured manifest files compare field order and omissions.
        return facts.to_js_value();
    }

    /// What:
    ///  Records the evidence path when the after-report hook is enabled.
    /// Why:
    ///  The captured run lists after-report calls only when the product has one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (enabled) afterReportLog.push({ evidence });
    /// ```
    fn after_report<'future>(
        &'future self,
        evidence: &'future str,
    ) -> BoxFuture<'future, Result<(), String>> {
        // What: Append the path when the case enables the hook.
        // Why:  A disabled hook stays undefined in the captured adapter.
        return Box::pin(async move {
            if self.after_report_enabled {
                self.after_report_log
                    .lock()
                    .expect("after-report log lock")
                    .push(String::from(evidence));
            }
            return Ok(());
        });
    }
}

/// What:
///  `replay_run_scenario` replays one multi-run campaign scenario.
/// Why:
///  Each run starts from the same fixture tool and evidence directory as the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCampaign(definition)
/// ```
pub(super) async fn replay_run_scenario(case: &Value) {
    // What: Read the case identity and expected runs.
    // Why:
    //  The id names every assertion and expected runs bound the loop.
    let id: &str = text(case, "id");
    let expected_runs: &Vec<Value> = case["expected"]["runs"].as_array().expect("expected runs");
    // What: Create one disposable root under Cargo's target temporary directory.
    // Why:  Fixtures and caches stay out of the repository and system temporary directory.
    let base: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base).expect("target temporary directory exists");
    let root_dir = tempfile::Builder::new()
        .prefix("campaign-runtime-case-")
        .tempdir_in(base)
        .expect("case root created");
    let root: &Path = root_dir.path();
    // What: Create the fixture working and Cargo home directories.
    // Why:  The tool file and evidence tree live under the disposable root.
    let work: String = join_path(root.to_string_lossy().as_ref(), "work");
    let cargo_bin: String = join_path(
        join_path(root.to_string_lossy().as_ref(), "cargo").as_str(),
        "bin",
    );
    fs::create_dir_all(work.as_str()).expect("work directory created");
    fs::create_dir_all(cargo_bin.as_str()).expect("cargo bin directory created");
    let tool_path: String = join_path(cargo_bin.as_str(), "cargo-mutants");
    fs::write(tool_path.as_str(), FAKE_TOOL_BYTES).expect("fake tool written");
    // What: Keep one fake Podman state across all runs of the case.
    // Why:  Starts and scored lines continue across a resume.
    let state: Arc<Mutex<FakePodmanState>> = Arc::new(Mutex::new(FakePodmanState::default()));
    let mut previous_calls: usize = 0;
    let mut previous_containerfiles: usize = 0;
    let mut previous_scored: usize = 0;
    let run_inputs = case["input"]["runs"].as_array().expect("input runs");
    for (index, run_input) in run_inputs.iter().enumerate() {
        // What: Remove the fake tool when the case tests a missing executable.
        // Why:  The captured run failed reading the tool before the build.
        if case["options"]["removeTool"].as_bool() == Some(true) {
            fs::remove_file(tool_path.as_str()).expect("fake tool removed");
        }
        // What: Read this run's environment map.
        // Why:  The fake Podman and hooks read their settings from it.
        let environment = environment_of(&run_input["environment"]);
        let before_build_log: Arc<Mutex<Vec<BeforeBuildContext>>> =
            Arc::new(Mutex::new(Vec::new()));
        let after_report_log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let hooks = Arc::new(FixtureHooks {
            proof: environment.get("FIXTURE_BASELINE_PROOF").cloned(),
            after_report_enabled: case["options"]["afterReport"].as_bool() == Some(true),
            before_build_log: Arc::clone(&before_build_log),
            after_report_log: Arc::clone(&after_report_log),
        });
        // What: Build the fixture product definition as the capture did.
        // Why:  The runtime under test must receive the same names,
        //  limits and hooks.
        let container_report: String = String::from("/report");
        let command: Vec<String> = campaign_command(
            &monochromatic_mutation_test_cli_cargo_mutants::campaign_files_build::CampaignCommandInput {
                output_directory: container_report.as_str(),
                timeout_seconds: 1,
                build_timeout_seconds: 1,
                additional_exclusions: &[],
                tail: &[],
                use_project_config: false,
            },
        );
        let pass_one: Option<PassOneDefinition> =
            if environment.get("FIXTURE_PASS_ONE").map(String::as_str) == Some("1") {
                Some(PassOneDefinition {
                    command: select_tests_arguments(command.as_slice(), "kind(lib)")
                        .expect("fixture pass one command"),
                })
            } else {
                None
            };
        let definition = CampaignDefinition {
            test_image: String::from("localhost/fixture-test:1"),
            mutation_image: String::from("localhost/fixture-mutation:1"),
            test_image_hint: case["options"]["testImageHint"]
                .as_str()
                .unwrap_or("")
                .to_owned(),
            scratch_base: join_path(work.as_str(), "scratch"),
            context_prefix: String::from("fixture-context-"),
            evidence_root: join_path(join_path(work.as_str(), "target").as_str(), "verification"),
            evidence_prefix: String::from("fixture-"),
            limits: default_container_limits(),
            container_report,
            command,
            pass_one,
            key_parts: Vec::new(),
            hooks: Some(hooks as Arc<dyn CampaignHooks>),
        };
        // What: Build the runtime with the fake Podman runner and fixed tool path.
        // Why:  No process environment or host program is read.
        let runner = FakePodmanRunner {
            state: Arc::clone(&state),
            environment: environment.clone(),
        };
        let runtime = CampaignRuntime::new(
            Arc::new(runner),
            Arc::new(SilentTerminationSignals),
            InstalledToolPathSource::Fixed {
                path: tool_path.clone(),
            },
            Arc::new(RecordingDiagnostics::default()),
        );
        // What: Run the campaign and keep its outcome or error.
        // Why:  Each captured run records one rejection or success.
        let outcome = run_campaign_with(&definition, &runtime).await;
        let expected_run: &Value = &expected_runs[index];
        match outcome {
            Ok(()) => {
                assert_eq!(
                    expected_run["outcome"]["ok"],
                    Value::Bool(true),
                    "expected success in {id} run {index}"
                );
            }
            Err(error) => {
                assert_eq!(
                    expected_run["outcome"]["ok"],
                    Value::Bool(false),
                    "expected failure in {id} run {index}"
                );
                assert_error(id, &error, &expected_run["outcome"]["error"], root);
            }
        }
        // What: Build this run's observed fields in the captured shape.
        // Why:  Calls,
        //  containerfiles,
        //  scored lines,
        //  trees and hooks compare together.
        let mut actual_run = object(vec![("environment", run_input["environment"].clone())]);
        let map = actual_run.as_object_mut().expect("run object");
        let locked = state.lock().expect("fake podman state lock");
        let calls: Vec<Value> = locked.calls[previous_calls..]
            .iter()
            .map(|arguments| {
                return Value::Array(
                    arguments
                        .iter()
                        .map(|argument| return Value::String(argument.clone()))
                        .collect(),
                );
            })
            .collect();
        let containerfiles: Vec<Value> = locked.containerfiles[previous_containerfiles..]
            .iter()
            .map(|content| return Value::String(content.clone()))
            .collect();
        let scored: Vec<Value> = locked.scored_log[previous_scored..]
            .iter()
            .map(|line| return Value::String(line.clone()))
            .collect();
        previous_calls = locked.calls.len();
        previous_containerfiles = locked.containerfiles.len();
        previous_scored = locked.scored_log.len();
        map.insert(String::from("calls"), Value::Array(calls));
        map.insert(String::from("containerfiles"), Value::Array(containerfiles));
        map.insert(String::from("scoredLog"), Value::Array(scored));
        map.insert(
            String::from("evidenceFiles"),
            read_tree(Path::new(join_path(work.as_str(), "target").as_str()), ""),
        );
        map.insert(
            String::from("scratchFiles"),
            read_tree(Path::new(join_path(work.as_str(), "scratch").as_str()), ""),
        );
        let contexts: Vec<Value> = before_build_log
            .lock()
            .expect("before-build log lock")
            .iter()
            .map(|context| return context_value(context))
            .collect();
        let after_reports: Vec<Value> = after_report_log
            .lock()
            .expect("after-report log lock")
            .iter()
            .map(|path| {
                return object(vec![("evidence", Value::String(path.clone()))]);
            })
            .collect();
        map.insert(String::from("beforeBuild"), Value::Array(contexts));
        map.insert(String::from("afterReport"), Value::Array(after_reports));
        // What: Remove the outcome field from the expected run before tree comparison.
        // Why:  The outcome was already checked with its error normalization rule.
        let mut expected_without_outcome = expected_run.clone();
        expected_without_outcome
            .as_object_mut()
            .expect("expected run object")
            .remove("outcome");
        assert_value(
            format!("{id} run {index}").as_str(),
            &actual_run,
            &expected_without_outcome,
            root,
        );
    }
    assert_eq!(run_inputs.len(), expected_runs.len(), "run count in {id}");
}

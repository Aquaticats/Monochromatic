//! What:
//!  Runs one captured source-move-composition case and compares its normalized outcome.
//! Why:
//!  Every captured case exercises a real Git fixture under a sterile HOME and runtime directory,
//!  with the production formatter,
//!  Git and check implementations.

/// Import collections for the sterile environment map and block map.
use std::collections::BTreeMap;
/// Import paths for fixture files.
use std::path::Path;
/// Import JSON value comparison.
use serde_json::Value;
/// Import the move model readers and records.
use git_policy_cli_container_tests::source_move_model_boundaries::{
    SourceLayoutFacts,
    SourceLayoutRecord,
};
use git_policy_cli_container_tests::source_move_model_reading_the_placement::{
    ReadPlacementWithInput,
    read_group,
    read_placement_with,
};
use git_policy_cli_container_tests::source_move_model_reading_the_target_blocks::read_target_blocks;
use git_policy_cli_container_tests::source_move_model_paths_a_move_writes::PlanMoveOptions;
use git_policy_cli_container_tests::source_move_model_records::{
    MoveOptions,
    TargetBlock,
};
use git_policy_cli_container_tests::source_placement::{
    PlacementAnswer,
    PlacementData,
};
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
/// Import the concrete composition operations and helpers.
use git_policy_cli_container_tests::source_move_composition_apply::{
    MoveRuntime,
    make_the_move,
};
use git_policy_cli_container_tests::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use git_policy_cli_container_tests::source_move_composition_errors::{
    from_apply,
    from_model,
};
use git_policy_cli_container_tests::source_move_composition_files::move_source_files;
use git_policy_cli_container_tests::source_move_composition_folder::move_source_folder;
use git_policy_cli_container_tests::source_move_composition_layout::load_layout;
use git_policy_cli_container_tests::source_move_composition_plan::plan_move;
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
/// Import the production Git backend and check runner.
use git_policy_cli_container_tests::source_move_apply_check::ShellCheckRunner;
use git_policy_cli_container_tests::source_move_apply_format::PlainRustFormatter;
use git_policy_cli_container_tests::source_move_apply_git_command::PlainGitBackend;
use git_policy_cli_container_tests::source_move_apply_options::GitContext;
use git_policy_cli_container_tests::source_move_apply_refuse_dirty_tree::refuse_dirty_tree;
/// Import the fixture helpers from the support module.
use super::source_move_composition_fixture::{
    build_move_options_from_spec,
    load_case,
    materialize_case,
};
use super::source_move_composition_tree::{
    normalize_value,
    snapshot_tree,
};

/// Build one JSON object from ordered key and value pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // The object being built.
    let mut map = serde_json::Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Map one sweep failure into its TypeScript class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, message: error.message }
/// ```
pub(super) fn failure_name_and_message(failure: &SweepFailure) -> (&'static str, String) {
    return match failure {
        SweepFailure::Refusal(message) => ("SourceFolderMoveRefusalError", message.clone()),
        SweepFailure::PlacementData(message) => ("PlacementDataError", message.clone()),
        SweepFailure::GroupRecord(message) => ("TheGroupOfEachTargetFolderError", message.clone()),
        SweepFailure::Other(message) => ("Error", message.clone()),
    };
}

/// Build the raw failure outcome object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, name, message, tree: snapshot(root) }
/// ```
fn failure_outcome(
    failure: &SweepFailure,
    root: &Path,
) -> Value {
    // The error class name and sentence.
    let (name, message) = failure_name_and_message(failure);
    return object_of(vec![
        ("ok", Value::Bool(false)),
        ("name", Value::String(name.to_string())),
        ("message", Value::String(message)),
        ("tree", snapshot_tree(root)),
    ]);
}

/// The inputs planMove and makeTheMove read from one fixture.
struct PlanInputs {
    /// The crate layout record.
    layout: SourceLayoutRecord,
    /// The group record.
    group: TheGroupOfEachTargetFolder,
    /// The planning data.
    data: PlacementData,
    /// The placement answer.
    answer: PlacementAnswer,
    /// Each target folder's page block.
    blocks: BTreeMap<String, TargetBlock>,
}

/// Read the five inputs planMove and makeTheMove share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { layout, group, data, answer, blocks }
/// ```
fn read_plan_inputs(options: &MoveOptions) -> Result<PlanInputs, SweepFailure> {
    // The crate's source layout.
    let layout = load_layout(
        options.crate_root.as_str(),
        options.data_path.as_str(),
        options.lifts_path.as_deref(),
    )?;
    // The group record.
    let group = read_group(options.crate_root.as_str(), options.group_path.as_deref())
        .map_err(from_model)?;
    // The planning data.
    let data = read_placement_data(Path::new(options.data_path.as_str())).map_err(|error| {
        return SweepFailure::PlacementData(error.message().to_string());
    })?;
    // The placement answer.
    let answer = read_placement_with(
        &ReadPlacementWithInput {
            crate_root: options.crate_root.as_str(),
            source_folder: options.source_folder.as_str(),
            data_path: options.data_path.as_str(),
            decided_path: options.decided_path.as_str(),
            layout: &layout,
            group: &group,
        },
        &ConcreteMoveTargetChecks,
    )
    .map_err(from_model)?;
    // Each target folder's page block.
    let blocks = read_target_blocks(Path::new(options.target_tree_files_path.as_str()))
        .map_err(from_model)?;
    return Ok(PlanInputs {
        layout,
        group,
        data,
        answer,
        blocks,
    });
}

/// Execute one operation and build its normalized actual outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (case.operation) { case 'moveSourceFolder': ...; }
/// ```
fn execute_operation(
    operation: &str,
    options: &MoveOptions,
    root: &str,
    environment: &BTreeMap<String, String>,
) -> Value {
    // The production Rust formatter.
    let formatter = PlainRustFormatter;
    // The production Git backend.
    let git_backend = PlainGitBackend;
    // The production check runner.
    let check_runner = ShellCheckRunner;
    // The runtime each write operation receives.
    let runtime = MoveRuntime {
        git: &git_backend,
        formatter: &formatter,
        check: &check_runner,
    };
    // The root path as a borrowed path.
    let root_path = Path::new(root);
    // The unnormalized outcome object.
    let raw: Value = match operation {
        "planMove" => match read_plan_inputs(options) {
            Ok(inputs) => {
                let input = PlanMoveOptions {
                    options,
                    answer: &inputs.answer,
                    blocks: &inputs.blocks,
                    layout: &inputs.layout,
                    group: &inputs.group,
                    data: &inputs.data,
                    level_take: false,
                    leaving: None,
                };
                match plan_move(&input) {
                    Ok(plan) => object_of(vec![
                        ("ok", Value::Bool(true)),
                        (
                            "plan",
                            serde_json::to_value(&plan.write_plan).expect("plan serializes"),
                        ),
                        ("tree", snapshot_tree(root_path)),
                    ]),
                    Err(error) => failure_outcome(&error, root_path),
                }
            }
            Err(error) => failure_outcome(&error, root_path),
        },
        "makeTheMove" => match read_plan_inputs(options) {
            Ok(inputs) => {
                let input = PlanMoveOptions {
                    options,
                    answer: &inputs.answer,
                    blocks: &inputs.blocks,
                    layout: &inputs.layout,
                    group: &inputs.group,
                    data: &inputs.data,
                    level_take: false,
                    leaving: None,
                };
                match plan_move(&input) {
                    Ok(plan) => match make_the_move(
                        options,
                        &plan,
                        inputs.layout.edition(),
                        &runtime,
                    ) {
                        Ok(made) => object_of(vec![
                            ("ok", Value::Bool(true)),
                            (
                                "made",
                                serde_json::to_value(&made).expect("made serializes"),
                            ),
                            ("tree", snapshot_tree(root_path)),
                        ]),
                        Err(error) => failure_outcome(&error, root_path),
                    },
                    Err(error) => failure_outcome(&error, root_path),
                }
            }
            Err(error) => failure_outcome(&error, root_path),
        },
        "moveSourceFolder" => match move_source_folder(options, &runtime) {
            Ok(report) => object_of(vec![
                ("ok", Value::Bool(true)),
                (
                    "report",
                    serde_json::to_value(&report).expect("report serializes"),
                ),
                ("tree", snapshot_tree(root_path)),
            ]),
            Err(error) => failure_outcome(&error, root_path),
        },
        "moveSourceFiles" => match move_source_files(options, &runtime) {
            Ok(report) => object_of(vec![
                ("ok", Value::Bool(true)),
                (
                    "report",
                    serde_json::to_value(&report).expect("report serializes"),
                ),
                ("tree", snapshot_tree(root_path)),
            ]),
            Err(error) => failure_outcome(&error, root_path),
        },
        "refuseDirtyTree" => {
            let context = GitContext {
                repository_root: root_path.to_path_buf(),
                environment: Some(environment.clone()),
            };
            match refuse_dirty_tree(root_path, &context, "native", &git_backend) {
                Ok(()) => object_of(vec![
                    ("ok", Value::Bool(true)),
                    ("tree", snapshot_tree(root_path)),
                ]),
                Err(error) => failure_outcome(&from_apply(error), root_path),
            }
        }
        other => panic!("unknown captured operation {other}"),
    };
    return normalize_value(&raw, root);
}

/// Compare one actual outcome with its captured expected outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
fn assert_outcome_matches(
    case_name: &str,
    step_index: usize,
    expected: &Value,
    actual: &Value,
) {
    // Whether the captured outcome succeeded.
    let expected_ok: bool = expected
        .get("ok")
        .and_then(Value::as_bool)
        .expect("expected outcome has ok");
    assert_eq!(
        actual.get("ok").and_then(Value::as_bool),
        Some(expected_ok),
        "case {case_name} step {step_index} outcome kind differs"
    );
    if expected_ok {
        for field in ["report", "made", "plan", "tree"] {
            if let Some(expected_field) = expected.get(field) {
                assert_eq!(
                    actual.get(field),
                    Some(expected_field),
                    "case {case_name} step {step_index} field {field} differs"
                );
            }
        }
    } else {
        for field in ["name", "message", "tree"] {
            assert_eq!(
                actual.get(field),
                expected.get(field),
                "case {case_name} step {step_index} field {field} differs"
            );
        }
    }
}

/// Replay one captured case and compare every expected outcome field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn run_case(case_name: &str) {
    // What: The final tree of the replayed case.
    // Why: Single-step tests ignore it while comparison tests read it.
    let _tree: Value = tree_after_case(case_name);
}

/// Replay one captured case and answer the tree it leaves after its last step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return snapshotTree(root);
/// ```
pub fn tree_after_case(case_name: &str) -> Value {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The disposable fixture, root text and sterile environment.
    let (_temp, root, environment) = materialize_case(&case);
    // What: Every step this case runs.
    // Why: Old cases run one operation while multi-call cases replay each call in order.
    let steps: Vec<Value> = match case.get("steps").and_then(Value::as_array) {
        Some(list) => list.clone(),
        None => vec![case.clone()],
    };
    // What: The tree left by the last step.
    // Why: Comparison tests compare the complete tree of two spellings.
    let mut last_tree: Value = Value::Null;
    for (step_index, step) in steps.iter().enumerate() {
        // The captured operation name of this step.
        let operation: &str = step
            .get("operation")
            .and_then(Value::as_str)
            .expect("step names its operation");
        // The options object of this step.
        let spec: &Value = step.get("options").expect("step carries options");
        // The move options for this step.
        let options: MoveOptions =
            build_move_options_from_spec(spec, root.as_str(), &environment);
        // The normalized actual outcome.
        let actual: Value = execute_operation(operation, &options, root.as_str(), &environment);
        // The captured expected outcome.
        let expected = step
            .get("expected")
            .expect("step carries expected outcome");
        assert_outcome_matches(case_name, step_index, expected, &actual);
        last_tree = actual.get("tree").cloned().unwrap_or(Value::Null);
    }
    return last_tree;
}

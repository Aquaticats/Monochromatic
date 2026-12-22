//! What:
//!  Replays the captured two-form and two-pass source move cases.
//! Why:
//!  The TypeScript file compares a sweep with the same rows moved one file at a time
//!  and checks the parent inner-folder pass leaves the same tree as the single-file form.

/// Import the move outcome and option builders.
use super::move_case_runner::{
    git_calls_value,
    move_options_from,
    outcome_of_move,
};
/// Import fixture helpers.
use super::fixture_files::{
    load_case,
    materialize_case,
    stand_in_hash,
};
/// Import the tree snapshot helper.
use super::fixture_snapshot::snapshot_tree;
/// Import normalization and object building.
use super::fixture_values::{
    normalize_value,
    object_of,
};
/// Import the in-process Git stand-in.
use super::recording_git::RecordingGit;
/// Import JSON values and paths.
use serde_json::Value;
use std::path::Path;

/// What:
///  One multi-step replay holds only its normalized outcome.
/// Why:
///  Its full trees already stand inside the outcome,
///  so the disposable folders may expire when the function returns.
pub struct ReplayedOutcome {
    /// The normalized actual outcome.
    pub outcome: Value,
}

/// Build one move options specification value for a custom multi-step case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { sourceFolder, files? };
/// ```
fn options_spec(
    source_folder: &str,
    files: Option<&[&str]>,
) -> Value {
    // The ordered option pairs.
    let mut pairs: Vec<(&str, Value)> = vec![(
        "sourceFolder",
        Value::String(source_folder.to_string()),
    )];
    if let Some(names) = files {
        pairs.push((
            "files",
            Value::Array(
                names
                    .iter()
                    .map(|name| return Value::String((*name).to_string()))
                    .collect(),
            ),
        ));
    }
    return object_of(pairs);
}

/// Compare one normalized outcome with its captured expected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
fn assert_captured(
    case_name: &str,
    actual: &Value,
    expected: &Value,
) {
    assert_eq!(
        actual,
        expected,
        "case {case_name} differs from its captured outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

/// Replay the captured sweep-versus-two-file-move case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = await moveSourceFiles({ sourceFolder: 'native/first_folder' });
/// const byFile = [await moveSourceFiles({ files: ['.../alpha.rs'] }), await moveSourceFiles({ files: ['.../delta.rs'] })];
/// ```
pub fn replay_sweep_and_two_files(case_name: &str) -> ReplayedOutcome {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The fixture the sweep runs on.
    let (_sweep_temp, sweep_root) = materialize_case(&case);
    // The sweep's recording stand-in.
    let sweep_git = RecordingGit::new(stand_in_hash());
    // The sweep options moving every row-sent file.
    let sweep_options = move_options_from(
        sweep_root.as_str(),
        &options_spec("native/first_folder", None),
    );
    // The sweep outcome.
    let sweep = outcome_of_move(sweep_root.as_str(), &sweep_options, &sweep_git);
    // The sweep tree before normalization.
    let sweep_tree = snapshot_tree(Path::new(sweep_root.as_str()));

    // The fixture the two single-file moves run on.
    let (_by_temp, by_root) = materialize_case(&case);
    // The two-move recording stand-in.
    let by_git = RecordingGit::new(stand_in_hash());
    // The first named-file move options.
    let first_options = move_options_from(
        by_root.as_str(),
        &options_spec("native/first_folder", Some(&["native/first_folder/alpha.rs"])),
    );
    // The first single-file outcome.
    let first = outcome_of_move(by_root.as_str(), &first_options, &by_git);
    // The second named-file move options.
    let second_options = move_options_from(
        by_root.as_str(),
        &options_spec("native/first_folder", Some(&["native/first_folder/delta.rs"])),
    );
    // The second single-file outcome.
    let second = outcome_of_move(by_root.as_str(), &second_options, &by_git);
    // The two-move tree before normalization.
    let by_tree = snapshot_tree(Path::new(by_root.as_str()));
    // Whether both forms left the same tree.
    let trees_equal: bool = sweep_tree == by_tree;
    // The unnormalized combined outcome.
    let raw: Value = object_of(vec![
        ("sweep", sweep),
        (
            "byFile",
            object_of(vec![
                ("first", first),
                ("second", second),
                ("tree", by_tree),
                ("gitCalls", git_calls_value(&by_git)),
            ]),
        ),
        ("treesEqual", Value::Bool(trees_equal)),
    ]);
    // The normalized actual outcome.
    let outcome: Value = normalize_value(&raw, sweep_root.as_str());
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_captured(case_name, &outcome, expected);
    return ReplayedOutcome {
        outcome,
    };
}

/// Replay the captured inner-folder-pass case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = await moveSourceFiles({ sourceFolder: 'native/first_folder' });
/// const second = await moveSourceFiles({ sourceFolder: 'native/first_folder/inner' });
/// const single = await moveSourceFiles({ sourceFolder: 'native/first_folder/inner', files: ['.../keep_inside.rs'] });
/// ```
pub fn replay_inner_folder_pass(case_name: &str) -> ReplayedOutcome {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The fixture the two passes run on.
    let (_pass_temp, pass_root) = materialize_case(&case);
    // The two-pass recording stand-in.
    let pass_git = RecordingGit::new(stand_in_hash());
    // The parent folder pass options.
    let first_options = move_options_from(
        pass_root.as_str(),
        &options_spec("native/first_folder", None),
    );
    // The parent folder pass outcome.
    let first_pass = outcome_of_move(pass_root.as_str(), &first_options, &pass_git);
    // The tree after the parent pass.
    let tree_after_first = snapshot_tree(Path::new(pass_root.as_str()));
    // The inner folder pass options.
    let second_options = move_options_from(
        pass_root.as_str(),
        &options_spec("native/first_folder/inner", None),
    );
    // The inner folder pass outcome.
    let second_pass = outcome_of_move(pass_root.as_str(), &second_options, &pass_git);
    // The final tree of the two-pass run.
    let pass_tree = snapshot_tree(Path::new(pass_root.as_str()));
    // Every Git call both passes recorded.
    let pass_calls = git_calls_value(&pass_git);

    // The fixture the single-file form runs on.
    let (_single_temp, single_root) = materialize_case(&case);
    // The single-file recording stand-in.
    let single_git = RecordingGit::new(stand_in_hash());
    // The single named-file options.
    let single_options = move_options_from(
        single_root.as_str(),
        &options_spec("native/first_folder/inner", Some(&["native/first_folder/inner/keep_inside.rs"])),
    );
    // The single-file outcome.
    let single = outcome_of_move(single_root.as_str(), &single_options, &single_git);
    // The single-file final tree.
    let single_tree = snapshot_tree(Path::new(single_root.as_str()));
    // Whether the two-pass and single-file forms left the same tree.
    let trees_equal: bool = pass_tree == single_tree;
    // The unnormalized combined outcome.
    let raw: Value = object_of(vec![
        ("firstPass", first_pass),
        ("treeAfterFirst", tree_after_first),
        ("secondPass", second_pass),
        ("passTree", pass_tree),
        ("passGitCalls", pass_calls),
        ("single", single),
        ("treesEqual", Value::Bool(trees_equal)),
    ]);
    // The normalized actual outcome.
    let outcome: Value = normalize_value(&raw, pass_root.as_str());
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_captured(case_name, &outcome, expected);
    return ReplayedOutcome {
        outcome,
    };
}

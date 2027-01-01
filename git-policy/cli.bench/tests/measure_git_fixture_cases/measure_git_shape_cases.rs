//! What:
//!  Replays sample-edit validation,
//!  paths and preparation effects.
//! Why:
//!  exact messages,
//!  edit names and staged changes pin the captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of shapeFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and normalization.
use crate::measure_git_support::{
    JsonValue,
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    field,
    fixture_directory,
    from_json,
    load_fixture,
    read_text,
    string_value,
};
/// The command runner used to read Git status in checks.
use git_policy_cli_bench::measure_git_command::{
    RunRequest,
    run_command,
};
/// The real-Git environment used by fixture commands.
use git_policy_cli_bench::measure_git_git::{
    REAL_GIT,
    environment,
    repository,
};
/// The sample edit random seam and record under replay.
use git_policy_cli_bench::measure_git_sample_edits::{
    RandomSource,
    sample_edits_of_with_random,
};
/// Standard map and shared random wrapper.
use std::collections::BTreeMap;
/// File-system paths for disposable fixtures.
use std::path::Path;
/// Shared ownership of random source trait objects.
use std::sync::Arc;

/// The committed shape document.
const SHAPE_FIXTURE: &str = include_str!("../../fixtures/service-measurement/shape.json");

/// A fixed random source returning the captured value.
struct FixedRandom;

/// What:
///  `impl RandomSource for FixedRandom` returns the captured value 0.5.
/// Why:
///  the edit line's decimal is deterministic in replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.random = () => 0.5;
/// ```
impl RandomSource for FixedRandom {
    /// What:
    ///  Return the fixed half value.
    /// Why:
    ///  the captured edit line reads `edit 4 0.5`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 0.5;
    /// ```
    fn next_random(&self) -> f64 {
        return 0.5;
    }
}

/// Run one real-Git read command for a fixture check.
async fn git_out(
    root: &Path,
    arguments: &[String],
) -> String {
    // What: Build a direct real-Git request with the fixture environment.
    // Why:  status and configuration values are read through production's runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (await runCommand({ command: REAL_GIT, args, capture: true, env: environment({ root, wrapped: false }) })).stdout;
    // ```
    let request = RunRequest {
        program: String::from(REAL_GIT),
        arguments: arguments.to_vec(),
        cwd: None,
        clear_environment: true,
        environment: environment(root, false, None).to_pairs(),
        allow_failure: false,
    };
    let outcome = run_command(&request)
        .await
        .expect("fixture Git command runs");
    return outcome.stdout;
}

/// Prepare the small root directory layout used by fixture repositories.
fn make_root_dirs(root: &Path) {
    // What: Create the three directories the sample environment names.
    // Why:  real-Git commands receive PATH and HOME under them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['bin', 'home', 'tools']) await mkdir(join(root, name));
    // ```
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
    std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
}

/// Read one optional string field from a case input.
fn optional_string(
    input: &JsonValue,
    key: &str,
) -> Option<String> {
    return match field(input, key) {
        JsonValue::Null => None,
        value => Some(string_value(value).to_string()),
    };
}

/// Every invalid sample-edit option reports the captured message and error name.
#[tokio::test]
async fn sample_edits_errors_match_captured_cases() {
    let fixture: JsonValue = load_fixture(SHAPE_FIXTURE);
    for case in cases_with_operation(&fixture, "sampleEditsOfError") {
        // What: Create a disposable root and a thirty-file repository.
        // Why:  validation cases inspect count checks and the tracked-file list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sampleEditsOf({ files, added, root, shaped, directory });
        // ```
        let temp = fixture_directory("measure-git-edit-error-");
        let root = temp.path().join("root");
        make_root_dirs(root.as_path());
        let repo = repository(root.as_path(), "repo")
            .await
            .expect("fixture repository is made");
        let input: &JsonValue = field(case, "input");
        let files = optional_string(input, "files");
        let added = optional_string(input, "added");
        let shaped: bool = match field(input, "shaped") {
            JsonValue::Bool(value) => *value,
            _ => panic!("shaped input is a boolean"),
        };
        let error = match sample_edits_of_with_random(
            root.as_path(),
            shaped,
            repo.as_path(),
            files.as_deref(),
            added.as_deref(),
            false,
            Arc::new(FixedRandom),
        )
        .await
        {
            Ok(_accepted) => panic!("invalid sample edits reject"),
            Err(error) => error,
        };
        let (expected_name, expected_message) = expected_error(case);
        assert_eq!(error.name(), expected_name, "{}", case_id(case));
        assert_eq!(error.to_string(), expected_message, "{}", case_id(case));
    }
}

/// Every sample's commit paths match the captured names.
#[tokio::test]
async fn sample_edits_paths_match_captured_cases() {
    let fixture: JsonValue = load_fixture(SHAPE_FIXTURE);
    for case in cases_with_operation(&fixture, "sampleEditsOfPaths") {
        // What: Resolve the edit record from the captured options.
        // Why:  pathsOf combines tracked names with sample-specific new files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const edits = await sampleEditsOf({ ... }); expect(edits.pathsOf(sample)).toEqual(expected);
        // ```
        let temp = fixture_directory("measure-git-edit-paths-");
        let root = temp.path().join("root");
        make_root_dirs(root.as_path());
        let repo = repository(root.as_path(), "repo")
            .await
            .expect("fixture repository is made");
        let input: &JsonValue = field(case, "input");
        let files = optional_string(input, "files");
        let added = optional_string(input, "added");
        let shaped: bool = match field(input, "shaped") {
            JsonValue::Bool(value) => *value,
            _ => panic!("shaped input is a boolean"),
        };
        let sample: i64 = match field(input, "sample") {
            JsonValue::Number(value) => *value as i64,
            _ => panic!("sample input is a number"),
        };
        let edits = sample_edits_of_with_random(
            root.as_path(),
            shaped,
            repo.as_path(),
            files.as_deref(),
            added.as_deref(),
            false,
            Arc::new(FixedRandom),
        )
        .await
        .expect("sample edits resolve");
        let expected: Vec<String> = from_json(expected_value(case));
        assert_eq!(edits.paths_of(sample), expected, "{}", case_id(case));
    }
}

/// Preparing one sample edits files,
/// appends rules text and stages new files.
#[tokio::test]
async fn sample_edits_prepare_matches_captured_case() {
    let fixture: JsonValue = load_fixture(SHAPE_FIXTURE);
    for case in cases_with_operation(&fixture, "sampleEditsOfPrepare") {
        // What: Make a disposable repository with base-committed files.
        // Why:  preparation appends changes that status and the commit would observe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const edits = await sampleEditsOf({ files: '2', added: '1', changeRules: true, root, shaped: false, directory });
        // await edits.prepare({ directory, sample: 4 });
        // ```
        let temp = fixture_directory("measure-git-edit-prepare-");
        let root = temp.path().join("root");
        make_root_dirs(root.as_path());
        let repo = repository(root.as_path(), "prepare-repo")
            .await
            .expect("fixture repository is made");
        let input: &JsonValue = field(case, "input");
        let files = optional_string(input, "files");
        let added = optional_string(input, "added");
        let change_rules: bool = match field(input, "changeRules") {
            JsonValue::Bool(value) => *value,
            _ => panic!("changeRules input is a boolean"),
        };
        let sample: i64 = match field(input, "sample") {
            JsonValue::Number(value) => *value as i64,
            _ => panic!("sample input is a number"),
        };
        let edits = sample_edits_of_with_random(
            root.as_path(),
            false,
            repo.as_path(),
            files.as_deref(),
            added.as_deref(),
            change_rules,
            Arc::new(FixedRandom),
        )
        .await
        .expect("sample edits resolve");
        edits
            .prepare_sample(repo.as_path(), sample)
            .await
            .expect("sample preparation succeeds");
        let repo_text: String = repo.to_string_lossy().into_owned();
        let status: String = git_out(
            root.as_path(),
            &[
                String::from("-C"),
                repo_text,
                String::from("status"),
                String::from("--porcelain"),
            ],
        )
        .await;
        let expected = expected_value(case);
        assert_eq!(
            status,
            string_value(field(expected, "status")),
            "{}",
            case_id(case)
        );
        let expected_files: BTreeMap<String, String> = from_json(field(expected, "files"));
        // What: Read each expected changed file from the fixture repository.
        // Why:  the captured map pins every edited and staged byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const files = {}; for (const name of Object.keys(expected.files)) files[name] = await readFile(join(repo, name), 'utf8');
        // ```
        let mut actual_files: BTreeMap<String, String> = BTreeMap::new();
        for name in expected_files.keys() {
            // `name` borrows one expected path; the file content is read under the repository.
            actual_files.insert(name.clone(), read_text(repo.join(name).as_path()));
        }
        assert_eq!(actual_files, expected_files, "{}", case_id(case));
    }
}

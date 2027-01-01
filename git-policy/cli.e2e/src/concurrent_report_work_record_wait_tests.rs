//! What:
//!  Captured-fixture controls for bounded push-record and branch-move waits.
//! Why:
//!  Wait cases pin record,
//!  settled and timeout order,
//!  including the until-claimed observation of the branch-aware capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // waitForPushRecord and waitForBranchMove cases
//! ```

use crate::concurrent_report_work_record::WorkRecordRepository;
use crate::concurrent_report_work_record_wait::{
    PushRecordObservation,
    wait_for_branch_move,
    wait_for_branch_move_with,
    wait_for_push_record,
    wait_for_push_record_with,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  Read one work-record fixture document.
/// Why:
///  Branch-aware wait cases and old branch-move cases are separate files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(name, 'utf8'))
/// ```
fn fixture(text: &str) -> Value {
    return serde_json::from_str(text).expect("the work-record fixture is JSON");
}

/// What:
///  Read a committed work-record fixture document by include path.
/// Why:
///  Tests need the old move cases and branch-aware wait cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('work_record_branch_cases.json', 'utf8'))
/// ```
fn branch_fixture() -> Value {
    return fixture(include_str!(
        "../fixtures/commit-report/work_record_branch_cases.json"
    ));
}

/// What:
///  Read the pre-7161 captured fixture for unchanged branch-move cases.
/// Why:
///  Branch-move observation did not change with branch-suffixed push ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('work_record_old_capture.json', 'utf8'))
/// ```
fn old_fixture() -> Value {
    return fixture(include_str!(
        "../fixtures/commit-report/work_record_old_capture.json"
    ));
}

/// What:
///  Return the crate build directory for disposable fixture folders.
/// Why:
///  Scratch goes under the build directory rather than the system temp folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target')
/// ```
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the build directory is created");
    return parent;
}

/// What:
///  Owned disposable repository layout used by one wait case.
/// Why:
///  The borrowed repository must point at paths that stay alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { gitDir: join(root, 'git'), commonDir: join(root, 'common'), branch }
/// ```
struct MaterializedWaitRepository {
    /// Own Git directory.
    git_dir: PathBuf,
    /// Common directory for loose reflections.
    common_dir: PathBuf,
    /// Local branch name.
    branch: String,
}

/// Methods that borrow the fixture repository for wait calls.
impl MaterializedWaitRepository {
    /// What:
    ///  Borrow fields as a `WorkRecordRepository`.
    /// Why:
    ///  The wait API accepts borrowed paths and branch text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { gitDir: this.gitDir, commonDir: this.commonDir, branch: this.branch }
    /// ```
    fn repository(&self) -> WorkRecordRepository<'_> {
        return WorkRecordRepository {
            git_dir: self.git_dir.as_path(),
            common_dir: self.common_dir.as_path(),
            branch: self.branch.as_str(),
        };
    }
}

/// What:
///  Create fixture directories and files for one wait case.
/// Why:
///  Wait calls must observe only disposable state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeSetup(caseRoot, setup)
/// ```
fn materialize_wait_repository(
    case_root: &Path,
    setup: &Value,
) -> MaterializedWaitRepository {
    let git_dir: PathBuf = case_root.join("git");
    let common_dir: PathBuf = case_root.join("common");
    fs::create_dir_all(git_dir.as_path()).expect("Git directory is created");
    fs::create_dir_all(common_dir.as_path()).expect("common directory is created");
    let files: &Vec<Value> = setup["files"].as_array().expect("setup files are a list");
    for file in files {
        let content: &str = file["content"]
            .as_str()
            .expect("fixture file content is text");
        let target: PathBuf = match file.get("state").and_then(Value::as_str) {
            Some(state) => git_dir
                .join("monochromatic-git-policy-cli")
                .join("work")
                .join(state)
                .join(file["name"].as_str().expect("state file has a name")),
            None => common_dir.join(file["path"].as_str().expect("ref file has a path")),
        };
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture parent directory is created");
        }
        fs::write(target, content).expect("fixture file is written");
    }
    let branch: String = setup
        .get("branch")
        .and_then(Value::as_str)
        .unwrap_or("main")
        .to_string();
    return MaterializedWaitRepository {
        git_dir,
        common_dir,
        branch,
    };
}

/// What:
///  Compare captured waitForBranchMove cases.
/// Why:
///  A changed tip returns moved even when settled,
///  and an unchanged tip returns settled before timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForBranchMove({ repository, from, running })).toBe(expected);
/// ```
#[test]
fn wait_for_branch_move_matches_captured_cases() {
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let mut counter: usize = 0;
    for root in [old_fixture(), branch_fixture()] {
        let cases: &Vec<Value> = root["waitForBranchMove"]
            .as_array()
            .expect("move cases are a list");
        for test_case in cases {
            counter += 1;
            let name: &str = test_case["name"].as_str().expect("case has a name");
            let case_root: PathBuf = scratch.path().join(format!("moves-{counter}"));
            fs::create_dir_all(case_root.as_path()).expect("case directory is created");
            let materialized =
                materialize_wait_repository(case_root.as_path(), &test_case["setup"]);
            let repository: WorkRecordRepository = materialized.repository();
            let settled: bool = test_case["settled"].as_bool().expect("settled is bool");
            let is_settled = || -> bool {
                return settled;
            };
            let callback: &dyn Fn() -> bool = &is_settled;
            let from: &str = test_case["from"].as_str().expect("from is text");
            let actual = wait_for_branch_move(&repository, from, callback).expect("branch wait");
            assert_eq!(
                actual.as_str(),
                test_case["output"].as_str().expect("move output is text"),
                "{name}"
            );
        }
    }
}

/// What:
///  Compare captured branch-aware waitForPushRecord cases.
/// Why:
///  Running and until-claimed observations distinguish current branch records,
///  claims,
///  terminal states and wrong branch records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await waitForPushRecord(observation)).toBe(expected);
/// ```
#[test]
fn wait_for_push_record_matches_captured_cases() {
    let root: Value = branch_fixture();
    let cases: &Vec<Value> = root["waitForPushRecord"]
        .as_array()
        .expect("push wait cases are a list");
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    for (index, test_case) in cases.iter().enumerate() {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let case_root: PathBuf = scratch.path().join(format!("push-waits-{index}"));
        fs::create_dir_all(case_root.as_path()).expect("case directory is created");
        let materialized = materialize_wait_repository(case_root.as_path(), &test_case["setup"]);
        let repository: WorkRecordRepository = materialized.repository();
        let kind: &str = test_case["observation"]["kind"]
            .as_str()
            .expect("observation kind is text");
        let actual = if kind == "running" {
            let settled: bool = test_case["observation"]["settled"]
                .as_bool()
                .expect("running observation names settled");
            let is_settled = || -> bool {
                return settled;
            };
            let observation = PushRecordObservation::Running {
                is_settled: &is_settled,
            };
            wait_for_push_record(&repository, &observation).expect("push wait")
        } else {
            let observation = PushRecordObservation::UntilClaimed;
            wait_for_push_record(&repository, &observation).expect("push wait")
        };
        assert_eq!(
            actual.as_str(),
            test_case["output"].as_str().expect("wait output is text"),
            "{name}"
        );
    }
}

/// What:
///  Check zero-deadline timeout branches without waiting sixty seconds.
/// Why:
///  No record,
///  no settled client and an unchanged branch must return timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForPushRecord(...) // with a zero deadline
/// ```
#[test]
fn zero_deadline_returns_timeout() {
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let setup: Value = serde_json::from_str(
        "{\"branch\":\"main\",\"files\":[{\"path\":\"refs/heads/main\",\"content\":\"aaa\\n\"}]}",
    )
    .expect("setup is JSON");
    let materialized = materialize_wait_repository(scratch.path(), &setup);
    let repository: WorkRecordRepository = materialized.repository();
    let is_settled = || -> bool {
        return false;
    };
    let callback: &dyn Fn() -> bool = &is_settled;
    let push_observation = PushRecordObservation::Running {
        is_settled: callback,
    };
    let push_result = wait_for_push_record_with(
        &repository,
        &push_observation,
        Duration::ZERO,
        Duration::ZERO,
    )
    .expect("push wait finishes");
    assert_eq!(push_result.as_str(), "timeout");
    let claim_result = wait_for_push_record_with(
        &repository,
        &PushRecordObservation::UntilClaimed,
        Duration::ZERO,
        Duration::ZERO,
    )
    .expect("claim wait finishes");
    assert_eq!(claim_result.as_str(), "timeout");
    let move_result =
        wait_for_branch_move_with(&repository, "aaa", callback, Duration::ZERO, Duration::ZERO)
            .expect("branch wait finishes");
    assert_eq!(move_result.as_str(), "timeout");
}

//! What:
//!  Captured-fixture controls for work-record listings,
//!  branch digests,
//!  claims,
//!  placements,
//!  branch tips and bounded waits.
//! Why:
//!  The old capture is preserved and the branch-aware capture covers issue
//!  7161's current branch-suffixed ids and wrong-branch rejection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // work-record cases plus push-work-records.unit.test.ts controls
//! ```

use super::*;
use crate::concurrent_report_work_record::{
    WorkRecordRepository,
    push_branch_suffix,
    push_record_id,
    push_record_names,
    read_branch_tip,
    work_record_placements,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read one committed work-record fixture document.
/// Why:
///  Old and branch-aware captures are separate files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(name, 'utf8'))
/// ```
fn fixture(text: &str) -> Value {
    return serde_json::from_str(text).expect("the work-record fixture is JSON");
}

/// What:
///  Read the pre-7161 captured fixture.
/// Why:
///  Its placement and tip cases remain valid historical controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const old = JSON.parse(await readFile('work_record_old_capture.json', 'utf8'));
/// ```
fn old_fixture() -> Value {
    return fixture(include_str!(
        "../fixtures/commit-report/work_record_old_capture.json"
    ));
}

/// What:
///  Read the branch-aware main capture fixture.
/// Why:
///  Its suffix,
///  id,
///  listing,
///  placement and wait cases are current behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branch = JSON.parse(await readFile('work_record_branch_cases.json', 'utf8'));
/// ```
fn branch_fixture() -> Value {
    return fixture(include_str!(
        "../fixtures/commit-report/work_record_branch_cases.json"
    ));
}

/// What:
///  An owned disposable repository layout used by one fixture case.
/// Why:
///  The borrowed `WorkRecordRepository` must point at paths that stay alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { gitDir: join(root, 'git'), commonDir: join(root, 'common'), branch }
/// ```
struct MaterializedRepository {
    /// Own Git directory.
    git_dir: PathBuf,
    /// Common directory for loose reflections.
    common_dir: PathBuf,
    /// Local branch name.
    branch: String,
}

/// Methods that borrow the fixture repository into the work-record readers.
impl MaterializedRepository {
    /// What:
    ///  Borrow fields as a `WorkRecordRepository`.
    /// Why:
    ///  The reader API accepts borrowed paths and branch text.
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
///  Return the crate build directory for disposable fixture folders.
/// Why:
///  Scratch goes under the crate build directory rather than the system temp folder.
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
///  Materialize one fixture setup under a fresh case directory.
/// Why:
///  Work-state files live under the Git directory and loose refs under common.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of setup.files) writeFixtureFile(root, file);
/// ```
fn materialize(
    case_root: &Path,
    setup: &Value,
) -> MaterializedRepository {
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
    return MaterializedRepository {
        git_dir,
        common_dir,
        branch,
    };
}

/// What:
///  Assert actual placements equal one fixture placement array.
/// Why:
///  State,
///  name and optional tries must match in state order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(workRecordPlacements(repository, id)).toEqual(expected);
/// ```
fn assert_placements_match(
    actual: &[WorkRecordPlacement],
    expected: &Value,
    name: &str,
) {
    let rows: &Vec<Value> = expected.as_array().expect("placements are a list");
    assert_eq!(actual.len(), rows.len(), "{name}");
    for (index, row) in rows.iter().enumerate() {
        let placement: &WorkRecordPlacement = &actual[index];
        assert_eq!(
            placement.state.as_str(),
            row["state"].as_str().expect("placement state is text"),
            "{name} state {index}"
        );
        assert_eq!(
            placement.name.as_str(),
            row["name"].as_str().expect("placement name is text"),
            "{name} name {index}"
        );
        let expected_tries: Option<f64> = row.get("tries").and_then(Value::as_f64);
        assert_eq!(placement.tries, expected_tries, "{name} tries {index}");
    }
}

/// What:
///  Compare every captured pushBranchSuffix and pushRecordId case.
/// Why:
///  Current push ids carry the linked wrapper's SHA-256 branch digest prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pushBranchSuffix(branch)).toBe(expected);
/// expect(pushRecordId({ branch, commit })).toBe(expected);
/// ```
#[test]
fn push_branch_suffix_and_id_match_captured_cases() {
    let root: Value = branch_fixture();
    let suffixes: &Vec<Value> = root["pushBranchSuffix"]
        .as_array()
        .expect("suffix cases are a list");
    for test_case in suffixes {
        let branch: &str = test_case["input"].as_str().expect("branch is text");
        let expected: &str = test_case["output"].as_str().expect("suffix is text");
        assert_eq!(push_branch_suffix(branch), expected, "{branch}");
    }
    let ids: &Vec<Value> = root["pushRecordId"]
        .as_array()
        .expect("id cases are a list");
    for test_case in ids {
        let branch: &str = test_case["branch"].as_str().expect("branch is text");
        let commit: &str = test_case["commit"].as_str().expect("commit is text");
        let expected: &str = test_case["output"].as_str().expect("id is text");
        assert_eq!(
            push_record_id(branch, commit),
            expected,
            "{branch} {commit}"
        );
    }
}

/// What:
///  Compare every branch-aware pushRecordNames case.
/// Why:
///  Current branch exact and claimed names are listed,
///  wrong branch and legacy suffix-less names are excluded,
///  and state order is preserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await pushRecordNames({ repository, states })).toEqual(expected);
/// ```
#[test]
fn branch_push_record_names_match_captured_cases() {
    let root: Value = branch_fixture();
    let cases: &Vec<Value> = root["pushRecordNames"]
        .as_array()
        .expect("pushRecordNames cases are a list");
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let case_root: PathBuf = scratch.path().join(format!(
            "names-{}",
            cases
                .iter()
                .position(|item| return std::ptr::eq(item, test_case))
                .expect("case position")
        ));
        fs::create_dir_all(case_root.as_path()).expect("case directory is created");
        let materialized = materialize(case_root.as_path(), &test_case["setup"]);
        let repository: WorkRecordRepository = materialized.repository();
        let state_texts: Vec<String> = match test_case.get("states").and_then(Value::as_array) {
            Some(items) => items
                .iter()
                .map(|item| return item.as_str().expect("state is text").to_string())
                .collect(),
            None => Vec::new(),
        };
        let state_slices: Vec<&str> = state_texts.iter().map(String::as_str).collect();
        let states: Option<&[&str]> = if test_case.get("states").is_some() {
            Some(state_slices.as_slice())
        } else {
            None
        };
        let actual: Vec<String> = push_record_names(&repository, states).expect("names read");
        let expected: Vec<String> = test_case["output"]
            .as_array()
            .expect("names output is a list")
            .iter()
            .map(|item| return item.as_str().expect("name is text").to_string())
            .collect();
        assert_eq!(actual, expected, "{name}");
    }
}

/// What:
///  Compare captured placement cases from both old and branch-aware captures.
/// Why:
///  Permitted,
///  torn,
///  claimed and absent rows must keep state order and tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await workRecordPlacements({ repository, id })).toEqual(expected);
/// ```
#[test]
fn work_record_placements_match_captured_cases() {
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let mut case_counter: usize = 0;
    for root in [old_fixture(), branch_fixture()] {
        let cases: &Vec<Value> = root["workRecordPlacements"]
            .as_array()
            .expect("placement cases are a list");
        for test_case in cases {
            case_counter += 1;
            let name: &str = test_case["name"].as_str().expect("case has a name");
            let case_root: PathBuf = scratch.path().join(format!("placements-{case_counter}"));
            fs::create_dir_all(case_root.as_path()).expect("case directory is created");
            let materialized = materialize(case_root.as_path(), &test_case["setup"]);
            let repository: WorkRecordRepository = materialized.repository();
            let id: &str = test_case["id"].as_str().expect("placement id is text");
            let actual = work_record_placements(&repository, id).expect("placements read");
            assert_placements_match(actual.as_slice(), &test_case["output"], name);
        }
    }
}

/// What:
///  Check branch-tip reading and rejected missing reference case.
/// Why:
///  Surrounding whitespace trims like JavaScript and a missing loose ref reports NotFound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await readBranchTip(repository)).toBe(expected);
/// ```
#[test]
fn read_branch_tip_matches_captured_cases() {
    let root: Value = old_fixture();
    let cases: &Vec<Value> = root["readBranchTip"]
        .as_array()
        .expect("branch tip cases are a list");
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    for (index, test_case) in cases.iter().enumerate() {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let case_root: PathBuf = scratch.path().join(format!("tips-{index}"));
        fs::create_dir_all(case_root.as_path()).expect("case directory is created");
        let materialized = materialize(case_root.as_path(), &test_case["setup"]);
        let repository: WorkRecordRepository = materialized.repository();
        if let Some(expected) = test_case.get("output").and_then(Value::as_str) {
            let actual: String = read_branch_tip(&repository).expect("branch tip reads");
            assert_eq!(actual, expected, "{name}");
        } else {
            let error = read_branch_tip(&repository).expect_err("missing ref is rejected");
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{name}");
        }
    }
}

/// What:
///  Check wrong-branch rejection and legacy-id placement compatibility.
/// Why:
///  A topic record is visible only for topic,
///  while generic placement lookup still reads a legacy push-<oid> id when asked for it explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await pushRecordNames({ repository: mainBranch })).not.toContain(topicRecord);
/// expect(await workRecordPlacements({ repository, id: legacyId })).toHaveLength(1);
/// ```
#[test]
fn wrong_branch_is_rejected_and_legacy_placement_lookup_works() {
    let commit = "4a421bca2e84385637e743c7a7717c8302bd0d06";
    let topic_id: String = push_record_id("topic", commit);
    let main_id: String = push_record_id("main", commit);
    let legacy_id: String = format!("push-{commit}");
    let setup_text: String = format!(
        "{{\"branch\":\"main\",\"files\":[{{\"state\":\"pending\",\"name\":\"{topic_id}\",\"content\":\"{{\\\"tries\\\":9}}\"}},{{\"state\":\"failed\",\"name\":\"{legacy_id}\",\"content\":\"{{\\\"tries\\\":2}}\"}}]}}"
    );
    let setup: Value = serde_json::from_str(setup_text.as_str()).expect("setup is JSON");
    let scratch = tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let materialized = materialize(scratch.path(), &setup);
    let repository: WorkRecordRepository = materialized.repository();
    let main_names = push_record_names(&repository, None).expect("main names read");
    assert!(
        !main_names.contains(&topic_id),
        "topic record is not listed for main"
    );
    assert!(
        !main_names.contains(&legacy_id),
        "legacy id is not a current branch record"
    );
    let main_placements =
        work_record_placements(&repository, main_id.as_str()).expect("main placements");
    assert!(
        main_placements.is_empty(),
        "wrong branch is not a main placement"
    );
    let wrong_branch = work_record_placements(&repository, topic_id.as_str())
        .expect_err("topic id is rejected against the main branch");
    assert_eq!(wrong_branch.kind(), std::io::ErrorKind::InvalidInput);
    let legacy_placements =
        work_record_placements(&repository, legacy_id.as_str()).expect("legacy placements");
    assert_eq!(
        legacy_placements.len(),
        1,
        "legacy id placement is still readable"
    );
    assert_eq!(legacy_placements[0].tries, Some(2.0));
    let topic_repo = WorkRecordRepository {
        git_dir: repository.git_dir,
        common_dir: repository.common_dir,
        branch: "topic",
    };
    let topic_names = push_record_names(&topic_repo, None).expect("topic names read");
    assert_eq!(topic_names, vec![topic_id.clone()]);
    let topic_placements =
        work_record_placements(&topic_repo, topic_id.as_str()).expect("topic placements read");
    assert_eq!(topic_placements.len(), 1, "topic record is found for topic");
}

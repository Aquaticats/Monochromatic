//! What:
//!  Controls that replay the captured real-Git index entry cases.
//! Why:
//!  Stage-zero capture reads actual Git index entries and blob bytes,
//!  so these tests use the supervised process boundary and real Git in disposable roots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured readIndexEntry cases from worker-fixture.ts
//! ```

use crate::concurrent_report_ledger_model::CapturedPath;
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
use crate::concurrent_worker_supervised_process::SupervisedWorkerProcess;
use crate::concurrent_worker_test_support::{
    TestRepository,
    base_environment,
    fresh_root,
    path_text,
};
use crate::concurrent_worker_worktree::read_index_entry;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Read the committed index capture fixture.
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-worker/index_capture_cases.json"
    ))
    .expect("the index capture fixture is JSON");
}

/// Build the isolated real-Git environment used by the capture.
fn index_environment(root: &Path) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = base_environment(root);
    environment.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    environment.insert(String::from("GIT_CEILING_DIRECTORIES"), path_text(root));
    return environment;
}

/// Apply one typed setup operation from the fixture.
async fn apply_setup(
    process: &dyn ConcurrentWorkerProcess,
    worktree: &Path,
    environment: &BTreeMap<String, String>,
    operation: &Value,
) {
    let kind = operation["kind"]
        .as_str()
        .expect("a setup operation names its kind");
    if kind == "git" {
        let args: Vec<String> =
            serde_json::from_value(operation["args"].clone()).expect("setup git args are strings");
        let spec = ProcessSpec {
            command: PathBuf::from("git"),
            args,
            cwd: worktree.to_path_buf(),
            env: environment.clone(),
        };
        let _output = process
            .checked_output(&spec)
            .await
            .expect("the fixture setup Git command succeeds");
        return;
    }
    let path = operation["path"]
        .as_str()
        .expect("a setup operation names its path");
    let absolute = worktree.join(path);
    if kind == "write" {
        let bytes: Vec<u8> = serde_json::from_value(operation["bytes"].clone())
            .expect("setup bytes are a byte array");
        if let Some(parent) = absolute.parent() {
            fs::create_dir_all(parent).expect("the setup file parent is made");
        }
        fs::write(&absolute, bytes).expect("the setup file is written");
        return;
    }
    if kind == "remove" {
        match fs::remove_file(&absolute) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("the setup file removal failed: {error}"),
        }
        return;
    }
    panic!("unknown setup operation kind {kind}");
}

/// Replay every captured real-Git index capture case.
#[tokio::test(flavor = "multi_thread")]
async fn index_capture_cases_match_real_git() {
    let root_fixture: Value = fixture();
    let cases = root_fixture["cases"]
        .as_array()
        .expect("index cases are a list");
    let process = SupervisedWorkerProcess::new();
    for case in cases {
        let name = case["name"].as_str().expect("an index case has a name");
        let scratch = fresh_root("concurrent-worker-index-");
        let root = scratch.path();
        fs::create_dir_all(root.join("home").join(".config")).expect("the fixture home is made");
        let worktree = root.join("repo");
        fs::create_dir_all(&worktree).expect("the fixture worktree is made");
        let environment = index_environment(root);
        let setup = case["input"]["setup"].as_array().expect("setup is a list");
        for operation in setup {
            apply_setup(&process, &worktree, &environment, operation).await;
        }
        let repository = TestRepository {
            worktree,
            branch: String::from("main"),
            real_git: PathBuf::from("git"),
            real_environment: environment.clone(),
            wrapper_environment: environment,
            editor_program: root.join("tools").join("editor"),
            scripted_editor_program: root.join("tools").join("scripted-editor"),
        };
        let path = case["input"]["path"]
            .as_str()
            .expect("an index case names its path");
        let expected = &case["expected"];
        let ok = expected["ok"].as_bool().expect("expected names ok");
        let outcome = read_index_entry(&process, &repository, path).await;
        if ok {
            let actual = outcome.expect("the captured index read succeeds");
            let expected_path: CapturedPath = serde_json::from_value(expected["value"].clone())
                .expect("the expected captured path parses");
            assert_eq!(actual, expected_path, "{name}");
        } else {
            let error = outcome.expect_err("the captured index read is rejected");
            let expected_message = expected["error"]["message"]
                .as_str()
                .expect("the rejected index case has a message");
            assert_eq!(error, expected_message, "{name}");
        }
        assert!(
            repository
                .real_environment()
                .contains_key("GIT_CEILING_DIRECTORIES"),
            "{name} isolates repository discovery"
        );
    }
}

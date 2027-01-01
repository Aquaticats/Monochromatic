//! What:
//!  Controls for the shared-supervisor process boundary.
//! Why:
//!  The real worker process starts Git with an isolated environment,
//!  captures streams,
//!  reports non-zero exits and refuses a missing program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process-fixture behavior used through the worker process boundary
//! ```

use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};
use crate::concurrent_worker_supervised_process::SupervisedWorkerProcess;
use crate::concurrent_worker_test_support::{
    base_environment,
    fresh_root,
    path_text,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Build the isolated Git environment for one process control.
fn git_environment(root: &std::path::Path) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = base_environment(root);
    environment.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    environment.insert(String::from("GIT_CEILING_DIRECTORIES"), path_text(root));
    return environment;
}

/// Build one Git specification under a temporary root.
fn git_spec(
    root: &std::path::Path,
    args: &[&str],
) -> ProcessSpec {
    return ProcessSpec {
        command: PathBuf::from("git"),
        args: args.iter().map(|word| return (*word).to_owned()).collect(),
        cwd: root.join("repo"),
        env: git_environment(root),
    };
}

/// Check the supervised query boundary against real Git.
#[tokio::test(flavor = "multi_thread")]
async fn supervised_queries_capture_text_bytes_and_refusals() {
    let scratch = fresh_root("concurrent-worker-process-");
    let root = scratch.path();
    fs::create_dir_all(root.join("home").join(".config")).expect("the fixture home is made");
    fs::create_dir_all(root.join("repo")).expect("the fixture worktree is made");
    let process = SupervisedWorkerProcess::new();
    let version_spec = git_spec(root, &["--version"]);
    let version_text = process
        .checked_output(&version_spec)
        .await
        .expect("git --version succeeds");
    assert!(version_text.starts_with("git version "), "{version_text:?}");
    let version_bytes = process
        .read_bytes(&version_spec)
        .await
        .expect("git --version bytes succeed");
    assert_eq!(version_bytes, version_text.as_bytes());
    let init_spec = git_spec(root, &["init", "--quiet", "--initial-branch=main"]);
    process
        .checked_output(&init_spec)
        .await
        .expect("git init succeeds");
    let missing_head = git_spec(root, &["rev-parse", "--verify", "HEAD"]);
    let error = process
        .checked_output(&missing_head)
        .await
        .expect_err("rev-parse of an unborn branch is refused");
    assert!(
        error.starts_with("git rev-parse --verify HEAD exited 128\n"),
        "{error:?}"
    );
    assert!(error.contains("fatal:"), "{error:?}");
    let missing_blob = git_spec(
        root,
        &[
            "cat-file",
            "blob",
            "0000000000000000000000000000000000000000",
        ],
    );
    let bytes_error = process
        .read_bytes(&missing_blob)
        .await
        .expect_err("reading a missing blob is refused");
    assert!(
        bytes_error
            .starts_with("git cat-file blob 0000000000000000000000000000000000000000 exited 128\n"),
        "{bytes_error:?}"
    );
    assert!(bytes_error.contains("fatal:"), "{bytes_error:?}");
}

/// Check supervised start,
/// settlement and the no-op kill after settlement.
#[tokio::test(flavor = "multi_thread")]
async fn supervised_start_settles_and_ignores_a_late_kill() {
    let scratch = fresh_root("concurrent-worker-process-start-");
    let root = scratch.path();
    fs::create_dir_all(root.join("home").join(".config")).expect("the fixture home is made");
    fs::create_dir_all(root.join("repo")).expect("the fixture worktree is made");
    let process = SupervisedWorkerProcess::new();
    let spec = git_spec(root, &["--version"]);
    let running = process.start(&spec).await.expect("git starts");
    let outcome = running.settle().await.expect("git settles");
    assert_eq!(outcome.exit_code, 0.0);
    assert_eq!(outcome.signal, None);
    assert!(
        outcome.stdout.starts_with("git version "),
        "{:?}",
        outcome.stdout
    );
    assert!(outcome.stderr.is_empty(), "{:?}", outcome.stderr);
    assert!(outcome.duration_ms >= 0.0);
    assert!(running.is_settled());
    running
        .kill()
        .await
        .expect("a settled process ignores kill");
    let again = running.settle().await.expect("settlement is repeatable");
    assert_eq!(again, outcome);
}

/// Check that a refused start names the program and runs nothing.
#[tokio::test(flavor = "multi_thread")]
async fn supervised_start_refusal_names_the_program() {
    let scratch = fresh_root("concurrent-worker-process-refuse-");
    let root = scratch.path();
    let missing_program = root.join("missing-program");
    let spec = ProcessSpec {
        command: missing_program.clone(),
        args: Vec::new(),
        cwd: root.to_path_buf(),
        env: BTreeMap::new(),
    };
    let process = SupervisedWorkerProcess::new();
    let outcome = process.start(&spec).await;
    let error = match outcome {
        Ok(_) => panic!("a missing program is refused"),
        Err(message) => message,
    };
    assert_eq!(
        error,
        format!("could not start {}", missing_program.display())
    );
}

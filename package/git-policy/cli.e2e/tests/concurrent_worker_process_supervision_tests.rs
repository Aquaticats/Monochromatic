//! What:
//!  Integration control for killing a real process through the supervised worker boundary.
//! Why:
//!  The launch fixtures prove the kill flag and ledger record with a stand-in;
//!  a real helper process shows that the shared supervisor signal reaches a running program,
//!  reaps it and reports the SIGKILL outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const running = startProcess(spec); mark = await marker; running.killGroup(); await running.outcome;
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_e2e::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
};
use git_policy_cli_e2e::concurrent_worker_supervised_process::SupervisedWorkerProcess;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};

/// Build a complete isolated helper environment under a temporary root.
fn helper_environment(root: &std::path::Path) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("HOME"),
        root.join("home").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_CONFIG_HOME"),
        root.join("home")
            .join(".config")
            .to_string_lossy()
            .into_owned(),
    );
    environment.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    environment.insert(
        String::from("GIT_CONFIG_GLOBAL"),
        String::from(git_policy_cli_e2e::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG),
    );
    environment.insert(String::from("LANG"), String::from("C"));
    environment.insert(String::from("LC_ALL"), String::from("C"));
    environment.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    environment.insert(
        String::from("E2E_MARKER_DIR"),
        root.join("markers").to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("E2E_LOG_DIR"),
        root.join("logs").to_string_lossy().into_owned(),
    );
    environment.insert(String::from("E2E_TOKEN"), String::from("tok"));
    environment.insert(String::from("E2E_EDITOR_MAX_MS"), String::from("60000"));
    return environment;
}

/// Wait for a path to appear within a ceiling.
fn wait_for_path(
    path: &std::path::Path,
    ceiling: Duration,
) -> bool {
    let start: Instant = Instant::now();
    while !path.exists() {
        if start.elapsed() >= ceiling {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return true;
}

/// Kill a real held helper process and observe the SIGKILL outcome.
#[tokio::test(flavor = "multi_thread")]
async fn supervised_kill_ends_a_real_held_helper() {
    check_held_editor(false).await;
}

/// A scenario can expire with a worker still waiting for the editor.
/// Its shutdown must find and reap the worker even if the workload lost the handle.
#[tokio::test(flavor = "multi_thread")]
async fn scenario_shutdown_stops_a_real_held_worker() {
    check_held_editor(true).await;
}

/// Nextest isolates the helper in the current test process,
/// so it owns this group's only launcher.
async fn check_held_editor(through_scenario: bool) {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&base).expect("the test scratch base is made");
    let scratch = tempfile::Builder::new()
        .prefix("concurrent-worker-supervision-")
        .tempdir_in(&base)
        .expect("the supervision scratch is made");
    let root = scratch.path();
    fs::create_dir_all(root.join("home").join(".config")).expect("the home is made");
    fs::create_dir_all(root.join("markers")).expect("the markers folder is made");
    fs::create_dir_all(root.join("logs")).expect("the logs folder is made");
    let work = root.join("work");
    fs::create_dir_all(&work).expect("the work folder is made");
    fs::write(work.join("COMMIT_EDITMSG"), "old\n").expect("the message file is written");
    let helper = PathBuf::from(env!(
        "CARGO_BIN_EXE_commit_helper_editor_that_holds_until_released"
    ));
    let spec = ProcessSpec {
        command: helper,
        args: vec![String::from("COMMIT_EDITMSG")],
        cwd: work,
        env: helper_environment(root),
    };
    let process = SupervisedWorkerProcess::new();
    let running = process
        .start(&spec)
        .await
        .expect("the holding helper starts");
    let pid = running
        .process_id()
        .expect("a real worker has a client PID");
    assert_ne!(pid, std::process::id(), "the worker has its own process");
    let marker = root.join("markers").join("tok.editor");
    assert!(
        wait_for_path(&marker, Duration::from_secs(10)),
        "the helper wrote its marker"
    );
    assert!(!running.is_settled(), "the helper waits before the kill");
    if through_scenario {
        let found = git_policy_cli_e2e::concurrent_process::kill_active_groups()
            .expect("scenario cleanup reaches the process groups");
        if found == 0 {
            // Leave no editor running even on a regression.
            running.kill().await.expect("recover the missing worker");
            running.settle().await.expect("reap the missing worker");
        }
        assert_eq!(found, 1, "the scenario must own the editor process group");
    } else {
        running.kill().await.expect("the running helper is killed");
    }
    let outcome = running.settle().await.expect("the killed helper settles");
    assert_eq!(outcome.exit_code, -1.0);
    assert_eq!(outcome.signal.as_deref(), Some("SIGKILL"));
    assert!(outcome.stdout.is_empty(), "{:?}", outcome.stdout);
    assert!(outcome.stderr.is_empty(), "{:?}", outcome.stderr);
    assert!(running.is_settled());
}

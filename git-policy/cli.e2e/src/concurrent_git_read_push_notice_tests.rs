//! What:
//!  Captured-fixture controls for showing push failure notices to a wrapped command.
//! Why:
//!  The notice directory decision,
//!  wrapper label,
//!  arguments,
//!  mustSucceed flag and ENOTDIR rejection must match the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // showPushNotices cases
//! ```

use crate::concurrent_git_read_push_notice::{
    RunningWrapperCommand,
    show_push_notices,
};
use crate::concurrent_report_ledger_model::{
    AuxiliaryRecord,
    ProcessOutcome,
};
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::{
    push_failures,
    record_push_failure,
};
use serde_json::Value;
use std::fs;
use std::future::Future;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Mutex;
use tempfile::TempDir;

/// What:
///  One wrapped command recorded by the test stand-in.
/// Why:
///  The fixture compares the label,
///  arguments,
///  working directory and required-success flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; args: string[]; cwd: string; mustSucceed: boolean }
/// ```
struct RecordedCall {
    /// Command label passed to the wrapper.
    label: String,
    /// Argument vector passed to the wrapper.
    args: Vec<String>,
    /// Working directory the caller's wrapper would run in.
    cwd: PathBuf,
    /// Required-success flag.
    must_succeed: bool,
}

/// What:
///  A stand-in wrapper command runner that records calls without starting a process.
/// Why:
///  The notice decision is verified without a live wrapper or service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger();
/// ```
struct RecordingWrapper {
    /// Worktree the caller's wrapper runs in.
    worktree: PathBuf,
    /// Recorded calls in order.
    calls: Mutex<Vec<RecordedCall>>,
}

/// What:
///  Run the stand-in wrapper,
///  record the call and return a successful outcome.
/// Why:
///  The captured fixture records `status --short` and its ledger auxiliary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async run(label, args, mustSucceed): Promise<ProcessOutcome>
/// ```
impl RunningWrapperCommand for RecordingWrapper {
    /// What:
    ///  Record one wrapped invocation and return a zero exit outcome.
    /// Why:
    ///  Only whether and how the wrapper ran is under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ledger.addAuxiliary({ label, outcome, mustSucceed, wrapper: true });
    /// return outcome;
    /// ```
    fn run<'a>(
        &'a self,
        label: &'a str,
        args: &'a [String],
        must_succeed: bool,
    ) -> impl Future<Output = Result<ProcessOutcome, String>> + Send + 'a {
        return async move {
            let outcome: ProcessOutcome = ProcessOutcome {
                exit_code: 0.0,
                signal: None,
                stdout: String::new(),
                stderr: String::new(),
                duration_ms: 0.0,
            };
            let call: RecordedCall = RecordedCall {
                label: label.to_owned(),
                args: args.to_vec(),
                cwd: self.worktree.clone(),
                must_succeed,
            };
            self.calls.lock().expect("calls lock").push(call);
            return Ok(outcome);
        };
    }
}

/// What:
///  Read the committed push notice fixture document.
/// Why:
///  One file holds setup layouts and the expected wrapper calls and rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('push-notice-cases.json', 'utf8'))
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-git-read/push-notice-cases.json"
    ))
    .expect("the push notice reference fixture is JSON");
}

/// What:
///  Return the crate build directory for disposable fixture folders.
/// Why:
///  Fixture scratch lives under the build directory rather than the system temporary folder.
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
///  Replace the case root path with the fixture placeholder.
/// Why:
///  Captured wrapper working directories and error text use `<caseRoot>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// message.split(caseRoot).join('<caseRoot>')
/// ```
fn normalize_case_root(
    text: &str,
    case_root: &Path,
) -> String {
    return text.replace(case_root.to_string_lossy().as_ref(), "<caseRoot>");
}

/// What:
///  Create the notice directory layout for one captured case.
/// Why:
///  Each case distinguishes an absent,
///  empty,
///  populated or non-directory notice path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (gitDirKind === 'directory') mkdir(noticeDirectory, { recursive: true });
/// ```
fn materialize_notice_case(
    case_root: &Path,
    setup: &Value,
) -> (PathBuf, PathBuf) {
    let git_dir: PathBuf = case_root.join("git");
    let worktree: PathBuf = case_root.join("repo");
    fs::create_dir_all(worktree.as_path()).expect("worktree directory is created");
    let kind: &str = setup["gitDir"].as_str().expect("setup names gitDir");
    if kind != "absent" {
        fs::create_dir_all(git_dir.as_path()).expect("Git directory is created");
    }
    let notice_directory: PathBuf = notice_directory(git_dir.as_path());
    if kind == "file" {
        let parent: PathBuf = notice_directory
            .parent()
            .expect("notice path has parent")
            .to_path_buf();
        fs::create_dir_all(parent.as_path()).expect("data directory is created");
        fs::write(notice_directory.as_path(), "not a directory\n").expect("notice file is written");
    } else if kind == "directory" {
        fs::create_dir_all(notice_directory.as_path()).expect("notice directory is created");
        for entry in setup["entries"].as_array().expect("entries are a list") {
            let name: &str = entry["name"].as_str().expect("entry has name");
            let target: PathBuf = notice_directory.join(name);
            if entry.get("kind").and_then(Value::as_str) == Some("directory") {
                fs::create_dir_all(target.as_path()).expect("notice subdirectory is created");
            } else {
                let content: &str = entry.get("content").and_then(Value::as_str).unwrap_or("");
                fs::write(target.as_path(), content).expect("notice entry is written");
            }
        }
    }
    return (git_dir, worktree);
}

/// What:
///  Check every captured push notice case.
/// Why:
///  Notice presence controls whether `status --short` runs,
///  and a non-directory notice path is rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await showPushNotices({ repository, ledger })
/// ```
#[tokio::test]
async fn push_notice_cases_match_captured_fixture() {
    let root: Value = fixture();
    let scratch: TempDir =
        tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let cases: &Vec<Value> = root["cases"].as_array().expect("notice cases are a list");
    for (index, test_case) in cases.iter().enumerate() {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let case_root: PathBuf = scratch.path().join(format!("notice-{index}"));
        fs::create_dir_all(case_root.as_path()).expect("case directory is created");
        let (git_dir, worktree): (PathBuf, PathBuf) =
            materialize_notice_case(case_root.as_path(), &test_case["setup"]);
        let wrapper: RecordingWrapper = RecordingWrapper {
            worktree: worktree.clone(),
            calls: Mutex::new(Vec::new()),
        };
        let result: Result<(), String> = show_push_notices(git_dir.as_path(), &wrapper).await;
        let expected: &Value = &test_case["expected"];
        if !expected["rejection"].is_null() {
            let error: String = result.expect_err("the notice read is rejected");
            assert_eq!(
                normalize_case_root(error.as_str(), case_root.as_path()),
                expected["rejection"]["message"]
                    .as_str()
                    .expect("rejection message is text"),
                "{name}"
            );
            continue;
        }
        result.expect("the notice check succeeds");
        let calls: Vec<RecordedCall> = wrapper.calls.into_inner().expect("calls lock");
        let expected_calls: &Vec<Value> = expected["wrapperCalls"]
            .as_array()
            .expect("wrapper calls are a list");
        assert_eq!(calls.len(), expected_calls.len(), "{name}");
        let mut auxiliaries: Vec<AuxiliaryRecord> = Vec::new();
        for (call_index, call) in calls.iter().enumerate() {
            let expected_call: &Value = &expected_calls[call_index];
            let expected_args: Vec<String> =
                serde_json::from_value(expected_call["args"].clone()).expect("expected args parse");
            assert_eq!(call.args, expected_args, "{name} call {call_index}");
            assert_eq!(
                normalize_case_root(call.cwd.to_string_lossy().as_ref(), case_root.as_path()),
                expected_call["cwd"].as_str().expect("expected cwd is text"),
                "{name} call {call_index} cwd"
            );
            assert_eq!(call.label, "show push notices", "{name} label");
            assert!(call.must_succeed, "{name} mustSucceed");
            let outcome: ProcessOutcome = ProcessOutcome {
                exit_code: 0.0,
                signal: None,
                stdout: String::new(),
                stderr: String::new(),
                duration_ms: 0.0,
            };
            auxiliaries.push(AuxiliaryRecord {
                label: call.label.clone(),
                outcome,
                must_succeed: call.must_succeed,
                wrapper: true,
            });
        }
        let expected_auxiliaries: Vec<AuxiliaryRecord> =
            serde_json::from_value(expected["auxiliaries"].clone())
                .expect("expected auxiliaries parse");
        assert_eq!(auxiliaries, expected_auxiliaries, "{name} auxiliaries");
    }
}

/// What:
///  Check that a real notice record written and read through the wrapper's own modules triggers the wrapper.
/// Why:
///  The harness notice check must see the production writer's directory and files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordPushFailure(...); const notices = pushFailures(gitDir);
/// ```
#[tokio::test]
async fn show_push_notices_runs_wrapper_for_real_notice_record() {
    let scratch: TempDir =
        tempfile::tempdir_in(build_directory()).expect("scratch directory is created");
    let git_dir: PathBuf = scratch.path().join("git");
    fs::create_dir_all(git_dir.as_path()).expect("Git directory is created");
    let commit = "abcdef0123";
    record_push_failure(
        git_dir.as_path(),
        "refs/heads/main",
        commit,
        PushOutcome::Refused,
        " ! [rejected] main -> main (non-fast-forward)\n",
    )
    .expect("the push failure notice is written");
    let notices = push_failures(git_dir.as_path());
    assert_eq!(notices.len(), 1, "one push failure record is read");
    assert!(
        !notices[0].text().is_empty(),
        "the notice has words for the person"
    );
    assert!(
        notices[0]
            .record()
            .starts_with(notice_directory(git_dir.as_path()).as_path()),
        "the record lives in the production notice directory"
    );
    let worktree: PathBuf = scratch.path().join("repo");
    fs::create_dir_all(worktree.as_path()).expect("worktree directory is created");
    let wrapper: RecordingWrapper = RecordingWrapper {
        worktree,
        calls: Mutex::new(Vec::new()),
    };
    show_push_notices(git_dir.as_path(), &wrapper)
        .await
        .expect("showing notices succeeds");
    let calls: Vec<RecordedCall> = wrapper.calls.into_inner().expect("calls lock");
    assert_eq!(calls.len(), 1, "one wrapped status command runs");
    assert_eq!(calls[0].label, "show push notices");
    assert_eq!(
        calls[0].args,
        vec![String::from("status"), String::from("--short")]
    );
    assert!(calls[0].must_succeed, "the status command must succeed");
}

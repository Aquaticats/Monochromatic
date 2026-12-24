//! Commit-source planning,
//! head commit and remote name fixture cases against local repositories.

use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure;
use git_policy_cli_container_tests::remote_machine_main::{
    RemoteMachineHooks,
    UnboundPreparationHooks,
    main as run_main,
};
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use git_policy_cli_container_tests::rented_commit_published::head_commit_of;
use git_policy_cli_container_tests::rented_commit_remote::remote_name_of;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
    commit_source_of,
};
use serde_json::Value;
use std::collections::VecDeque;
use std::path::{
    Path,
    PathBuf,
};

use super::fixture_files_environment_and_programs::RepositoryFixture;
use super::fixture_files_environment_and_programs::fixture_git;
use super::fixture_files_environment_and_programs::git_run;
use super::fixture_files_environment_and_programs::make_repository;
use super::fixture_files_environment_and_programs::read_fixture;
use super::fixture_files_environment_and_programs::scratch_dir;
use super::repository_case_values::build_remote_name_repository;
use super::repository_case_values::normalized_expected;
use super::repository_case_values::optional_name;
use super::repository_case_values::push_local_remote;
use super::repository_case_values::refusal;
use super::repository_case_values::source_outcome;
use super::repository_case_values::success;

const FIXTURE_REMOTE_URL: &str = "https://example.invalid/owner/repo.git";

#[test]
fn planning_cases_match_the_committed_fixture() {
    let fixture_file: Value = read_fixture("source-and-remote-cases.json");
    let cases: &Vec<Value> = fixture_file["cases"].as_array().expect("cases array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["outcome"];
        let scratch = scratch_dir("repository-planning");
        let root: &Path = scratch.path();
        let git = fixture_git(root);
        let actual: Value;
        let repo_for_expected: RepositoryFixture;
        if name.starts_with("commitSourceOf:") {
            let origin_kind: &str = input["originKind"].as_str().expect("originKind");
            let pushed: bool = input["pushed"].as_bool().expect("pushed");
            let repo: RepositoryFixture = match origin_kind {
                "credentialed-github-shaped-rewritten-to-bare" => make_repository(
                    root,
                    Some("https://user:secret@example.invalid/owner/repo.git?token=secret"),
                    pushed,
                    true,
                    "main",
                ),
                "github-shaped-rewritten-to-bare" => {
                    make_repository(root, Some(FIXTURE_REMOTE_URL), pushed, true, "main")
                }
                "nonexistent-local-file-url" => make_repository(
                    root,
                    Some("file:///nonexistent/rented-remote.git"),
                    pushed,
                    false,
                    "main",
                ),
                "no-remote" => make_repository(root, None, pushed, false, "main"),
                "local-bare-path" => {
                    let created: RepositoryFixture =
                        make_repository(root, None, false, false, "main");
                    push_local_remote(&git, &created);
                    created
                }
                other => panic!("unknown originKind {other}"),
            };
            let root_text: String = repo.checkout.to_string_lossy().into_owned();
            actual = source_outcome(commit_source_of(&git, root_text.as_str()));
            repo_for_expected = repo;
            let normalized: Value = normalized_expected(expected, &repo_for_expected);
            assert_eq!(actual, normalized, "{name}");
            if origin_kind == "credentialed-github-shaped-rewritten-to-bare" {
                let rendered: String = serde_json::to_string(&actual).expect("outcome serializes");
                assert!(
                    !rendered.contains("secret"),
                    "credential must not appear in {name}"
                );
                assert!(
                    !rendered.contains("token"),
                    "token word must not appear in {name}"
                );
            }
            continue;
        }
        if name.starts_with("headCommitOf:") {
            let repo_kind: &str = input["repoKind"].as_str().expect("repoKind");
            let repo: RepositoryFixture = if repo_kind == "empty" {
                let checkout: std::path::PathBuf = root.join("checkout");
                let checkout_text: String = checkout.to_string_lossy().into_owned();
                git_run(
                    &git,
                    root,
                    &[
                        "init",
                        "--quiet",
                        "--initial-branch=main",
                        checkout_text.as_str(),
                    ],
                );
                RepositoryFixture {
                    folder: std::path::PathBuf::from(root),
                    bare: root.join("bare.git"),
                    checkout,
                    commit: String::new(),
                }
            } else {
                make_repository(root, Some(FIXTURE_REMOTE_URL), true, true, "main")
            };
            let root_text: String = repo.checkout.to_string_lossy().into_owned();
            actual = match head_commit_of(&git, root_text.as_str()) {
                Ok(commit) => success(Value::String(commit)),
                Err(error) => refusal(error),
            };
            repo_for_expected = repo;
            assert_eq!(
                actual,
                normalized_expected(expected, &repo_for_expected),
                "{name}"
            );
            continue;
        }
        if name.starts_with("remoteNameOf:") {
            let repo: RepositoryFixture = build_remote_name_repository(root, input);
            let root_text: String = repo.checkout.to_string_lossy().into_owned();
            actual = success(optional_name(remote_name_of(&git, root_text.as_str())));
            repo_for_expected = repo;
            assert_eq!(
                actual,
                normalized_expected(expected, &repo_for_expected),
                "{name}"
            );
            continue;
        }
    }
}

/// What:
///  A recording runner that answers pre-scripted command outcomes in call order.
/// Why:
///  the main-call controls assert which commands ran and replay only the calls they need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingRunner { calls = []; async runCommand(program, args) { return this.outcomes.shift(); } }
/// ```
struct RecordingRunner {
    outcomes: VecDeque<CommandOutcome>,
    calls: Vec<(String, Vec<String>)>,
}

impl RecordingRunner {
    fn new(outcomes: Vec<CommandOutcome>) -> Self {
        return Self {
            outcomes: VecDeque::from(outcomes),
            calls: Vec::new(),
        };
    }
}

impl RemoteMachineProgramRunner for RecordingRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        self.calls.push((program.to_owned(), args.to_vec()));
        return self.outcomes.pop_front().unwrap_or(CommandOutcome {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        });
    }
}

/// What:
///  A hook pair that records whether prepare or snapshot push was reached.
/// Why:
///  a fetch call must reach prepare and never push a worktree snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingHooks { prepareCalls = 0; snapshotCalls = 0; }
/// ```
struct RecordingHooks {
    prepare_calls: usize,
    snapshot_calls: usize,
}

impl RecordingHooks {
    fn new() -> Self {
        return Self {
            prepare_calls: 0,
            snapshot_calls: 0,
        };
    }
}

impl RemoteMachineHooks for RecordingHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _call_token: &str,
        _lock_path: Option<&str>,
        _write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure> {
        self.prepare_calls += 1;
        return Ok(());
    }

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        _runner: &mut R,
        _chosen: &GuestFacts,
        _backend: &GuestBackend,
        _root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        self.snapshot_calls += 1;
        return Ok(());
    }
}

/// What:
///  Drives `remote_machine_main` with no commit source on an unpushed repository.
/// Why:
///  the call must refuse before any provider listing,
///  create or recipe call and name the push command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await main({ argv: ['check', 'zh-r1'], commitSource: undefined });
/// expect(result.message).toContain("git push origin main");
/// expect(mvmCalls).toEqual([]);
/// ```
#[test]
fn remote_machine_main_refuses_unpushed_commit_before_any_provider_call() {
    // `scratch` holds the disposable bare remote and checkout.
    let scratch = scratch_dir("main-unpushed");
    // `root` is the fixture folder.
    let root: &Path = scratch.path();
    // `git` is the isolated fixture Git query runner used to build the repository.
    let git = fixture_git(root);
    // `repo` is the repository whose commit is not pushed to its origin.
    let repo: RepositoryFixture = make_repository(root, None, false, false, "main");
    // `checkout_text` is the checkout folder's owned path.
    let checkout_text: String = repo.checkout.to_string_lossy().into_owned();
    // `bare_text` is the local bare remote path.
    let bare_text: String = repo.bare.to_string_lossy().into_owned();
    git_run(
        &git,
        repo.checkout.as_path(),
        &["remote", "add", "origin", bare_text.as_str()],
    );
    let mut runner = RecordingRunner::new(Vec::new());
    // `hooks` would record prepare or snapshot calls if the refusal reached them.
    let mut hooks = UnboundPreparationHooks;
    // `log_dir` is a disposable log folder the call must not create before the refusal.
    let log_dir_path: PathBuf = root.join("logs-not-made");
    // `log_dir` is that folder's owned text.
    let log_dir: String = log_dir_path.to_string_lossy().into_owned();
    // `lines` collects every report line printed by the refused call.
    let mut lines: Vec<String> = Vec::new();
    // `report` records one printed line.
    let mut report = |line: &str| {
        lines.push(line.to_owned());
    };
    // `write` discards the call's streamed output.
    let mut write = |_text: &str| {};
    let argv: [String; 4] = [
        String::from("check"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("zh-r1"),
    ];
    let failure = run_main(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        checkout_text.as_str(),
        Some(log_dir.as_str()),
        Some("9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f"),
        None,
        &mut report,
        &mut write,
    )
    .expect_err("unpushed commit refuses the call");
    assert_eq!(failure.name(), "RentedMachineError");
    assert!(
        failure.message().contains("git push origin main"),
        "message was {}",
        failure.message()
    );
    assert!(
        failure.message().contains(&repo.commit),
        "message was {}",
        failure.message()
    );
    assert!(
        runner.calls.is_empty(),
        "no mvm call runs: {:?}",
        runner.calls
    );
    assert!(lines.is_empty(), "no line printed: {lines:?}");
}

/// What:
///  Drives `remote_machine_main` with a fetch commit source and checks checkout without a snapshot push.
/// Why:
///  a successful fetch must print the checkout line and never run the snapshot hook or push subject.tar.gz.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await main({ argv: ['check', 'zh-r1'], commitSource: { kind: 'fetch', commit, remoteUrl } });
/// expect(status).toBe(0);
/// expect(hooks.snapshotCalls).toBe(0);
/// expect(calls.some((call) => call.args.includes('subject.tar.gz'))).toBe(false);
/// ```
#[test]
fn remote_machine_main_with_fetch_checks_out_commit_and_never_pushes_the_snapshot() {
    // `scratch` holds the call's disposable worktree root and log folder.
    let scratch = scratch_dir("main-fetch");
    // `root` is the worktree root passed to main.
    let root: PathBuf = scratch.path().join("worktree");
    std::fs::create_dir_all(root.as_path()).expect("worktree root is made");
    // `log_dir` is the disposable host log folder.
    let log_dir: PathBuf = scratch.path().join("logs");
    // `fetched` is the commit and URL the machine fetches.
    let fetched: RentedFetchedCommit = RentedFetchedCommit {
        commit: String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        remote_url: String::from("https://example.invalid/repo.git"),
    };
    // `answer` builds one status-0 command outcome with optional stdout.
    let answer = |stdout: &str| -> CommandOutcome {
        return CommandOutcome {
            status: 0,
            stdout: stdout.to_owned(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    };
    // `outcomes` scripts the list, the fetch detached script and the action detached script.
    let outcomes: Vec<CommandOutcome> = vec![
        answer(""),
        answer(""),
        answer(""),
        answer(""),
        answer(""),
        answer("DONE=0\n"),
        answer(""),
        answer(""),
        answer(""),
        answer("DONE=0\n"),
        answer(""),
    ];
    let mut runner = RecordingRunner::new(outcomes);
    // `hooks` records prepare and snapshot calls.
    let mut hooks = RecordingHooks::new();
    // `lines` collects every report line printed by the call.
    let mut lines: Vec<String> = Vec::new();
    // `report` records one printed line.
    let mut report = |line: &str| {
        lines.push(line.to_owned());
    };
    // `write` appends streamed action output.
    let mut printed: String = String::new();
    let mut write = |text: &str| {
        printed.push_str(text);
    };
    let argv: [String; 4] = [
        String::from("check"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("zh-r1"),
    ];
    let status = run_main(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        root.to_string_lossy().as_ref(),
        Some(log_dir.to_string_lossy().as_ref()),
        Some("9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f"),
        Some(RentedCommitSource::Fetch {
            fetched: fetched.clone(),
        }),
        &mut report,
        &mut write,
    )
    .expect("fetch call returns");
    assert_eq!(status, 0);
    assert_eq!(hooks.prepare_calls, 1);
    assert_eq!(hooks.snapshot_calls, 0);
    assert!(lines.iter().any(|line| return line.contains(&format!(
        "checking out commit {} on 'zh-r1'",
        fetched.commit
    ))));
    assert!(
        !lines
            .iter()
            .any(|line| return line.contains("pushing the worktree snapshot"))
    );
    assert!(runner.calls.iter().all(|(_program, args)| {
        return !args
            .iter()
            .any(|word| return word.contains("subject.tar.gz"));
    }));
    assert!(runner.calls.iter().any(|(program, args)| {
        return program == "mvm"
            && args
                .iter()
                .any(|word| return word.contains("rented-fetch-"));
    }));
    let _printed = printed;
}

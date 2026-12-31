use monochromatic_empty_home as _;

mod check_results_commit_support;
mod check_results_support;
mod check_results_tree_support;

use check_results_commit_support::{
    AlwaysFolderProbe,
    BoundedProbe,
    FixedOutcomeRunner,
    FixtureRunner,
    RefusingProbe,
    normalize_start_problem,
    write_probe_outcome,
};
use check_results_support::{
    read_fixture,
    scratch_dir,
    strings,
};
use check_results_tree_support::{
    assert_error_text,
    case_path,
    materialize,
    text_value,
};
use git_policy_cli_container_tests::check_results_commit_line::{
    commit_lines_of_in,
    run_commit_command,
};
use git_policy_cli_container_tests::check_results_paths::{
    PathKind,
    path_kind_of,
};
use git_policy_cli_container_tests::scope_accounting_command_outcome::ScopeCommandOutcome;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[test]
fn commit_lines_match_every_captured_case() {
    let fixture: Value = read_fixture("commit-line.json");
    let cases = fixture["cases"]
        .as_array()
        .expect("commit cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let scratch = scratch_dir("commit-line-");
        let root: &Path = scratch.path();
        materialize(root, input);
        let worktree: String =
            case_path(root, input["worktree"].as_str().expect("worktree is text"));
        let probe = BoundedProbe {
            root: root.to_string_lossy().into_owned(),
        };
        let runner = FixtureRunner {
            git: &input["git"],
            root: root.to_string_lossy().into_owned(),
            recorded: RefCell::new(None),
        };
        let result = commit_lines_of_in(worktree.as_str(), &probe, &runner);
        if expected["kind"] == text_value("refused") {
            match result {
                Ok(_) => panic!("{name} must be refused"),
                Err(error) => assert_error_text(
                    error.message(),
                    expected["message"]
                        .as_str()
                        .expect("refusal message is text"),
                    root,
                ),
            }
            continue;
        }
        let lines: Vec<String> = result
            .unwrap_or_else(|error| panic!("{name} failed: {}", error.message()))
            .iter()
            .map(|line| {
                let normalized: String = line.replace(root.to_string_lossy().as_ref(), "<case>");
                return normalize_start_problem(
                    normalized.as_str(),
                    input["git"]["mode"].as_str() == Some("missing"),
                );
            })
            .collect();
        assert_eq!(lines, strings(&expected["lines"]), "{name}");
        let recorded: Value = runner.recorded.borrow().clone().unwrap_or(Value::Null);
        assert_eq!(recorded, expected["invocation"], "{name} invocation");
    }
}

#[test]
fn commit_lines_report_a_timed_out_outcome_from_the_producer_source() {
    let runner = FixedOutcomeRunner {
        outcome: ScopeCommandOutcome {
            status: -1,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
            problem: None,
        },
    };
    let lines: Vec<String> = commit_lines_of_in("/w", &AlwaysFolderProbe, &runner)
        .expect("timed out outcome answers one line");
    assert_eq!(
        lines,
        vec![String::from(
            "/w: the commit could not be read: git rev-parse --short=10 HEAD at the checkout root /w was still running after 600000 ms, the bound it is given, so it was stopped and told nothing"
        )]
    );
}

#[test]
fn a_marker_probe_refusal_reaches_the_caller() {
    let runner = FixedOutcomeRunner {
        outcome: ScopeCommandOutcome {
            status: 0,
            stdout: String::from("abc1234567\n"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        },
    };
    let result = commit_lines_of_in("/w", &RefusingProbe, &runner);
    match result {
        Ok(_) => panic!("probe refusal must be returned"),
        Err(error) => assert!(error.message().contains("could not be looked at")),
    }
}

#[test]
fn run_commit_command_returns_success_and_nonzero_through_the_shared_supervisor() {
    let probe_binary = env!("CARGO_BIN_EXE_respond_to_cargo_probe");
    for (status, stdout, stderr) in [(0_i64, "abc1234567\n", ""), (2_i64, "", "fatal: refused\n")] {
        let scratch = scratch_dir("commit-process-");
        let directory: &Path = scratch.path();
        write_probe_outcome(directory, stdout, stderr, status);
        let link = directory.join("git");
        std::os::unix::fs::symlink(probe_binary, link.as_path())
            .expect("test probe binary is linked as git");
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        environment.insert(String::from("GIT_ASKPASS"), String::new());
        environment.insert(String::from("GIT_TERMINAL_PROMPT"), String::from("0"));
        let args = vec![
            String::from("-C"),
            String::from("/w"),
            String::from("rev-parse"),
            String::from("--short=10"),
            String::from("HEAD"),
        ];
        let outcome: ScopeCommandOutcome = run_commit_command(
            link.to_string_lossy().as_ref(),
            args.as_slice(),
            1_000,
            &environment,
            None,
        );
        assert_eq!(outcome.status, status as i32);
        assert_eq!(outcome.stdout, stdout);
        assert_eq!(outcome.stderr, stderr);
        assert!(!outcome.timed_out);
        assert_eq!(outcome.problem, None);
        let invocation_text: String = fs::read_to_string(directory.join("invocation.json"))
            .expect("probe recorded its invocation");
        let invocation: Value =
            serde_json::from_str(invocation_text.as_str()).expect("recorded invocation is JSON");
        assert_eq!(
            invocation["args"],
            Value::Array(
                args.iter()
                    .map(|arg| return text_value(arg.as_str()))
                    .collect()
            )
        );
    }
}

#[test]
fn run_commit_command_ends_a_child_at_its_deadline() {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, value);
    }
    let args = vec![String::from("5")];
    let outcome: ScopeCommandOutcome =
        run_commit_command("sleep", args.as_slice(), 100, &environment, None);
    assert!(outcome.timed_out);
    assert_eq!(outcome.status, -1);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, "");
    assert_eq!(outcome.problem, None);
}

#[test]
fn run_commit_command_returns_a_problem_for_a_missing_program() {
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let outcome: ScopeCommandOutcome = run_commit_command(
        "definitely-not-a-real-program-for-check-results-rust-fixture",
        &[],
        1_000,
        &environment,
        None,
    );
    assert_eq!(outcome.status, -1);
    assert!(!outcome.timed_out);
    assert!(outcome.problem.is_some());
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, "");
}

#[test]
fn path_kind_of_reports_missing_folder_other_and_refusal() {
    let scratch = scratch_dir("path-kind-");
    let root: &Path = scratch.path();
    assert_eq!(
        path_kind_of(root.join("absent").as_path()).expect("missing path is an answer"),
        PathKind::Missing
    );
    fs::create_dir(root.join("folder")).expect("fixture folder is created");
    assert_eq!(
        path_kind_of(root.join("folder").as_path()).expect("folder path is an answer"),
        PathKind::Folder
    );
    fs::write(root.join("file"), "x").expect("fixture file is written");
    assert_eq!(
        path_kind_of(root.join("file").as_path()).expect("file path is an answer"),
        PathKind::Other
    );
    assert_eq!(
        path_kind_of(root.join("file").join("child").as_path()).expect("not-directory is missing"),
        PathKind::Missing
    );
    assert!(path_kind_of(Path::new("bad\0path")).is_err());
}

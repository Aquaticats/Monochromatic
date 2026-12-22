//! Replays the captured commit-line cases.

use crate::bounded_check_command_fixture_support::{
    read_fixture,
    scratch_dir,
    string_list,
};
use git_policy_cli_container_tests::check_results_commit_line::{
    CommitCommandRequest,
    CommitCommandRunner,
    RealCheckoutMarkerProbe,
    commit_lines_of,
    commit_lines_of_in,
};
use git_policy_cli_container_tests::scope_accounting_command_outcome::ScopeCommandOutcome;
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

struct ReplayRunner {
    mode: String,
    calls: RefCell<Vec<Vec<String>>>,
}

impl CommitCommandRunner for ReplayRunner {
    fn run(&self, request: &CommitCommandRequest<'_>) -> ScopeCommandOutcome {
        self.calls.borrow_mut().push(request.args.to_vec());
        return match self.mode.as_str() {
            "answers" => ScopeCommandOutcome {
                status: 0,
                stdout: String::from("abcdef1234\n"),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            },
            "nothing" => ScopeCommandOutcome {
                status: 128,
                stdout: String::new(),
                stderr: String::from("fatal: the stand-in git cannot answer\n"),
                timed_out: false,
                problem: None,
            },
            "no-commit" => ScopeCommandOutcome {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            },
            _other => ScopeCommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: Some(String::from("unknown mode")),
            },
        };
    }
}

#[test]
fn captured_commit_lines_match() {
    let fixture: Value = read_fixture("check-result-cases.json");
    let scratch = scratch_dir("commit-no-checkout-");
    let raw_root: String = scratch.path().to_string_lossy().into_owned();
    let canonical_root: String = fs::canonicalize(scratch.path())
        .expect("empty root canonicalizes")
        .to_string_lossy()
        .into_owned();
    let lines: Vec<String> = commit_lines_of(raw_root.as_str()).expect("commit lines");
    let normalized: Vec<String> = lines
        .iter()
        .map(|line| {
            return line
                .replace(raw_root.as_str(), "<worktree>")
                .replace(canonical_root.as_str(), "<worktree>");
        })
        .collect();
    let expected: Vec<String> = string_list(&fixture["commitLineNoCheckout"]["lines"]);
    assert_eq!(normalized, expected);

    for case in fixture["commitLineGitCases"]
        .as_array()
        .expect("git cases")
    {
        let mode: &str = case["mode"].as_str().expect("mode");
        let root_scratch = scratch_dir("commit-git-case-");
        let checkout: PathBuf = root_scratch.path().join("checkout");
        let worktree: PathBuf = checkout.join("package").join("a");
        fs::create_dir_all(worktree.as_path()).expect("package folder exists");
        fs::create_dir_all(checkout.join(".git")).expect(".git marker exists");
        let raw_checkout: String = checkout.to_string_lossy().into_owned();
        let canonical_checkout: String = fs::canonicalize(checkout.as_path())
            .expect("checkout canonicalizes")
            .to_string_lossy()
            .into_owned();
        let raw_worktree: String = worktree.to_string_lossy().into_owned();
        let canonical_worktree: String = fs::canonicalize(worktree.as_path())
            .expect("worktree canonicalizes")
            .to_string_lossy()
            .into_owned();
        let runner = ReplayRunner {
            mode: mode.to_string(),
            calls: RefCell::new(Vec::new()),
        };
        let actual_lines: Vec<String> = commit_lines_of_in(
            raw_worktree.as_str(),
            &RealCheckoutMarkerProbe,
            &runner,
        )
        .expect("commit lines");
        let normalize = |text: &str| -> String {
            let mut value = text.replace(raw_checkout.as_str(), "<worktree>");
            value = value.replace(canonical_checkout.as_str(), "<worktree>");
            value = value.replace(raw_worktree.as_str(), "<worktree>/package/a");
            value = value.replace(canonical_worktree.as_str(), "<worktree>/package/a");
            return value;
        };
        let normalized_lines: Vec<String> = actual_lines
            .iter()
            .map(|line| return normalize(line.as_str()))
            .collect();
        let expected_lines: Vec<String> = string_list(&case["lines"]);
        assert_eq!(normalized_lines, expected_lines, "{mode}");
        let recorded: Vec<Value> = runner
            .calls
            .borrow()
            .iter()
            .map(|call| {
                return Value::Array(
                    call.iter()
                        .map(|arg| return Value::String(normalize(arg.as_str())))
                        .collect(),
                );
            })
            .collect();
        assert_eq!(Value::Array(recorded), case["calls"], "{mode}");
    }
}

use monochromatic_empty_home as _;

pub mod commit_helper_fixture_runner;

use commit_helper_fixture_runner::{
    ProgramRequest,
    behavior_fixture,
    fresh_scratch,
    hook_binary,
    normalize_text,
    prepare_environment_root,
    read_text_optional,
    real_git,
    string_list,
};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

#[test]
fn lint_staged_hook_cases_match_captured_repositories() {
    let root_fixture: Value = behavior_fixture();
    let cases: &Vec<Value> = root_fixture["hookProgram"]["lintStagedCases"]
        .as_array()
        .expect("lint-staged cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = fresh_scratch("commit-helper-lint-staged-");
        let root: PathBuf = prepare_environment_root(scratch.path());
        let case_root: PathBuf = root.join("lint-staged").join(name);
        let repo: PathBuf = case_root.join("repo");
        let markers: PathBuf = case_root.join("markers");
        let logs: PathBuf = case_root.join("logs");
        fs::create_dir_all(&repo).expect("repository directory is made");
        fs::create_dir_all(&markers).expect("markers directory is made");
        fs::create_dir_all(&logs).expect("logs directory is made");
        real_git(&repo, &["init", "--quiet", "--initial-branch=main"], &root);
        real_git(&repo, &["config", "user.name", "e2e"], &root);
        real_git(
            &repo,
            &["config", "user.email", "e2e@example.invalid"],
            &root,
        );
        real_git(&repo, &["config", "core.autocrlf", "false"], &root);
        fs::write(repo.join("file.txt"), "base\n").expect("seed file is written");
        real_git(&repo, &["add", "--", "file.txt"], &root);
        real_git(&repo, &["commit", "--quiet", "--message", "seed"], &root);
        match name {
            "no-changes" | "git-start-failure" => {}
            "staged-change-only" => {
                fs::write(repo.join("file.txt"), "staged\n").expect("staged file is written");
                real_git(&repo, &["add", "--", "file.txt"], &root);
            }
            "partial-staging-reapplies-unstaged-diff" => {
                fs::write(repo.join("file.txt"), "staged\n").expect("staged file is written");
                real_git(&repo, &["add", "--", "file.txt"], &root);
                fs::write(repo.join("file.txt"), "unstaged\n").expect("unstaged file is written");
            }
            other => panic!("unexpected lint-staged case {other}"),
        }
        let mut overrides = serde_json::Map::new();
        if name == "git-start-failure" {
            overrides.insert("PATH".to_owned(), Value::String(String::new()));
        }
        let request = ProgramRequest {
            program: hook_binary(),
            arguments: vec!["pre-commit".to_owned()],
            working_directory: repo.clone(),
            environment_root: root.clone(),
            marker_directory: markers.clone(),
            log_directory: logs.clone(),
            defaults: vec![
                ("E2E_TOKEN".to_owned(), "tok".to_owned()),
                ("E2E_HOOK_MODE".to_owned(), "lint-staged".to_owned()),
            ],
            overrides: Value::Object(overrides),
        };
        let outcome = request.run().expect("the lint-staged hook binary runs");
        assert_eq!(
            i64::from(outcome.exit_code),
            case["exitCode"].as_i64().expect("captured exit code"),
            "case {name} exit code"
        );
        assert_eq!(
            normalize_text(&outcome.stdout, &root),
            normalize_text(case["stdout"].as_str().expect("stdout text"), &root),
            "case {name} stdout"
        );
        match &case["stderr"] {
            Value::String(text) => assert_eq!(
                normalize_text(&outcome.stderr, &root),
                normalize_text(text, &root),
                "case {name} stderr"
            ),
            Value::Object(_) => {
                assert!(
                    !outcome.stderr.trim().is_empty(),
                    "case {name} prints a diagnostic"
                );
                assert!(outcome.stderr.to_ascii_lowercase().contains("git"));
            }
            other => panic!("unexpected held stderr shape {other}"),
        }
        let expected_log_files = string_list(&case["logFiles"]);
        let log_listing = commit_helper_fixture_runner::log_file_names(&logs);
        assert_eq!(log_listing, expected_log_files, "case {name} log files");
        let expected_markers = &case["markers"];
        assert_eq!(
            commit_helper_fixture_runner::read_markers(&markers),
            *expected_markers,
            "case {name} markers"
        );
        assert_eq!(
            commit_helper_fixture_runner::hook_log_lines(&logs, &root),
            string_list(&case["hookLog"]),
            "case {name} hook log"
        );
        assert_eq!(
            read_text_optional(&repo.join("file.txt")).expect("worktree file exists"),
            case["worktree"].as_str().expect("worktree text"),
            "case {name} worktree"
        );
        assert_eq!(
            real_git(&repo, &["diff", "--cached"], &root),
            case["stagedDiff"].as_str().expect("staged diff"),
            "case {name} staged diff"
        );
        assert_eq!(
            real_git(&repo, &["diff"], &root),
            case["unstagedDiff"].as_str().expect("unstaged diff"),
            "case {name} unstaged diff"
        );
        assert_eq!(
            real_git(&repo, &["stash", "list"], &root),
            case["stashList"].as_str().expect("stash list"),
            "case {name} stash list"
        );
        let patch_names: Vec<String> = fs::read_dir(&logs)
            .expect("logs directory reads")
            .map(|entry| return entry.expect("log entry reads").file_name())
            .map(|file_name| return file_name.to_string_lossy().into_owned())
            .filter(|file_name| return file_name.starts_with("lint-staged-"))
            .collect();
        match &case["patch"] {
            Value::Null => assert!(patch_names.is_empty(), "case {name} has no patch"),
            Value::String(expected_patch) => {
                assert_eq!(patch_names.len(), 1, "case {name} has one patch");
                let actual_patch: String = read_text_optional(&logs.join(&patch_names[0]))
                    .expect("the patch file is readable");
                assert_eq!(&actual_patch, expected_patch, "case {name} patch");
            }
            other => panic!("unexpected patch shape {other}"),
        }
    }
}

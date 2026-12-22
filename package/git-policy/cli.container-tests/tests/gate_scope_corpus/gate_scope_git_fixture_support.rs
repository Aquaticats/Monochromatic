//! Disposable Git checkout fixtures for the gate scope corpus tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::gate_scope_fixture_support::fixture_environment;

/// The standing Git,
/// named by its own absolute path rather than a search-path word.
pub const STANDING_GIT_PROGRAM: &str = "/usr/bin/git";

/// The directories a fixture Git command finds Git's own helpers in.
pub const STANDING_GIT_SEARCH_PATH: &str = "/usr/bin:/bin";

/// Which Git program a fixture starts and which directories lead its search path.
pub struct GitFixtureOptions<'options> {
    /// Program path or word a fixture Git command starts.
    pub program: &'options str,
    /// Directories leading the standing search path,
    /// such as a recording stand-in's.
    pub leading_search_directories: &'options [String],
}

/// Run one plain Git command in a disposable repository.
pub fn git_run(
    root: &Path,
    directory: &Path,
    arguments: &[String],
) -> String {
    let options = GitFixtureOptions {
        program: STANDING_GIT_PROGRAM,
        leading_search_directories: &[],
    };
    return git_run_with(root, directory, arguments, &options);
}

/// Run one Git command with an injected program and leading search directories.
pub fn git_run_with(
    root: &Path,
    directory: &Path,
    arguments: &[String],
    options: &GitFixtureOptions<'_>,
) -> String {
    let path_value: String = if options.leading_search_directories.is_empty() {
        String::from(STANDING_GIT_SEARCH_PATH)
    } else {
        format!(
            "{}:{STANDING_GIT_SEARCH_PATH}",
            options.leading_search_directories.join(":")
        )
    };
    let environment: BTreeMap<String, String> =
        fixture_environment(root, path_value.as_str());
    let mut words: Vec<String> = vec![
        String::from("-C"),
        directory.to_string_lossy().into_owned(),
    ];
    words.extend(arguments.iter().cloned());
    let output: Output = Command::new(options.program)
        .args(words)
        .env_clear()
        .envs(&environment)
        .output()
        .expect("plain git starts");
    if !output.status.success() {
        panic!(
            "git failed: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
    }
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// One disposable checkout with a gate worktree that holds the package.
pub struct GateRepository {
    /// Absolute path of the checkout.
    pub repository: PathBuf,
    /// Worktree name under the worktrees folder.
    pub worktree: String,
    /// Absolute path of the worktree.
    pub worktree_path: PathBuf,
}

/// Create a checkout with one gate worktree holding the package and one empty worktree.
pub fn create_gate_repository(root: &Path) -> GateRepository {
    let repository: PathBuf = root.join("repo");
    let worktree: String = String::from("gate-under-test");
    let worktree_path: PathBuf = repository.join(".claude/worktrees").join(&worktree);
    fs::create_dir_all(worktree_path.join("package/git-policy/cli"))
        .expect("package folder is made");
    fs::write(worktree_path.join("package/git-policy/cli/package.json"), "{}\n")
        .expect("package file is written");
    fs::create_dir_all(repository.join(".claude/worktrees/nothing-to-gate"))
        .expect("empty worktree is made");
    return GateRepository {
        repository,
        worktree,
        worktree_path,
    };
}

/// A throwaway checkout with a clean gate worktree one commit behind main.
pub struct ThrowawayCheckout {
    /// Absolute path of the checkout.
    pub repository: PathBuf,
    /// Worktree name under the worktrees folder.
    pub worktree: String,
    /// Absolute path of the gate worktree.
    pub worktree_path: PathBuf,
    /// Short main commit before normalization.
    pub main_sha: String,
    /// Short gate commit before normalization.
    pub gate_sha: String,
    /// Runtime directory the fixture's Git commands receive.
    pub runtime_directory: PathBuf,
}

/// Create a disposable checkout with one main commit ahead of a clean gate worktree.
pub fn create_throwaway_checkout(root: &Path) -> ThrowawayCheckout {
    let runtime_directory: PathBuf = root.join("runtime");
    let run_git = |directory: &Path, arguments: &[String]| -> String {
        return git_run(root, directory, arguments);
    };
    return create_throwaway_checkout_using(root, runtime_directory, &run_git);
}

/// Create a disposable checkout whose Git commands use the injected program and environment.
pub fn create_throwaway_checkout_with_git(
    root: &Path,
    options: &GitFixtureOptions<'_>,
) -> ThrowawayCheckout {
    let runtime_directory: PathBuf = root.join("runtime");
    let run_git = |directory: &Path, arguments: &[String]| -> String {
        return git_run_with(root, directory, arguments, options);
    };
    return create_throwaway_checkout_using(root, runtime_directory, &run_git);
}

fn create_throwaway_checkout_using<Run>(
    root: &Path,
    runtime_directory: PathBuf,
    run_git: &Run,
) -> ThrowawayCheckout
where
    Run: Fn(&Path, &[String]) -> String,
{
    let repository: PathBuf = root.join("repo");
    let worktree: String = String::from("gate-under-test");
    let worktree_path: PathBuf = repository.join(".claude/worktrees").join(&worktree);
    fs::create_dir_all(repository.join("package/git-policy/cli"))
        .expect("package folder is made");
    fs::write(repository.join("package/git-policy/cli/package.json"), "{}\n")
        .expect("package file is written");
    fs::write(repository.join("tracked.txt"), "tracked\n").expect("tracked file is written");
    let strings = |values: &[&str]| -> Vec<String> {
        return values.iter().map(|value| return value.to_string()).collect();
    };
    let _init: String = run_git(
        repository.as_path(),
        strings(&["init", "--quiet", "--initial-branch=main", "."]).as_slice(),
    );
    let _added: String = run_git(
        repository.as_path(),
        strings(&["add", "tracked.txt", "package/git-policy/cli/package.json"]).as_slice(),
    );
    let _first: String = run_git(
        repository.as_path(),
        strings(&[
            "-c",
            "user.email=gate-test@example.invalid",
            "-c",
            "user.name=Gate Test",
            "commit",
            "--quiet",
            "-m",
            "first",
            "tracked.txt",
            "package/git-policy/cli/package.json",
        ])
        .as_slice(),
    );
    let _worktree: String = run_git(
        repository.as_path(),
        strings(&[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree_path.to_string_lossy().as_ref(),
        ])
        .as_slice(),
    );
    let gate_sha: String = run_git(
        worktree_path.as_path(),
        strings(&["rev-parse", "--short=10", "HEAD"]).as_slice(),
    )
    .trim()
    .to_string();
    fs::write(repository.join("later.txt"), "later\n").expect("later file is written");
    let _later: String = run_git(
        repository.as_path(),
        strings(&["add", "later.txt"]).as_slice(),
    );
    let _second: String = run_git(
        repository.as_path(),
        strings(&[
            "-c",
            "user.email=gate-test@example.invalid",
            "-c",
            "user.name=Gate Test",
            "commit",
            "--quiet",
            "-m",
            "second",
            "later.txt",
        ])
        .as_slice(),
    );
    let main_sha: String = run_git(
        repository.as_path(),
        strings(&["rev-parse", "--short=10", "main"]).as_slice(),
    )
    .trim()
    .to_string();
    return ThrowawayCheckout {
        repository,
        worktree,
        worktree_path,
        main_sha,
        gate_sha,
        runtime_directory,
    };
}

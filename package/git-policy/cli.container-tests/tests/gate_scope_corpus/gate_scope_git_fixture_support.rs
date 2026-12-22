//! Disposable Git checkout fixtures for the gate scope corpus tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::gate_scope_fixture_support::fixture_environment;

/// Run one plain Git command in a disposable repository.
pub fn git_run(
    root: &Path,
    directory: &Path,
    arguments: &[String],
) -> String {
    let environment: BTreeMap<String, String> =
        fixture_environment(root, "/usr/bin:/bin");
    let mut words: Vec<String> = vec![
        String::from("-C"),
        directory.to_string_lossy().into_owned(),
    ];
    words.extend(arguments.iter().cloned());
    let output: Output = Command::new("git")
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
}

/// Create a disposable checkout with one main commit ahead of a clean gate worktree.
pub fn create_throwaway_checkout(root: &Path) -> ThrowawayCheckout {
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
    let _init: String = git_run(
        root,
        repository.as_path(),
        strings(&["init", "--quiet", "--initial-branch=main", "."]).as_slice(),
    );
    let _added: String = git_run(
        root,
        repository.as_path(),
        strings(&["add", "tracked.txt", "package/git-policy/cli/package.json"]).as_slice(),
    );
    let _first: String = git_run(
        root,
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
    let _worktree: String = git_run(
        root,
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
    let gate_sha: String = git_run(
        root,
        worktree_path.as_path(),
        strings(&["rev-parse", "--short=10", "HEAD"]).as_slice(),
    )
    .trim()
    .to_string();
    fs::write(repository.join("later.txt"), "later\n").expect("later file is written");
    let _later: String = git_run(
        root,
        repository.as_path(),
        strings(&["add", "later.txt"]).as_slice(),
    );
    let _second: String = git_run(
        root,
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
    let main_sha: String = git_run(
        root,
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
    };
}

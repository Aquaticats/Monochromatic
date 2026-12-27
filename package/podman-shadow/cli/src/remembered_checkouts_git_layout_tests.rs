//! Tests of finding the main checkout of each way Git lays out a repository:
//! an ordinary repository,
//! a worktree,
//! a worktree with relative paths,
//! a worktree of a bare repository beside and inside it,
//! and a submodule.
//! Each repository is made with real git in a throwaway folder.

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process starter that runs real git.
use std::process::Command;

/// Import the checkout lookup and the record writer.
use super::{
    main_checkout_of,
    read_remembered_checkouts,
    remember_checkout,
};
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;

/// What:
/// `fn run_git(folder: &Path, arguments: &[&str])` runs real git in `folder` and fails the test on a nonzero status.
/// Why:
/// Each layout must come from Git itself and not from a hand-written `.git` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGit(folder: string, args: string[]): void { const result = spawnSync('git', ['-C', folder, ...args]); if (result.status !== 0) throw new Error(result.stderr); }
/// ```
fn run_git(
    folder: &Path,
    arguments: &[&str],
) {
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .expect("start git");
    assert!(
        output.status.success(),
        "git {:?} in {}: {}",
        arguments,
        folder.display(),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// `fn make_repository(folder: &Path)` creates a repository with one empty commit.
/// Why:
/// Worktrees and submodules need a commit to stand at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeRepository(folder: string): void { mkdirSync(folder); runGit(folder, ['init', '--quiet']); runGit(folder, ['-c', 'user.name=fixture', '-c', 'user.email=fixture@example.invalid', 'commit', '--allow-empty', '--quiet', '-m', 'fixture']); }
/// ```
fn make_repository(folder: &Path) {
    std::fs::create_dir_all(folder).expect("make repository folder");
    run_git(folder, &["init", "--quiet"]);
    run_git(
        folder,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "--quiet",
            "-m",
            "fixture",
        ],
    );
}

/// What:
/// `fn text(path: &Path) -> &str` lends a path as text for a git argument.
/// Why:
/// The throwaway folders of the test are UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = (path: string): string => path;
/// ```
fn text(path: &Path) -> &str {
    return path.to_str().expect("a text path");
}

/// What:
/// `fn canonical(path: &Path) -> PathBuf` is the resolved path of a folder.
/// Why:
/// `/home` and temporary folders may be links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const canonical = (path: string): string => realpathSync(path);
/// ```
fn canonical(path: &Path) -> PathBuf {
    return path.canonicalize().expect("resolve the folder");
}

#[test]
fn an_ordinary_repository_is_found_from_its_subfolder() {
    let root: tempfile::TempDir = scratch();
    let main: PathBuf = root.path().join("main");
    make_repository(&main);
    let subfolder: PathBuf = main.join("src").join("inside");
    std::fs::create_dir_all(&subfolder).expect("subfolder");
    let resolved_main: PathBuf = canonical(&main);
    assert_eq!(
        main_checkout_of(&resolved_main),
        Some(resolved_main.clone())
    );
    assert_eq!(
        main_checkout_of(&subfolder),
        Some(resolved_main.clone()),
        "subfolder"
    );
}

#[test]
fn a_worktree_with_relative_paths_finds_the_main_checkout() {
    let root: tempfile::TempDir = scratch();
    let main: PathBuf = root.path().join("main");
    make_repository(&main);
    run_git(
        &main,
        &[
            "worktree",
            "add",
            "--relative-paths",
            "--detach",
            "--quiet",
            "relative-worktree",
        ],
    );
    let worktree: PathBuf = main.join("relative-worktree");
    assert!(
        std::fs::read_to_string(worktree.join(".git"))
            .expect("relative .git file")
            .contains("gitdir: ../"),
        "the worktree was not made with relative paths"
    );
    assert_eq!(main_checkout_of(&worktree), Some(canonical(&main)));
}

#[test]
fn a_worktree_of_a_bare_repository_is_its_own_checkout_beside_and_inside_it() {
    let root: tempfile::TempDir = scratch();
    let seed: PathBuf = root.path().join("seed");
    make_repository(&seed);
    let bare: PathBuf = root.path().join("project.git");
    run_git(
        root.path(),
        &["clone", "--quiet", "--bare", text(&seed), text(&bare)],
    );
    let beside: PathBuf = root.path().join("beside-worktree");
    run_git(
        &bare,
        &["worktree", "add", "--detach", "--quiet", text(&beside)],
    );
    let inside: PathBuf = bare.join("inside-worktree");
    run_git(
        &bare,
        &["worktree", "add", "--detach", "--quiet", text(&inside)],
    );
    let resolved_beside: PathBuf = canonical(&beside);
    let resolved_inside: PathBuf = canonical(&inside);
    assert_eq!(
        main_checkout_of(&resolved_beside),
        Some(resolved_beside.clone()),
        "beside"
    );
    assert_eq!(
        main_checkout_of(&resolved_inside),
        Some(resolved_inside.clone()),
        "inside"
    );
    let subfolder: PathBuf = resolved_beside.join("src");
    std::fs::create_dir_all(&subfolder).expect("subfolder");
    assert_eq!(
        main_checkout_of(&subfolder),
        Some(resolved_beside.clone()),
        "subfolder of a bare worktree"
    );
    let state: PathBuf = root.path().join("state");
    remember_checkout(&state, &resolved_beside).expect("remember the bare worktree");
    let records = read_remembered_checkouts(&state).expect("read records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].folder, resolved_beside);
}

#[test]
fn a_submodule_is_its_own_checkout() {
    let root: tempfile::TempDir = scratch();
    let sub: PathBuf = root.path().join("sub");
    make_repository(&sub);
    let parent: PathBuf = root.path().join("parent");
    make_repository(&parent);
    run_git(
        &parent,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            text(&sub),
            "sub",
        ],
    );
    run_git(
        &parent,
        &[
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "add the submodule",
            ".gitmodules",
            "sub",
        ],
    );
    let module_folder: PathBuf = parent.join("sub");
    let resolved_module: PathBuf = canonical(&module_folder);
    let inside: PathBuf = resolved_module.join("src");
    std::fs::create_dir_all(&inside).expect("inside the submodule");
    assert_eq!(
        main_checkout_of(&resolved_module),
        Some(resolved_module.clone())
    );
    assert_eq!(
        main_checkout_of(&inside),
        Some(resolved_module.clone()),
        "subfolder of a submodule"
    );
}

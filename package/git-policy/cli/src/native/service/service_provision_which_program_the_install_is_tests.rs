//! Controls for which file the toolchain's launcher record names as the installed wrapper:
//! the two shapes of a checkout's Git directory,
//! and every state in which no install is known.
//! Each scene is built by the writer that makes it in life
//! (`package/mpm-shadow/cli/src/toolchain/launcher.rs`,
//! `render_record`),
//! and no control starts a program or reaches a manager.

use super::*;
use crate::test_support::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// The tool id `mpm-shadow` writes for this wrapper,
/// copied from the record of this repository's own launcher
/// (`package/git-policy/cli/.cache/toolchain-launchers/monochromatic-git-policy-cli.launch`,
/// read 2026-11-30).
const THIS_TOOL: &str = "cargo:monochromatic-git-policy-cli";

/// The tool id a record of another tool holds,
/// which is the same file's field for `mpm-shadow`.
const ANOTHER_TOOL: &str = "cargo:mpm-shadow";

/// A record as `mpm-shadow` renders one:
/// the tool's id,
/// the tree's lock file,
/// the binary to run,
/// and the scope that made the launcher.
fn a_record(
    tool: &str,
    lock_file: &Path,
    real: &Path,
) -> String {
    return format!(
        "{{\"toolId\":\"{tool}\",\"lockFile\":\"{}\",\"real\":\"{}\",\"scope\":\"repo\"}}",
        lock_file.display(),
        real.display()
    );
}

/// What a scene gives a control:
/// the folder it removes,
/// the Git directory Git would answer for the worktree,
/// and the file the record names.
struct Scene {
    root: PathBuf,
    git_dir: PathBuf,
    install: PathBuf,
}

/// A linked worktree of a checkout,
/// the way `git worktree add` leaves it:
/// the worktree's `.git` is a file naming the administrative directory,
/// and that directory's `gitdir` names the worktree's `.git` back.
fn a_linked_worktree(name: &str) -> Scene {
    let root: PathBuf = fixture(name);
    let checkout: PathBuf = root.join("checkout");
    let admin: PathBuf = root.join("repository/.git/worktrees/topic");
    std::fs::create_dir_all(admin.as_path()).expect("the administrative directory");
    std::fs::create_dir_all(checkout.join(".cache/toolchain-launchers").as_path())
        .expect("the launcher folder");
    let pointer: PathBuf = checkout.join(".git");
    std::fs::write(pointer.as_path(), format!("gitdir: {}\n", admin.display()))
        .expect("the worktree's .git file");
    std::fs::write(
        admin.join("gitdir").as_path(),
        format!("{}\n", pointer.display()),
    )
    .expect("the pointer back");
    let install: PathBuf = root.join("toolchain/current/monochromatic-git-policy-cli");
    std::fs::create_dir_all(install.parent().expect("the install's folder"))
        .expect("the install's folder");
    std::fs::write(install.as_path(), b"#!/bin/sh\n").expect("the installed wrapper");
    let scene: Scene = Scene {
        root,
        git_dir: admin,
        install,
    };
    return scene;
}

/// The record beside the checkout's launchers,
/// written the way an install writes it.
fn write_the_record(
    scene: &Scene,
    text: &str,
) {
    std::fs::write(
        scene
            .root
            .join("checkout/.cache/toolchain-launchers/monochromatic-git-policy-cli.launch")
            .as_path(),
        text.as_bytes(),
    )
    .expect("the record");
}

/// The lock file a record names,
/// which is the checkout's own `toolchain.lock.json`.
fn the_lock_file(scene: &Scene) -> PathBuf {
    let lock: PathBuf = scene.root.join("checkout/toolchain.lock.json");
    std::fs::write(lock.as_path(), b"{\"tools\":[]}\n").expect("the lock file");
    return lock;
}

/// The record's `real` is the file the install runs,
/// read from a linked worktree's Git directory,
/// which is the shape every worktree of this repository has.
#[test]
fn the_file_the_install_names_is_read_from_a_linked_worktrees_git_directory() {
    let scene: Scene = a_linked_worktree("install-record-linked-lib");
    write_the_record(
        &scene,
        a_record(
            THIS_TOOL,
            the_lock_file(&scene).as_path(),
            scene.install.as_path(),
        )
        .as_str(),
    );
    assert_eq!(
        install_the_record_names(scene.git_dir.as_path()),
        Some(scene.install.clone()),
        "the record's real is the install"
    );
    remove(scene.root.as_path());
}

/// A main worktree's Git directory is `<root>/.git` itself,
/// and the record beside it is read the same way.
#[test]
fn the_file_the_install_names_is_read_from_a_main_worktrees_git_directory() {
    let scene: Scene = a_linked_worktree("install-record-main-lib");
    let main: PathBuf = scene.root.join("main-checkout");
    std::fs::create_dir_all(main.join(".git").as_path())
        .expect("the main worktree's Git directory");
    std::fs::create_dir_all(main.join(".cache/toolchain-launchers").as_path())
        .expect("the launcher folder");
    std::fs::write(
        main.join(".cache/toolchain-launchers/monochromatic-git-policy-cli.launch")
            .as_path(),
        a_record(
            THIS_TOOL,
            main.join("toolchain.lock.json").as_path(),
            scene.install.as_path(),
        )
        .as_bytes(),
    )
    .expect("the record");
    assert_eq!(
        install_the_record_names(main.join(".git").as_path()),
        Some(scene.install.clone()),
        "the parent of a `.git` directory is the root the record is read from"
    );
    remove(scene.root.as_path());
}

/// Every state in which no install is known answers nothing,
/// so a program there says no line:
/// a bare repository,
/// a checkout the install never put a record in,
/// a record of another tool,
/// and a record that names no file.
#[test]
fn no_install_is_known_where_no_record_of_this_tool_names_one() {
    let scene: Scene = a_linked_worktree("install-record-none-lib");
    assert_eq!(
        install_the_record_names(scene.git_dir.as_path()),
        None,
        "no record is no install"
    );
    let bare: PathBuf = scene.root.join("bare/repository.git");
    std::fs::create_dir_all(bare.as_path()).expect("the bare repository");
    assert_eq!(
        install_the_record_names(bare.as_path()),
        None,
        "a bare repository's Git directory names no checkout"
    );
    write_the_record(
        &scene,
        a_record(
            ANOTHER_TOOL,
            the_lock_file(&scene).as_path(),
            scene.install.as_path(),
        )
        .as_str(),
    );
    assert_eq!(
        install_the_record_names(scene.git_dir.as_path()),
        None,
        "another tool's record is no install of this wrapper"
    );
    write_the_record(
        &scene,
        "{\"toolId\":\"cargo:monochromatic-git-policy-cli\"}",
    );
    assert_eq!(
        install_the_record_names(scene.git_dir.as_path()),
        None,
        "a record with no real names no file"
    );
    write_the_record(&scene, "not a record at all");
    assert_eq!(
        install_the_record_names(scene.git_dir.as_path()),
        None,
        "bytes that are no record name no install"
    );
    remove(scene.root.as_path());
}

/// A Git directory the file system does not tie to a checkout names no install,
/// which is what a `--separate-git-dir` and a checkout in the middle of an add both leave.
#[test]
fn a_git_directory_with_no_checkout_around_it_names_no_install() {
    let scene: Scene = a_linked_worktree("install-record-unrelated-lib");
    let separate: PathBuf = scene.root.join("elsewhere/gitdir");
    std::fs::create_dir_all(separate.as_path()).expect("the separate Git directory");
    assert_eq!(
        install_the_record_names(separate.as_path()),
        None,
        "a Git directory named otherwise than `.git` with no pointer names nothing"
    );
    let half_added: PathBuf = scene.root.join("repository/.git/worktrees/half");
    std::fs::create_dir_all(half_added.as_path()).expect("the administrative directory");
    assert_eq!(
        install_the_record_names(half_added.as_path()),
        None,
        "an administrative directory whose pointer is not there names nothing"
    );
    remove(scene.root.as_path());
}

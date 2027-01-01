//! Controls of the question asked of the tree that is to go,
//! one for each answer a `.git` entry and a walk can give.

use super::*;
use std::os::unix::fs::PermissionsExt as _;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// A repository with a worktree `outer`,
/// and a registration whose record is gone.
struct Scene {
    root: PathBuf,
    common: PathBuf,
    outer: PathBuf,
}

fn scene(label: &str) -> Scene {
    let root: PathBuf = std::fs::canonicalize(fixture(label)).expect("the fixture");
    let main: PathBuf = root.join("main");
    std::fs::create_dir(main.as_path()).expect("the main checkout");
    git(main.as_path(), &["init", "--quiet"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=first"],
    );
    for name in ["outer", "gone"] {
        let path: PathBuf = root.join(name);
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                path.to_str().expect("a UTF-8 fixture path"),
            ],
        );
    }
    let common: PathBuf = main.join(".git");
    std::fs::remove_file(common.join("worktrees/gone/gitdir")).expect("the record goes");
    let outer: PathBuf = root.join("outer");
    return Scene {
        root,
        common,
        outer,
    };
}

fn asked(scene: &Scene) -> Option<String> {
    return an_untold_worktree_below_a_tree_not_yet_walked(
        scene.common.as_path(),
        scene.outer.as_path(),
    );
}

/// A folder inside whose `.git` names the registration keeps the worktree,
/// written absolute or relative.
#[test]
fn a_pointer_that_names_an_untold_registration_keeps_the_worktree() {
    let scene: Scene = scene("untold-pointer");
    let inside: PathBuf = scene.outer.join("a/b");
    std::fs::create_dir_all(inside.as_path()).expect("the folder");
    for pointer in [
        format!(
            "gitdir: {}\n",
            scene.common.join("worktrees/gone").display()
        ),
        String::from("gitdir: ../../../main/.git/worktrees/gone\n"),
    ] {
        std::fs::write(inside.join(".git"), pointer.as_bytes()).expect("the pointer");
        let said: String = asked(&scene).expect("it keeps the worktree");
        assert!(said.contains("is inside it"), "{said}");
        assert!(said.contains(inside.to_str().expect("UTF-8")), "{said}");
    }
    remove(scene.root.as_path());
}

/// A leftover keeps no worktree it is not in:
/// no `.git` below,
/// one that names another registration,
/// and one that is no pointer.
#[test]
fn a_leftover_that_is_not_inside_keeps_nothing() {
    let scene: Scene = scene("untold-elsewhere");
    assert_eq!(asked(&scene), None, "nothing inside");
    let inside: PathBuf = scene.outer.join("a");
    std::fs::create_dir_all(inside.as_path()).expect("the folder");
    for content in [
        format!(
            "gitdir: {}\n",
            scene.common.join("worktrees/outer").display()
        ),
        String::from("no pointer\n"),
    ] {
        std::fs::write(inside.join(".git"), content.as_bytes()).expect("the file");
        assert_eq!(asked(&scene), None, "{content}");
    }
    remove(scene.root.as_path());
}

/// What the walk or the reading cannot see keeps the worktree while a leftover stands,
/// and only then.
#[test]
fn what_cannot_be_seen_below_keeps_the_worktree_while_a_leftover_stands() {
    let scene: Scene = scene("untold-unseen");
    let closed: PathBuf = scene.outer.join("closed");
    std::fs::create_dir_all(closed.as_path()).expect("the folder");
    std::fs::set_permissions(closed.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("a folder nobody may list");
    if std::fs::read_dir(closed.as_path()).is_err() {
        let said: String = asked(&scene).expect("an unfinished walk proves nothing");
        assert!(said.contains("nothing proves no other worktree"), "{said}");
    }
    std::fs::set_permissions(closed.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the folder opens");
    let inside: PathBuf = closed.join(".git");
    std::fs::write(inside.as_path(), b"gitdir: somewhere\n").expect("a pointer");
    std::fs::set_permissions(inside.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("a pointer nobody may read");
    if std::fs::read(inside.as_path()).is_err() {
        let said: String = asked(&scene).expect("an unread pointer may name it");
        assert!(said.contains("nothing proves no other worktree"), "{said}");
    }
    std::fs::remove_dir_all(scene.common.join("worktrees/gone")).expect("the leftover goes");
    assert_eq!(
        asked(&scene),
        None,
        "with no leftover nothing is asked of the tree"
    );
    remove(scene.root.as_path());
}

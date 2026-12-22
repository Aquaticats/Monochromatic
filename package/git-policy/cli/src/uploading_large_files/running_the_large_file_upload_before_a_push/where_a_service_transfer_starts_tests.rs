//! Service transfers may release a worktree only when moving the child
//! cannot change the destination or select another helper program.

use super::{address_query, outside, PushGit, QueryOutput, RepoLayout};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use std::ffi::OsString;
use std::path::PathBuf;

/// No files are needed.
/// The service already resolved these locations.
fn linked() -> (PushGit, RepoLayout) {
    let checkout = PathBuf::from("/checkout/worktrees/feature");
    let shared = PathBuf::from("/checkout/.git");
    let location = RepoLayout {
        git_dir: shared.join("worktrees/feature"),
        common_dir: shared,
        worktree_root: checkout.clone(),
        prefix: Vec::new(),
        object_format: ObjectFormat::Sha1,
    };
    let git = PushGit {
        real_git: PathBuf::from("/tools/git"),
        cwd: checkout,
        lfs: true,
        environment: vec![(OsString::from("PATH"), OsString::from("/tools"))],
    };
    return (git, location);
}

/// The argument spelling used by the push planner.
fn words(arguments: &[&str]) -> Vec<OsString> {
    return arguments.iter().map(OsString::from).collect();
}

/// A remote lookup result with no diagnostic output.
fn addresses(urls: &[u8]) -> QueryOutput {
    return QueryOutput {
        code: Some(0),
        stdout: urls.to_vec(),
        stderr: Vec::new(),
    };
}

#[test]
fn a_matching_or_explicit_service_push_looks_up_the_already_chosen_remote() {
    let (git, location) = linked();
    let expected = words(&["remote", "get-url", "--push", "--all", "--", "backup"]);
    for arguments in [
        words(&["push", "backup"]),
        words(&["push", "backup", "HEAD:refs/heads/feature"]),
        words(&["push", "--set-upstream", "backup", "feature:refs/heads/feature"]),
    ] {
        assert_eq!(address_query(&git, Some(&location), &arguments).as_ref(), Some(&expected));
    }
}

#[test]
fn a_main_checkout_or_an_uncertain_invocation_needs_no_lookup() {
    let (git, location) = linked();
    let push = words(&["push", "backup"]);
    assert!(address_query(&git, None, &push).is_none());
    for arguments in [
        vec![],
        words(&["fetch", "backup"]),
        words(&["push"]),
        words(&["push", ""]),
        words(&["push", "--set-upstream"]),
        words(&["push", "--unknown", "backup"]),
    ] {
        assert!(address_query(&git, Some(&location), &arguments).is_none());
    }
    let mut main = location.clone();
    main.git_dir = main.common_dir.clone();
    assert!(address_query(&git, Some(&main), &push).is_none());
    let mut contained = location.clone();
    contained.common_dir = git.cwd.join("admin");
    assert!(address_query(&git, Some(&contained), &push).is_none());
    let mut other = location;
    other.worktree_root = git.cwd.join("different");
    assert!(address_query(&git, Some(&other), &push).is_none());
}

#[test]
fn an_unresolved_or_directory_dependent_destination_keeps_the_current_directory() {
    let (git, location) = linked();
    assert!(outside(&git, Some(&location), None).is_none());
    let mut failed = addresses(b"/shared/backup.git\n");
    failed.code = Some(1);
    assert!(outside(&git, Some(&location), Some(&failed)).is_none());
    for response in [
        b"".as_slice(), b"\n", b"\xff", b"../backup", b"./a:directory", b"helper::extra",
        b"DISABLED", b":", b"unknown://host", b"ssh://", b"/absolute\nrelative\n",
    ] {
        assert!(outside(&git, Some(&location), Some(&addresses(response))).is_none());
    }
    let mut relative = git;
    relative.environment.push((OsString::from("PATH"), OsString::from("/tools:.")));
    let remote = addresses(b"ssh://example.invalid/repository");
    assert!(outside(&relative, Some(&location), Some(&remote)).is_none());
}

#[test]
fn the_transfer_never_needs_the_deleted_git_directory_or_linked_checkout() {
    let (git, location) = linked();
    let remote = addresses(b"/backup\ngit@example.invalid:path\nhttps://example.invalid/repo\n");
    let child = outside(&git, Some(&location), Some(&remote)).expect("independent destinations");
    assert_eq!(child.cwd, location.common_dir);
    assert_eq!(git.cwd, location.worktree_root);
    assert_eq!(child.real_git, git.real_git);
    assert!(child.lfs);
    let root = location.common_dir.parent().expect("main checkout").to_path_buf();
    for (key, path) in [("GIT_DIR", location.common_dir), ("GIT_WORK_TREE", root)] {
        let entry = (OsString::from(key), path.into_os_string());
        assert!(child.environment.contains(&entry));
        assert!(!git.environment.contains(&entry));
    }
}

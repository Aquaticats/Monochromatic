//! Check the number of real Git reads as well as the bytes they return.
//! Run the part that sets GIT_TRACE in its own process so parallel tests keep their environment.

use std::path::PathBuf;
use std::time::Duration;

use super::{
    A_STAND_IN_GIT_THAT_ANSWERS_SHOW_AND_NEVER_ANSWERS_LS_TREE,
    BASE_COMMIT_VARIABLE,
    FIXTURE_FOLDER_VARIABLE,
    STAND_IN_FOLDER_VARIABLE,
    THE_BOUND_THAT_LETS_A_STAND_INS_CALL_ANSWER,
    git,
    repository_whose_catalog_is_below_the_top,
};
use crate::constants::LOCKFILE_NAME;
use crate::git_base::git_base_lockfiles::git_lockfiles_within;
use crate::git_base::{
    LockBaseRead,
    git_lockfiles_at,
};
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};

/// These characters separate records or fields in text protocols.
/// Git paths can contain all of them.
const ODD_ROOT: &str = "folder with spaces\nsecond line:--batch";
/// A blob may contain its own terminators.
/// The size in its header defines the end.
const ODD_BODY: &str = "one\0blob 1\0z\0two\n";
/// The other file comes from the shared nested checkout fixture.
const NESTED_ROOT: &str = "package/a/one";

/// The child asks in a different order from the tree and includes a path the commit does not hold.
fn read_the_group() {
    let work = PathBuf::from(std::env::var_os(FIXTURE_FOLDER_VARIABLE).expect("checkout"));
    let commit: String = std::env::var(BASE_COMMIT_VARIABLE).expect("base commit");
    let reader = git_lockfiles_at(&work.join("catalog"), &commit);
    let answers: Vec<LockBaseRead> = reader.read_lockfiles(&[NESTED_ROOT, "not here", ODD_ROOT]);
    assert_eq!(
        answers,
        [
            LockBaseRead::Text("catalog lock\n\n".to_string()),
            LockBaseRead::Absent,
            LockBaseRead::Text(format!("{ODD_BODY}\n")),
        ]
    );
}

#[test]
fn a_group_of_base_lockfiles_uses_one_blob_reader_and_checks_an_absence() {
    if is_the_child() {
        read_the_group();
        return;
    }
    let (root, work, _previous) = repository_whose_catalog_is_below_the_top();
    let catalog = work.join("catalog");
    let unusual = catalog.join(ODD_ROOT);
    std::fs::create_dir(&unusual).expect("unusual crate root");
    std::fs::write(unusual.join(LOCKFILE_NAME), ODD_BODY).expect("binary contents");
    git(&catalog, &["add", "--", ODD_ROOT]);
    git(
        &work,
        &["commit", "--quiet", "--message", "add the other root"],
    );
    let commit: String = git(&work, &["rev-parse", "HEAD"]);
    let trace = root.path().join("git-trace");
    let _heard: String = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            (
                FIXTURE_FOLDER_VARIABLE,
                work.to_str().expect("checkout path"),
            ),
            (BASE_COMMIT_VARIABLE, &commit),
            ("GIT_TRACE", trace.to_str().expect("trace path")),
            ("PATH", "/usr/bin:/bin"),
        ],
    );
    let calls: String = std::fs::read_to_string(trace).expect("trace of Git builtins");
    // The batch reads both lockfiles of this group, and the one root it answered missing for is settled by one
    // `ls-tree` over that path, so no root costs a read of its own.
    assert_eq!(
        calls.matches("built-in: git ls-tree ").count(),
        1,
        "the one absence of this group was not settled by one git ls-tree over the paths the batch answered missing for: {calls}"
    );
    assert_eq!(
        calls.matches("built-in: git cat-file ").count(),
        1,
        "{calls}"
    );
    assert_eq!(
        calls.matches("built-in: git show ").count(),
        0,
        "a root whose lockfile the base does not hold was confirmed by a git show of its own: {calls}"
    );
    // The one `ls-tree` names the absent root's path, so the absence was asked about that path and not guessed.
    assert!(calls.contains("not here/Cargo.lock"), "{calls}");
}

/// The existing stand-in sleeps for every operation except show.
/// In particular it
/// never answers cat-file.
/// A stop must not start a fresh Git wait for each path.
#[test]
fn a_group_that_reaches_its_bound_refuses_every_root_without_retrying_the_stalled_read() {
    if is_the_child() {
        let folder = PathBuf::from(std::env::var_os(STAND_IN_FOLDER_VARIABLE).expect("stand-in"));
        let reader = git_lockfiles_within(
            &folder,
            "the-base",
            THE_BOUND_THAT_LETS_A_STAND_INS_CALL_ANSWER,
        );
        let roots = [NESTED_ROOT, ODD_ROOT];
        assert_eq!(
            reader.read_lockfiles(&roots),
            vec![LockBaseRead::Unreadable; roots.len()]
        );
        return;
    }
    let root = crate::test_scratch::scratch();
    let program = root.path().join("git");
    std::fs::write(
        &program,
        A_STAND_IN_GIT_THAT_ANSWERS_SHOW_AND_NEVER_ANSWERS_LS_TREE,
    )
    .expect("write the stand-in");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("make the stand-in executable");
    let path = format!("{}:/usr/bin:/bin", root.path().display());
    let heard = the_same_test_in_a_child(
        Duration::from_secs(180),
        &[
            ("PATH", &path),
            (
                STAND_IN_FOLDER_VARIABLE,
                root.path().to_str().expect("stand-in path"),
            ),
        ],
    );
    assert!(heard.contains("git cat-file --batch"), "{heard}");
    assert!(heard.contains("did not finish within"), "{heard}");
    assert!(!heard.contains("git show"), "{heard}");
    assert!(!heard.contains("git ls-tree"), "{heard}");
}

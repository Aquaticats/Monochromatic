//! Check the number of real Git reads as well as the bytes they return.
//! Run the part that sets GIT_TRACE in its own process so parallel tests keep their environment.

use std::path::PathBuf;
use std::time::Duration;

use super::{
    BASE_COMMIT_VARIABLE,
    FIXTURE_FOLDER_VARIABLE,
    git,
    repository_whose_catalog_is_below_the_top,
};
use crate::constants::LOCKFILE_NAME;
use crate::git_base::{
    LockBaseRead,
    git_lockfiles_at,
};
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};

/// These characters separate records or fields in text protocols. Git paths can contain all of them.
const ODD_ROOT: &str = "folder with spaces\nsecond line:--batch";
/// A blob may contain its own terminators. The size in its header defines the end.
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
    assert_eq!(
        calls.matches("built-in: git ls-tree ").count(),
        1,
        "{calls}"
    );
    assert_eq!(
        calls.matches("built-in: git cat-file ").count(),
        1,
        "{calls}"
    );
    assert_eq!(calls.matches("built-in: git show ").count(), 1, "{calls}");
    assert!(calls.contains("not here/Cargo.lock"), "{calls}");
}

//! What:
//!  Controls for the service's memory of copied-file comparisons:
//!  it forgets a worktree that was removed,
//!  and it stops at the bound it names.
//! Why:
//!  A memory that never forgot or never stopped would grow with every worktree the service ever looked at,
//!  and both controls fail when their line is taken out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! memory.remember(root, a, b, leftId, rightId, true);
//! memory.forgetGoneWorktrees();
//! expect(memory.rememberedWorktrees()).toBe(0);
//! ```

use super::{
    ComparisonMemory,
    FileIdentity,
    MAX_REMEMBERED_WORKTREES,
    identity_of_path,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// How long the control waits so a freshly written file's change time is settled.
/// Why:
///  The comparison memory keeps only an identity `stamp_is_settled` trusts,
///  and 20 ms is that function's own margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await sleep(50);
/// ```
const A_SETTLED_WAIT: Duration = Duration::from_millis(50);

/// What:
///  One tiny file in `root`,
///  named by `name`,
///  with its settled identity read back.
/// Why:
///  Every remembered comparison needs two identities of settled files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = writeAndReadIdentity(root, 'one');
/// ```
fn a_settled_file(
    root: &Path,
    name: &str,
) -> PathBuf {
    let path: PathBuf = root.join(name);
    std::fs::write(path.as_path(), b"A=1\n").expect("a fixture file");
    return path;
}

/// What:
///  The identity of one fixture file.
/// Why:
///  The control stores a real identity so the settled check reads the file's own times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = identityOfPath(path);
/// ```
fn identity_of(path: &Path) -> FileIdentity {
    return identity_of_path(path).expect("the fixture file's identity");
}

#[test]
fn a_worktree_that_is_gone_is_forgotten() {
    let root: PathBuf = fixture("landed-comparisons-forget-gone");
    let worktree: PathBuf = root.join("gone-worktree");
    std::fs::create_dir(worktree.as_path()).expect("the worktree folder");
    let left: PathBuf = a_settled_file(worktree.as_path(), "left");
    let right: PathBuf = a_settled_file(worktree.as_path(), "right");
    std::thread::sleep(A_SETTLED_WAIT);
    let memory: ComparisonMemory = ComparisonMemory::new();
    memory.remember(
        worktree.as_path(),
        left.as_path(),
        right.as_path(),
        identity_of(left.as_path()),
        identity_of(right.as_path()),
        true,
    );
    assert_eq!(
        memory.remembered_worktrees(),
        1,
        "the worktree is remembered"
    );
    remove(worktree.as_path());
    memory.forget_gone_worktrees();
    assert_eq!(
        memory.remembered_worktrees(),
        0,
        "a gone worktree is forgotten"
    );
    remove(root.as_path());
}

#[test]
fn the_memory_never_holds_more_worktrees_than_its_bound() {
    let root: PathBuf = fixture("landed-comparisons-bounded");
    let memory: ComparisonMemory = ComparisonMemory::new();
    let count: usize = MAX_REMEMBERED_WORKTREES + 1;
    let mut identities: Vec<(PathBuf, PathBuf, PathBuf)> = Vec::new();
    for index in 0..count {
        let worktree: PathBuf = root.join(format!("worktree-{index}"));
        std::fs::create_dir(worktree.as_path()).expect("a worktree folder");
        let left: PathBuf = a_settled_file(worktree.as_path(), "left");
        let right: PathBuf = a_settled_file(worktree.as_path(), "right");
        identities.push((worktree, left, right));
    }
    std::thread::sleep(A_SETTLED_WAIT);
    for (worktree, left, right) in &identities {
        memory.remember(
            worktree.as_path(),
            left.as_path(),
            right.as_path(),
            identity_of(left.as_path()),
            identity_of(right.as_path()),
            true,
        );
    }
    assert_eq!(
        memory.remembered_worktrees(),
        MAX_REMEMBERED_WORKTREES,
        "the memory stops at the bound it names"
    );
    remove(root.as_path());
}

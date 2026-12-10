//! What:
//!  The removal of a released scratch directory:
//!  that it happens beside the caller,
//!  that it happens at all,
//!  and that it names nothing it was not given.
//! Why:
//!  A removal waited for in the landing loop would make every queued commit wait for the device,
//!  which is what taking it off the person's path was for;
//!  a removal that silently did nothing would leave the trees to pile up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // start(tree); expect(await waitUntilGone(tree)).toBe(true);
//! ```

/// The removal under control.
use super::start;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for the removal to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// Whether `path` is gone within the patience.
fn wait_until_gone(path: &Path) -> bool {
    let began: Instant = Instant::now();
    while path.exists() {
        if began.elapsed() >= PATIENCE {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return true;
}

/// A released scratch directory goes,
/// with what it held,
/// and the caller does not wait for it.
#[test]
fn a_released_scratch_directory_is_removed_beside_the_caller() {
    let root: PathBuf = fixture("release-removal");
    let tree: PathBuf = root.join("monochromatic-git-policy-cli-service-0a1b2c3d");
    std::fs::create_dir_all(tree.join("shadow/objects")).expect("the tree");
    std::fs::write(tree.join("commit.index"), b"index").expect("a file in the tree");
    let began: Instant = Instant::now();
    start(tree.clone());
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "the caller returned after {:?}",
        began.elapsed()
    );
    assert!(wait_until_gone(tree.as_path()), "the tree is still there");
    assert!(root.exists(), "only the tree goes");
    remove(root.as_path());
}

/// A directory that is already gone is no failure and no line.
#[test]
fn a_directory_that_is_already_gone_ends_quietly() {
    let root: PathBuf = fixture("release-removal-gone");
    std::fs::create_dir_all(root.as_path()).expect("the fixture");
    start(root.join("absent"));
    assert!(!root.join("absent").exists());
    remove(root.as_path());
}

/// What:
///  The line a removal that passed its ceiling writes about the tree it left,
///  for a tree the service drew:
///  it names the sweep of this worktree's drawn folder,
///  and it never says the sweep of the repository scratch directory removes what is left of it.
/// Why:
///  A drawn tree stands in `<common-dir>/monochromatic-git-policy-cli-shadow-drawn/<worktree>`,
///  and no sweep of the repository scratch directory reaches a folder there
///  (`shadow_drawn.rs`,
///  `sweep_drawn`).
///  The line used to send a person to that sweep,
///  which is the second-pass read of `0.6.1-alpha.63`'s finding L9,
///  and a person sent to the wrong sweep looks in a folder the tree never stood in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theLineOfARemovalThatDidNotFinish(drawnTree, ceiling); expect(line).toContain("this worktree's drawn folder"); expect(line).not.toContain("the sweep of the repository scratch directory removes what is left");
/// ```
#[test]
fn the_line_of_a_removal_that_did_not_finish_names_the_sweep_that_reaches_a_drawn_tree() {
    // What: this control's own disposable folder, which names the worktree the drawn tree belongs to.
    // Why:  the line reads no filesystem, and a path under this login's home would be a fixed name a real account's
    //       folder could collide with, so the two directories come from the fixture's own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture('release-removal-drawn-line'); const worktree = join(root, 'work/repo');
    // ```
    let root: PathBuf = fixture("release-removal-drawn-line");
    let worktree: PathBuf = root.join("work").join("repo");
    // What: a drawn tree of that worktree, by the release's own rule for the folder.
    // Why:  the folder a drawn tree sits in is the one fact the line's words turn on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = join(drawnRootFor(worktree, join(worktree, '.git')), 'monochromatic-git-policy-cli-shadow-0a1b');
    // ```
    let tree: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::drawn_root_for(
        worktree.as_path(),
        worktree.join(".git").as_path(),
    )
    .join("monochromatic-git-policy-cli-shadow-0a1b2c3d");
    // What: the line the release builds for that tree at the removal's own ceiling.
    // Why:  this is the state the finding names: a removal that passed its ceiling and left something behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineOfARemovalThatDidNotFinish(tree, SCRATCH_REMOVAL_CEILING);
    // ```
    let line: String = super::the_line_of_a_removal_that_did_not_finish(
        tree.display().to_string().as_str(),
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::SCRATCH_REMOVAL_CEILING,
    );
    assert!(
        line.contains(tree.display().to_string().as_str()),
        "the line names the tree it left: {line}"
    );
    assert!(
        line.contains("this worktree's drawn folder"),
        "the line names the sweep that reaches a drawn tree: {line}"
    );
    assert!(
        !line.contains("the sweep of the repository scratch directory removes what is left"),
        "the line does not send a person to a sweep that never reaches a drawn tree: {line}"
    );
    remove(root.as_path());
}

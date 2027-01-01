//! Controls for the paths whose entries hold no bytes a merge can carry,
//! and for the sentence that stops the merge there.

use super::*;
/// What:
///  `output_of_within_bound` runs a command this control built and answers its output,
///  waiting on this thread for no longer than the ceiling it is given;
///  at that ceiling it ends the child and answers an error saying how long it waited.
/// Why:
///  A control that ran `mkfifo` with no ceiling held the whole suite when that program never answered
///  (issue 6436),
///  and the ceiling it is given here is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = outputOfWithinBound(command, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;

/// What:
///  How long one command of this control may run before the wait ends it.
/// Why:
///  The crate gives one command of a control sixty seconds
///  (`FIXTURE_GIT_BOUND`,
///  `the_real_git_and_the_stand_ins_a_control_starts/fixture_git_query_bounds.rs`),
///  sized from the longest disk stall one `fsync` of a trivial command showed on this host,
///  4.74 s;
///  `mkfifo` writes one directory entry and answers in milliseconds,
///  and a program that has not answered in this long is a child the control would otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMAND_OF_THIS_CONTROL_IS_GIVEN = FIXTURE_GIT_BOUND; // 60 s
/// ```
const A_COMMAND_OF_THIS_CONTROL_IS_GIVEN: std::time::Duration = FIXTURE_GIT_BOUND;

/// What:
///  A named pipe stands at one path and every other kind of entry stands at another,
///  and only the pipe is named.
/// Why:
///   A plain file and a link hold bytes the carry keeps,
/// and a directory is judged by its own module,
/// so naming any of them here would stop a merge that loses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(aSpecialFileTheMergeChanges(root, [pipe, plain, link, dir])).toEqual([pipe]);
/// ```
#[cfg(unix)]
#[test]
fn a_named_pipe_is_named_and_a_plain_file_a_link_and_a_directory_are_not() {
    let parent: PathBuf = fixture("merge-special-file-scan");
    std::fs::write(parent.join("plain.txt"), b"plain\n").expect("file");
    std::fs::create_dir(parent.join("directory")).expect("directory");
    std::os::unix::fs::symlink("plain.txt", parent.join("link.txt")).expect("link");
    let mut mkfifo: std::process::Command = std::process::Command::new("mkfifo");
    mkfifo.arg(parent.join("pipe"));
    // What: the pipe is made under this control's own ceiling, so an `mkfifo` that never answers fails here.
    let made: std::process::ExitStatus =
        output_of_within_bound(&mut mkfifo, A_COMMAND_OF_THIS_CONTROL_IS_GIVEN)
            .expect("mkfifo")
            .status;
    assert!(made.success(), "the fixture holds a named pipe");
    let paths: Vec<Vec<u8>> = ["plain.txt", "directory", "link.txt", "pipe", "absent.txt"]
        .iter()
        .map(|name| {
            return name.as_bytes().to_vec();
        })
        .collect();
    let found: Vec<Vec<u8>> = a_special_file_the_merge_changes(parent.as_path(), paths.as_slice());
    assert_eq!(
        found,
        vec![b"pipe".to_vec()],
        "only the entry that holds no bytes is named"
    );
    remove(parent.as_path());
}

/// What:
///  The sentence names the paths and says where they still are and what to do.
/// Why:
///   The merge stops without changing anything,
/// so the person has to know their entries were kept and how the merge can be run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theLine('feature', [b'pipe'])).toContain('pipe');
/// ```
#[test]
fn the_line_names_the_paths_kept_where_they_are_and_the_way_to_run_the_merge() {
    let said: String = the_line("feature", &[b"pipe".to_vec(), b"dev/socket".to_vec()]);
    assert!(
        said.starts_with("monochromatic-git-policy-cli: git merge feature: "),
        "{said}"
    );
    assert!(
        said.contains("pipe") && said.contains("dev/socket"),
        "every path is named: {said}"
    );
    assert!(
        said.contains("a named pipe, a socket or a device"),
        "what stands there is said: {said}"
    );
    assert!(said.contains("the merge was not made"), "{said}");
    assert!(
        said.contains("nothing in the worktree, the index or the branch changed"),
        "{said}"
    );
    assert!(
        said.contains("still in your checkout as they were"),
        "{said}"
    );
    assert!(said.contains("run the merge again"), "{said}");
}

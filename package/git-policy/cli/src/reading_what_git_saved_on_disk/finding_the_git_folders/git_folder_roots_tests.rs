//! Controls for finding a command's Git directories without starting Git:
//! a `.git` pointer file,
//! a Git directory that names a common directory,
//! and both of those names holding a named pipe instead,
//! which must answer at once rather than hold the command.
//! Why:
//!  The sweep of a stopped child's locks reads these two files when Git has just failed,
//!  so a pipe at either name would hold every wrapped command in such a repository for ever
//!  (`crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file`;
//! issue 6415 for the same shape at the wrapper's own records).

/// The rules under test.
use super::{
    git_directory_of,
    roots_for,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Fixture folders and their removal.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within;
use std::path::PathBuf;

/// A `.git` pointer file names the Git directory it holds,
/// relative to the working directory that holds the file.
#[test]
fn a_git_file_names_its_git_directory() {
    let root: PathBuf = fixture("git-roots-pointer");
    std::fs::create_dir_all(root.join("git/worktrees/w").as_path()).expect("the Git directory");
    std::fs::write(root.join(".git"), "gitdir: git/worktrees/w\n").expect("the pointer");
    assert_eq!(
        git_directory_of(root.as_path()),
        Some(root.join("git/worktrees/w"))
    );
    remove(root.as_path());
}

/// A `.git` pointer file names the Git directory Git reads from it,
/// with the only bytes Git takes off being the line ends at the file's end.
/// Why:
///  Git's reader requires the eight bytes `gitdir: `,
///  then removes every carriage return and line feed at the end and keeps the rest
///  (`read_gitfile_raw`,
/// `setup.c:1045` to `setup.c:1053` of Git 2.56.1),
///  so a Git directory whose name ends in a space is the directory Git uses.
///  A reader that trimmed whitespace named a directory Git does not name,
///  and the sweep of a stopped child's locks then cleared the locks of no repository
///  (issue 6411).
///  The case is Git's own:
/// `git init --separate-git-dir` writes the directory it is given as it is,
///  and the file it writes there holds exactly these bytes (measured 2026-11-30 with Git 2.56.1).
#[test]
fn a_pointer_names_the_git_directory_git_reads_from_it() {
    let root: PathBuf = fixture("git-roots-space");
    // What:     a Git directory whose last name is `sep-git`, a space, exactly as `git init --separate-git-dir` writes it.
    // Why:      the space is the one byte a whitespace trim takes and Git's reader keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const admin = join(root, 'sep-git '); mkdirSync(admin);
    // ```
    let admin: PathBuf = root.join("sep-git ");
    std::fs::create_dir(admin.as_path()).expect("a Git directory whose name ends in a space");
    std::fs::write(
        root.join(".git"),
        format!("gitdir: {}\n", admin.display()).as_bytes(),
    )
    .expect("the pointer Git writes");
    assert_eq!(
        git_directory_of(root.as_path()),
        Some(admin.clone()),
        "the space at the end of the Git directory's name is part of the path Git names"
    );
    // What:     a pointer whose path holds a newline, which Git's reader takes whole because it removes only the line
    //           ends at the file's end.
    // Why:      a reader that took the file's first line would answer another directory,
    //           and one that exists is another repository's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner = join(root, 'new\nline'); mkdirSync(inner); writeFileSync(join(root, '.git'), `gitdir: ${inner}\n`);
    // ```
    let with_a_newline: PathBuf = root.join("new\nline");
    std::fs::create_dir(with_a_newline.as_path())
        .expect("a Git directory whose name holds a newline");
    std::fs::write(
        root.join(".git"),
        format!("gitdir: {}\n", with_a_newline.display()).as_bytes(),
    )
    .expect("the pointer Git writes");
    assert_eq!(
        git_directory_of(root.as_path()),
        Some(with_a_newline.clone()),
        "a name that holds a newline is whole, as Git reads it"
    );
    remove(root.as_path());
}

/// A `.git` that is a named pipe names no Git directory here,
/// and the walk answers at once:
/// opening a named pipe for reading waits for a writer that may never come,
/// which is what a plain read of the same name does,
/// and what the read of a name swapped for a pipe after the look would have done.
#[test]
fn a_git_file_that_is_a_named_pipe_answers_at_once() {
    let root: PathBuf = fixture("git-roots-named-pipe");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        root.join(".git").as_path(),
        0o600,
    )
    .expect("a named pipe where a .git goes");
    let inside: PathBuf = root.clone();
    let walked = finished_within(move || return git_directory_of(inside.as_path()));
    let Some(found) = walked else {
        panic!("a `.git` that is a named pipe held the walk")
    };
    assert_ne!(
        found,
        Some(root.clone()),
        "a pipe is no pointer file, so this directory's Git directory is not named"
    );
    // The read this module made before, on the same fixture under the same bound, so the bound above is shown to see a wait.
    let pointer: PathBuf = root.join(".git");
    let waited = finished_within(move || return std::fs::read_to_string(pointer).ok());
    assert!(
        waited.is_none(),
        "a plain read of the same name waits, so the bound above can see a wait"
    );
    remove(root.as_path());
}

/// A Git directory that names a common directory gives both as roots,
/// and a `commondir` that is a named pipe gives the one directory rather than holding the sweep.
#[test]
fn a_commondir_that_is_a_named_pipe_gives_one_root_at_once() {
    let root: PathBuf = fixture("git-roots-commondir");
    let common: PathBuf = root.join("common");
    let own: PathBuf = common.join("worktrees/w");
    std::fs::create_dir_all(own.as_path()).expect("the linked worktree's Git directory");
    std::fs::write(own.join("commondir"), "../..\n").expect("the pointer");
    let both: Vec<PathBuf> = roots_for(root.as_path(), Some(own.clone()));
    assert_eq!(
        both.len(),
        2,
        "a linked worktree has its own Git directory and the common one: {both:?}"
    );
    std::fs::remove_file(own.join("commondir")).expect("the plain `commondir`");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        own.join("commondir").as_path(),
        0o600,
    )
    .expect("a named pipe where a `commondir` goes");
    let inside: PathBuf = own.clone();
    let working: PathBuf = root.clone();
    let walked = finished_within(move || return roots_for(working.as_path(), Some(inside)));
    let Some(one) = walked else {
        panic!("a `commondir` that is a named pipe held the sweep")
    };
    assert_eq!(
        one,
        vec![own],
        "a pipe names no common directory, so the Git directory is the one root"
    );
    remove(root.as_path());
}

//! Controls of the worktree a conversion starts from:
//! the administrative directory its `.git` pointer file names,
//! read by Git's own rule for that file.
//! Why:
//!  The conversion swaps the whole directory,
//!  so the proof that the registration names this worktree back is read from the directory the pointer names;
//!  a pointer naming a directory Git does not name proved a worktree that is not the one converted
//!  (issue 6411).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const candidate = inspect(worktree); expect(candidate.admin).toBe(join(common, 'worktrees', 'topic '));
//! ```

/// The rules under test.
use super::inspect;
/// Fixture folders and their removal.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A registered linked worktree whose pair names each other,
///  with the registration's name written by `registration`.
/// Why:
///  One body makes the fixture for every case below,
///  so a case states only the registration's name and the pointer's spelling differ between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registered(root, registration: string) { const common = join(root, 'repo/.git'); const admin = join(common, 'worktrees', registration); ... }
/// ```
fn registered(
    root: &Path,
    registration: &str,
) -> (PathBuf, PathBuf) {
    // What:     the repository's common Git directory and the registration Git would make for a worktree.
    // Why:      the pointer file names the registration, and the registration names the worktree's own `.git` file back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const common = join(root, 'repo/.git'); const admin = join(common, 'worktrees', registration);
    // ```
    let common: PathBuf = root.join("repo/.git");
    let admin: PathBuf = common.join("worktrees").join(registration);
    std::fs::create_dir_all(admin.as_path()).expect("the registration");
    std::fs::write(admin.join("commondir"), b"../..\n").expect("the registration's commondir");
    // What:     the worktree itself, whose pointer file names that registration.
    // Why:      `inspect` reads both files and refuses a pair that does not name each other back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(root, 'worktree'); mkdirSync(worktree); writeFileSync(join(worktree, '.git'), `gitdir: ${admin}\n`); writeFileSync(join(admin, 'gitdir'), join(worktree, '.git'));
    // ```
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", admin.display()).as_bytes(),
    )
    .expect("the pointer Git writes");
    std::fs::write(
        admin.join("gitdir"),
        format!("{}\n", worktree.join(".git").display()).as_bytes(),
    )
    .expect("the registration's back-link");
    return (worktree, admin);
}

/// What:
///  The administrative directory a conversion starts from is the one Git reads from the worktree's pointer file,
///  with only the line ends at that file's end taken off.
/// Why:
///   Git removes the carriage returns and line feeds at the end and keeps every other byte
///   (`read_gitfile_raw`,
///  `setup.c`),
///   so a registration whose name ends in a space is that registration,
///   and a name that holds a newline is whole.
///   A reader that trimmed the space resolved a registration that does not exist and refused the worktree,
///   which is the conversion this candidate exists for (issue 6411).
#[test]
fn a_pointer_names_the_registration_git_reads_from_it() {
    let root: PathBuf = fixture("convert-candidate-space");
    // What:     a registration whose last name ends in a space.
    // Why:      the space is the byte a whitespace trim takes and Git's reader keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const (worktree, admin) = registered(root, 'topic ');
    // ```
    let (worktree, admin) = registered(root.as_path(), "topic ");
    let candidate = inspect(worktree.as_path()).expect("the registration the pointer names");
    assert_eq!(
        candidate.admin,
        std::fs::canonicalize(admin.as_path()).expect("the registration resolves"),
        "the space at the end of the registration's name is part of the path Git names"
    );
    // What:     a registration whose name holds a newline, which Git takes whole.
    // Why:      the first line of that pointer names a registration that does not exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = registered(join(root, 'newline'), 'new\nline'); expect(inspect(second.worktree).admin).toBe(realpathSync(second.admin));
    // ```
    let second_root: PathBuf = root.join("newline");
    std::fs::create_dir_all(second_root.as_path()).expect("a second fixture root");
    let (second_worktree, second_admin) = registered(second_root.as_path(), "new\nline");
    let second = inspect(second_worktree.as_path()).expect("the registration the pointer names");
    assert_eq!(
        second.admin,
        std::fs::canonicalize(second_admin.as_path()).expect("the registration resolves"),
        "a registration whose name holds a newline is whole, as Git reads it"
    );
    // What:     a pointer Git refuses, which names no registration at all.
    // Why:      a guessed directory would be a worktree the conversion was never asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(third.worktree, '.git'), 'gitdir:/elsewhere\n'); expect(() => inspect(third.worktree)).toThrow();
    // ```
    let third_root: PathBuf = root.join("refused");
    std::fs::create_dir_all(third_root.as_path()).expect("a third fixture root");
    let (third_worktree, _third_admin) = registered(third_root.as_path(), "topic");
    std::fs::write(third_worktree.join(".git"), b"gitdir:/elsewhere\n")
        .expect("a file Git refuses");
    let refused: String = inspect(third_worktree.as_path()).expect_err("a pointer Git refuses");
    assert!(
        refused.contains("has no gitdir line"),
        "the refusal names what the file lacks: {refused}"
    );
    remove(root.as_path());
}

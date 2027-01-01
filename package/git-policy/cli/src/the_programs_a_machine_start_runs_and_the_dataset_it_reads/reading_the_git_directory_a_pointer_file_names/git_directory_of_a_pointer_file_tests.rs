//! Controls of the Git directory a worktree's `.git` pointer file names.
//! Why:
//!  Git's rule for that file decides which directory a command works in
//!  (`read_gitfile_raw` in `setup.c`,
//!  quoted in the module's own doc),
//!  and a reader that trims one byte more answers a directory Git does not name
//!  (issue 6411).
//!  Each case below is one byte of that difference:
//!  the space and the tab Git keeps,
//!  the carriage return and line feed it takes,
//!  the newline that stays inside a name,
//!  and the four files it refuses.
//!  The bytes are built the way Git's writer builds them:
//!  `write_worktree_linking_files` writes `gitdir: %s` and `write_file` ends it with one line feed
//!  (`strbuf_complete_line`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(directoryNamedBy(worktree, Buffer.from('gitdir: /common/worktrees/topic \n'))).toBe('/common/worktrees/topic ');
//! ```

use super::{
    directory_named_by,
    the_bytes_it_names,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The line feed Git's writer ends a pointer file with,
///  which is the byte its reader takes off again.
/// Why:
///  Every case below writes the file the way the writer writes it,
///  so a reader is never asked about bytes no Git wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const END_OF_LINE = '\n';
/// ```
const END_OF_LINE: &str = "\n";

/// What:
///  The opening bytes Git requires,
///  which a case that tests the refusal writes differently.
/// Why:
///  One constant keeps the accepted spelling the same in every fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREFIX = 'gitdir: ';
/// ```
const PREFIX: &str = "gitdir: ";

/// What:
///  A pointer file's bytes for the absolute name `path`,
///  written as Git's writer writes them.
/// Why:
///  The one line feed is the byte Git's reader takes off,
///  so a case that expects it kept would fail on a fixture that forgot it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pointer = (path: string) => Buffer.from(`gitdir: ${path}\n`);
/// ```
fn pointer_naming(path: &Path) -> Vec<u8> {
    return format!("{PREFIX}{}{END_OF_LINE}", path.display()).into_bytes();
}

/// A directory `name` under a fixture root exists,
/// and the pointer file Git would write for it names it,
/// with the space at the end of the name still there.
#[test]
fn a_directory_whose_name_ends_in_a_space_is_the_directory_named() {
    let root: PathBuf = fixture("pointer-file-space");
    // What:     the administrative directory a worktree add makes, under a name that ends in a space.
    // Why:      `git worktree add` replaces a space in the worktree's last path part with `-`
    //           (`sanitize_refname_component`, `worktree.c:495`),
    //           and `git init --separate-git-dir` writes the directory it is given as it is,
    //           so a space at the end is a name Git's writer can leave (measured 2026-11-30).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const admin = join(root, 'sep-git ');
    // mkdirSync(admin);
    // ```
    let admin: PathBuf = root.join("sep-git ");
    std::fs::create_dir(admin.as_path()).expect("a Git directory whose name ends in a space");
    assert_eq!(
        directory_named_by(root.as_path(), pointer_naming(admin.as_path()).as_slice()),
        Some(admin.clone()),
        "the space at the end of the name is part of the directory Git names"
    );
    remove(root.as_path());
}

/// A directory whose name ends in a tab is named with the tab,
/// because Git takes only carriage returns and line feeds off the end of the file.
#[test]
fn a_directory_whose_name_ends_in_a_tab_keeps_it() {
    let root: PathBuf = fixture("pointer-file-tab");
    let admin: PathBuf = root.join("sep-git\t");
    std::fs::create_dir(admin.as_path()).expect("a Git directory whose name ends in a tab");
    assert_eq!(
        directory_named_by(root.as_path(), pointer_naming(admin.as_path()).as_slice()),
        Some(admin.clone()),
        "a tab at the end of the name is part of the directory Git names"
    );
    remove(root.as_path());
}

/// Every carriage return and line feed at the file's end is taken,
/// in any order,
/// and nothing before them is.
#[test]
fn only_the_line_ends_at_the_files_end_are_taken() {
    let root: PathBuf = fixture("pointer-file-line-ends");
    let admin: PathBuf = root.join("sep-git ");
    std::fs::create_dir(admin.as_path()).expect("a Git directory whose name ends in a space");
    // What:     the same pointer written with a carriage return and a line feed after it, which a Windows tool leaves.
    // Why:      Git removes both bytes in any order,
    //           so the directory named is the same one the line-feed-only file names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crlf = Buffer.from(`gitdir: ${admin}\r\n`);
    // ```
    let crlf: Vec<u8> = format!("{PREFIX}{}\r\n", admin.display()).into_bytes();
    assert_eq!(
        directory_named_by(root.as_path(), crlf.as_slice()),
        Some(admin.clone()),
        "a carriage return and a line feed at the end are both taken, and the space before them stays"
    );
    // What:     the same pointer ended by two line feeds, which a second writer's copy leaves.
    // Why:      Git counts a run of them, not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoLines = Buffer.from(`gitdir: ${admin}\n\n`);
    // ```
    let two_lines: Vec<u8> = format!("{PREFIX}{}\n\n", admin.display()).into_bytes();
    assert_eq!(
        directory_named_by(root.as_path(), two_lines.as_slice()),
        Some(admin.clone()),
        "a run of line ends at the end is taken as far as it goes"
    );
    // What:     what the name holds once those bytes are gone.
    // Why:      the case is about the file's end alone, so this shows the name before it untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(namedBy(crlf)?.toString()).toBe(`${admin}`);
    // ```
    assert_eq!(
        the_bytes_it_names(crlf.as_slice()).map(<[u8]>::to_vec),
        Some(admin.display().to_string().into_bytes()),
        "no byte of the name itself is taken"
    );
    remove(root.as_path());
}

/// A name that holds a newline is the whole name,
/// because Git takes only the newlines at the file's end.
#[test]
fn a_name_that_holds_a_newline_is_whole() {
    let root: PathBuf = fixture("pointer-file-newline");
    let admin: PathBuf = root.join("sep-git-new\nline");
    std::fs::create_dir_all(admin.as_path()).expect("a Git directory whose name holds a newline");
    assert_eq!(
        directory_named_by(root.as_path(), pointer_naming(admin.as_path()).as_slice()),
        Some(admin.clone()),
        "the newline inside the name is part of the directory Git names"
    );
    remove(root.as_path());
}

/// A file Git refuses names no directory:
/// one without the opening bytes,
/// one whose opening bytes have no space after the colon,
/// one that names nothing,
/// and one whose first byte is a line feed.
#[test]
fn a_pointer_git_would_refuse_names_nothing() {
    let root: PathBuf = fixture("pointer-file-refusals");
    let admin: PathBuf = root.join("sep-git");
    std::fs::create_dir(admin.as_path()).expect("a Git directory");
    // What:     the four bytes of a file that does not open with `gitdir: `, `gitdir:` with no space among them.
    // Why:      Git refuses each of them with `READ_GITFILE_ERR_INVALID_FORMAT`,
    //           so a reader that guessed at a path would name a directory Git never uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = ['', 'gitdir:/elsewhere\n', 'gitdir:\n', `\ngitdir: /elsewhere\n`];
    // ```
    let no_opening_bytes: &[&str] = &[
        "",
        "gitdir:/elsewhere\n",
        "gitdir:\n",
        "\ngitdir: /elsewhere\n",
    ];
    for refused in no_opening_bytes {
        assert_eq!(
            directory_named_by(root.as_path(), refused.as_bytes()),
            None,
            "{refused:?} is no pointer Git reads"
        );
    }
    // What:     the file that opens with the eight bytes and names nothing after them.
    // Why:      Git answers `READ_GITFILE_ERR_NO_PATH` for it,
    //           where a reader that joined the empty name would name the worktree itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(directoryNamedBy(root, Buffer.from('gitdir: \n'))).toBeUndefined();
    // ```
    let names_nothing: Vec<u8> = format!("{PREFIX}{END_OF_LINE}").into_bytes();
    assert_eq!(
        directory_named_by(root.as_path(), names_nothing.as_slice()),
        None,
        "a file that names no path names no directory"
    );
    remove(root.as_path());
}

/// A relative name is resolved against the worktree that holds the file,
/// which is the directory Git resolves it against.
#[test]
fn a_relative_name_is_resolved_against_the_worktree_that_holds_the_file() {
    let root: PathBuf = fixture("pointer-file-relative");
    let admin: PathBuf = root.join("common/worktrees/topic ");
    std::fs::create_dir_all(admin.as_path()).expect("a Git directory whose name ends in a space");
    // What:     the pointer Git writes for a repository made with `--relative-paths`, which names the directory below
    //           the worktree rather than from the file system root.
    // Why:      Git prefixes such a name with the directory of the file (`read_gitfile_gently`, `setup.c:973`),
    //           so the answer is the worktree's own directory and never the reader's current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = Buffer.from('gitdir: common/worktrees/topic \n');
    // ```
    let relative: Vec<u8> = format!("{PREFIX}common/worktrees/topic {END_OF_LINE}").into_bytes();
    assert_eq!(
        directory_named_by(root.as_path(), relative.as_slice()),
        Some(admin.clone()),
        "a relative name is resolved against the worktree and keeps its space"
    );
    remove(root.as_path());
}

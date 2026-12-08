//! What:
//!  The shape a commit has when a policy corrects many files at once:
//!  every corrected file reaches the commit and the worktree,
//!  and the cost of the pass is not one Git program for each file.
//! Why:
//!  A final-newline pass corrected a thousand files and took 12,181 ms against real Git's 136 ms on 2026-11-16,
//!  because the pass started a `hash-object` and an `update-index` for every corrected file,
//!  and asked for each file's settled index entry in a start of its own
//!  (`doc/troubleshooting/cli-git-one-git-child-of-a-commit-takes-seconds.md`).
//!  A pass that writes its blobs and entries in one start each,
//!  and reads every settled entry in one listing,
//!  must still land exactly the tree real Git lands for the same corrected bytes,
//!  and must still install them into the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // 1,000 files without a final newline; commit; expect HEAD's tree == write-tree of the index; expect porcelain == ''
//! ```

use super::commit::{
    assert_nothing_left,
    git_text,
    keep_maintenance_in_the_foreground,
    remove_settled,
    run_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    repository,
    stderr_of,
};
use std::ffi::OsStr;
use std::path::PathBuf;

/// The count of the large pass:
///  the shape a policy corrects in one go in the reports of 2026-11-16.
/// Why:
///  It is the size at which a Git start per corrected file was measured,
///  so the same size keeps this control beside that measurement,
///  and one file is the ordinary pass the same control makes.
const MANY_FILES: usize = 1_000;

/// How many directories the corrected files are spread over.
const DIRECTORIES: usize = 10;

/// The repository-relative path of corrected file `number`.
fn corrected_file(number: usize) -> String {
    return format!("d{:02}/f{:04}.txt", number % DIRECTORIES, number);
}

/// A fixture repository holding `files` committed files,
/// with automatic maintenance kept in the foreground.
fn repository_of_files(
    fixture: &Fixture,
    files: usize,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    for number in 0..files {
        let file: PathBuf = repo.join(corrected_file(number));
        std::fs::create_dir_all(file.parent().expect("parent")).expect("directory");
        std::fs::write(file, format!("base {number}\n")).expect("file");
    }
    git(fixture, repo.as_path(), &["add", "--all"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// A commit of `files` files that lack their final newline lands the corrected tree,
/// leaves the worktree holding the corrected bytes,
/// and leaves nothing of the transaction behind.
fn a_correction_pass_of(
    fixture_name: &str,
    files: usize,
) {
    let fixture: Fixture = fixture(fixture_name);
    let repo: PathBuf = repository_of_files(&fixture, files);
    for number in 0..files {
        std::fs::write(repo.join(corrected_file(number)), format!("edit {number}"))
            .expect("edit without a newline");
    }
    git(&fixture, repo.as_path(), &["add", "--all"]);
    let landed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--quiet", "--message=corrected"],
    );
    assert_eq!(
        landed.code,
        Some(0),
        "a correction pass of {files} files: {}",
        stderr_of(&landed)
    );
    let landed_tree: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_string();
    let installed_tree: String = git_text(&fixture, repo.as_path(), &["write-tree"])
        .trim()
        .to_string();
    assert_eq!(
        landed_tree, installed_tree,
        "the commit lands the corrected tree the installed index holds"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        "",
        "the correction reaches the worktree and leaves nothing staged"
    );
    // The first file and the last are read back from the commit, so a tree that matched while the bytes did not cannot pass.
    let mut proven: Vec<usize> = vec![0];
    proven.push(files.saturating_sub(1));
    for number in proven {
        let shown: String = git_text(
            &fixture,
            repo.as_path(),
            &["show", format!("HEAD:{}", corrected_file(number)).as_str()],
        );
        assert!(
            shown.ends_with('\n'),
            "the committed file {} ends with a newline: {shown:?}",
            corrected_file(number)
        );
    }
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// One corrected file,
/// the ordinary case,
/// lands exactly as Git's own tree of the corrected index.
#[test]
fn a_correction_pass_of_one_file_lands_the_corrected_tree() {
    a_correction_pass_of("correction-pass-one", 1);
}

/// A thousand corrected files land exactly as Git's own tree of the corrected index,
/// within the bound a commit is given.
#[test]
fn a_correction_pass_of_a_thousand_files_lands_the_corrected_tree() {
    a_correction_pass_of("correction-pass-thousand", MANY_FILES);
}

//! What:
//!  The tree and the parent every commit shape of issue 6358 lands, held against real Git's own commit of the same
//!  change set,
//!  and the answer an ignore rule earns from the same command line.
//! Why:
//!  A round that takes Git starts and byte reads out of the preparation must not move what lands:
//! the commit the wrapper makes holds the same tree,
//!  on the same parent,
//!  as real Git's commit of the same change set,
//!  and a path an ignore rule covers is refused or taken exactly as before.
//!  The shapes are the issue's own:
//! a commit naming many changed files,
//!  one naming many new files,
//!  one whose files lose their final newline,
//!  and `git commit -a`.
//!  Each is measured at the size a control can afford,
//! and these sizes are this file's own, not the issue's:
//! what the issue's page measures at 20,000 paths is the same shape at a size where one control can hold it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commitThroughBoth('edits'); expect(wrapped.tree).toBe(direct.tree); expect(wrapped.parent).toBe(direct.parent);
//! ```

use super::commit::{
    assert_nothing_left,
    git_text,
    keep_maintenance_in_the_foreground,
    remove_settled,
    run_commit,
};
use super::support::{
    Fixture,
    fixture,
    git,
    native_git,
    porcelain,
    repository,
    stderr_of,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// How many tracked files the changed-files,
/// new-files and corrections shapes carry.
///  Each is large enough that the preparation meets several files and small enough that one control of the whole
///  binary target is quick,
/// which is the size this file can afford rather than the issue's own.
const MANY_FILES: usize = 24;

/// How many tracked files the `git commit -a` shape changes.
const ALL_FILES: usize = 16;

/// How many directories the files are spread over,
/// so a tree walk meets a real directory tree rather than one flat folder.
const DIRECTORIES: usize = 4;

/// The repository-relative path of file `number` of a fixture.
fn shaped_file(number: usize) -> String {
    return format!("d{:02}/f{:03}.txt", number % DIRECTORIES, number);
}

/// The repository-relative paths of the first `count` files.
fn shaped_paths(count: usize) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for number in 0..count {
        paths.push(shaped_file(number));
    }
    return paths;
}

/// The repository-relative paths of the `count` new files a shape adds.
fn new_paths(count: usize) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for number in 0..count {
        paths.push(format!("new{:03}.txt", number));
    }
    return paths;
}

/// What:
///  The words of a commit that names `paths`,
///  and the words of a `git commit -a`.
/// Why:
///  The two arms of a round must be given one change set,
///  so the difference between them is the route and never the change.
struct Shape {
    /// The words real Git's arm is given.
    direct: Vec<String>,
    /// The words the wrapper's arm is given,
    /// which differ only where the wrapper refuses a word real Git takes.
    wrapped: Vec<String>,
    /// How many tracked files the arm edits.
    edited: usize,
    /// How many files the arm adds and stages before its commit.
    added: usize,
    /// Whether the edited files are written without their final newline,
    /// which only the wrapper's arm meets.
    without_final_newline: bool,
}

impl Shape {
    /// The words of the direct arm as borrowed text.
    fn direct_words(&self) -> Vec<&str> {
        return self
            .direct
            .iter()
            .map(String::as_str)
            .collect();
    }

    /// The words of the wrapped arm as borrowed text.
    fn wrapped_words(&self) -> Vec<&str> {
        return self
            .wrapped
            .iter()
            .map(String::as_str)
            .collect();
    }

    /// Write this shape's change set into `repo` for one arm.
    ///  The corrections shape's direct arm is given the corrected bytes,
    /// because a file the wrapper corrects is the file real Git can only commit with its newline.
    fn prepare(
        &self,
        repo: &Path,
        direct: bool,
    ) {
        for number in 0..self.edited {
            let path: String = shaped_file(number);
            if self.without_final_newline && !direct {
                std::fs::write(repo.join(path.as_str()), format!("edit {number}"))
                    .expect("edit without a newline");
            } else {
                std::fs::write(repo.join(path.as_str()), format!("edit {number}\n")).expect("edit");
            }
        }
        for path in new_paths(self.added) {
            std::fs::write(repo.join(path.as_str()), format!("new {path}\n")).expect("new file");
        }
    }
}

/// What:
///  A repository holding `count` committed files,
/// with automatic maintenance kept in the foreground.
/// Why:
///  A detached repack under a control's own reads is the flakiness this keeps out,
///  as the correction pass's control does.
fn repository_of_files(
    fixture: &Fixture,
    count: usize,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    for path in shaped_paths(count) {
        let file: PathBuf = repo.join(path.as_str());
        std::fs::create_dir_all(file.parent().expect("parent")).expect("directory");
        std::fs::write(file, format!("base {path}\n")).expect("file");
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

/// The commit `repo`'s `HEAD` names,
/// as its own object name.
fn head_of(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(fixture, repo, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
}

/// The tree and the parent one arm's commit landed,
/// read from the commit itself.
fn landed_commit(
    fixture: &Fixture,
    repo: &Path,
) -> (String, String) {
    let tree: String = git_text(fixture, repo, &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_string();
    let parent: String = git_text(fixture, repo, &["rev-parse", "HEAD^"])
        .trim()
        .to_string();
    return (tree, parent);
}

/// Restore `repo` to its base commit,
/// removing everything a previous arm left untracked,
/// so the second arm starts from the tree the first one did.
fn restore(
    fixture: &Fixture,
    repo: &Path,
    base: &str,
) {
    git(fixture, repo, &["reset", "--hard", "--quiet", base]);
    git(fixture, repo, &["clean", "-ffdxq"]);
}

/// Stage the new files one shape adds,
/// as `native-perf` stages them before its timer.
fn stage_new_files(
    fixture: &Fixture,
    repo: &Path,
    count: usize,
) {
    let added: Vec<String> = new_paths(count);
    let mut words: Vec<&str> = vec!["add", "--"];
    words.extend(added.iter().map(String::as_str));
    git(fixture, repo, words.as_slice());
}

/// What:
///  One shape's proof:
///  the wrapper's commit and real Git's commit of the same change set land one tree on one parent,
///  and the wrapper's arm leaves no transaction behind.
/// Why:
///  Both arms start from the base commit restored whole,
///  so a difference between the trees is the route's and never the fixture's.
fn the_two_arms_land_one_tree(
    fixture_name: &str,
    shape: &Shape,
) {
    let fixture: Fixture = fixture(fixture_name);
    let repo: PathBuf = repository_of_files(&fixture, MANY_FILES);
    let base: String = head_of(&fixture, repo.as_path());
    shape.prepare(repo.as_path(), false);
    if shape.added > 0 {
        stage_new_files(&fixture, repo.as_path(), shape.added);
    }
    let wrapped = run_commit(&fixture, repo.as_path(), shape.wrapped_words().as_slice());
    assert_eq!(
        wrapped.code,
        Some(0),
        "{fixture_name}: the wrapper's arm committed: {}",
        stderr_of(&wrapped)
    );
    let (wrapped_tree, wrapped_parent): (String, String) = landed_commit(&fixture, repo.as_path());
    assert_eq!(
        wrapped_parent, base,
        "{fixture_name}: the wrapper's commit sits on the base"
    );
    if shape.without_final_newline {
        // The correction reaches the worktree, so a tree that matched while the bytes did not cannot pass.
        assert_eq!(
            porcelain(&fixture, repo.as_path()),
            "",
            "{fixture_name}: the correction reached the worktree and left nothing staged"
        );
    }
    restore(&fixture, repo.as_path(), base.as_str());
    shape.prepare(repo.as_path(), true);
    if shape.added > 0 {
        stage_new_files(&fixture, repo.as_path(), shape.added);
    }
    git(&fixture, repo.as_path(), shape.direct_words().as_slice());
    let (direct_tree, direct_parent): (String, String) = landed_commit(&fixture, repo.as_path());
    assert_eq!(
        direct_parent, base,
        "{fixture_name}: real Git's commit sits on the base"
    );
    assert_eq!(
        wrapped_tree, direct_tree,
        "{fixture_name}: the wrapper lands the tree real Git lands for the same change set"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  The shape of a commit that names every changed file of the repository.
/// Why:
///  It is the issue's own first shape,
///  and the one whose preparation asks Git the most questions at this size.
fn an_edit_shape() -> Shape {
    let mut words: Vec<String> = vec![
        String::from("commit"),
        String::from("--quiet"),
        String::from("--message=shape"),
        String::from("--"),
    ];
    words.extend(shaped_paths(MANY_FILES));
    return Shape {
        direct: words.clone(),
        wrapped: words,
        edited: MANY_FILES,
        added: 0,
        without_final_newline: false,
    };
}

/// What:
///  The shape of a commit that names every new file of the repository.
/// Why:
///  It is the issue's own second shape;
/// the new files are staged before the commit, as `native-perf` stages them.
fn a_new_files_shape() -> Shape {
    let mut words: Vec<String> = vec![
        String::from("commit"),
        String::from("--quiet"),
        String::from("--message=shape"),
        String::from("--"),
    ];
    words.extend(new_paths(MANY_FILES));
    return Shape {
        direct: words.clone(),
        wrapped: words,
        edited: 0,
        added: MANY_FILES,
        without_final_newline: false,
    };
}

/// What:
///  The shape of a commit whose named files lose their final newline.
/// Why:
///  It is the issue's own third shape,
/// and the wrapper corrects those bytes inside the commit it makes.
fn a_corrections_shape() -> Shape {
    let mut words: Vec<String> = vec![
        String::from("commit"),
        String::from("--quiet"),
        String::from("--message=shape"),
        String::from("--"),
    ];
    words.extend(shaped_paths(MANY_FILES));
    return Shape {
        direct: words.clone(),
        wrapped: words,
        edited: MANY_FILES,
        added: 0,
        without_final_newline: true,
    };
}

/// What:
///  The shape of a `git commit -a` over many changed files.
/// Why:
///  It is the issue's fourth shape;
/// the wrapper refuses `--all` unless the invocation opts out,
///  so its arm carries the opt-out and real Git's carries none.
fn an_all_shape() -> Shape {
    return Shape {
        direct: vec![
            String::from("commit"),
            String::from("--quiet"),
            String::from("--message=all-shape"),
            String::from("--all"),
        ],
        wrapped: vec![
            String::from("commit"),
            String::from("--quiet"),
            String::from("--no-enforce-only"),
            String::from("--message=all-shape"),
            String::from("--all"),
        ],
        edited: ALL_FILES,
        added: 0,
        without_final_newline: false,
    };
}

/// What:
///  A repository whose `*.log` files an ignore rule covers,
///  with one committed file beside them.
/// Why:
///  A path an ignore rule covers is what `git add` refuses while the index holds no entry at it,
///  and that refusal is the answer a commit must not change.
fn a_repository_with_an_ignore_rule(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), "*.log\n").expect("ignore file");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(fixture, repo.as_path(), &["add", ".gitignore", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// A commit that names a path an ignore rule covers and the index does not track is refused,
/// nothing of it is committed,
/// and real Git refuses the same command line.
#[test]
fn a_named_ignored_path_is_refused_and_nothing_is_committed() {
    let fixture: Fixture = fixture("shape-named-ignored-refused");
    let repo: PathBuf = a_repository_with_an_ignore_rule(&fixture);
    std::fs::write(repo.join("x.log"), "secret\n").expect("ignored file");
    let before: String = head_of(&fixture, repo.as_path());
    let refused = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignored", "x.log"],
    );
    assert_eq!(
        refused.code,
        Some(1),
        "the wrapper refused the named ignored path: {}",
        stderr_of(&refused)
    );
    let said: String = stderr_of(&refused);
    assert!(
        said.contains("named-path-ignored"),
        "the refusal names its own code: {said}"
    );
    let after: String = head_of(&fixture, repo.as_path());
    assert_eq!(before, after, "no commit was made");
    // Real Git refuses the same command line, which is what makes the refusal the answer rather than a wrapper rule.
    let direct = native_git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=ignored", "x.log"],
    );
    assert!(
        !direct.status.success(),
        "real Git refuses a named ignored path as well: {}",
        String::from_utf8_lossy(&direct.stderr)
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A path an ignore rule covers that the index tracks through a force-add is committed,
/// and lands the tree real Git lands for the same change set.
#[test]
fn a_named_ignored_path_the_index_tracks_is_committed_as_before() {
    let fixture: Fixture = fixture("shape-named-ignored-kept");
    let repo: PathBuf = a_repository_with_an_ignore_rule(&fixture);
    std::fs::write(repo.join("y.log"), "kept\n").expect("ignored file");
    git(&fixture, repo.as_path(), &["add", "--force", "y.log"]);
    let base: String = head_of(&fixture, repo.as_path());
    let wrapped = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=kept", "y.log"],
    );
    assert_eq!(
        wrapped.code,
        Some(0),
        "the wrapper took the tracked ignored path: {}",
        stderr_of(&wrapped)
    );
    let (wrapped_tree, _wrapped_parent): (String, String) = landed_commit(&fixture, repo.as_path());
    restore(&fixture, repo.as_path(), base.as_str());
    std::fs::write(repo.join("y.log"), "kept\n").expect("ignored file");
    git(&fixture, repo.as_path(), &["add", "--force", "y.log"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=kept", "y.log"],
    );
    let (direct_tree, direct_parent): (String, String) = landed_commit(&fixture, repo.as_path());
    assert_eq!(direct_parent, base, "real Git's commit sits on the base");
    assert_eq!(
        wrapped_tree, direct_tree,
        "the wrapper lands the tree real Git lands for the same tracked ignored path"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The issue's changed-files shape lands the same tree and parent as real Git's own commit of it.
#[test]
fn a_commit_naming_many_changed_files_lands_the_tree_real_git_lands() {
    the_two_arms_land_one_tree("shape-edits", &an_edit_shape());
}

/// The issue's new-files shape lands the same tree and parent as real Git's own commit of it.
#[test]
fn a_commit_naming_many_new_files_lands_the_tree_real_git_lands() {
    the_two_arms_land_one_tree("shape-new-files", &a_new_files_shape());
}

/// The issue's corrections shape lands the corrected tree,
/// on the same parent,
/// as real Git's own commit of the corrected bytes.
#[test]
fn a_commit_of_many_final_newline_corrections_lands_the_tree_real_git_lands() {
    the_two_arms_land_one_tree("shape-corrections", &a_corrections_shape());
}

/// The issue's `git commit -a` shape lands the same tree and parent as real Git's own commit of it.
#[test]
fn a_commit_all_of_many_changed_files_lands_the_tree_real_git_lands() {
    the_two_arms_land_one_tree("shape-commit-all", &an_all_shape());
}

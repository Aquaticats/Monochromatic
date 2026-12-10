//! What:
//! The tree and the parent every commit shape of issue 6358 lands,
//! held against real Git's own commit of the same change set,
//! and the answer an ignore rule earns from the same command line.
//! Why:
//! A round that takes Git starts and byte reads out of the preparation must not move what lands:
//! the commit the wrapper makes holds the same tree,
//! on the same parent,
//! as real Git's commit of the same change set,
//! and a path an ignore rule covers is refused or taken exactly as before.
//! The shapes are the issue's own:
//! a commit naming many changed files,
//! one naming many new files,
//! one whose files lose their final newline,
//! and `git commit -a`.
//! Each is measured at the size a control can afford,
//! and these sizes are this file's own,
//! not the issue's:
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
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::native_git;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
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
/// Each is large enough that the preparation meets several files and small enough that one control of the whole
/// binary target is quick,
/// which is the size this file can afford rather than the issue's own.
const MANY_FILES: usize = 24;

/// How many tracked files the `git commit -a` shape changes.
const ALL_FILES: usize = 16;

/// How many directories the files are spread over,
/// so a tree walk meets a real directory tree rather than one flat folder.
const DIRECTORIES: usize = 4;

/// The file the byte-order control commits before the paths it names.
/// Its name is one the new names sort among,
/// so a tree that holds the new names in their own right order and this one anywhere cannot pass.
const BASE_NAME: &str = "base.txt";

/// What:
/// The new paths the byte-order control stages and names,
/// in the order its command line spells them,
/// which is not the order Git writes them in.
/// Why:
/// The order of names on a command line is no part of what a commit may mean (issue 6931),
/// so the control spells them in the reverse of the index's own order,
/// once and by hand.
/// `a-b` and `a/x.txt` are the pair a reader orders wrongly by comparing the bare names:
/// Git sorts a directory as if its name ended with `/`,
/// and `/` sorts after `-`,
/// so the file `a-b` comes before the directory `a` in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_AS_THE_CONTROL_SPELLS_THEM = ['z/z.txt', 'a/x.txt', 'a-b'];
/// ```
const NAMES_AS_THE_CONTROL_SPELLS_THEM: &[&str] = &["z/z.txt", "a/x.txt", "a-b"];

/// What:
/// The paths the byte-order control's commit must hold,
/// each once,
/// in the order Git writes them:
/// the order the index itself keeps them in.
/// Why:
/// A tree whose entries stand in another order is one GitHub refuses on push,
/// and a path written twice in a tree is one Git reports as `treeNotSorted`,
/// so the control compares the whole listing and not a count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_IN_GITS_ORDER = ['a-b', 'a/x.txt', 'base.txt', 'z/z.txt'];
/// ```
const NAMES_IN_GITS_ORDER: &[&str] = &["a-b", "a/x.txt", "base.txt", "z/z.txt"];

/// The one new path the doubled-path control stages and names twice.
/// Its name sorts after `base.txt` and before `z/z.txt`,
/// so a tree that holds it once is one whose whole order the control can compare.
const TWICE_NAMED: &str = "twice.txt";

/// What:
/// The paths the doubled-path control's tree must hold,
/// each once,
/// in Git's own order.
/// Why:
/// A commit naming one path twice must land the same tree a commit naming it once lands,
/// and a tree holding it twice is one `git fsck` reports as `duplicateEntries`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_OF_THE_DOUBLED_PATH_TREE = [BASE_NAME, TWICE_NAMED];
/// ```
const NAMES_OF_THE_DOUBLED_PATH_TREE: &[&str] = &[BASE_NAME, TWICE_NAMED];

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
/// The words of a commit that names `paths`,
/// and the words of a `git commit -a`.
/// Why:
/// The two arms of a round must be given one change set,
/// so the difference between them is the route and never the change.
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
    /// How many of the edited files are written without their final newline,
    /// which only the wrapper's arm meets;
    /// the first this many of them,
    /// so a shape whose count is neither zero nor the whole edit is one the pass corrects only in part.
    corrected: usize,
}

impl Shape {
    /// The words of the direct arm as borrowed text.
    fn direct_words(&self) -> Vec<&str> {
        return self.direct.iter().map(String::as_str).collect();
    }

    /// The words of the wrapped arm as borrowed text.
    fn wrapped_words(&self) -> Vec<&str> {
        return self.wrapped.iter().map(String::as_str).collect();
    }

    /// Write this shape's change set into `repo` for one arm.
    /// The corrections shape's direct arm is given the corrected bytes,
    /// because a file the wrapper corrects is the file real Git can only commit with its newline.
    fn prepare(
        &self,
        repo: &Path,
        direct: bool,
    ) {
        for number in 0..self.edited {
            let path: String = shaped_file(number);
            if number < self.corrected && !direct {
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

    /// What:
    /// The repository-relative paths this shape's commit names.
    /// Why:
    /// The control of unchanged behaviour reads each named file's worktree bytes,
    /// and a `git commit -a` names the tracked paths it changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [...shapedPaths(edited), ...newPaths(added)]
    /// ```
    fn named(&self) -> Vec<String> {
        let mut paths: Vec<String> = shaped_paths(self.edited);
        paths.extend(new_paths(self.added));
        return paths;
    }
}

/// What:
/// A repository holding `count` committed files,
/// with automatic maintenance kept in the foreground.
/// Why:
/// A detached repack under a control's own reads is the flakiness this keeps out,
/// as the correction pass's control does.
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
/// One shape's proof:
/// the wrapper's commit and real Git's commit of the same change set land one tree on one parent,
/// and the wrapper's arm leaves no transaction behind.
/// Why:
/// Both arms start from the base commit restored whole,
/// so a difference between the trees is the route's and never the fixture's.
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
    if shape.corrected > 0 {
        // The correction reaches the worktree, so a tree that matched while the bytes did not cannot pass.
        assert_eq!(
            porcelain(&fixture, repo.as_path()),
            "",
            "{fixture_name}: the correction reached the worktree and left nothing staged"
        );
        the_index_and_the_worktree_hold_the_landed_tree(
            &fixture,
            repo.as_path(),
            shape.named().as_slice(),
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
/// The real index stages exactly the tree the commit landed,
/// and every named file's worktree bytes are the blob `HEAD` holds at it.
/// Why:
/// A staged entry left behind is work the person did not ask for,
/// and a worktree holding other bytes than the commit landed is a correction that reached only the commit.
/// `git diff --cached --name-only` reads the index against `HEAD` and `git diff --name-only` reads the worktree against
/// the index,
/// so the two empty answers say the real index stages exactly what landed and the worktree holds it.
/// Each named file's own bytes are compared with the blob the commit holds,
/// because two empty answers alone do not say the bytes are the corrected ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(gitText(['diff', '--cached', '--name-only'])).toBe(''); expect(gitText(['diff', '--name-only'])).toBe('');
/// for (const path of named) expect(readFile(path)).toEqual(nativeGit(['show', `HEAD:${path}`]).stdout);
/// ```
fn the_index_and_the_worktree_hold_the_landed_tree(
    fixture: &Fixture,
    repo: &Path,
    named: &[String],
) {
    let staged: String = git_text(fixture, repo, &["diff", "--cached", "--name-only"]);
    assert_eq!(
        staged.trim(),
        "",
        "the real index stages exactly the tree the commit landed: {staged}"
    );
    let unstaged: String = git_text(fixture, repo, &["diff", "--name-only"]);
    assert_eq!(
        unstaged.trim(),
        "",
        "the worktree holds the tree the real index stages: {unstaged}"
    );
    for path in named {
        let held: std::process::Output =
            native_git(fixture, repo, &["show", format!("HEAD:{path}").as_str()]);
        let worktree: Vec<u8> =
            std::fs::read(repo.join(path.as_str())).expect("the named file is in the worktree");
        assert_eq!(
            worktree, held.stdout,
            "{path}: the worktree holds the bytes the commit holds at it"
        );
    }
}

/// What:
/// The shape of a commit whose named files are only partly ones a policy corrects:
/// the first half lose their final newline and the wrapper corrects them,
/// and the rest are ordinary edits the pass leaves alone.
/// Why:
/// A round that stops `git add` from writing the entries the pass corrects must keep staging every path the pass left:
/// a shape where every named path is corrected cannot see a path dropped from the staging,
/// and a shape where none is cannot see a corrected path kept out of the pass.
fn a_mixed_corrections_shape() -> Shape {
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
        corrected: MANY_FILES / 2,
    };
}

/// What:
/// The shape of a commit that names every changed file of the repository.
/// Why:
/// It is the issue's own first shape,
/// and the one whose preparation asks Git the most questions at this size.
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
        corrected: 0,
    };
}

/// What:
/// The shape of a commit that names every new file of the repository.
/// Why:
/// It is the issue's own second shape;
/// the new files are staged before the commit,
/// as `native-perf` stages them.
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
        corrected: 0,
    };
}

/// What:
/// The shape of a commit whose named files lose their final newline.
/// Why:
/// It is the issue's own third shape,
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
        corrected: MANY_FILES,
    };
}

/// What:
/// The shape of a `git commit -a` over many changed files.
/// Why:
/// It is the issue's fourth shape;
/// the wrapper refuses `--all` unless the invocation opts out,
/// so its arm carries the opt-out and real Git's carries none.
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
        corrected: 0,
    };
}

/// What:
/// A repository whose `*.log` files an ignore rule covers,
/// with one committed file beside them.
/// Why:
/// A path an ignore rule covers is what `git add` refuses while the index holds no entry at it,
/// and that refusal is the answer a commit must not change.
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

/// A commit whose named files a policy corrects only in part lands the tree real Git lands,
/// leaves the real index staging exactly that tree,
/// and leaves every named file's worktree bytes equal to the blob `HEAD` holds at it.
#[test]
fn a_commit_of_a_mixed_selection_keeps_the_index_and_the_worktree_holding_the_landed_tree() {
    the_two_arms_land_one_tree("shape-mixed-corrections", &a_mixed_corrections_shape());
}

/// The issue's `git commit -a` shape lands the same tree and parent as real Git's own commit of it.
#[test]
fn a_commit_all_of_many_changed_files_lands_the_tree_real_git_lands() {
    the_two_arms_land_one_tree("shape-commit-all", &an_all_shape());
}

/// What:
/// A repository whose real index stages the control's new paths as additions,
/// each one added in the order the control spells them and not in Git's order.
/// Why:
/// Issue 6931 is met only when an `add` before the commit changes nothing about the tree,
/// so the additions are staged in the caller's own order and the commit names the same paths,
/// and the base commit is made first so the tree holds an entry the commit does not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepositoryStagingNewPathsOutOfOrder(fixture): string {
/// const repo = repository(fixture, 'repo');
/// write(join(repo, BASE_NAME), 'base\n'); git(fixture, repo, ['add', '--', BASE_NAME]);
/// git(fixture, repo, ['commit', '--quiet', '--message=base']);
/// for (const name of NAMES_AS_THE_CONTROL_SPELLS_THEM) write(join(repo, name), `new ${name}\n`);
/// git(fixture, repo, ['add', '--', ...NAMES_AS_THE_CONTROL_SPELLS_THEM]);
/// return repo;
/// }
/// ```
fn a_repository_staging_new_paths_out_of_byte_order(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(BASE_NAME), "base\n").expect("base file");
    git(fixture, repo.as_path(), &["add", "--", BASE_NAME]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    for name in NAMES_AS_THE_CONTROL_SPELLS_THEM {
        let file: PathBuf = repo.join(name);
        // A path below a folder the fixture has not made yet is one `write` cannot create, so the folder is made first.
        std::fs::create_dir_all(file.parent().expect("the path's folder")).expect("directory");
        std::fs::write(file, format!("new {name}\n")).expect("new file");
    }
    let mut words: Vec<&str> = vec!["add", "--"];
    words.extend_from_slice(NAMES_AS_THE_CONTROL_SPELLS_THEM);
    git(fixture, repo.as_path(), words.as_slice());
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// What:
/// The paths the commit `repo`'s `HEAD` landed,
/// in Git's own order,
/// once `git fsck --strict` has accepted the tree.
/// Why:
/// A tree Git reports on is one GitHub refuses on push,
/// so one read answers both questions the control asks,
/// and a failure that is about the order shows the whole tree beside Git's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsOfTheAcceptedTree(fixture, repo): string[] {
/// const fsck = nativeGit(fixture, repo, ['fsck', '--strict', '--no-dangling']);
/// const listing = gitText(fixture, repo, ['ls-tree', '-r', '--name-only', 'HEAD']);
/// assert(fsck.status === 0 && fsck.stdout === '' && fsck.stderr === '', `${fsck.stderr}${listing}`);
/// return listing.trim().split('\n');
/// }
/// ```
fn the_paths_of_the_accepted_tree(
    fixture: &Fixture,
    repo: &Path,
) -> Vec<String> {
    let fsck = native_git(fixture, repo, &["fsck", "--strict", "--no-dangling"]);
    let listing: String = git_text(fixture, repo, &["ls-tree", "-r", "--name-only", "HEAD"]);
    // What: the tree the commit landed, as one line, so a failure that is about the order shows it.
    // Why:  `fsck`'s own line names the tree object and nothing of the entries that stand wrongly in it.
    let held: String = listing.trim().replace('\n', " ");
    assert!(
        fsck.status.success() && fsck.stdout.is_empty() && fsck.stderr.is_empty(),
        "git fsck --strict accepts the tree the commit landed: status {:?}, stdout {}, stderr {}, tree {held}",
        fsck.status.code(),
        String::from_utf8_lossy(&fsck.stdout),
        String::from_utf8_lossy(&fsck.stderr)
    );
    return listing.lines().map(str::to_string).collect();
}

/// What:
/// The one setting that makes the wrapper hand a commit to Git,
/// written into the repository at `repo`.
/// Why:
/// The defect this file controls is in the private index the commit is made through,
/// so a control reaches it only on the route where Git builds the commit:
/// the route a signed commit takes
/// (`config_needs_native` in `the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_prepare_changes_config_and_pathspec_steps.rs`),
/// which is every commit of a workstation whose configuration signs.
/// A fixture holds no signing key,
/// so the control names another key of that same list,
/// and one that changes no byte of a commit whose message came on the command line.
/// A commit of named paths whose message is embedded takes the other route,
/// where the service builds it with `git fast-import` and the tree holds Git's order whatever the carry holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommitGitBuilds(fixture, repo) { git(fixture, repo, ['config', 'commit.verbose', 'true']); }
/// ```
fn a_commit_git_builds(
    fixture: &Fixture,
    repo: &Path,
) {
    git(fixture, repo, &["config", "commit.verbose", "true"]);
}

/// A named-path commit of staged additions spelled out of Git's order lands a tree Git accepts and lists:
/// `git fsck --strict` reports nothing,
/// and every path stands in the tree once,
/// in Git's own order.
#[test]
fn a_named_path_commit_of_staged_additions_out_of_byte_order_lands_a_sorted_tree_of_one_name_each()
{
    let fixture: Fixture = fixture("shape-byte-order");
    let repo: PathBuf = a_repository_staging_new_paths_out_of_byte_order(&fixture);
    a_commit_git_builds(&fixture, repo.as_path());
    // The real index is the order a tree must hold: Git keeps it sorted by the path's own bytes, and a commit naming the
    //  same paths in another order may not change that.
    let staged: String = git_text(&fixture, repo.as_path(), &["ls-files"]);
    assert_eq!(
        staged.lines().collect::<Vec<&str>>(),
        NAMES_IN_GITS_ORDER,
        "the real index stages the control's paths in Git's own order"
    );
    let mut words: Vec<&str> = vec![
        "commit",
        "--quiet",
        "--message=names-out-of-byte-order",
        "--",
    ];
    words.extend_from_slice(NAMES_AS_THE_CONTROL_SPELLS_THEM);
    let landed = run_commit(&fixture, repo.as_path(), words.as_slice());
    assert_eq!(
        landed.code,
        Some(0),
        "the wrapper committed the paths its command line named: {}",
        stderr_of(&landed)
    );
    assert_eq!(
        the_paths_of_the_accepted_tree(&fixture, repo.as_path()),
        NAMES_IN_GITS_ORDER,
        "the tree holds every named path once, in Git's own order"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A named-path commit that spells one path twice lands a tree Git accepts,
/// holding that path once.
#[test]
fn a_named_path_commit_naming_one_path_twice_lands_that_path_once() {
    let fixture: Fixture = fixture("shape-doubled-path");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    a_commit_git_builds(&fixture, repo.as_path());
    std::fs::write(repo.join(BASE_NAME), "base\n").expect("base file");
    git(&fixture, repo.as_path(), &["add", "--", BASE_NAME]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(repo.join(TWICE_NAMED), "twice\n").expect("twice file");
    git(&fixture, repo.as_path(), &["add", "--", TWICE_NAMED]);
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    let landed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=names-one-path-twice",
            "--",
            TWICE_NAMED,
            TWICE_NAMED,
        ],
    );
    assert_eq!(
        landed.code,
        Some(0),
        "the wrapper committed the path its command line named twice: {}",
        stderr_of(&landed)
    );
    assert_eq!(
        the_paths_of_the_accepted_tree(&fixture, repo.as_path()),
        NAMES_OF_THE_DOUBLED_PATH_TREE,
        "the tree holds the path the command line named twice, once"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A commit whose named files a policy corrects leaves a pack file in the object store,
///  and `git fsck --no-dangling` accepts the repository it left.
/// Why:
///  The corrected entries are staged from bytes this process read,
///  and the blobs those entries named at first are written into one pack so that `git write-tree` finds them.
///  A pack Git cannot verify is a store it refuses later,
///  so this holds the whole object store to Git's own check
///  rather than to the commit's exit status.
///  `--no-dangling` keeps the check to the reachability of what the commit and the pack hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fsck.status).toBe(0); expect(fsck.stdout.trim()).toBe(''); expect(packIndexes(repo).length).toBeGreaterThan(0);
/// ```
#[test]
fn a_correcting_commit_leaves_a_pack_that_git_fsck_accepts() {
    let fixture: Fixture = fixture("shape-pack-fsck");
    let repo: PathBuf = repository_of_files(&fixture, MANY_FILES);
    for path in shaped_paths(MANY_FILES) {
        let file: PathBuf = repo.join(path.as_str());
        std::fs::write(file, format!("edit {path}")).expect("edit without a newline");
    }
    let landed = run_commit(
        &fixture,
        repo.as_path(),
        a_corrections_shape().wrapped_words().as_slice(),
    );
    assert_eq!(
        landed.code,
        Some(0),
        "the wrapper committed the corrected files: {}",
        stderr_of(&landed)
    );
    // What: the pack files the commit's own staging wrote into this repository's object store.
    // Why:  the entries are only valid because those blobs exist, so a commit that landed without one did not take
    //  this route at all and the check would say nothing.
    let pack_folder: PathBuf = repo.join(".git").join("objects").join("pack");
    let packs: Vec<String> = std::fs::read_dir(pack_folder.as_path())
        .expect("the pack folder exists")
        .map(|entry| {
            return entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .filter(|name| return name.ends_with(".idx"))
        .collect();
    assert!(
        !packs.is_empty(),
        "the commit left a pack index in {}",
        pack_folder.display()
    );
    let fsck: std::process::Output =
        native_git(&fixture, repo.as_path(), &["fsck", "--no-dangling"]);
    assert!(
        fsck.status.success(),
        "git fsck --no-dangling accepts the store: status {:?}, stdout {}, stderr {}",
        fsck.status.code(),
        String::from_utf8_lossy(&fsck.stdout),
        String::from_utf8_lossy(&fsck.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&fsck.stdout).trim(),
        "",
        "git fsck reports nothing about the store"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A correcting commit in a SHA-256 repository lands,
///  and `git fsck --no-dangling` accepts the pack it left.
/// Why:
///  The pack's object names and its own checksum take the repository's object format,
///  so a repository whose names are 32 bytes is the case that tells a writer which hardcoded one format from one that
///  read it:
///  every name in such a pack is wrong,
///  and Git refuses the store.
///  The staging asks the layout for the format it found,
///  and this is the control that holds it to that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = initWith('--object-format=sha256'); expect(catFileE(name)).toBe(0); expect(fsck.status).toBe(0);
/// ```
#[test]
fn a_correcting_commit_in_a_sha256_repository_leaves_a_pack_git_accepts() {
    let fixture: Fixture = fixture("shape-sha256-pack");
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        &fixture,
        repo.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--object-format=sha256",
        ],
    );
    let format: String = git_text(
        &fixture,
        repo.as_path(),
        &["rev-parse", "--show-object-format"],
    );
    assert_eq!(
        format.trim(),
        "sha256",
        "the fixture holds a SHA-256 repository"
    );
    std::fs::write(repo.join("a.txt"), b"base\n").expect("base a");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base", "--", "a.txt"],
    );
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    // The bytes a pass corrects: no final newline, and nothing staged them.
    std::fs::write(repo.join("a.txt"), b"one").expect("edit without a newline");
    let landed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=corrected", "--", "a.txt"],
    );
    assert_eq!(
        landed.code,
        Some(0),
        "the wrapper committed in a SHA-256 repository: {}",
        stderr_of(&landed)
    );
    let held: String = git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]);
    assert_eq!(held, "one\n", "the commit holds the corrected bytes");
    let fsck: std::process::Output =
        native_git(&fixture, repo.as_path(), &["fsck", "--no-dangling"]);
    assert!(
        fsck.status.success(),
        "git fsck --no-dangling accepts the SHA-256 store: status {:?}, stdout {}, stderr {}",
        fsck.status.code(),
        String::from_utf8_lossy(&fsck.stdout),
        String::from_utf8_lossy(&fsck.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&fsck.stdout).trim(),
        "",
        "git fsck reports nothing about the SHA-256 store"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

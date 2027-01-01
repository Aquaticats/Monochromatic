//! What:
//!  The marks-the-index-hides fact read against repositories real Git holds:
//!  an edit behind `--assume-unchanged`,
//!  an edit behind `--skip-worktree`,
//!  a link whose target changed,
//!  a file Git's own line-ending rules leave equal to its entry,
//!  a path whose file is not in the worktree,
//!  and a listing Git never answered.
//! Why:
//!  `git status` says nothing about any of these entries,
//!  so this reading is the whole evidence a refusal of them rests on,
//!  and each arm is a state a person reaches with `git update-index --assume-unchanged` or `--skip-worktree`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(changesTheIndexMarksHide(git, { assumeUnchanged: true, skipWorktree: false }).assumeUnchanged).toEqual(['f.txt']);
//! ```

/// The reading under test,
///  and the two marks a form writes over.
use super::{
    MarksTheFormWritesOver,
    index_work_no_status_names,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
    fixture,
    git,
};
/// The provider,
/// built on a fixture repository.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{
    GitFacts,
    git_facts,
};
/// The answer's shape.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    HiddenChanges,
    WorkNoStatusNames,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// A disposable repository,
/// its real Git and its removal.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The marks of a form that writes worktree files over the index.
const ASSUME_ONLY: MarksTheFormWritesOver = MarksTheFormWritesOver {
    assume_unchanged: true,
    skip_worktree: false,
};

/// The marks of a form that also names the entries the index marks skip-worktree.
const BOTH: MarksTheFormWritesOver = MarksTheFormWritesOver {
    assume_unchanged: true,
    skip_worktree: true,
};

/// An answer that names no change and no submodule at all.
fn nothing() -> WorkNoStatusNames {
    return WorkNoStatusNames {
        hidden: HiddenChanges {
            assume_unchanged: Vec::<String>::new(),
            skip_worktree: Vec::<String>::new(),
        },
        submodules: Vec::<String>::new(),
    };
}

/// An answer that names one path behind an assume-unchanged mark and no submodule.
fn one(path: &str) -> WorkNoStatusNames {
    let mut answer: WorkNoStatusNames = nothing();
    answer.hidden.assume_unchanged.push(String::from(path));
    return answer;
}

/// An answer that names one path behind a skip-worktree mark and no submodule.
fn one_skip_worktree(path: &str) -> WorkNoStatusNames {
    let mut answer: WorkNoStatusNames = nothing();
    answer.hidden.skip_worktree.push(String::from(path));
    return answer;
}

/// An answer that names the submodule paths of a repository and no change.
fn submodules(paths: &[&str]) -> WorkNoStatusNames {
    let mut answer: WorkNoStatusNames = nothing();
    for path in paths {
        answer.submodules.push(String::from(*path));
    }
    return answer;
}

/// The provider whose one global option names `repo`,
///  so Git answers for that repository and not for this process's directory.
fn facts_for(repo: &Path) -> GitFacts {
    let global: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_os_string()];
    return git_facts(Path::new(REAL_GIT), global.as_slice(), &[]);
}

/// What:
///  A repository whose one tracked file holds `base\n`.
///  The fixture directory comes back beside it,
///  because the control removes the whole fixture.
/// Why:
///   Every arm starts from the same state,
///  and a fixture folder per control is the crate's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, repo] = aRepositoryWithOneFile('behind-a-mark');
/// ```
fn a_repository_with_one_file(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("f.txt"), b"base\n").expect("the tracked file");
    std::fs::set_permissions(repo.join("f.txt"), std::fs::Permissions::from_mode(0o644))
        .expect("the tracked file's mode");
    git(repo.as_path(), &["add", "--", "f.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    return (root, repo);
}

/// What:
///  Write a same-length edit over `f.txt` and put the modification time back.
/// Why:
///   The state is the one a run of 2026-11-15 built,
///  and a reading that trusted the time would call it clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saved = statSync(path).mtime; writeFileSync(path, 'evil\n'); utimesSync(path, saved, saved);
/// ```
fn an_edit_of_the_same_length_with_its_time_put_back(repo: &Path) {
    let path: PathBuf = repo.join("f.txt");
    let before: std::fs::Metadata = std::fs::metadata(path.as_path()).expect("the tracked file");
    let saved: std::time::SystemTime = before.modified().expect("its modification time");
    std::fs::write(path.as_path(), b"evil\n").expect("the person's edit");
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the file");
    file.set_times(std::fs::FileTimes::new().set_modified(saved))
        .expect("the time put back");
}

/// What:
///  An edit behind `--assume-unchanged` is named,
///  the same edit with no mark is not,
///  and an unmodified marked entry is not either.
/// Why:
///   `git status --porcelain=v1 --untracked-files=no` prints nothing in the marked state
///  (which this control asserts),
///  so this reading is the only one that sees the person's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(changesTheIndexMarksHide(git, ASSUME_ONLY).assumeUnchanged).toEqual(['f.txt']);
/// ```
#[test]
fn an_edit_behind_a_mark_is_named_and_the_same_edit_unmarked_is_not() {
    let (root, repo): (PathBuf, PathBuf) = a_repository_with_one_file("behind-a-mark");
    git(
        repo.as_path(),
        &["update-index", "--assume-unchanged", "--", "f.txt"],
    );
    an_edit_of_the_same_length_with_its_time_put_back(repo.as_path());
    let status: std::process::Output = git(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=no"],
    );
    assert!(
        status.stdout.is_empty(),
        "the status hides the edit: {}",
        String::from_utf8_lossy(status.stdout.as_slice())
    );
    let mut marked: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut marked, ASSUME_ONLY).expect("the marks read"),
        one("f.txt")
    );
    // A mark whose entry still holds the index's bytes is no change at all.
    std::fs::write(repo.join("f.txt"), b"base\n").expect("the entry's own bytes");
    let mut unmodified: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut unmodified, ASSUME_ONLY).expect("the marks read"),
        nothing()
    );
    // The same bytes with no mark are what `git status` lists, so no reading of the marks names them.
    git(
        repo.as_path(),
        &["update-index", "--no-assume-unchanged", "--", "f.txt"],
    );
    an_edit_of_the_same_length_with_its_time_put_back(repo.as_path());
    let mut unmarked: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut unmarked, ASSUME_ONLY).expect("the marks read"),
        nothing()
    );
    remove(root.as_path());
}

/// What:
///  A change of the executable bit alone behind either mark is named,
///  a permission bit Git does not track is not,
///  and a file the index records as executable whose worktree copy is not is named too.
/// Why:
///  `git hash-object` reads the bytes alone,
///  so the guard called a marked file with the person's executable bit clean,
///  while a forced checkout set the bit back to the index's mode and said nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(changesTheIndexMarksHide(git, ASSUME_ONLY).assumeUnchanged).toEqual(['f.txt']);
/// ```
#[test]
fn an_executable_bit_change_behind_either_mark_is_named() {
    let (root, repo): (PathBuf, PathBuf) = a_repository_with_one_file("behind-a-mark-mode");
    git(repo.as_path(), &["config", "core.filemode", "true"]);
    let path: PathBuf = repo.join("f.txt");
    git(
        repo.as_path(),
        &["update-index", "--assume-unchanged", "--", "f.txt"],
    );
    // The owner's execute bit is the one Git records; a group execute bit alone is no change.
    std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the person's executable bit");
    let status: std::process::Output = git(
        repo.as_path(),
        &["status", "--porcelain=v1", "--untracked-files=no"],
    );
    assert!(
        status.stdout.is_empty(),
        "the status hides the mode change: {}",
        String::from_utf8_lossy(status.stdout.as_slice())
    );
    let mut assumed: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut assumed, ASSUME_ONLY).expect("the marks read"),
        one("f.txt")
    );
    std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o654))
        .expect("a group execute bit alone");
    let mut group_only: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut group_only, ASSUME_ONLY).expect("the marks read"),
        nothing()
    );
    // The index holds the executable bit and the worktree copy lost it.
    git(
        repo.as_path(),
        &["update-index", "--chmod=+x", "--", "f.txt"],
    );
    git(
        repo.as_path(),
        &["update-index", "--assume-unchanged", "--", "f.txt"],
    );
    std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("the lost executable bit");
    let mut lost: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut lost, ASSUME_ONLY).expect("the marks read"),
        one("f.txt")
    );
    // The same change behind a skip-worktree mark is named for a form that writes such entries.
    git(
        repo.as_path(),
        &["update-index", "--chmod=-x", "--", "f.txt"],
    );
    git(
        repo.as_path(),
        &["update-index", "--no-assume-unchanged", "--", "f.txt"],
    );
    git(
        repo.as_path(),
        &["update-index", "--skip-worktree", "--", "f.txt"],
    );
    std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the person's executable bit");
    let mut skipped: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut skipped, BOTH).expect("the marks read"),
        one_skip_worktree("f.txt")
    );
    // A repository whose core.filemode is false records no executable bit, so no mode change is named.
    git(repo.as_path(), &["config", "core.filemode", "false"]);
    let mut unrecorded: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut unrecorded, BOTH).expect("the marks read"),
        nothing()
    );
    remove(root.as_path());
}

/// What:
///  An edit behind `--skip-worktree` is named when the form writes those entries,
///  and a skip-worktree entry whose file is not in the worktree is named by no form.
/// Why:
///   Only the spellings that name skip-worktree entries write them,
///  and a sparse checkout's entries outside the cone are exactly the case where the file is absent:
///  nothing of the person's stands there to lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(changesTheIndexMarksHide(git, BOTH).skipWorktree).toEqual(['f.txt']);
/// ```
#[test]
fn a_skip_worktree_entry_is_named_only_for_a_form_that_writes_it_and_only_while_its_file_stands() {
    let (root, repo): (PathBuf, PathBuf) =
        a_repository_with_one_file("behind-a-skip-worktree-mark");
    git(
        repo.as_path(),
        &["update-index", "--skip-worktree", "--", "f.txt"],
    );
    an_edit_of_the_same_length_with_its_time_put_back(repo.as_path());
    // A form that writes no skip-worktree entry is not told about this one.
    let mut other: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut other, ASSUME_ONLY).expect("the marks read"),
        nothing()
    );
    let mut naming: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut naming, BOTH).expect("the marks read"),
        one_skip_worktree("f.txt")
    );
    // The file a sparse checkout leaves outside its cone holds nothing.
    std::fs::remove_file(repo.join("f.txt")).expect("the file goes");
    let mut sparse: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut sparse, BOTH).expect("the marks read"),
        nothing()
    );
    remove(root.as_path());
}

/// What:
///  A link whose target text changed behind a mark is named,
///  and a file whose line endings a smudge rule changed is not,
///  because Git's own conversion leaves it equal to its entry.
/// Why:
///   `git hash-object` follows a link,
///  so a link's object is read whole instead,
///  and a conversion is exactly what makes the bytes of the worktree differ from the object
///  while the entry is unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(changesTheIndexMarksHide(git, ASSUME_ONLY).assumeUnchanged).toEqual(['target-link']);
/// ```
#[test]
fn a_link_is_compared_by_its_target_and_a_converted_file_is_left_equal() {
    let (root, repo): (PathBuf, PathBuf) = a_repository_with_one_file("behind-a-mark-links");
    std::fs::write(repo.join("crlf.txt"), b"one\ntwo\n").expect("the tracked file");
    std::fs::write(repo.join(".gitattributes"), b"* text=auto\n").expect("the attribute");
    git(repo.as_path(), &["add", "--", "crlf.txt", ".gitattributes"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=attributes"],
    );
    std::os::unix::fs::symlink("f.txt", repo.join("target-link")).expect("the link");
    git(repo.as_path(), &["add", "--", "target-link"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=link"]);
    git(
        repo.as_path(),
        &[
            "update-index",
            "--assume-unchanged",
            "--",
            "target-link",
            "crlf.txt",
        ],
    );
    // The worktree's copy of the converted file holds the smudged line endings, as a checkout writes them.
    std::fs::write(repo.join("crlf.txt"), b"one\r\ntwo\r\n").expect("the smudged copy");
    let mut converted: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut converted, ASSUME_ONLY).expect("the marks read"),
        nothing(),
        "the conversion leaves the file equal to its entry"
    );
    // A link whose target text changed is a change, and its own object still holds the old text.
    std::fs::remove_file(repo.join("target-link")).expect("the old link goes");
    std::os::unix::fs::symlink("crlf.txt", repo.join("target-link")).expect("the new link");
    let mut relinked: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut relinked, ASSUME_ONLY).expect("the marks read"),
        one("target-link")
    );
    remove(root.as_path());
}

/// What:
///  The same listing names the paths the repository records as submodules,
///  so the recursive form's question has them without a second Git start.
/// Why:
///  One listing of the index answers both questions,
///  and a submodule's path is what the next question asks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(indexWorkNoStatusNames(git, ASSUME_ONLY).submodules).toEqual(['sub']);
/// ```
#[test]
fn the_same_listing_names_the_submodules_the_repository_records() {
    let (root, repo): (PathBuf, PathBuf) = a_repository_with_one_file("behind-a-mark-submodule");
    let library: PathBuf = repository(root.as_path(), "library");
    std::fs::write(library.join("s.txt"), b"one\n").expect("the library's file");
    git(library.as_path(), &["add", "--", "s.txt"]);
    git(library.as_path(), &["commit", "--quiet", "--message=one"]);
    git(
        repo.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("a text path"),
            "sub",
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    let mut facts: GitFacts = facts_for(repo.as_path());
    assert_eq!(
        index_work_no_status_names(&mut facts, ASSUME_ONLY).expect("the listing reads"),
        submodules(&["sub"])
    );
    remove(root.as_path());
}

/// What:
///  A repository Git cannot read the index of is a failure,
///  never an answer that nothing is hidden.
/// Why:
///  A refusal that read a failed question as "nothing stands there" would let the form write over the work
///  the question was about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => changesTheIndexMarksHide(notARepository, ASSUME_ONLY)).toThrow();
/// ```
#[test]
fn a_listing_git_never_answered_is_a_failure() {
    let root: PathBuf = fixture("behind-a-mark-no-repository");
    let directory: PathBuf = root.join("plain");
    std::fs::create_dir(directory.as_path()).expect("a plain folder");
    let mut facts: GitFacts = facts_for(directory.as_path());
    assert!(
        index_work_no_status_names(&mut facts, ASSUME_ONLY).is_err(),
        "a folder that is no repository answers with a failure"
    );
    remove(root.as_path());
}

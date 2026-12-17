//! What:
//!  The endings a merge meets beside another merge at work in one checkout,
//!  run through the built executable in a throwaway repository:
//!  a saved merge left alone while another merge still holds the install mark,
//!  and `git merge --abort` that keeps an edit on a path the merge never changed.
//! Why:
//!  Issue 6993:
//!  a command run beside a merge that is installing its result must not settle the merge saved
//!  on a side ref as though the working merge had been interrupted,
//!  and `git merge --abort` must undo its own merge while leaving other writers' edits
//!  on paths the merge did not touch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = holdAt('merge-intent'); const saved = await merged(['merge','two'], {CLI_GIT_TEST_ONLY_MERGE_INSTALL_CEILING_MS:'1200'});
//! const status = await wrapped(['status','--porcelain=v1']);
//! expect(status.stderr).not.toContain('interrupted'); expect(head()).toBe(before);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::merge_at_once_index::{
    INSTALL_CEILING_MILLIS,
    INSTALL_CEILING_VARIABLE,
    both_folders_are_present,
    finish_merge,
    installing_mark,
    spawn_to_logs,
    two_branches,
    wait_until_file,
};
use super::merge_isolation::records_in;
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};

/// What:
///  A command run beside a merge that still holds the install mark leaves the saved merge alone,
///  says nothing of an interrupted merge,
///  and the saved merge lands after the working merge ends.
/// Why:
///  The merge that is installing owns the checkout until it ends;
///  settling a saved merge while it runs would install a second merge under it and call a working merge interrupted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = holdAt('merge-intent'); const saved = await merged(['merge','two'], ceiling);
/// const status = await wrapped(['status','--porcelain=v1']);
/// expect(status.code).toBe(0); expect(status.stderr).not.toContain('interrupted');
/// expect(records()).toHaveLength(2); expect(head()).toBe(before);
/// release(first); await wrapped(['status']); expect(await writeTree(repo)).toEqual(await headTree(repo));
/// ```
#[test]
fn a_command_beside_an_installing_merge_leaves_the_saved_merge_alone() {
    let fixture: Fixture = fixture("merge-live-install-recovery");
    let repo: PathBuf = two_branches(&fixture, "repo");
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    let first_err: PathBuf = markers.join("first.stderr.log");
    let first_out: PathBuf = markers.join("first.stdout.log");
    let mut first: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge one", "one"],
    );
    first.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    let first_child: Child = spawn_to_logs(&mut first, first_out.as_path(), first_err.as_path());
    wait_until_file(
        markers.join("merge-intent.reached").as_path(),
        "the first merge's intent pause",
    );
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let mut second: Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--message=test: merge two", "two"],
    );
    second.env(INSTALL_CEILING_VARIABLE, INSTALL_CEILING_MILLIS);
    let saved: Observed = observe(&mut second, b"");
    let saved_said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the saved merge exits 0: {saved_said}");
    assert!(
        saved_said.contains("saved on refs/cli-git/kept/"),
        "the second merge is saved beside the install: {saved_said}"
    );
    let third: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    let third_said: String = String::from_utf8_lossy(third.stderr.as_slice()).into_owned();
    assert_eq!(third.code, Some(0), "the third command runs: {third_said}");
    assert!(
        !third_said.contains("interrupted") && !third_said.contains("not finished"),
        "a merge at work is never called interrupted: {third_said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        before,
        "the installing merge's branch has not moved yet"
    );
    assert!(
        !repo.join("two").exists(),
        "nothing of the saved merge is in the checkout while the other merge installs"
    );
    assert!(
        installing_mark(repo.as_path()).exists(),
        "the install mark still belongs to the merge at work"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        )
        .len(),
        2,
        "both records stand: the installing merge's and the saved merge's"
    );
    std::fs::write(markers.join("merge-intent.release"), b"").expect("the release");
    let _first_said: String = finish_merge(first_child, first_err.as_path(), "the first merge");
    let later: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    let later_said: String = String::from_utf8_lossy(later.stderr.as_slice()).into_owned();
    assert_eq!(
        later.code,
        Some(0),
        "the next command lands the saved merge: {later_said}"
    );
    let index_tree: String = git_text(&fixture, repo.as_path(), &["write-tree"])
        .trim()
        .to_owned();
    let head_tree: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_owned();
    assert_eq!(
        index_tree, head_tree,
        "the index equals the branch: {later_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "2",
        "both merges are in the branch"
    );
    both_folders_are_present(repo.as_path());
    assert!(
        !installing_mark(repo.as_path()).exists(),
        "the install mark is gone"
    );
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "no merge record is left"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"]
        ),
        "",
        "the side ref went when the merge landed"
    );
    remove_settled(&fixture);
}

/// A repository whose `main` and `feature` conflict in `a.txt` and change `b.txt`,
/// with an uninvolved `doc.txt` both sides share.
fn conflicting_branches(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("a.txt"), b"base a\n").expect("a.txt");
    std::fs::write(repo.join("b.txt"), b"base b\n").expect("b.txt");
    std::fs::write(repo.join("doc.txt"), b"base doc\n").expect("doc.txt");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "b.txt", "doc.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("a.txt"), b"feature a\n").expect("a.txt");
    std::fs::write(repo.join("b.txt"), b"feature b\n").expect("b.txt");
    git(fixture, repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature work"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main a\n").expect("a.txt");
    git(fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main work"],
    );
    return repo;
}

/// A checked-out linked worktree of `repo` at its `main`,
/// where the decision leaves a conflict open as Git leaves it.
fn linked_checkout(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
) -> PathBuf {
    let work: PathBuf = fixture.root.join(name);
    git(
        fixture,
        repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            work.to_str().expect("a text path"),
            "main",
        ],
    );
    return work;
}

/// What:
///  `git merge --abort` undoes its own merge and keeps an unstaged edit on a path the merge never changed,
///  while a staged edit on the same path is still refused before anything changes.
/// Why:
///  Git's merge reset writes back only paths whose tree differs between `HEAD` and the merge's result,
///  so an unstaged edit on an uninvolved path survives the abort;
///  the guard has to judge that path by the merge's own changes and still refuse content the index holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = await wrapped(['merge','--no-edit','feature']); expect(stopped.code).not.toBe(0);
/// write('doc.txt', 'edited\\n'); const aborted = await wrapped(['merge','--abort']);
/// expect(aborted.code).toBe(0); expect(read('doc.txt')).toBe('edited\\n'); expect(exists('.git/MERGE_HEAD')).toBe(false);
/// ```
#[test]
fn merge_abort_keeps_an_unstaged_edit_on_a_path_the_merge_never_changed() {
    let fixture: Fixture = fixture("merge-abort-keeps-uninvolved");
    let repo: PathBuf = conflicting_branches(&fixture, "repo");
    // The decision parks a conflict in the main checkout; a linked worktree keeps Git's open merge.
    let work: PathBuf = linked_checkout(&fixture, repo.as_path(), "work");
    let stopped: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--no-edit", "feature"]),
        b"",
    );
    assert_ne!(
        stopped.code,
        Some(0),
        "the conflicting merge stops as Git does"
    );
    assert!(
        set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the merge stayed open"
    );
    std::fs::write(work.join("doc.txt"), b"edited by another writer\n").expect("the edit");
    let aborted: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--abort"]),
        b"",
    );
    let said: String = String::from_utf8_lossy(aborted.stderr.as_slice()).into_owned();
    assert_eq!(aborted.code, Some(0), "the abort runs: {said}");
    assert!(
        !set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the merge is undone"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("doc.txt")).expect("doc.txt"),
        "edited by another writer\n",
        "the other writer's edit stands"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("a.txt")).expect("a.txt"),
        "main a\n",
        "the conflicted path is back at HEAD"
    );
    remove_settled(&fixture);
}

/// What:
///  A staged edit on a path the merge never changed is still refused by `git merge --abort`
///  before anything changes,
///  naming the path.
/// Why:
///  Git's reset discards content the index holds,
///  so the guard must keep refusing it even though an unstaged edit on the same path survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('doc.txt', 'staged\\n'); await git(['add','doc.txt']); const refused = await wrapped(['merge','--abort']);
/// expect(refused.code).toBe(1); expect(refused.stderr).toContain('doc.txt'); expect(exists('.git/MERGE_HEAD')).toBe(true);
/// ```
#[test]
fn merge_abort_still_refuses_a_staged_edit_on_a_path_the_merge_never_changed() {
    let fixture: Fixture = fixture("merge-abort-refuses-staged");
    let repo: PathBuf = conflicting_branches(&fixture, "repo");
    // The decision parks a conflict in the main checkout; a linked worktree keeps Git's open merge.
    let work: PathBuf = linked_checkout(&fixture, repo.as_path(), "work");
    let stopped: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--no-edit", "feature"]),
        b"",
    );
    assert_ne!(
        stopped.code,
        Some(0),
        "the conflicting merge stops as Git does"
    );
    std::fs::write(work.join("doc.txt"), b"staged by another writer\n").expect("the edit");
    git(&fixture, work.as_path(), &["add", "--", "doc.txt"]);
    let refused: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--abort"]),
        b"",
    );
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert_ne!(refused.code, Some(0), "the abort is refused: {said}");
    assert!(
        said.contains("doc.txt"),
        "the refusal names the path: {said}"
    );
    assert!(
        set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the open merge is untouched"
    );
    assert_eq!(
        std::fs::read_to_string(work.join("doc.txt")).expect("doc.txt"),
        "staged by another writer\n",
        "the staged content stands"
    );
    remove_settled(&fixture);
}

/// What:
///  A `git worktree add` started while a merge is open in a linked worktree succeeds,
///  and the open merge stays exactly as it was.
/// Why:
///  6993:
///  the add must go through while an open merge waits in the checkout,
///  and the new worktree must hold no merge state from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = await wrapped(['merge','--no-edit','feature']); const added = await wrapped(['worktree','add','-b','topic','../topic']);
/// expect(added.code).toBe(0); expect(read('../topic/a.txt')).toBe('main a\n'); expect(exists('.git/MERGE_HEAD')).toBe(true);
/// ```
#[test]
fn a_worktree_add_during_an_open_merge_goes_through_and_leaves_the_merge_alone() {
    let fixture: Fixture = fixture("merge-add-during-open");
    let repo: PathBuf = conflicting_branches(&fixture, "repo");
    // The decision parks a conflict in the main checkout; a linked worktree keeps Git's open merge.
    let work: PathBuf = linked_checkout(&fixture, repo.as_path(), "work");
    let stopped: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--no-edit", "feature"]),
        b"",
    );
    assert_ne!(
        stopped.code,
        Some(0),
        "the conflicting merge stops as Git does"
    );
    assert!(
        set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the merge stayed open"
    );
    let marker_before: Vec<u8> = std::fs::read(work.join("a.txt")).expect("conflict text");
    let added: Observed = run_wrapped(
        &fixture,
        work.as_path(),
        &["worktree", "add", "-b", "topic", "../topic"],
    );
    let said: String = String::from_utf8_lossy(added.stderr.as_slice()).into_owned();
    assert_eq!(added.code, Some(0), "the add goes through: {said}");
    let topic: PathBuf = fixture.root.join("topic");
    assert_eq!(
        std::fs::read_to_string(topic.join("a.txt")).expect("topic a.txt"),
        "main a\n",
        "the new worktree holds the branch's committed file"
    );
    assert_eq!(
        std::fs::read(set_git_path(&topic).join("MERGE_HEAD")).ok(),
        None,
        "the new worktree has no merge state"
    );
    assert!(
        set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the open merge still waits in its worktree"
    );
    assert_eq!(
        std::fs::read(work.join("a.txt")).expect("conflict text after add"),
        marker_before,
        "the open merge's conflict file is untouched"
    );
    remove_settled(&fixture);
}

/// How many folders the ignored tree in the abort trace control holds.
/// Why:
///  The issue asks for a folder of some thousand subfolders,
///  so a walk of one ignored folder would show many opens even when each folder is opened once.
const IGNORED_SUBFOLDERS: usize = 1_000;

/// A repository whose branches conflict in three files,
///  with an ignored build folder below a tracked directory.
fn repository_with_three_conflicts_and_an_ignored_folder(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"pkg/app/target/\n").expect(".gitignore");
    std::fs::create_dir_all(repo.join("pkg/app")).expect("the tracked app folder");
    std::fs::write(repo.join("pkg/app/main.txt"), b"app\n").expect("the tracked app file");
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(repo.join(name), b"base\n").expect(name);
    }
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            ".gitignore",
            "pkg/app/main.txt",
            "a.txt",
            "b.txt",
            "c.txt",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(repo.join(name), b"feature\n").expect(name);
    }
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "b.txt", "c.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    for name in ["a.txt", "b.txt", "c.txt"] {
        std::fs::write(repo.join(name), b"main\n").expect(name);
    }
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "b.txt", "c.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main"],
    );
    return repo;
}

///  `git merge --abort` opens no folder of an ignored tree that no tree names,
///  counted in a trace of every process the abort starts.
/// Why:
///  Issue 7033:
///  the ignored-file question crossed every directory on the way to a tracked path as a pathspec,
///  and Git walked the whole ignored build folder several times.
///  Every folder below `pkg/app/target` that the abort opens is one the guard should not need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trace = await traced(['merge', '--abort']);
/// expect(opensOf(trace, 'pkg/app/target')).toBe(0);
/// ```
#[test]
fn merge_abort_opens_no_folder_below_an_ignored_tree_no_tree_names() {
    let label: &str = "merge_abort_opens_no_folder_below_an_ignored_tree_no_tree_names";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let fixture: Fixture = fixture("merge-abort-ignored-folder");
    let repo: PathBuf = repository_with_three_conflicts_and_an_ignored_folder(&fixture);
    let work: PathBuf = linked_checkout(&fixture, repo.as_path(), "work");
    let stopped: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--no-edit", "feature"]),
        b"",
    );
    assert_ne!(stopped.code, Some(0), "the merge stops at three conflicts");
    let target: PathBuf = work.join("pkg/app/target");
    for index in 0..IGNORED_SUBFOLDERS {
        let folder: PathBuf = target.join(format!("deep-{index}"));
        std::fs::create_dir_all(folder.as_path()).expect("an ignored folder");
        std::fs::write(folder.join("built.txt"), b"built\n").expect("an ignored file");
    }
    let trace: PathBuf = fixture.root.join("abort-trace.txt");
    let mut inner: Command = wrapped_commit(&fixture, work.as_path(), &["merge", "--abort"]);
    let mut outer: Command = Command::new(strace_program().expect("strace is installed"));
    outer
        .arg("--follow-forks")
        .arg("--quiet")
        .arg("--string-limit=4096")
        .arg("--no-abbrev")
        .arg("--decode-fds=path")
        .arg(format!("--output={}", trace.display()))
        .arg("--trace=openat")
        .arg(inner.get_program())
        .args(inner.get_args());
    outer.env_clear();
    for (name, setting) in inner.get_envs() {
        if let Some(text) = setting {
            outer.env(name, text);
        }
    }
    if let Some(directory) = inner.get_current_dir() {
        outer.current_dir(directory);
    }
    let aborted: Observed = observe(&mut outer, b"");
    let said: String = String::from_utf8_lossy(aborted.stderr.as_slice()).into_owned();
    assert_eq!(aborted.code, Some(0), "the abort runs: {said}");
    assert!(
        !set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the merge is gone: {said}"
    );
    let text: String = std::fs::read_to_string(trace.as_path()).expect("the trace file");
    let opened: usize = text
        .lines()
        .filter(|line| {
            return line.contains("openat(")
                && line.contains("O_DIRECTORY")
                && line.contains("pkg/app/target");
        })
        .count();
    assert_eq!(
        opened,
        0,
        "the abort opened a folder of an ignored tree no tree names, {opened} times: {}",
        trace.display()
    );
    remove_settled(&fixture);
}

/// What:
///  A merge abort still refuses an ignored file at a path the merge deleted and the abort writes back.
/// Why:
///  Narrowing the ignored-file question to the paths a merge abort writes must keep the path the merge itself deleted,
///  which the restored `HEAD` tracks and the merge result does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('local.env', 'my secret\n');
/// const refused = await wrapped(['merge', '--abort']);
/// expect(refused.code).toBe(1); expect(refused.stderr).toContain('local.env');
/// ```
#[test]
fn merge_abort_still_refuses_an_ignored_file_at_a_path_the_merge_deletes() {
    let fixture: Fixture = fixture("merge-abort-ignored-merge-deleted");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"local.env\n").expect(".gitignore");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("a.txt");
    std::fs::write(repo.join("local.env"), b"tracked\n").expect("local.env");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "a.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["add", "--force", "--", "local.env"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::remove_file(repo.join("local.env")).expect("the removal");
    std::fs::write(repo.join("a.txt"), b"feature\n").expect("a.txt");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "a.txt", "local.env"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=feature"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main\n").expect("a.txt");
    git(&fixture, repo.as_path(), &["add", "--", "a.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main"],
    );
    let work: PathBuf = linked_checkout(&fixture, repo.as_path(), "work");
    let stopped: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--no-edit", "feature"]),
        b"",
    );
    assert_ne!(stopped.code, Some(0), "the merge stops at its conflict");
    assert!(
        !work.join("local.env").exists(),
        "the merge deleted the path"
    );
    std::fs::write(work.join("local.env"), b"my secret\n").expect("the ignored file");
    let refused: Observed = observe(
        &mut wrapped_commit(&fixture, work.as_path(), &["merge", "--abort"]),
        b"",
    );
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert_eq!(refused.code, Some(1), "the abort is refused: {said}");
    assert!(said.contains("local.env"), "the refusal names it: {said}");
    assert_eq!(
        std::fs::read(work.join("local.env")).expect("the ignored file"),
        b"my secret\n",
        "nothing was written over the ignored file: {said}"
    );
    assert!(
        set_git_path(work.as_path()).join("MERGE_HEAD").exists(),
        "the merge still waits: {said}"
    );
    remove_settled(&fixture);
}

/// The administrative Git directory a linked worktree's `.git` pointer names.
fn set_git_path(worktree: &std::path::Path) -> PathBuf {
    let pointer: String = std::fs::read_to_string(worktree.join(".git")).expect("the git pointer");
    let line: &str = pointer
        .strip_prefix("gitdir: ")
        .expect("a gitdir pointer")
        .trim();
    return PathBuf::from(line);
}

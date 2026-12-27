//! What:
//!  A `git merge` saved because another program holds `index.lock`,
//!  run through the built executable:
//!  the one record it leaves,
//!  what later commands print and do with it,
//!  what a kill between the record written first and the saved record leaves,
//!  and two commands finishing it at once.
//! Why:
//!  A saved merge must land once,
//!  say only what is true,
//!  and never wait for a lock while it says it goes on without waiting
//!  (`SPEC.md`,
//!  "Merges and commits never fail").
//!  Two records of one saved merge are what an earlier release left,
//!  and what a kill between the two steps of this release leaves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! write('.git/index.lock', ''); await wrapped(['merge', 'feature']); expect(records()).toHaveLength(1);
//! ```
use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::merge_at_once_index::{
    spawn_to_logs,
    wait_until_file,
};
use super::merge_isolation::{
    diverged,
    records_in,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_observation::{
    Observed,
    observe,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_index_lock::LIVE_GIT_LOCK_LOOK_AGAIN_BOUND;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::file_steps_that_report_why_they_failed::lock_pid_path;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The repository of a merge that carries the person's own edit:
///  `feature` changes the fifth line of `lines.txt`,
///  `main` adds `main-side.txt`,
///  and the person edits the first line of `lines.txt`.
/// Why:
///  A merge whose paths hold the person's work captures those bytes in its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// base('one\ntwo\nthree\nfour\nfive\n'); feature('five side'); main('main-side.txt'); edit('one mine');
/// ```
fn carried_edit_repository(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    // What: the repository with its one empty initial commit.
    // Why:  every commit below sits on top of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repo = repository(fixture, name);
    // ```
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    std::fs::write(repo.join("lines.txt"), "one\ntwo\nthree\nfour\nfive\n").expect("lines.txt");
    git(fixture, repo.as_path(), &["add", "--", "lines.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lines"],
    );
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "feature"],
    );
    std::fs::write(repo.join("lines.txt"), "one\ntwo\nthree\nfour\nfive side\n")
        .expect("the feature's line");
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=feature line"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("main-side.txt"), "main\n").expect("main-side.txt");
    git(fixture, repo.as_path(), &["add", "--", "main-side.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main side"],
    );
    std::fs::write(repo.join("lines.txt"), "one mine\ntwo\nthree\nfour\nfive\n")
        .expect("the person's edit");
    return repo;
}

/// What:
///  The refs under one prefix in a repository.
/// Why:
///  A control reads whether the capture ref and the side ref were left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refsUnder = (prefix) => git(['for-each-ref', '--format=%(refname)', prefix]).split('\n').filter(Boolean);
/// ```
fn refs_under(
    fixture: &Fixture,
    repo: &Path,
    prefix: &str,
) -> Vec<String> {
    let listed: String = git_text(
        fixture,
        repo,
        &["for-each-ref", "--format=%(refname)", prefix],
    );
    return listed
        .lines()
        .map(str::trim)
        .filter(|name| {
            return !name.is_empty();
        })
        .map(String::from)
        .collect();
}

/// What:
///  Both lines of the person's and the feature's edits in `lines.txt`,
///  each on one line of its own.
/// Why:
///  A carry that is dropped or written twice is visible in the file's contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = () => readFileSync('lines.txt', 'utf8');
/// ```
fn lines_file(repo: &Path) -> String {
    return std::fs::read_to_string(repo.join("lines.txt")).expect("lines.txt");
}

/// What:
///  The person's edit and the feature's edit both survive the recovery of two records.
/// Why:
///  This is the state a work-loss check needs:
///  the person's uncommitted line and the merge's own line both stand in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lines()).toContain('one mine'); expect(lines()).toContain('five side');
/// ```
fn assert_both_edits_are_kept(repo: &Path) {
    let lines: String = lines_file(repo);
    assert!(
        lines.contains("one mine"),
        "the person's own line is kept: {lines:?}"
    );
    assert!(
        lines.contains("five side"),
        "the merge's line is in the file: {lines:?}"
    );
}

/// The phase at which both records of one saved merge stand.
const BETWEEN_THE_RECORDS: &str = "merge-saved-record-written";

/// The words a command prints while it waits for the index lock.
const WAITS: &str = "waits for the index lock of this repository";

/// The words a command prints for a saved merge it leaves behind a held lock.
const GOES_ON: &str = "goes on without waiting";

/// The folder a repository keeps its merge records in.
fn records_of(repo: &Path) -> Vec<PathBuf> {
    return records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
}

/// One Git query's answer without its line end.
fn answer(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) -> String {
    return git_text(fixture, repo, arguments).trim().to_owned();
}

/// Standard error as text.
fn said_by(observed: &Observed) -> String {
    return String::from_utf8_lossy(observed.stderr.as_slice()).into_owned();
}

/// The commits of one saved merge.
struct SavedMerge {
    /// The branch's commit before the merge.
    old_oid: String,
    /// The merge commit the side ref names.
    new_oid: String,
}

/// The commits of the saved merge as the repository holds them now.
fn saved_merge_of(
    fixture: &Fixture,
    repo: &Path,
) -> SavedMerge {
    return SavedMerge {
        old_oid: answer(fixture, repo, &["rev-parse", "HEAD"]),
        new_oid: answer(
            fixture,
            repo,
            &[
                "for-each-ref",
                "--format=%(objectname)",
                "refs/cli-git/kept",
            ],
        ),
    };
}

/// What:
///  Run one `git merge --no-ff --no-edit feature` while an `index.lock` with content stands.
/// Why:
///  Every control below starts from the merge this saves,
///  with one record and the branch unmoved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/index.lock', 'an index'); await wrapped(['merge', 'feature']); expect(records()).toHaveLength(1);
/// ```
fn save_behind_a_held_lock(
    fixture: &Fixture,
    repo: &Path,
) -> SavedMerge {
    super::support_git_processes_of_a_repository::hold_index_lock(repo);
    let saved: Observed = run_commit(fixture, repo, &["merge", "--no-ff", "--no-edit", "feature"]);
    let said: String = said_by(&saved);
    assert_eq!(saved.code, Some(0), "the merge saves itself: {said}");
    assert_eq!(
        records_of(repo).len(),
        1,
        "one merge leaves one record: {said}"
    );
    return saved_merge_of(fixture, repo);
}

/// Let the held lock go.
fn release_held_lock(repo: &Path) {
    super::support_git_processes_of_a_repository::release_index_lock(repo);
}

/// What:
///  Run one wrapped command and kill it at a named step.
/// Why:
///  A kill at an exact step is the only way to leave what a command leaves there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wrapped(args, { env: { CLI_GIT_TEST_ONLY_PHASE_SIGNAL: `${phase}:kill:${dir}` } });
/// ```
fn killed_at(
    fixture: &Fixture,
    repo: &Path,
    phase: &str,
    arguments: &[&str],
) {
    let markers: PathBuf = fixture.root.join(format!("killed-at-{phase}"));
    std::fs::create_dir_all(markers.as_path()).expect("the marker directory");
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:kill:{}", markers.display()),
    );
    let killed: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    assert_ne!(killed.code, Some(0), "the command was killed");
    assert!(
        markers.join(format!("{phase}.reached")).exists(),
        "{phase} was reached: {}",
        said_by(&killed)
    );
}

/// What:
///  Leave the two records of one saved merge,
///  by killing the merge between writing the saved record and removing the first.
/// Why:
///  That is also the pair an earlier release left for every merge it saved:
///  one record with no side ref and one with it,
///  written by one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(lock, ''); killAt('merge-saved-record-written', ['merge', 'feature']); expect(records()).toHaveLength(2);
/// ```
fn two_records_behind_a_held_lock(
    fixture: &Fixture,
    repo: &Path,
) -> SavedMerge {
    super::support_git_processes_of_a_repository::hold_index_lock(repo);
    killed_at(
        fixture,
        repo,
        BETWEEN_THE_RECORDS,
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    assert_eq!(records_of(repo).len(), 2, "both records stand");
    return saved_merge_of(fixture, repo);
}

/// Whether one record's file names a side ref.
fn names_a_side_ref(record: &Path) -> bool {
    let text: String = std::fs::read_to_string(record).expect("the merge record");
    let value: serde_json::Value = serde_json::from_str(text.as_str()).expect("record JSON");
    return value["sideRef"].as_str().is_some();
}

/// What:
///  Make the record with the side ref sort first or last in the recovery's walk.
/// Why:
///  Records are walked in file-name order and their names are random,
///  so swapping the two names runs both orders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (hasSideRef(records[0]) !== sideFirst) swapFileNames(records);
/// ```
fn put_side_ref_record_first(
    repo: &Path,
    side_first: bool,
) {
    let records: Vec<PathBuf> = records_of(repo);
    assert_eq!(records.len(), 2, "two records stand before the swap");
    if names_a_side_ref(records[0].as_path()) == side_first {
        return;
    }
    let temporary: PathBuf = records[0].with_extension("swap");
    std::fs::rename(records[0].as_path(), temporary.as_path()).expect("first rename");
    std::fs::rename(records[1].as_path(), records[0].as_path()).expect("second rename");
    std::fs::rename(temporary.as_path(), records[1].as_path()).expect("third rename");
}

/// What:
///  Assert the saved merge landed once and nothing of it is left to finish.
/// Why:
///  Every ending below that lands the merge has to hold all of this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(mergeCount()).toBe(1); expect(records()).toEqual([]); expect(refs('refs/cli-git')).toEqual([]);
/// ```
fn assert_landed_once(
    fixture: &Fixture,
    repo: &Path,
    said: &str,
) {
    assert_eq!(
        answer(fixture, repo, &["rev-list", "--count", "--merges", "HEAD"]),
        "1",
        "one merge commit stands: {said}"
    );
    assert_eq!(
        records_of(repo),
        Vec::<PathBuf>::new(),
        "no record is left: {said}"
    );
    assert!(
        refs_under(fixture, repo, "refs/cli-git/kept").is_empty(),
        "the side ref is gone: {said}"
    );
    assert!(
        refs_under(fixture, repo, "refs/cli-git/carried").is_empty(),
        "the capture ref is gone: {said}"
    );
}

/// What:
///  Assert the line of a saved merge this command finished.
/// Why:
///  A saved merge was neither interrupted nor already in the checkout,
///  and the line says what was installed and where the person's edits are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(said).toContain(`finished the merge saved on refs/cli-git/kept/`); expect(said).not.toContain('interrupted');
/// ```
fn assert_says_a_saved_merge_was_finished(
    said: &str,
    new_oid: &str,
    edits: &str,
) {
    assert!(
        said.contains("finished the merge saved on refs/cli-git/kept/"),
        "the saved merge is named: {said}"
    );
    assert!(
        said.contains(format!("now names {new_oid}").as_str()),
        "what was installed is named: {said}"
    );
    assert!(
        said.contains("its changes are in the index and the files"),
        "where the merge is now is said: {said}"
    );
    assert!(
        said.contains(edits),
        "the person's edits are described: {said}"
    );
    assert!(
        !said.contains("interrupted") && !said.contains("already in the checkout"),
        "nothing false of a saved merge is said: {said}"
    );
}

/// The sentence for a merge whose paths held the person's edits.
const EDITS_CARRIED: &str = "Your uncommitted edits to the files it changes are on top of it";

/// The sentence for a merge whose paths held none.
const NO_EDITS: &str = "held no uncommitted edit of yours";

/// One merge leaves one record that names its side ref,
/// with the capture where the person's edits stood on its paths,
/// and the next `git status` finishes it once and says so.
#[test]
fn one_merge_behind_a_held_index_lock_leaves_one_record() {
    for carries in [true, false] {
        let fixture: Fixture = fixture(format!("merge-held-lock-one-record-{carries}").as_str());
        let repo: PathBuf = match carries {
            true => carried_edit_repository(&fixture, "repo"),
            false => super::merge_isolation::diverged(&fixture, "repo"),
        };
        let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
        assert!(names_a_side_ref(records_of(repo.as_path())[0].as_path()));
        assert_eq!(
            refs_under(&fixture, repo.as_path(), "refs/cli-git/carried").len(),
            usize::from(carries),
            "a capture is kept only for edits on the merge's paths"
        );
        release_held_lock(repo.as_path());
        let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = said_by(&status);
        assert_eq!(status.code, Some(0), "status exits 0: {said}");
        assert_eq!(
            answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
            saved.new_oid
        );
        assert_landed_once(&fixture, repo.as_path(), said.as_str());
        assert_says_a_saved_merge_was_finished(
            said.as_str(),
            saved.new_oid.as_str(),
            if carries { EDITS_CARRIED } else { NO_EDITS },
        );
        if carries {
            assert_both_edits_are_kept(repo.as_path());
        }
        remove_settled(&fixture);
    }
}

/// Two records of one saved merge,
/// left by a kill between the two steps or by an earlier release,
/// are finished once in either order,
/// with the lines of one record.
#[test]
fn two_records_of_one_saved_merge_are_finished_once_in_either_order() {
    for side_first in [true, false] {
        let fixture: Fixture = fixture(format!("merge-held-lock-two-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = two_records_behind_a_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = said_by(&status);
        assert_eq!(status.code, Some(0), "status exits 0: {said}");
        assert_eq!(
            answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
            saved.new_oid
        );
        assert_landed_once(&fixture, repo.as_path(), said.as_str());
        assert_says_a_saved_merge_was_finished(
            said.as_str(),
            saved.new_oid.as_str(),
            EDITS_CARRIED,
        );
        let mut lines: Vec<&str> = said.lines().collect();
        let printed: usize = lines.len();
        lines.sort_unstable();
        lines.dedup();
        assert_eq!(lines.len(), printed, "no line is printed twice: {said}");
        assert_both_edits_are_kept(repo.as_path());
        remove_settled(&fixture);
    }
}

/// With the lock still held,
/// a command says it goes on without waiting and does:
/// no wait is announced,
/// the record that names the side ref stays,
/// and a later command finishes the merge.
#[test]
fn two_records_behind_a_held_lock_make_no_command_wait() {
    for side_first in [true, false] {
        let fixture: Fixture = fixture(format!("merge-held-lock-no-wait-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = two_records_behind_a_held_lock(&fixture, repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = said_by(&status);
        assert_eq!(status.code, Some(0), "status exits 0: {said}");
        assert!(
            said.contains(GOES_ON),
            "the saved merge is said to wait: {said}"
        );
        assert!(!said.contains(WAITS), "the command does not wait: {said}");
        let records: Vec<PathBuf> = records_of(repo.as_path());
        assert_eq!(records.len(), 1, "one record is left: {said}");
        assert!(names_a_side_ref(records[0].as_path()));
        assert_eq!(
            answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
            saved.old_oid
        );
        release_held_lock(repo.as_path());
        let later: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        assert_landed_once(&fixture, repo.as_path(), said_by(&later).as_str());
        assert_both_edits_are_kept(repo.as_path());
        remove_settled(&fixture);
    }
}

/// A record with no side ref whose merge changed nothing,
/// which a kill before the save leaves,
/// has nothing to write back,
/// so a held lock makes no command wait for it.
#[test]
fn a_record_that_has_nothing_to_put_back_waits_for_no_lock() {
    let fixture: Fixture = fixture("merge-held-lock-nothing-to-put-back");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    killed_at(
        &fixture,
        repo.as_path(),
        "merge-carried",
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    assert_eq!(records_of(repo.as_path()).len(), 1);
    std::fs::write(repo.join(".git/index.lock"), b"").expect("an empty index.lock");
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let said: String = said_by(&status);
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert!(!said.contains(WAITS), "nothing is waited for: {said}");
    assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{said}");
    assert!(lines_file(repo.as_path()).contains("one mine"), "{said}");
    release_held_lock(repo.as_path());
    remove_settled(&fixture);
}

/// A branch another program moved past a saved merge,
/// with the lock still held:
/// the command waits for nothing,
/// keeps the merge commit on its side ref,
/// and says what stays and where,
/// and nothing about files put back.
#[test]
fn a_saved_merge_the_branch_moved_past_is_reported_as_it_stands() {
    for two_records in [false, true] {
        let fixture: Fixture = fixture(format!("merge-held-lock-moved-{two_records}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = match two_records {
            true => two_records_behind_a_held_lock(&fixture, repo.as_path()),
            false => save_behind_a_held_lock(&fixture, repo.as_path()),
        };
        let between: String = answer(
            &fixture,
            repo.as_path(),
            &["commit-tree", "-p", "HEAD", "-m", "between", "HEAD^{tree}"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["update-ref", "HEAD", between.as_str()],
        );
        let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = said_by(&status);
        assert_eq!(status.code, Some(0), "status exits 0: {said}");
        assert!(!said.contains(WAITS), "nothing is waited for: {said}");
        assert_eq!(
            answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
            between
        );
        assert_eq!(records_of(repo.as_path()), Vec::<PathBuf>::new(), "{said}");
        assert_eq!(
            refs_under(&fixture, repo.as_path(), "refs/cli-git/kept").len(),
            1
        );
        assert!(
            said.contains(
                format!("The merge commit {} is kept on that ref", saved.new_oid).as_str()
            ),
            "what stays and where is said: {said}"
        );
        assert!(
            said.contains("Nothing of this merge is in the index or the files, and your uncommitted edits are kept"),
            "the person's edits are described: {said}"
        );
        assert!(
            !said.contains("put back") && !said.contains("matches the branch"),
            "nothing is said of files that were never written: {said}"
        );
        assert!(lines_file(repo.as_path()).contains("one mine"), "{said}");
        release_held_lock(repo.as_path());
        remove_settled(&fixture);
    }
}

/// A wrapped `git commit` or `git merge` as the next command finishes the saved merge first.
#[test]
fn the_next_commit_or_merge_finishes_the_saved_merge_first() {
    for next in ["commit", "merge"] {
        let fixture: Fixture = fixture(format!("merge-held-lock-next-{next}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        std::fs::write(repo.join("later.txt"), "later\n").expect("later.txt");
        git(&fixture, repo.as_path(), &["add", "--", "later.txt"]);
        let arguments: &[&str] = match next {
            "commit" => &["commit", "--quiet", "--message=after", "--", "later.txt"],
            _ => &["merge", "--no-ff", "--no-edit", "feature"],
        };
        let observed: Observed = run_commit(&fixture, repo.as_path(), arguments);
        let said: String = said_by(&observed);
        assert_eq!(observed.code, Some(0), "{next} exits 0: {said}");
        let merged_at: &str = match next {
            "commit" => "HEAD^",
            _ => "HEAD",
        };
        assert_eq!(
            answer(&fixture, repo.as_path(), &["rev-parse", merged_at]),
            saved.new_oid
        );
        assert_landed_once(&fixture, repo.as_path(), said.as_str());
        assert_both_edits_are_kept(repo.as_path());
        remove_settled(&fixture);
    }
}

/// A record with no side ref whose merge the branch already names,
/// which an earlier release left when it was killed after removing the saved record,
/// is finished once.
#[test]
fn a_record_left_after_the_merge_landed_is_finished_once() {
    let fixture: Fixture = fixture("merge-held-lock-landed-leftover");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = two_records_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let plain: PathBuf = records_of(repo.as_path())
        .into_iter()
        .find(|record| {
            return !names_a_side_ref(record.as_path());
        })
        .expect("the record with no side ref");
    let aside: PathBuf = fixture.root.join("plain.json");
    std::fs::rename(plain.as_path(), aside.as_path()).expect("set the record aside");
    let landed: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(landed.code, Some(0), "{}", said_by(&landed));
    std::fs::rename(aside.as_path(), plain.as_path()).expect("put the record back");
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let said: String = said_by(&status);
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        saved.new_oid
    );
    assert_landed_once(&fixture, repo.as_path(), said.as_str());
    assert_both_edits_are_kept(repo.as_path());
    remove_settled(&fixture);
}

/// A command killed while it finishes a saved merge leaves the install mark it held:
/// the next command takes the mark over and finishes the merge once.
#[test]
fn a_finish_killed_while_it_holds_the_install_mark_is_finished_by_the_next_command() {
    let fixture: Fixture = fixture("merge-held-lock-killed-finisher");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    killed_at(
        &fixture,
        repo.as_path(),
        "merge-recovery-installed",
        &["status", "--porcelain=v1"],
    );
    assert!(
        repo.join(".git/monochromatic-git-policy-cli-merges/.installing")
            .exists()
    );
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let said: String = said_by(&status);
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        saved.new_oid
    );
    assert_landed_once(&fixture, repo.as_path(), said.as_str());
    assert_both_edits_are_kept(repo.as_path());
    remove_settled(&fixture);
}

/// The person's uncommitted edit is on the line the merge changes:
/// the finished merge holds both sides between markers,
/// says so once,
/// and says the merge was installed.
#[test]
fn an_edit_of_the_merges_own_line_is_kept_beside_the_merges() {
    let fixture: Fixture = fixture("merge-held-lock-same-line");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    std::fs::write(repo.join("lines.txt"), "one\ntwo\nthree\nfour\nfive mine\n")
        .expect("the person's edit of the merge's line");
    let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    assert_eq!(
        lines_file(repo.as_path()),
        "one\ntwo\nthree\nfour\nfive mine\n"
    );
    release_held_lock(repo.as_path());
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let said: String = said_by(&status);
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        saved.new_oid
    );
    assert_landed_once(&fixture, repo.as_path(), said.as_str());
    assert_says_a_saved_merge_was_finished(said.as_str(), saved.new_oid.as_str(), EDITS_CARRIED);
    assert_eq!(
        said.matches("lines.txt").count() - said.matches("git add -- ").count(),
        1,
        "{said}"
    );
    let lines: String = lines_file(repo.as_path());
    for kept in ["five mine", "five side", "<<<<<<<", ">>>>>>>"] {
        assert!(lines.contains(kept), "{kept} is in the file: {lines:?}");
    }
    remove_settled(&fixture);
}

/// A command held at a named step,
/// with its standard error in a file.
struct Held {
    /// The held command.
    child: Child,
    /// Where its markers go.
    markers: PathBuf,
    /// The step it is held at.
    phase: &'static str,
    /// Its standard error.
    log: PathBuf,
}

/// Start a wrapped `git status` that pauses at `phase`.
fn status_held_at(
    fixture: &Fixture,
    repo: &Path,
    phase: &'static str,
    name: &str,
) -> Held {
    let markers: PathBuf = fixture.root.join(format!("held-{name}"));
    std::fs::create_dir_all(markers.as_path()).expect("the marker directory");
    let log: PathBuf = markers.join("stderr");
    let mut command: Command = wrapped_commit(fixture, repo, &["status", "--porcelain=v1"]);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:pause:{}", markers.display()),
    );
    let child: Child = spawn_to_logs(
        &mut command,
        markers.join("stdout").as_path(),
        log.as_path(),
    );
    wait_until_file(
        markers.join(format!("{phase}.reached")).as_path(),
        "the held status reaching its step",
    );
    return Held {
        child,
        markers,
        phase,
        log,
    };
}

/// Let a held command go on.
fn release(held: &Held) {
    std::fs::write(held.markers.join(format!("{}.release", held.phase)), b"").expect("the release");
}

/// Wait for a released command and answer its status and standard error.
fn ended(held: Held) -> (Option<i32>, String) {
    let code: Option<i32> = wait_within(held.child, Duration::from_secs(120))
        .expect("the held status ends")
        .code();
    return (code, std::fs::read_to_string(held.log).unwrap_or_default());
}

/// Assert that of two commands exactly one reports the merge,
/// and neither calls it unfinished.
fn assert_one_command_finished_it(said: &str) {
    assert_eq!(
        said.matches("finished the merge saved on").count(),
        1,
        "one command reports the finish: {said}"
    );
    assert_eq!(
        said.matches("your changes to lines.txt").count(),
        1,
        "the carry is reported once: {said}"
    );
    assert!(
        !said.contains("was not finished") && !said.contains("partly installed"),
        "neither command calls the merge unfinished: {said}"
    );
}

/// Two commands that both read the record before either settled it:
/// the merge lands once,
/// both exit 0,
/// and no line says anything is partly installed.
#[test]
fn two_commands_that_read_one_saved_merge_together_land_it_once() {
    let fixture: Fixture = fixture("merge-held-lock-together");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let first: Held = status_held_at(&fixture, repo.as_path(), "merge-recovery-planned", "first");
    let second: Held = status_held_at(&fixture, repo.as_path(), "merge-recovery-planned", "second");
    // Both are let go before either is waited for, so their settles run at the same moment.
    release(&first);
    release(&second);
    let (first_code, first_said): (Option<i32>, String) = ended(first);
    let (second_code, second_said): (Option<i32>, String) = ended(second);
    let said: String = format!("first: {first_said}\nsecond: {second_said}");
    println!("{said}");
    assert_eq!((first_code, second_code), (Some(0), Some(0)), "{said}");
    assert_one_command_finished_it(said.as_str());
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        saved.new_oid
    );
    assert_landed_once(&fixture, repo.as_path(), said.as_str());
    assert_both_edits_are_kept(repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  Two commands that meet one saved merge,
///  where the second finds the first holding the settle mark and leaves the merge to it,
///  and the first meets an index lock a live Git command holds for a moment.
/// Why:
///  A real run showed both commands exiting 0 with neither reporting the finish:
///  the second left the pass to the first,
///  and the first met the optional index lock the second's own `git status` took and went on without waiting.
///  Holding the first after its one look at a live Git lock,
///  while the second passes it and runs its status,
///  makes that order stand still,
///  so the control is red without the second look and green with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdLiveGitLock(repo); const first = statusHeldAt('merge-recovery-planned'); const second = statusHeldAt('merge-recovery-planned');
/// release(first); await reached('merge-recovery-lock-seen'); release(second); await secondEnds(); letLockGo(); release(first);
/// expect(oneCommandFinishedIt); expect(head).toBe(saved.newOid);
/// ```
#[test]
fn two_commands_that_meet_one_saved_merge_finish_it_behind_a_brief_live_git_lock() {
    let fixture: Fixture = fixture("merge-held-lock-together-live-git");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    // A live Git process that holds no lock itself, named by the PID file of the lock this control holds for a moment:
    //  the classification reads it as a live Git command's lock.
    let mut live_git_command: Command =
        Command::new(crate::support_program_names_and_time_bound::REAL_GIT);
    live_git_command
        .current_dir(repo.as_path())
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut live_git: Child =
        spawn_owned(&mut live_git_command).expect("the live Git process starts");
    let _live_stdin: ChildStdin = live_git
        .stdin
        .take()
        .expect("the live Git process holds its input open");
    let lock: PathBuf = repo.join(".git/index.lock");
    let pid_file: PathBuf = lock_pid_path(repo.join(".git/index").as_path());
    std::fs::write(lock.as_path(), b"").expect("the brief live Git lock stands");
    std::fs::write(pid_file.as_path(), format!("pid {}\n", live_git.id()))
        .expect("the lock's PID file names the live Git process");
    let second: Held = status_held_at(&fixture, repo.as_path(), "merge-recovery-planned", "second");
    let first: Held = status_held_at(
        &fixture,
        repo.as_path(),
        "merge-recovery-lock-seen",
        "first",
    );
    release(&second);
    let (second_code, second_said): (Option<i32>, String) = ended(second);
    std::fs::remove_file(lock.as_path()).expect("the brief live Git lock goes");
    let _pid_gone = std::fs::remove_file(pid_file.as_path());
    let _killed = live_git.kill();
    let _reaped = wait_within(live_git, Duration::from_secs(30));
    release(&first);
    let (first_code, first_said): (Option<i32>, String) = ended(first);
    let said: String = format!("first: {first_said}\nsecond: {second_said}");
    println!("{said}");
    assert_eq!((first_code, second_code), (Some(0), Some(0)), "{said}");
    assert_one_command_finished_it(said.as_str());
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        saved.new_oid
    );
    assert_landed_once(&fixture, repo.as_path(), said.as_str());
    assert_both_edits_are_kept(repo.as_path());
    remove_settled(&fixture);
}

/// How long a busy machine may add to a measured wait before a control calls it late.
/// Why:
///  The bound is the wait's own;
/// a host that holds the thread asleep past the bound is not a defect of the wait.
const BUSY_MACHINE_ALLOWANCE: Duration = Duration::from_secs(30);

/// What:
///  A saved merge whose index lock a live Git command keeps past the bound
///  ends the command with status 0 and stays on its record for the next command.
/// Why:
///  The look waits on purpose for a short bound and then leaves the merge for the next command;
///  it never waits forever for a lock that stays,
///  and the person's command still succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdLiveGitLock(repo); const began = now(); const status = await wrapped(['status']);
/// expect(status.code).toBe(0); expect(now() - began).toBeGreaterThanOrEqual(BOUND); expect(now() - began).toBeLessThan(BOUND + ALLOWANCE); expect(records()).toHaveLength(1);
/// ```
#[test]
fn a_saved_merge_behind_a_live_git_lock_that_stays_is_left_for_the_next_command_at_the_bound() {
    let fixture: Fixture = fixture("merge-held-lock-live-git-stays");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let mut live_git_command: Command =
        Command::new(crate::support_program_names_and_time_bound::REAL_GIT);
    live_git_command
        .current_dir(repo.as_path())
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut live_git: Child =
        spawn_owned(&mut live_git_command).expect("the live Git process starts");
    let _live_stdin: ChildStdin = live_git
        .stdin
        .take()
        .expect("the live Git process holds its input open");
    let lock: PathBuf = repo.join(".git/index.lock");
    let pid_file: PathBuf = lock_pid_path(repo.join(".git/index").as_path());
    std::fs::write(lock.as_path(), b"").expect("the standing live Git lock");
    std::fs::write(pid_file.as_path(), format!("pid {}\n", live_git.id()))
        .expect("the lock's PID file names the live Git process");
    let began: Instant = Instant::now();
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let took: Duration = began.elapsed();
    let said: String = said_by(&status);
    std::fs::remove_file(lock.as_path()).expect("the standing live Git lock goes");
    let _pid_gone = std::fs::remove_file(pid_file.as_path());
    let _killed = live_git.kill();
    let _reaped = wait_within(live_git, Duration::from_secs(30));
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert!(
        took >= LIVE_GIT_LOCK_LOOK_AGAIN_BOUND,
        "the look waited the bound before leaving the merge: {took:?}"
    );
    assert!(
        took < LIVE_GIT_LOCK_LOOK_AGAIN_BOUND + BUSY_MACHINE_ALLOWANCE,
        "the look ended at the bound plus the busy-machine allowance: {took:?}"
    );
    assert_eq!(
        records_of(repo.as_path()).len(),
        1,
        "the record stays for the next command: {said}"
    );
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "main"]),
        saved.old_oid,
        "the branch did not move: {said}"
    );
    assert!(
        said.contains("goes on without waiting"),
        "the command says it goes on: {said}"
    );
    assert!(
        said.contains("index.lock"),
        "the line names the lock: {said}"
    );
    remove_settled(&fixture);
}

/// Two real commands start together after the target moved:
/// one pass at a time makes the saved merge again once,
/// and no record is written back after the other command removed it.
#[test]
fn two_commands_make_one_saved_merge_again_once() {
    let fixture: Fixture = fixture("merge-held-lock-made-again-together");
    let repo: PathBuf = diverged(&fixture, "repo");
    let _saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    std::fs::write(repo.join("moved.txt"), b"moved\n").expect("the other session's file");
    git(&fixture, repo.as_path(), &["add", "--", "moved.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=moved", "--", "moved.txt"],
    );
    let moved: String = answer(&fixture, repo.as_path(), &["rev-parse", "main"]);
    let feature: String = answer(&fixture, repo.as_path(), &["rev-parse", "feature"]);
    let first: Held = status_held_at(
        &fixture,
        repo.as_path(),
        "merge-saved-made-again-made",
        "first",
    );
    let second: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let second_said: String = said_by(&second);
    assert_eq!(
        second.code,
        Some(0),
        "the second command exits 0: {second_said}"
    );
    assert!(
        !second_said.contains("was made again"),
        "the second command leaves the pass the first holds: {second_said}"
    );
    release(&first);
    let (first_code, first_said): (Option<i32>, String) = ended(first);
    let said: String = format!("first: {first_said}\nsecond: {second_said}");
    println!("{said}");
    assert_eq!(first_code, Some(0), "the first command exits 0: {said}");
    assert_eq!(
        said.matches("was made again").count(),
        1,
        "one command makes the saved merge again: {said}"
    );
    assert_eq!(
        answer(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "HEAD"]
        ),
        format!("{moved} {feature}"),
        "the merge is made once on the moved target: {said}"
    );
    assert_eq!(
        records_of(repo.as_path()),
        Vec::<PathBuf>::new(),
        "no record is left: {said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["for-each-ref", "--format=%(refname)", "refs/cli-git/kept"]
        ),
        "",
        "no side ref is left: {said}"
    );
    remove_settled(&fixture);
}

/// A second command run while the first has written the merge and not yet moved the branch
/// leaves that finish to the first,
/// and the merge lands once.
#[test]
fn a_command_beside_one_that_is_installing_the_saved_merge_leaves_it_alone() {
    let fixture: Fixture = fixture("merge-held-lock-beside");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = save_behind_a_held_lock(&fixture, repo.as_path());
    release_held_lock(repo.as_path());
    let first: Held = status_held_at(
        &fixture,
        repo.as_path(),
        "merge-recovery-installed",
        "first",
    );
    let second: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let second_said: String = said_by(&second);
    release(&first);
    let (first_code, first_said): (Option<i32>, String) = ended(first);
    let said: String = format!("first: {first_said}\nsecond: {second_said}");
    println!("{said}");
    assert_eq!((first_code, second.code), (Some(0), Some(0)), "{said}");
    assert_one_command_finished_it(said.as_str());
    assert_eq!(
        answer(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        saved.new_oid
    );
    assert_landed_once(&fixture, repo.as_path(), said.as_str());
    assert_both_edits_are_kept(repo.as_path());
    remove_settled(&fixture);
}
/// What:
///  A repository with a bare remote and a fixture service,
///  on a branch that carries the person's own edit into a merge of `feature`.
/// Why:
///  The push controls need the real service and remote to see how many push records stand
///  and when the remote receives the merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = { fixture, repo, remote, service };
/// ```
struct RemoteWorld {
    /// The fixture root and its service cleanup.
    fixture: Fixture,
    /// The repository that merges.
    repo: PathBuf,
    /// The bare remote that `main` tracks.
    remote: PathBuf,
    /// The fixture's commit service.
    service: FixtureService,
}

/// What:
///  A repository whose `main` tracks a bare `origin/main`,
///  with `feature` and the person's own edit ready.
/// Why:
///  The push controls need both a saved merge and a place the merge is pushed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const world = remoteWorld('name');
/// ```
fn remote_world(name: &str) -> RemoteWorld {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let remote: PathBuf = fixture.root.join("remote.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return RemoteWorld {
        fixture,
        repo,
        remote,
        service,
    };
}

/// What:
///  Run a wrapped command with the fixture service reachable.
/// Why:
///  A push the recovery queues wakes this service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runIn = (world, args) => observe(wrappedCommit(world).env('XDG_RUNTIME_DIR', world.service.runtime).args(args));
/// ```
fn run_in_remote_world(
    world: &RemoteWorld,
    arguments: &[&str],
) -> Observed {
    let mut command: std::process::Command =
        wrapped_commit(&world.fixture, world.repo.as_path(), arguments);
    command.env("XDG_RUNTIME_DIR", &world.service.runtime);
    return observe(&mut command, b"");
}

/// What:
///  How many push records of any state the work tree holds.
/// Why:
///  The push record's id is made from the kind,
///  the commit and the branch,
///  so a second hand-over of one merge adds no second record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushRecords = (repo) => ['pending','claimed','recovering','done','failed'].sum((s) => count(work.join(s).glob('push-*')));
/// ```
fn push_records(repo: &Path) -> usize {
    let work: PathBuf = repo.join(".git/monochromatic-git-policy-cli/work");
    return ["pending", "claimed", "recovering", "done", "failed"]
        .iter()
        .map(|state| {
            return std::fs::read_dir(work.join(state)).map_or(0, |listing| {
                return listing
                    .flatten()
                    .filter(|entry| {
                        return entry.file_name().to_string_lossy().starts_with("push-");
                    })
                    .count();
            });
        })
        .sum();
}

/// A saved merge finished by the next `git status` is pushed once,
/// with one push record.
#[test]
fn a_status_after_the_saved_merge_pushes_it_once() {
    let world: RemoteWorld = remote_world("merge-held-lock-push-status");
    let repo: PathBuf = world.repo.clone();
    super::support_git_processes_of_a_repository::hold_index_lock(&repo);
    let merged: Observed =
        run_in_remote_world(&world, &["merge", "--no-ff", "--no-edit", "feature"]);
    assert_eq!(merged.code, Some(0), "{}", said_by(&merged));
    let saved: SavedMerge = saved_merge_of(&world.fixture, repo.as_path());
    settle_service_work(repo.as_path());
    release_held_lock(repo.as_path());
    let status: Observed = run_in_remote_world(&world, &["status", "--porcelain=v1"]);
    let said: String = said_by(&status);
    settle_service_work(repo.as_path());
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert_eq!(
        answer(
            &world.fixture,
            world.remote.as_path(),
            &["rev-parse", "main"]
        ),
        saved.new_oid,
        "the remote holds the merge: {said}"
    );
    assert_eq!(push_records(repo.as_path()), 1, "one push record stands");
    assert_landed_once(&world.fixture, repo.as_path(), said.as_str());
    remove_settled(&world.fixture);
}

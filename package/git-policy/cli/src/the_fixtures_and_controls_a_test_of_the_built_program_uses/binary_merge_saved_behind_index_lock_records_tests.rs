//! What:
//!  One `git merge` run through the built executable while another program holds `index.lock`:
//!  how many merge records it leaves behind,
//!  what each record says,
//!  and what later commands do with them.
//! Why:
//!  The wrapper writes an intent record before it looks at `index.lock`,
//!  and a merge it saves behind a held lock writes a second record that names the side ref.
//!  A reader needs the records side by side and each later command's outcome
//!  to judge whether two records for one merge can lose work or move a branch backwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! write('.git/index.lock', ''); const saved = await wrapped(['merge', '--no-ff', '--no-edit', 'feature']);
//! expect(records()).toHaveLength(2); print(records().map(readJson));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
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
///  A merge whose paths hold the person's work captures those bytes in its record,
///  so both records of one saved merge name one capture ref.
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
    std::fs::write(repo.join("lines.txt"), "one\ntwo\nthree\nfour\nfive\n")
        .expect("lines.txt");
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
///  The fields that tell the two records of one saved merge apart,
///  as one line of text.
/// Why:
///  The transaction identifier and the timestamps differ on every run,
///  so the comparison names the fields the page claims and keeps a reader from matching UUIDs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = (record) => `sideRef=${record.sideRef ?? '<none>'} carried=${record.carried?.reference ?? '<none>'} oldOid=${record.oldOid} newOid=${record.newOid} typedRef=${record.typedRef ?? '<none>'} conflictPathsHex=${record.conflictPathsHex ?? '<none>'}`;
/// ```
fn record_fields(path: &Path) -> String {
    // What: the record's JSON value.
    // Why:  each field below is read from the record the merge wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = JSON.parse(readFileSync(path, 'utf8'));
    // ```
    let text: String = std::fs::read_to_string(path).expect("the merge record");
    let value: serde_json::Value =
        serde_json::from_str(text.as_str()).expect("record JSON");
    let side_ref: &str = value["sideRef"].as_str().unwrap_or("<none>");
    let carried: &str = value["carried"]["reference"].as_str().unwrap_or("<none>");
    let old_oid: &str = value["oldOid"].as_str().unwrap_or("<none>");
    let new_oid: &str = value["newOid"].as_str().unwrap_or("<none>");
    let typed_ref: &str = value["typedRef"].as_str().unwrap_or("<none>");
    let conflict_paths: &str = value["conflictPathsHex"].as_str().unwrap_or("<none>");
    return format!(
        "sideRef={side_ref} carried={carried} oldOid={old_oid} newOid={new_oid} typedRef={typed_ref} conflictPathsHex={conflict_paths}"
    );
}

/// What:
///  The side ref a saved merge's line names.
/// Why:
///  The side ref is chosen from the clock,
///  so a control reads its name from the command's own sentence rather than typing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sideRef = (said) => 'refs/' + said.split('saved on refs/')[1].split(/\s/)[0];
/// ```
fn side_ref_of(said: &str) -> String {
    let (_, rest) = said
        .split_once("saved on refs/")
        .expect("the saved merge's line names its side ref");
    return format!(
        "refs/{}",
        rest.split_whitespace().next().expect("a ref name")
    );
}

/// What:
///  One saved merge as its line,
///  its side ref and its two commits.
/// Why:
///  Every control below starts from the same saved merge and reads the same values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedMerge = { said: string; sideRef: string; oldOid: string; newOid: string };
/// ```
struct SavedMerge {
    /// The branch's commit before the merge.
    old_oid: String,
    /// The merge commit the side ref names.
    new_oid: String,
}

/// What:
///  Run one `git merge --no-ff --no-edit feature` while an empty `index.lock` stands.
/// Why:
///  That is the state a merge saved behind a held lock leaves,
///  with two records and the branch unmoved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write('.git/index.lock', ''); const saved = await runCommit(['merge', '--no-ff', '--no-edit', 'feature']);
/// expect(saved.code).toBe(0); expect(records()).toHaveLength(2);
/// ```
fn save_merge_behind_held_lock(
    fixture: &Fixture,
    repo: &Path,
) -> SavedMerge {
    let old_oid: String = git_text(fixture, repo, &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("an empty index.lock");
    let saved: Observed =
        run_commit(fixture, repo, &["merge", "--no-ff", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the merge saves itself: {said}");
    let records: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(
        records.len(),
        2,
        "the saved merge leaves its first and second record: {said}"
    );
    let side_ref: String = side_ref_of(said.as_str());
    let new_oid: String = git_text(fixture, repo, &["rev-parse", side_ref.as_str()])
        .trim()
        .to_owned();
    return SavedMerge {
        old_oid,
        new_oid,
    };
}

/// What:
///  Let the held lock go.
/// Why:
///  every later command below runs after the other program has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rm('.git/index.lock');
/// ```
fn release_held_lock(repo: &Path) {
    std::fs::remove_file(repo.join(".git/index.lock")).expect("the held lock goes");
}

/// What:
///  Save the merge behind a held lock with the fixture service reachable.
/// Why:
///  A remote control reads the service's push record after the same saved merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(lock, ''); const saved = await runInRemoteWorld(world, ['merge', '--no-ff', '--no-edit', 'feature']);
/// ```
fn save_merge_behind_held_lock_in_remote_world(world: &RemoteWorld) -> SavedMerge {
    let old_oid: String = git_text(&world.fixture, world.repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let lock: PathBuf = world.repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("an empty index.lock");
    let saved: Observed =
        run_in_remote_world(world, &["merge", "--no-ff", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the merge saves itself: {said}");
    let records: Vec<PathBuf> = records_in(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    assert_eq!(records.len(), 2, "the saved merge leaves two records: {said}");
    let side_ref: String = side_ref_of(said.as_str());
    let new_oid: String = git_text(
        &world.fixture,
        world.repo.as_path(),
        &["rev-parse", side_ref.as_str()],
    )
    .trim()
    .to_owned();
    return SavedMerge {
        old_oid,
        new_oid,
    };
}

/// What:
///  Make the side-ref record sort first or last in the recovery walk.
/// Why:
///  Records are settled in file-name order,
///  and their names are random identifiers,
///  so swapping the two names makes both orders run in every control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = recordsIn(); if ((records[0].hasSideRef) !== sideFirst) swapFileNames(records);
/// ```
fn put_side_ref_record_first(
    repo: &Path,
    side_first: bool,
) {
    let directory: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let records: Vec<PathBuf> = records_in(directory.as_path());
    assert_eq!(records.len(), 2, "two records stand before the swap");
    let first_text: String = std::fs::read_to_string(records[0].as_path()).expect("record");
    let first_value: serde_json::Value =
        serde_json::from_str(first_text.as_str()).expect("record JSON");
    let first_is_side: bool = first_value["sideRef"].as_str().is_some();
    if first_is_side == side_first {
        return;
    }
    let temporary: PathBuf = records[0].with_extension("swap");
    std::fs::rename(records[0].as_path(), temporary.as_path()).expect("first rename");
    std::fs::rename(records[1].as_path(), records[0].as_path()).expect("second rename");
    std::fs::rename(temporary.as_path(), records[1].as_path()).expect("third rename");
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
///  How many merge commits the checked-out branch holds.
/// Why:
///  A merge that installs twice leaves a merge commit whose parent is another merge commit,
///  and the count says which happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mergeCount = () => Number(git(['rev-list', '--count', '--merges', 'HEAD']).trim());
/// ```
fn merge_count(
    fixture: &Fixture,
    repo: &Path,
) -> usize {
    return git_text(fixture, repo, &["rev-list", "--count", "--merges", "HEAD"])
        .trim()
        .parse()
        .expect("a merge count");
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

/// What:
///  One `git merge` behind a held `index.lock` leaves two `.json` records in the merge folder:
///  the first names no side ref and the second names the saved merge's side ref,
///  and both name the same carried work and the same old and new commits.
/// Why:
///  This is the state the page describes,
///  printed before and after the one merge command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recordsBefore).toHaveLength(0); write(lock, '');
/// const saved = await wrapped(['merge', '--no-ff', '--no-edit', 'feature']);
/// expect(recordsAfter).toHaveLength(2); print(recordsAfter.map(fields));
/// ```
#[test]
fn one_merge_behind_a_held_index_lock_leaves_two_records() {
    let fixture: Fixture = fixture("merge-held-lock-two-records");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let records_dir: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let before: Vec<PathBuf> = records_in(records_dir.as_path());
    println!("records before merge: {}", before.len());
    assert!(
        before.is_empty(),
        "a fresh repository holds no merge record: {before:?}"
    );
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("an empty index.lock");
    let saved: Observed =
        run_commit(&fixture, repo.as_path(), &["merge", "--no-ff", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the merge saves itself: {said}");
    let after: Vec<PathBuf> = records_in(records_dir.as_path());
    println!("records after one git merge with index.lock held: {}", after.len());
    assert_eq!(
        after.len(),
        2,
        "one merge leaves two records in the merge folder"
    );
    let side_ref: String = side_ref_of(said.as_str());
    let mut fields: Vec<String> = Vec::new();
    for record in &after {
        let described: String = record_fields(record.as_path());
        println!("record {}: {described}", record.display());
        fields.push(described);
    }
    let without_side: usize = fields
        .iter()
        .filter(|one| {
            return one.contains("sideRef=<none>");
        })
        .count();
    let with_side: usize = fields
        .iter()
        .filter(|one| {
            return one.contains(format!("sideRef={side_ref}").as_str());
        })
        .count();
    assert_eq!(without_side, 1, "one record names no side ref: {fields:?}");
    assert_eq!(with_side, 1, "one record names the saved side ref: {fields:?}");
    let carried_refs: Vec<String> = fields
        .iter()
        .map(|one| {
            return one
                .split("carried=")
                .nth(1)
                .expect("a carried field")
                .split_whitespace()
                .next()
                .expect("a carried ref")
                .to_owned();
        })
        .collect();
    assert_eq!(
        carried_refs[0], carried_refs[1],
        "both records name the same capture ref: {fields:?}"
    );
    assert_ne!(
        carried_refs[0], "<none>",
        "both records name a capture: {fields:?}"
    );
    let old_oids: Vec<String> = fields
        .iter()
        .map(|one| {
            return one
                .split("oldOid=")
                .nth(1)
                .expect("an oldOid field")
                .split_whitespace()
                .next()
                .expect("an old oid")
                .to_owned();
        })
        .collect();
    let new_oids: Vec<String> = fields
        .iter()
        .map(|one| {
            return one
                .split("newOid=")
                .nth(1)
                .expect("a newOid field")
                .split_whitespace()
                .next()
                .expect("a new oid")
                .to_owned();
        })
        .collect();
    assert_eq!(old_oids[0], old_oids[1], "both records name one old commit");
    assert_eq!(new_oids[0], new_oids[1], "both records name one merge commit");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        old_oids[0],
        "the branch has not moved yet"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", side_ref.as_str()]).trim(),
        new_oids[0],
        "the side ref names the merge commit"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the held lock is the fixture's and stays"
    );
    release_held_lock(repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  The next wrapped `git status`,
///  after the lock is gone,
///  settles both records in either file-name order:
///  it installs the merge once,
///  drops both records and both refs,
///  keeps both edits,
///  and prints the interrupted-merge line.
/// Why:
///  The line printed for a merge that this command installed says the merge's files were already in the checkout,
///  which is false for a merge that was saved behind a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await run(['status', '--porcelain=v1']);
/// expect(records()).toHaveLength(0); expect(head()).toBe(saved.newOid); expect(merges).toBe(1);
/// ```
#[test]
fn the_next_git_status_settles_both_records_once_in_either_order() {
    for side_first in [true, false] {
        let fixture: Fixture =
            fixture(format!("merge-held-lock-status-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = save_merge_behind_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        let status: Observed =
            run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
        let records_left: usize = records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path(),
        )
        .len();
        let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let merges: usize = merge_count(&fixture, repo.as_path());
        let side_refs: Vec<String> =
            refs_under(&fixture, repo.as_path(), "refs/cli-git/kept");
        let carried_refs: Vec<String> =
            refs_under(&fixture, repo.as_path(), "refs/cli-git/carried");
        let lines: String = lines_file(repo.as_path());
        println!(
            "status order side_first={side_first}: code={:?} head_is_saved_merge={} merge_commits={merges} records_left={records_left} kept_refs={} carried_refs={} person_line_kept={} feature_line_kept={} stderr={said:?}",
            status.code,
            head == saved.new_oid,
            side_refs.len(),
            carried_refs.len(),
            lines.contains("one mine"),
            lines.contains("five side")
        );
        assert_eq!(status.code, Some(0), "status exits 0: {said}");
        assert_eq!(head, saved.new_oid, "the branch names the saved merge");
        assert_eq!(merges, 1, "the merge is installed once");
        assert_eq!(records_left, 0, "both records are gone");
        assert!(
            side_refs.is_empty(),
            "the side ref goes with the records: {side_refs:?}"
        );
        assert!(
            carried_refs.is_empty(),
            "the capture ref goes: {carried_refs:?}"
        );
        assert_both_edits_are_kept(repo.as_path());
        assert!(
            said.contains("finished an interrupted merge"),
            "the notice calls a saved merge interrupted: {said}"
        );
        assert!(
            said.contains("the merge's files were already in the checkout"),
            "the notice says the files were already in the checkout: {said}"
        );
        remove_settled(&fixture);
    }
}

/// What:
///  The next wrapped `git merge --no-ff --no-edit feature`:
///  recovery lands the saved merge once and the requested merge finds it already in the branch.
/// Why:
///  A second merge of the same branch would leave another merge commit if the records installed twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const again = await run(['merge', '--no-ff', '--no-edit', 'feature']);
/// expect(mergeCount()).toBe(1); expect(head()).toBe(saved.newOid); expect(records()).toHaveLength(0);
/// ```
#[test]
fn the_next_git_merge_installs_the_saved_merge_once_in_either_order() {
    for side_first in [true, false] {
        let fixture: Fixture =
            fixture(format!("merge-held-lock-next-merge-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = save_merge_behind_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        let merge: Observed =
            run_commit(&fixture, repo.as_path(), &["merge", "--no-ff", "--no-edit", "feature"]);
        let said: String = String::from_utf8_lossy(merge.stderr.as_slice()).into_owned();
        let out: String = String::from_utf8_lossy(merge.stdout.as_slice()).into_owned();
        let records_left: usize = records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path(),
        )
        .len();
        let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let merges: usize = merge_count(&fixture, repo.as_path());
        println!(
            "next merge order side_first={side_first}: code={:?} head_is_saved_merge={} merge_commits={merges} records_left={records_left} stdout={out:?} stderr={said:?}",
            merge.code,
            head == saved.new_oid
        );
        assert_eq!(merge.code, Some(0), "the merge command exits 0: {said}");
        assert_eq!(head, saved.new_oid, "the branch names the saved merge");
        assert_eq!(merges, 1, "only one merge commit stands");
        assert_eq!(records_left, 0, "both records are gone");
        assert_both_edits_are_kept(repo.as_path());
        assert!(
            refs_under(&fixture, repo.as_path(), "refs/cli-git/kept").is_empty(),
            "the side ref is gone"
        );
        assert!(
            refs_under(&fixture, repo.as_path(), "refs/cli-git/carried").is_empty(),
            "the capture ref is gone"
        );
        remove_settled(&fixture);
    }
}

/// What:
///  The next wrapped command `git commit` after the lock is gone:
///  recovery settles both records first,
///  then the commit lands on top of the merge commit.
/// Why:
///  A commit between the saved merge and a later read must build on the merge,
///  not on its old parent and not lose the carried edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = await run(['commit', '--quiet', '--message=after', '--', 'later.txt']);
/// expect(parents(head)).toEqual([saved.newOid]); expect(records()).toHaveLength(0);
/// ```
#[test]
fn a_commit_as_the_next_command_settles_both_records_before_committing() {
    for side_first in [true, false] {
        let fixture: Fixture =
            fixture(format!("merge-held-lock-commit-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = save_merge_behind_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        std::fs::write(repo.join("later.txt"), "later\n").expect("later.txt");
        git(&fixture, repo.as_path(), &["add", "--", "later.txt"]);
        let commit: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=after", "--", "later.txt"],
        );
        let said: String = String::from_utf8_lossy(commit.stderr.as_slice()).into_owned();
        let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let parent: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^"])
            .trim()
            .to_owned();
        let records_left: usize = records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path(),
        )
        .len();
        let merges: usize = merge_count(&fixture, repo.as_path());
        println!(
            "commit next order side_first={side_first}: code={:?} commit_parent_is_saved_merge={} merge_commits={merges} records_left={records_left} person_line_kept={} stderr={said:?}",
            commit.code,
            parent == saved.new_oid,
            lines_file(repo.as_path()).contains("one mine")
        );
        assert_eq!(commit.code, Some(0), "the commit exits 0: {said}");
        assert_eq!(parent, saved.new_oid, "the commit sits on the merge commit");
        assert_ne!(head, saved.new_oid, "the branch moved to the new commit");
        assert_eq!(merges, 1, "one merge commit stands below the commit");
        assert_eq!(records_left, 0, "both records are gone");
        assert_both_edits_are_kept(repo.as_path());
        remove_settled(&fixture);
    }
}

/// What:
///  A commit another program makes directly between the saved merge and the next wrapped command:
///  the next command drops both records,
///  keeps the side ref and the person's edit,
///  and leaves the branch at that newer commit rather than moving it backwards.
/// Why:
///  The record with no side ref and the record with one meet a moved branch through different branches of recovery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(['commit', '--allow-empty', '--message=between']); const status = await run(['status']);
/// expect(head()).toBe(between); expect(records()).toHaveLength(0); expect(keptRefs).toHaveLength(1);
/// ```
#[test]
fn a_direct_commit_between_the_save_and_the_next_command_moves_no_branch_backwards() {
    for side_first in [true, false] {
        let fixture: Fixture =
            fixture(format!("merge-held-lock-between-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = save_merge_behind_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--allow-empty", "--message=between"],
        );
        let between: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let status: Observed =
            run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
        let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let records_left: usize = records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path(),
        )
        .len();
        let kept_refs: Vec<String> =
            refs_under(&fixture, repo.as_path(), "refs/cli-git/kept");
        let carried_refs: Vec<String> =
            refs_under(&fixture, repo.as_path(), "refs/cli-git/carried");
        println!(
            "direct commit between order side_first={side_first}: code={:?} branch_still_the_newer_commit={} branch_is_saved_merge={} merge_commits={} records_left={records_left} kept_refs={kept_refs:?} carried_refs={} person_line_kept={} stderr={said:?}",
            status.code,
            head == between,
            head == saved.new_oid,
            merge_count(&fixture, repo.as_path()),
            carried_refs.len(),
            lines_file(repo.as_path()).contains("one mine")
        );
        assert_eq!(status.code, Some(0), "status exits 0: {said}");
        assert_eq!(head, between, "the branch stays at the newer commit");
        assert_ne!(head, saved.old_oid, "the branch did not move backwards");
        assert_eq!(records_left, 0, "both records are gone");
        assert_eq!(
            kept_refs.len(),
            1,
            "the side ref keeps the saved merge commit: {kept_refs:?}"
        );
        assert!(
            carried_refs.is_empty(),
            "the capture ref goes: {carried_refs:?}"
        );
        assert!(
            lines_file(repo.as_path()).contains("one mine"),
            "the person's own line is kept"
        );
        remove_settled(&fixture);
    }
}

/// What:
///  A command killed at the removal of the first of the two records:
///  the next command finishes the work,
///  with one merge commit,
///  no records,
///  no refs and both edits kept.
/// Why:
///  A kill between the two records is the state most likely to show a second install or a lost capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killAt('merge-record-removed', ['status']); const later = await run(['status']);
/// expect(records()).toHaveLength(0); expect(head()).toBe(saved.newOid); expect(merges).toBe(1);
/// ```
#[test]
fn a_command_killed_between_the_two_records_is_finished_once_by_the_next() {
    for side_first in [true, false] {
        let fixture: Fixture =
            fixture(format!("merge-held-lock-killed-{side_first}").as_str());
        let repo: PathBuf = carried_edit_repository(&fixture, "repo");
        let saved: SavedMerge = save_merge_behind_held_lock(&fixture, repo.as_path());
        release_held_lock(repo.as_path());
        put_side_ref_record_first(repo.as_path(), side_first);
        let markers: PathBuf = fixture.root.join("kill-markers");
        std::fs::create_dir_all(markers.as_path()).expect("the marker directory");
        let phase: &str = "merge-record-removed";
        let mut command: std::process::Command =
            wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        command.env(
            PHASE_SIGNAL_VARIABLE,
            format!("{phase}:kill:{}", markers.display()),
        );
        let killed: Observed =
            observe_without_waiting_for_the_after_commit_work(&mut command, b"");
        assert_ne!(killed.code, Some(0), "the command was killed");
        assert!(
            markers.join(format!("{phase}.reached")).exists(),
            "{phase} was reached"
        );
        let after_kill_records: usize = records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path(),
        )
        .len();
        let after_kill_head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let later: Observed =
            run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
        let said: String = String::from_utf8_lossy(later.stderr.as_slice()).into_owned();
        let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim()
            .to_owned();
        let records_left: usize = records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path(),
        )
        .len();
        let merges: usize = merge_count(&fixture, repo.as_path());
        let side_refs: Vec<String> =
            refs_under(&fixture, repo.as_path(), "refs/cli-git/kept");
        let carried_refs: Vec<String> =
            refs_under(&fixture, repo.as_path(), "refs/cli-git/carried");
        println!(
            "killed between order side_first={side_first}: records_after_kill={after_kill_records} head_after_kill_is_saved_merge={} later_code={:?} head_is_saved_merge={} merge_commits={merges} records_left={records_left} kept_refs={} carried_refs={} person_line_kept={} feature_line_kept={} stderr={said:?}",
            after_kill_head == saved.new_oid,
            later.code,
            head == saved.new_oid,
            side_refs.len(),
            carried_refs.len(),
            lines_file(repo.as_path()).contains("one mine"),
            lines_file(repo.as_path()).contains("five side")
        );
        assert_eq!(later.code, Some(0), "the later command exits 0: {said}");
        assert_eq!(head, saved.new_oid, "the branch names the saved merge");
        assert_eq!(merges, 1, "one merge commit stands");
        assert_eq!(records_left, 0, "both records are gone");
        assert!(side_refs.is_empty(), "the side ref is gone");
        assert!(carried_refs.is_empty(), "the capture ref is gone");
        assert_eq!(
            push_records(repo.as_path()),
            0,
            "the fixture has no remote, so nothing was queued to push"
        );
        assert_both_edits_are_kept(repo.as_path());
        remove_settled(&fixture);
    }
}

/// What:
///  A saved merge that carries the person's edit,
///  with the lock still held:
///  the next wrapped `status` starts waiting for the index lock
///  although nothing of the merge is in the checkout,
///  and the wait notice names the lock.
/// Why:
///  The record with no side ref restores the captured work before it is dropped,
///  and that restore waits for a held lock with the finishing wait's one-minute ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(stderr, ''); const child = spawn(status); await seen(stderr, 'waits for the index lock of this repository');
/// expect(child.alive).toBe(true); child.kill(); release(lock); await wrapped(['status']); expect(merges).toBe(1);
/// ```
#[test]
fn a_command_with_a_carried_saved_merge_waits_for_a_held_lock_that_nothing_of_the_merge_met() {
    let fixture: Fixture = fixture("merge-held-lock-wait-carried");
    let repo: PathBuf = carried_edit_repository(&fixture, "repo");
    let saved: SavedMerge = save_merge_behind_held_lock(&fixture, repo.as_path());
    let log: PathBuf = fixture.root.join("status.stderr");
    let mut command: Command = wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(
            std::fs::File::create(log.as_path()).expect("the status log"),
        ));
    let mut child: Child = spawn_owned(&mut command).expect("status starts");
    let began: Instant = Instant::now();
    let mut seen: String = String::new();
    while began.elapsed() < Duration::from_secs(30) {
        seen = std::fs::read_to_string(log.as_path()).unwrap_or_default();
        if seen.contains("waits for the index lock of this repository") {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    println!("carried saved merge with lock held, status stderr: {seen:?}");
    assert!(
        seen.contains("waits for the index lock of this repository"),
        "the command waits for the held lock: {seen:?}"
    );
    let still_running: bool = child.try_wait().expect("status state").is_none();
    println!("carried saved merge, status still running after the wait notice: {still_running}");
    assert!(
        still_running,
        "the command does not return at once while the lock is held: {seen:?}"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the held lock is still in place"
    );
    let after_kill_records: usize = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    )
    .len();
    println!("carried saved merge, records while the command waits: {after_kill_records}");
    assert_eq!(after_kill_records, 2, "both records wait with the held lock");
    let _killed = child.kill();
    let _ended = wait_within(child, Duration::from_secs(30));
    release_held_lock(repo.as_path());
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(status.code, Some(0));
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let merges: usize = merge_count(&fixture, repo.as_path());
    let records_left: usize = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    )
    .len();
    println!(
        "carried saved merge, after the lock is released: head_is_saved_merge={} merge_commits={merges} records_left={records_left} carried_refs={}",
        head == saved.new_oid,
        refs_under(&fixture, repo.as_path(), "refs/cli-git/carried").len()
    );
    assert_eq!(head, saved.new_oid, "the branch names the saved merge");
    assert_eq!(merges, 1, "one merge commit stands");
    assert_eq!(records_left, 0, "both records are gone");
    assert_both_edits_are_kept(repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  A saved merge with nothing to carry,
///  with the lock still held:
///  the next wrapped `status` returns at once,
///  drops the record with no side ref,
///  keeps the record with the side ref and the lock,
///  and leaves the branch where it was.
/// Why:
///  This is the contrast with the carried merge:
///  no record wait is made when there is no capture to restore,
///  and the saved merge stays for the command after the lock frees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = now(); const status = await wrapped(['status']); expect(now() - began).toBeLessThan(30s);
/// expect(records()).toHaveLength(1); expect(head()).toBe(old);
/// ```
#[test]
fn a_command_with_an_unloaded_saved_merge_returns_at_once_with_the_lock_still_held() {
    let fixture: Fixture = fixture("merge-held-lock-wait-clean");
    let repo: PathBuf = diverged(&fixture, "repo");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("an empty index.lock");
    let saved: Observed =
        run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    assert_eq!(saved.code, Some(0));
    let records_dir: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    assert_eq!(records_in(records_dir.as_path()).len(), 2);
    let old_head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let began: Instant = Instant::now();
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let took: Duration = began.elapsed();
    let said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    let left: Vec<PathBuf> = records_in(records_dir.as_path());
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    println!(
        "unloaded saved merge with lock held, status: code={:?} took_ms={} records_left={} head_still_old={} lock_still_held={} stderr={said:?}",
        status.code,
        took.as_millis(),
        left.len(),
        head == old_head,
        lock.exists()
    );
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert!(
        took < Duration::from_secs(30),
        "status returns without waiting the locked-merge ceiling: {took:?}"
    );
    assert_eq!(
        left.len(),
        1,
        "the record with no side ref goes and the saved record stays"
    );
    assert_eq!(head, old_head, "the branch has not moved while the lock stands");
    assert!(lock.exists(), "the held lock is still in place");
    let saved_tip: String = saved_merge_tip(&fixture, repo.as_path());
    assert!(
        !saved_tip.is_empty(),
        "the saved side ref still names the merge commit"
    );
    release_held_lock(repo.as_path());
    let landed: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(landed.code, Some(0));
    assert_eq!(
        records_in(records_dir.as_path()),
        Vec::<PathBuf>::new(),
        "the saved record goes after the lock frees"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"])
            .trim(),
        saved_tip,
        "the saved merge landed once"
    );
    assert_eq!(merge_count(&fixture, repo.as_path()), 1);
    remove_settled(&fixture);
}

/// What:
///  The commit the repository's saved side ref names.
/// Why:
///  The unloaded-merge control did not keep its saved line,
///  so it reads the side-ref record's own `newOid` for the merge commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const savedMergeTip = (fixture, repo) => git(['for-each-ref', '--format=%(objectname)', 'refs/cli-git/kept']).trim();
/// ```
fn saved_merge_tip(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return git_text(
        fixture,
        repo,
        &["for-each-ref", "--format=%(objectname)", "refs/cli-git/kept"],
    )
    .trim()
    .to_owned();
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
                        return entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with("push-");
                    })
                    .count();
            });
        })
        .sum();
}

/// What:
///  One saved merge behind a held lock,
///  settled by the next wrapped `git status` with a real remote and service:
///  the remote receives the merge once,
///  one push record stands in `done`,
///  and the side and capture refs are gone.
/// Why:
///  The record with the side ref completes first here,
///  so both outcomes count as on the branch,
///  and the hand-over runs for both of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// saveBehindLock(); removeLock(); sideRecordFirst(); const status = await runInRemoteWorld(world, ['status']);
/// settleServiceWork(); expect(remoteTip()).toBe(saved.newOid); expect(pushRecords()).toBe(1);
/// ```
#[test]
fn a_status_after_the_saved_merge_pushes_it_once_with_one_push_record() {
    let world: RemoteWorld = remote_world("merge-held-lock-push-status");
    let saved: SavedMerge = save_merge_behind_held_lock_in_remote_world(&world);
    settle_service_work(world.repo.as_path());
    let remote_before: String = git_text(
        &world.fixture,
        world.remote.as_path(),
        &["rev-parse", "main"],
    )
    .trim()
    .to_owned();
    release_held_lock(world.repo.as_path());
    put_side_ref_record_first(world.repo.as_path(), true);
    let status: Observed = run_in_remote_world(&world, &["status", "--porcelain=v1"]);
    let said: String = String::from_utf8_lossy(status.stderr.as_slice()).into_owned();
    settle_service_work(world.repo.as_path());
    let remote_after: String = git_text(
        &world.fixture,
        world.remote.as_path(),
        &["rev-parse", "main"],
    )
    .trim()
    .to_owned();
    let local: String = git_text(&world.fixture, world.repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let records_left: usize = records_in(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    )
    .len();
    let pushes: usize = push_records(world.repo.as_path());
    println!(
        "push after status: code={:?} head_is_saved_merge={} remote_moved_to_saved_merge={} remote_was_old={} merge_commits={} records_left={records_left} push_records={pushes} stderr={said:?}",
        status.code,
        local == saved.new_oid,
        remote_after == saved.new_oid,
        remote_after == remote_before,
        merge_count(&world.fixture, world.repo.as_path())
    );
    assert_eq!(status.code, Some(0), "status exits 0: {said}");
    assert_eq!(local, saved.new_oid, "the branch names the saved merge");
    assert_eq!(remote_after, saved.new_oid, "the remote holds the merge");
    assert_eq!(records_left, 0, "both records are gone");
    assert_eq!(pushes, 1, "one push record stands for the merge");
    assert_eq!(
        merge_count(&world.fixture, world.repo.as_path()),
        1,
        "one merge commit stands"
    );
    assert_both_edits_are_kept(world.repo.as_path());
    remove_settled(&world.fixture);
}

/// What:
///  The next wrapped command `git push` after the saved merge:
///  recovery lands the merge and the push carries it,
///  with one push record and one merge commit.
/// Why:
///  A typed push is one of the commands a person may run next while two records stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// saveBehindLock(); removeLock(); sideRecordFirst(); const push = await runInRemoteWorld(world, ['push']);
/// settleServiceWork(); expect(remoteTip()).toBe(saved.newOid); expect(pushRecords()).toBe(1);
/// ```
#[test]
fn a_git_push_as_the_next_command_carries_the_saved_merge_once() {
    let world: RemoteWorld = remote_world("merge-held-lock-push-next");
    let saved: SavedMerge = save_merge_behind_held_lock_in_remote_world(&world);
    settle_service_work(world.repo.as_path());
    release_held_lock(world.repo.as_path());
    put_side_ref_record_first(world.repo.as_path(), true);
    let pushed: Observed = run_in_remote_world(&world, &["push"]);
    let said: String = String::from_utf8_lossy(pushed.stderr.as_slice()).into_owned();
    settle_service_work(world.repo.as_path());
    let remote_after: String = git_text(
        &world.fixture,
        world.remote.as_path(),
        &["rev-parse", "main"],
    )
    .trim()
    .to_owned();
    let local: String = git_text(&world.fixture, world.repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let records_left: usize = records_in(
        world
            .repo
            .join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    )
    .len();
    let pushes: usize = push_records(world.repo.as_path());
    println!(
        "push as next command: code={:?} head_is_saved_merge={} remote_moved_to_saved_merge={} merge_commits={} records_left={records_left} push_records={pushes} stderr={said:?}",
        pushed.code,
        local == saved.new_oid,
        remote_after == saved.new_oid,
        merge_count(&world.fixture, world.repo.as_path())
    );
    assert_eq!(pushed.code, Some(0), "push exits 0: {said}");
    assert_eq!(local, saved.new_oid, "the branch names the saved merge");
    assert_eq!(remote_after, saved.new_oid, "the remote holds the merge");
    assert_eq!(records_left, 0, "both records are gone");
    assert_eq!(pushes, 1, "one push record stands for the merge");
    assert_eq!(
        merge_count(&world.fixture, world.repo.as_path()),
        1,
        "one merge commit stands"
    );
    remove_settled(&world.fixture);
}

/// What:
///  A merge with no person's edit to carry,
///  so the two records name no capture ref.
/// Why:
///  A reader comparing the two records' fields needs the shape a clean checkout leaves too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(lock, ''); await wrapped(['merge', '--no-edit', 'feature']); print(records().map(fields)); expect(carried).toBeUndefined();
/// ```
#[test]
fn a_saved_merge_without_carried_work_leaves_two_records_without_a_capture_ref() {
    let fixture: Fixture = fixture("merge-held-lock-clean-two-records");
    let repo: PathBuf = diverged(&fixture, "repo");
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("an empty index.lock");
    let saved: Observed =
        run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the merge saves itself: {said}");
    let after: Vec<PathBuf> = records_in(
        repo.join(".git/monochromatic-git-policy-cli-merges")
            .as_path(),
    );
    let fields: Vec<String> = after
        .iter()
        .map(|record| {
            let described: String = record_fields(record.as_path());
            println!("clean record {}: {described}", record.display());
            return described;
        })
        .collect();
    assert_eq!(after.len(), 2, "one merge leaves two records");
    for one in &fields {
        assert!(
            one.contains("carried=<none>"),
            "a clean merge names no capture: {fields:?}"
        );
    }
    assert_eq!(
        fields
            .iter()
            .filter(|one| {
                return one.contains("sideRef=<none>");
            })
            .count(),
        1,
        "one record names no side ref: {fields:?}"
    );
    release_held_lock(repo.as_path());
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(status.code, Some(0));
    assert_eq!(
        records_in(
            repo.join(".git/monochromatic-git-policy-cli-merges")
                .as_path()
        ),
        Vec::<PathBuf>::new(),
        "both records are gone after the next command"
    );
    remove_settled(&fixture);
}

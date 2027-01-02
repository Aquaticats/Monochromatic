//! What:
//!  What a person reads from a commit the service refused because the record it writes before it lands one could
//!  not be written:
//!  the folder,
//!  the answer the operating system gave there,
//!  and that nothing in the repository changed.
//! Why:
//!  Issue 6289:
//!  on 2026-11-12 the disk under the wrapper's state folder was full while the repository's own disk had 559 GiB free,
//!  and the refusal sent the person to the service's log for a cause the service knew.
//!  The record's folder is made to refuse a write here,
//!  which is the state a full file system,
//!  a permission and a read-only mount each leave it as,
//!  so no disk is filled for the control.
//!  The first control is the one this round reports red before the change and green after it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const shown = runCommit(fixture, repo, ['commit', '-m', 'x', '--', 'a.txt']);
//! expect(shown.code).toBe(1);
//! expect(stderrOf(shown)).toContain('Permission denied');
//! expect(stderrOf(shown)).toContain('Nothing in the repository changed.');
//! expect(headOf(repo)).toBe(before);
//! ```

use super::client_service::edited_repository;
use super::commit::{
    remove_settled,
    run_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::service_runtime;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    porcelain,
    stderr_of,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::NOTHING_CHANGED;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The commit whose record cannot be written:
/// an ordinary message and one named path,
/// which the service builds itself,
/// so no commit object exists for the refusal to name.
const A_COMMIT_THE_SERVICE_BUILDS: &[&str] = &[
    "commit",
    "--quiet",
    "--message=record refused",
    "--",
    "a.txt",
];

/// The mode of a folder that takes no new file,
/// which is what a full file system,
/// a permission and a read-only mount each leave the record's folder as.
const NO_NEW_FILES: u32 = 0o500;

/// The mode the fixture puts the folder back to,
/// so the fixture can be removed.
const OWNER_WRITES_AGAIN: u32 = 0o700;

/// What:
///  The folder the service's landing board keeps each request's decision record in,
///  read from the journal folder the fixture starts its service with.
/// Why:
///  The unit names `--journal <state>/monochromatic-git-policy-cli/service/<instance>`,
///  and the board's records sit in `busy` below it,
///  which is the folder the write in issue 6289 met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordFolder = join(fixture.root, 'journal', 'busy');
/// ```
fn record_folder(fixture: &Fixture) -> PathBuf {
    return crate::support_fixture_service_start::journal_of_a_worktree(
        fixture,
        fixture.root.join("repo/.git").as_path(),
    )
    .join("busy");
}

/// What:
///  Starts the fixture's service and makes the record's folder take no new file,
///  keeping one entry inside it so a service that starts afterwards cannot clear the folder.
/// Why:
///  The control's cause is the folder itself,
///  and a folder the write cannot be made in is the state a full disk leaves without any disk being filled.
///  An entry inside is what a board's own `remove_dir_all` then meets,
///  so the folder keeps its mode even if the service is started again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serviceRuntime(fixture); writeFileSync(join(folder, 'a-record-an-earlier-run-left'), ''); chmodSync(folder, 0o500);
/// ```
fn keep_the_folder_from_taking_a_file(fixture: &Fixture) -> PathBuf {
    let started: Option<PathBuf> = service_runtime(fixture);
    assert!(
        started.is_some(),
        "the fixture starts the service its commit goes to"
    );
    let folder: PathBuf = record_folder(fixture);
    std::fs::write(folder.join("a-record-an-earlier-run-left"), b"withdrawn\n")
        .expect("an entry the folder keeps");
    std::fs::set_permissions(
        folder.as_path(),
        std::fs::Permissions::from_mode(NO_NEW_FILES),
    )
    .expect("make the record's folder take no new file");
    return folder;
}

/// What:
///  The answer the operating system gives a write in `folder`,
///  taken from the system by the control and never typed.
/// Why:
///  A folder that did not refuse the write fails here,
///  before the sentence that must carry this answer is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = (() => { try { writeFileSync(join(folder, 'a-probe')); } catch (e) { return e; } })();
/// ```
fn the_answer_a_write_meets(folder: &Path) -> std::io::Error {
    return std::fs::File::create(folder.join("a-probe"))
        .expect_err("the record's folder refuses a write");
}

/// The commit one worktree's branch is at.
fn head_of(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["rev-parse", "HEAD"]);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// What:
///  One refusal of a record that could not be written,
///  end to end:
///  what the command printed,
///  the commit it did not make,
///  and the index and worktree it left as they were.
/// Why:
///  The sentence is the promise of issue 6289,
///  and a refusal that changed the person's index or files would be a worse failure than the one it reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = { head: headOf(repo), status: porcelain(fixture, repo) };
/// const shown = runCommit(...);
/// expect(shown.code).toBe(1); expect(stderrOf(shown)).toContain(...);
/// expect(headOf(repo)).toBe(before.head); expect(porcelain(fixture, repo)).toBe(before.status);
/// ```
#[test]
fn a_commit_whose_record_the_folder_refused_says_why_and_changes_nothing() {
    let fixture: Fixture = fixture("a-commit-whose-record-the-folder-refused");
    let repo: PathBuf = edited_repository(&fixture);
    let folder: PathBuf = keep_the_folder_from_taking_a_file(&fixture);
    let refused: std::io::Error = the_answer_a_write_meets(folder.as_path());
    let before_head: String = head_of(&fixture, repo.as_path());
    let before_status: String = porcelain(&fixture, repo.as_path());
    let shown: Observed = run_commit(&fixture, repo.as_path(), A_COMMIT_THE_SERVICE_BUILDS);
    std::fs::set_permissions(
        folder.as_path(),
        std::fs::Permissions::from_mode(OWNER_WRITES_AGAIN),
    )
    .expect("let the fixture be emptied again");
    let words: String = stderr_of(&shown);
    println!("the command printed: {words}");
    assert_eq!(
        refused.raw_os_error(),
        Some(libc::EACCES),
        "this control's cause is the account's permission"
    );
    assert_eq!(
        shown.code,
        Some(1),
        "a commit whose record cannot be written fails: {words}"
    );
    assert!(
        words.contains(folder.display().to_string().as_str()),
        "the sentence names the folder the record was to be written in: {words}"
    );
    assert!(
        words.contains("Permission denied"),
        "and the answer the operating system gave there: {words}"
    );
    assert!(
        !words.contains("os error"),
        "no term the wrapper never shows a person: {words}"
    );
    assert!(
        words.contains(NOTHING_CHANGED),
        "the refusal says nothing in the repository changed: {words}"
    );
    // What: the sentence that sends the person to the log, which this refusal no longer prints for a cause it knows.
    // Why:  issue 6289 is exactly that sentence standing where the folder and the system's answer belong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(words).not.toContain("look at the service's log");
    // ```
    assert!(
        !words.contains("look at the service's log"),
        "the refusal does not send the person to the log for what it can say itself: {words}"
    );
    assert_eq!(
        head_of(&fixture, repo.as_path()),
        before_head,
        "no commit was made: {words}"
    );
    assert_eq!(
        porcelain(&fixture, repo.as_path()),
        before_status,
        "the index and the worktree are as they were: {words}"
    );
    remove_settled(&fixture);
}

/// The message of the commit one worktree's branch is at.
fn subject_of(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let output: std::process::Output = git(fixture, repo, &["log", "-1", "--format=%s"]);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// What:
///  A commit whose record folder was taken away from under a running service lands anyway,
///  because the folder holds nothing but the service's own records and the service makes it again.
/// Why:
///  A threaded run of `the_background_commit_helper::landing_commits::service_land` on one processor answered a commit `unavailable` with
///  `No such file or directory` because `journal/busy` was not there,
///  six admissions,
///  and its client ended `MayNotHaveLanded`
///  (`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`).
///  The project's rule is that a commit never fails,
///  and this control is that state through the command a person types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startService(fixture); rmSync(recordFolder(fixture), { recursive: true });
/// const shown = runCommit(fixture, repo, ['commit', '--quiet', '--message=record refused', '--', 'a.txt']);
/// expect(shown.code).toBe(0); expect(subjectOf(repo)).toBe('record refused');
/// ```
#[test]
fn a_commit_whose_record_folder_was_taken_away_lands_anyway() {
    let fixture: Fixture = fixture("a-commit-whose-record-folder-was-taken-away");
    let repo: PathBuf = edited_repository(&fixture);
    let started: Option<PathBuf> = service_runtime(&fixture);
    assert!(
        started.is_some(),
        "the fixture starts the service its commit goes to"
    );
    // What: the folder the running service made for its decisions, taken away while the service serves.
    // Why:  no decision of any request removes it, so its absence is a state the service mends and never a reason to
    //       refuse the commit.
    let folder: PathBuf = record_folder(&fixture);
    std::fs::remove_dir_all(folder.as_path()).expect("take the record's folder away");
    let before_head: String = head_of(&fixture, repo.as_path());
    let shown: Observed = run_commit(&fixture, repo.as_path(), A_COMMIT_THE_SERVICE_BUILDS);
    let words: String = stderr_of(&shown);
    println!("the command printed: {words}");
    assert_eq!(shown.code, Some(0), "the commit lands: {words}");
    assert_ne!(
        head_of(&fixture, repo.as_path()),
        before_head,
        "a commit was made: {words}"
    );
    assert_eq!(
        subject_of(&fixture, repo.as_path()),
        "record refused",
        "the commit that landed is the one the person asked for: {words}"
    );
    remove_settled(&fixture);
}

/// What:
///  The same refusal for a second cause the folder can meet:
///  the folder cannot be made,
///  because a plain file stands at its name.
/// Why:
///  A sentence that named one fixed cause would read the same here,
///  and the answer must be the system's own,
///  so this control reads a different answer from the same command (issue 6289).
///  The folder's absence is not that cause any more:
///  a folder the service can make again is a commit that lands
///  (`a_commit_whose_record_folder_was_taken_away_lands_anyway`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(folder, { recursive: true }); writeFileSync(folder, 'a file where the folder was'); const shown = runCommit(...);
/// expect(stderrOf(shown)).toContain('Not a directory');
/// ```
#[test]
fn a_commit_whose_record_folder_cannot_be_made_says_its_own_answer() {
    let fixture: Fixture = fixture("a-commit-whose-record-folder-cannot-be-made");
    let repo: PathBuf = edited_repository(&fixture);
    let started: Option<PathBuf> = service_runtime(&fixture);
    assert!(
        started.is_some(),
        "the fixture starts the service its commit goes to"
    );
    let folder: PathBuf = record_folder(&fixture);
    std::fs::remove_dir_all(folder.as_path()).expect("take the record's folder away");
    std::fs::write(folder.as_path(), b"a file where the folder was")
        .expect("a file at the folder's name");
    let refused: std::io::Error = the_answer_a_write_meets(folder.as_path());
    let before_head: String = head_of(&fixture, repo.as_path());
    let shown: Observed = run_commit(&fixture, repo.as_path(), A_COMMIT_THE_SERVICE_BUILDS);
    let words: String = stderr_of(&shown);
    println!("the command printed: {words}");
    assert_eq!(
        refused.raw_os_error(),
        Some(libc::ENOTDIR),
        "this control's cause is the file standing at the folder's name"
    );
    assert_eq!(
        shown.code,
        Some(1),
        "a commit whose record cannot be written fails: {words}"
    );
    assert!(
        words.contains("Not a directory"),
        "the sentence names this cause's own answer: {words}"
    );
    assert!(
        !words.contains("Permission denied"),
        "and not another cause's words: {words}"
    );
    assert!(
        words.contains(folder.display().to_string().as_str()),
        "it names the folder the record was to be written in: {words}"
    );
    assert!(
        words.contains(NOTHING_CHANGED),
        "the refusal says nothing in the repository changed: {words}"
    );
    assert_eq!(
        head_of(&fixture, repo.as_path()),
        before_head,
        "no commit was made: {words}"
    );
    std::fs::remove_file(folder.as_path())
        .expect("take the file that stood at the folder's name away");
    remove_settled(&fixture);
}

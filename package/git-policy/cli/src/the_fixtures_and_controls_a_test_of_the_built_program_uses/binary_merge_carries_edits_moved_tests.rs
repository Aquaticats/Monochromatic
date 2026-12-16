//! What:
//!  An isolated merge that has landed and is still carrying the person's work,
//!  while another command lands a commit on the same branch.
//! Why:
//!  Dozens of agents run Git in one worktree at once (`SPEC.md`,
//! "Merges and commits never fail"),
//!  and the window between the merge's own update and its carry is long enough for one of them to land a commit in it.
//!  The carry then finds the merge's paths holding that commit's content,
//!  and the record and the ref that keep every byte of the person's work are the only copy left of the older layer.
//!  `never discard user data` says the bytes stay,
//!  and the answer a recovery already gives for a killed merge is the one these controls demand of a running command:
//!  the person's layers are merged with the branch as it is now,
//!  the later commit stands,
//!  and the command exits 0.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const paused = pausedAt('merge-applied'); commit('another session'); const ran = paused.released();
//! expect(ran.code).toBe(0); expect(read('a.txt')).toContain('the person line'); expect(head()).toBe(landed);
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::merge_carries_edits::{
    FEATURE_THIRD,
    PERSON_LINE,
    diverged,
    on_main_a,
    records,
    said,
    side_refs,
    status,
    text_at,
};
use super::merge_carries_edits_kill::{
    Paused,
    edited,
    paused_at,
};
use super::merge_at_once_index::{
    Held,
    MARKER_PATIENCE,
    finish_merge,
    hold_the_merge_at,
    installing_mark,
    spawn_to_logs,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::git;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    TransactionOwner,
    parse_transaction_owner,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

/// The line another session commits to the very path this merge carries.
const LANDED_LINE: &str = "another session's committed line";

/// The line the agent branch appends to the same path,
/// which the second merge lands once it has waited for the first merge's carry.
const AGENT_LINE: &str = "another agent's committed line";

/// The prefix of the line a merge prints while another merge holds the install mark,
/// from `notice_line` in
/// `src/combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_install_guard_waiting.rs:243`.
const WAIT_LINE_PREFIX: &str =
    "still waiting for the merge that is installing its result in this worktree (process ";

/// How often a control looks for a line in a log.
const LOG_POLL: Duration = Duration::from_millis(20);

/// What:
///  The promises a merge that met a commit landing under it keeps,
/// read from the checkout alone:
///  the branch holds the commit that landed,
///  and nothing of the merge's own bookkeeping outlives the person's bytes.
/// Why:
///   The merge is the parent of the branch here,
/// so the two-parent check of a finished merge is the wrong one:
///  what must hold is that the other command's commit was not rewritten,
/// and that no record or ref is left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(head()).toBe(landed); expect(records()).toBe(''); expect(sideRefs()).toBe('');
/// ```
fn assert_the_later_commit_stands(
    fixture: &Fixture,
    repo: &Path,
    landed: &str,
    label: &str,
) {
    assert_eq!(
        git_text(fixture, repo, &["rev-parse", "HEAD"]),
        landed,
        "{label}: the branch holds the commit that landed"
    );
    assert!(
        !repo.join(".git/MERGE_HEAD").exists(),
        "{label}: no MERGE_HEAD is left"
    );
    assert_eq!(
        git_text(
            fixture,
            repo,
            &["--no-optional-locks", "ls-files", "--unmerged"]
        ),
        "",
        "{label}: no unmerged entry"
    );
    assert_eq!(records(repo), "", "{label}: no merge record is left");
    assert_eq!(side_refs(fixture, repo), "", "{label}: no side ref is left");
}

/// Wait until `log` holds `line`,
/// failing at `MARKER_PATIENCE`,
/// or as soon as `child` ends without saying it.
fn wait_until_log_says(
    log: &Path,
    line: &str,
    child: &mut Child,
    what: &str,
) {
    let began: Instant = Instant::now();
    loop {
        let said: String = std::fs::read_to_string(log).unwrap_or_default();
        if said.contains(line) {
            return;
        }
        if let Some(status) = child.try_wait().expect("the command's status") {
            panic!("{what} ({line:?}) was not said; the command ended {status:?}: {said}");
        }
        assert!(
            began.elapsed() < MARKER_PATIENCE,
            "{what} ({line:?}) was not said within {MARKER_PATIENCE:?}: {said}"
        );
        std::thread::sleep(LOG_POLL);
    }
}

/// A commit another session lands on this very branch while the merge is between its own update and its carry:
/// the later commit stands,
/// the person's unsaved line comes back onto the branch as it is now,
/// and the merge exits 0 with no record and no side ref left.
#[test]
fn an_edit_survives_a_commit_that_lands_while_the_carry_runs() {
    let fixture: Fixture = fixture("carry-live-commit");
    let repo: PathBuf = edited(&fixture, "repo");
    let paused: Paused = paused_at(&fixture, repo.as_path(), "merge-applied");
    // Another session commits a change to the very path this merge carries, on this very branch.
    let merged: String = text_at(repo.as_path(), "a.txt").expect("a.txt holds the merge");
    assert!(
        merged.contains(FEATURE_THIRD),
        "the merge landed before the other commit: {merged:?}"
    );
    assert!(
        !merged.contains(PERSON_LINE),
        "the person's line is in the capture, not in the file: {merged:?}"
    );
    std::fs::write(repo.join("a.txt"), format!("{merged}{LANDED_LINE}\n"))
        .expect("the other session's edit");
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--all",
            "--message=another session's commit",
        ],
    );
    let landed: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let output: Output = paused.released("merge-applied");
    let words: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the merge exits 0 with the other session's commit standing: {words}"
    );
    assert_the_later_commit_stands(
        &fixture,
        repo.as_path(),
        landed.as_str(),
        "a commit landing during the carry",
    );
    let after: String = text_at(repo.as_path(), "a.txt").expect("a.txt is there");
    assert!(
        after.contains(LANDED_LINE),
        "the other session's line stands in the file: {after:?}"
    );
    assert!(
        after.contains(FEATURE_THIRD),
        "the merge's own line is in the file: {after:?}"
    );
    assert!(
        after.contains(PERSON_LINE),
        "the person's earlier line is merged onto the branch as it is now: {after:?}"
    );
    assert_eq!(
        status(&fixture, repo.as_path()),
        " M a.txt\n",
        "the person's line is still unsaved: {words}"
    );
    assert!(
        words.contains("moved to"),
        "the command says the branch moved under the carry: {words}"
    );
    remove_settled(&fixture);
}

/// The interleaving the audit reported,
/// in the order the install mark gives it now:
/// a second wrapped merge starts while the first merge is paused in its carry,
/// says that it waits and which process it waits for,
/// the first is let go and exits 0,
/// the second then lands and exits 0,
/// the second agent's commit and line survive,
/// and the person's earlier unsaved line is merged onto that new head rather than dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdTheMergeAt('merge-applied'); const second = spawn(['merge','--no-edit','agent']);
/// await waitForTheLine(second.stderr, 'still waiting for the merge that is installing its result in this worktree (process ');
/// expect(second.stderr).toContain(`(process ${holderPid},`);
/// expect(held.release()).toBe(0); expect(await second).toExit(0);
/// expect(bothMergesAreIn(HEAD)).toBe(true); expect(read('a.txt')).toContain(AGENT_LINE + PERSON_LINE + FEATURE_THIRD);
/// expect(indexTree()).toEqual(headTree()); expect(noMarkAndNoRecord()).toBe(true);
/// ```
#[test]
fn an_edit_survives_a_second_merge_that_lands_while_the_carry_runs() {
    let fixture: Fixture = fixture("carry-live-second-merge");
    let repo: PathBuf = diverged(&fixture, "repo");
    // The branch a second agent merged while the first merge carries: it appends a line to the very same file.
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "agent"],
    );
    std::fs::write(repo.join("a.txt"), format!("{}{AGENT_LINE}\n", on_main_a()))
        .expect("the agent branch's edit");
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=agent branch work"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(
        repo.join("a.txt"),
        format!("{}{PERSON_LINE}\n", on_main_a()),
    )
    .expect("the person's unsaved line");
    let held: Held = hold_the_merge_at(&fixture, repo.as_path(), "merge-applied");
    let second_err: PathBuf = fixture.root.join("second.stderr.log");
    let second_out: PathBuf = fixture.root.join("second.stdout.log");
    let mut second_command: Command =
        wrapped_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "agent"]);
    let mut second_child: Child = spawn_to_logs(
        &mut second_command,
        second_out.as_path(),
        second_err.as_path(),
    );
    wait_until_log_says(
        second_err.as_path(),
        WAIT_LINE_PREFIX,
        &mut second_child,
        "the second merge's wait line",
    );
    let waited: String =
        std::fs::read_to_string(second_err.as_path()).expect("the second merge's log");
    let mark: PathBuf = installing_mark(repo.as_path());
    let mark_bytes: Vec<u8> = std::fs::read(mark.as_path())
        .expect("the first merge holds its install mark while it carries");
    let owner: TransactionOwner =
        parse_transaction_owner(mark_bytes.as_slice()).expect("the install mark names its owner");
    let waiting_for: String = format!("(process {},", owner.owner_pid);
    assert!(
        waited.contains(waiting_for.as_str()),
        "the second merge says it waits and for whom: {waited}"
    );
    let first_code: Option<i32> = held.release();
    let first_words: String =
        std::fs::read_to_string(fixture.root.join("held.stderr")).unwrap_or_default();
    assert_eq!(
        first_code,
        Some(0),
        "the first merge exits 0: {first_words}"
    );
    let second_words: String = finish_merge(second_child, second_err.as_path(), "the second merge");
    let landed: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    assert_the_later_commit_stands(
        &fixture,
        repo.as_path(),
        landed.as_str(),
        "a second merge waiting for the carry",
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "2",
        "HEAD holds both merges: {second_words}"
    );
    let after: String = text_at(repo.as_path(), "a.txt").expect("a.txt is there");
    assert!(
        after.contains(AGENT_LINE),
        "the second agent's line stands in the file: {after:?}"
    );
    assert!(
        after.contains(PERSON_LINE),
        "the person's earlier line is merged onto the new head: {after:?}"
    );
    assert!(
        after.contains(FEATURE_THIRD),
        "the first merge's line is in the file too: {after:?}"
    );
    let head: String = git_text(&fixture, repo.as_path(), &["show", "HEAD:a.txt"]);
    assert!(
        head.contains(AGENT_LINE),
        "the new head holds the second agent's line: {head:?}"
    );
    assert!(
        head.contains(FEATURE_THIRD),
        "the new head holds the first merge's line: {head:?}"
    );
    assert!(
        !head.contains(PERSON_LINE),
        "the person's line is not in the branch: {head:?}"
    );
    let index_tree: String = git_text(&fixture, repo.as_path(), &["write-tree"])
        .trim()
        .to_owned();
    let head_tree: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^{tree}"])
        .trim()
        .to_owned();
    assert_eq!(
        index_tree, head_tree,
        "the index and HEAD agree on everything else: {second_words}"
    );
    assert_eq!(
        status(&fixture, repo.as_path()),
        " M a.txt\n",
        "the person's line is still unsaved: {second_words}"
    );
    assert!(!mark.exists(), "no install mark is left after both merges");
    remove_settled(&fixture);
}

/// What:
///  A branch another command moved off the merge while its carry ran:
///  the merge exits 0,
///  keeps the record and the capture ref,
///  says where the person's bytes are,
///  and the next command puts them back.
/// Why:
///   A commit that is not built on the merge is one this command may not write the merge's paths over,
/// and the owner's bar is that the command ends and nothing of the person's is removed
/// (`never discard user data`,
///  "Merges and commits never fail").
/// A record that no later command can settle would be worse than the defect,
/// so the next command must finish it,
///  which is what the exit status of `git merge-base --is-ancestor` decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paused = pausedAt('merge-applied'); resetHard('HEAD^1'); commitEmpty(); const ran = paused.released();
/// expect(ran.code).toBe(0); expect(records()).not.toBe(''); await wrapped(['status']); expect(read('a.txt')).toContain('the person line');
/// ```
#[test]
fn an_edit_survives_a_branch_another_command_moved_off_the_merge() {
    let fixture: Fixture = fixture("carry-live-moved-away");
    let repo: PathBuf = edited(&fixture, "repo");
    let paused: Paused = paused_at(&fixture, repo.as_path(), "merge-applied");
    // Another command puts the branch back on the merge's first parent and commits there: not built on the merge.
    git(&fixture, repo.as_path(), &["reset", "--hard", "HEAD^1"]);
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=a branch off the merge",
        ],
    );
    let away: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let output: Output = paused.released("merge-applied");
    let words: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the merge ends and names where the bytes are: {words}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        away,
        "the branch stays where the other command left it"
    );
    assert!(
        words.contains("not built on this merge"),
        "the line says the commit is not built on the merge: {words}"
    );
    assert!(
        !records(repo.as_path()).is_empty(),
        "the record stays, because the person's bytes are not back in the file: {words}"
    );
    assert!(
        side_refs(&fixture, repo.as_path()).contains("refs/cli-git/carried/"),
        "the capture ref stays with the bytes: {words}"
    );
    assert_eq!(
        text_at(repo.as_path(), "a.txt").as_deref(),
        Some(on_main_a().as_str()),
        "the file holds what the other command left"
    );
    // The next command in the worktree is what settles the record and puts the person's work back.
    let next: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    assert_eq!(
        next.code,
        Some(0),
        "the next command finishes the record instead of refusing: {}",
        said(&next)
    );
    let back: String = text_at(repo.as_path(), "a.txt").expect("a.txt is there");
    assert!(
        back.contains(PERSON_LINE),
        "the person's line is back: {back:?}"
    );
    assert_eq!(
        records(repo.as_path()),
        "",
        "the record went once the bytes were back"
    );
    assert_eq!(
        side_refs(&fixture, repo.as_path()),
        "",
        "the capture ref went with it"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        away,
        "the branch is still the other command's"
    );
    remove_settled(&fixture);
}

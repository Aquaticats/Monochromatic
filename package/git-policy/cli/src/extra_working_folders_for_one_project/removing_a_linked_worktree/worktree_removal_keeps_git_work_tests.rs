//! What:
//!  Controls of the question what Git work a removal would leave named by nothing:
//!  the records it reads,
//!  and the check of a record nothing can be answered from.
//! Why:
//!  The reading of one record decides whether a worktree is kept or destroyed,
//!  so each shape it accepts or refuses is stated by a control of its own:
//!  a reflog line or a lock file Git would not read names nothing.
//!  A worktree's own `HEAD` record has its controls beside its reading
//!  (`worktree_removal_detached_head_tests.rs`),
//!  and the sentence a person reads beside the words it is written from
//!  (`worktree_removal_the_sentence_a_person_reads_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(reflogLineNames(line)).toBeUndefined();
//! ```

use super::{
    is_a_reflog_file_name,
    reflog_line_names,
    the_answers_git_gave,
    the_message_of_a_reflog_line,
    the_same_object_name,
    the_worktrees_it_takes,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A lock file a killed Git left below `logs` is no reflog.
/// Why:
///  Git's own reader skips every file whose name is no ref name,
///  and reading a lock's lines as names once authorized a removal that took the only name of a commit.
#[test]
fn a_lock_file_a_killed_git_left_is_no_reflog() {
    assert!(is_a_reflog_file_name(b"HEAD"));
    assert!(is_a_reflog_file_name(b"refs/heads/feature"));
    assert!(!is_a_reflog_file_name(b"HEAD.lock"));
    assert!(!is_a_reflog_file_name(b"HEAD "));
}

/// What:
///  A line Git did not write as a reflog entry names nothing,
///  and one it did write names the commit it left and the commit it moved to.
/// Why:
///  The two names of a reflog line are what a removal asks about,
///  so a line of another shape is skipped rather than read as a name.
#[test]
fn a_reflog_line_git_did_not_write_names_nothing() {
    let old: String = String::from("1".repeat(40));
    let new: String = String::from("2".repeat(40));
    let written: String =
        format!("{old} {new} Fixture <fixture@example.invalid> 1700000000 +0000\tcommit\n");
    assert_eq!(
        reflog_line_names(written.as_bytes()),
        Some((old.clone(), new.clone()))
    );
    assert_eq!(reflog_line_names(b"not a reflog line\n"), None);
    assert_eq!(
        reflog_line_names(format!("{old} {new} Fixture _ 1700000000 +0000\tcommit\n").as_bytes()),
        None
    );
}

/// What:
///  A removal takes the worktree it names first.
/// Why:
///  Every question of the guard reads this list,
///  so the worktree the person typed is the one a report about it names first.
#[test]
fn the_worktrees_a_removal_takes_begin_with_the_one_it_names() {
    let taken: Vec<super::Taken> = the_worktrees_it_takes(
        Path::new("/repo/.git"),
        Path::new("/repo/topic"),
        Path::new("/repo/.git/worktrees/topic"),
    )
    .expect("a common directory that holds no registration");
    assert_eq!(taken.len(), 1);
    assert_eq!(taken[0].root, Path::new("/repo/topic"));
    assert_eq!(taken[0].admin, Path::new("/repo/.git/worktrees/topic"));
}

/// What:
///  Two object names are the same object whatever case each was written in.
/// Why:
///  This is the comparison Git makes of two names,
///  and every other answer here rests on it.
#[test]
fn two_object_names_are_compared_as_git_compares_them() {
    assert!(the_same_object_name("0f1af2e0f295", "0F1AF2E0F295",));
    assert!(!the_same_object_name("0f1af2e0f295", "0f1af2e0f296",));
}

/// What:
///  The message of a reflog line is every byte after its first tab,
///  and a line of the older shape holds none.
/// Why:
///  Git prints the message of the entry it judged beside its answer,
///  so the message is what proves which entry an answer belongs to,
///  and a log Git wrote may hold a line of either shape.
#[test]
fn a_reflog_lines_message_is_what_follows_its_first_tab() {
    assert_eq!(
        the_message_of_a_reflog_line(
            b"1 2 Fixture <fixture@example.invalid> 1700000000 +0000\tcommit: c1\n"
        ),
        "commit: c1"
    );
    assert_eq!(
        the_message_of_a_reflog_line(
            b"1 2 Fixture <fixture@example.invalid> 1700000000 +0000 commit: c1\n"
        ),
        ""
    );
}

/// What:
///  Each word Git 2.56.1 writes in a dry run's answer is read as the decision it is,
///  and an answer about other entries than the ones read is no answer.
/// Why:
///  The reading is the whole of what ties an answer to an entry:
///  a shape it did not expect must keep the worktree rather than count an entry as a name,
///  and an answer about a different number of entries or about other messages belongs to lines this program
///  did not read.
///  Both spacings after a word are measured:
///  `keep commit: c1` from a dry run over a reference named on the command line,
///  and `would prune  commit (amend): c2` with two spaces from the same run.
#[test]
fn the_answers_a_dry_run_gives_are_read_against_the_entries_it_was_asked_about() {
    let messages: Vec<&str> = vec!["commit: c1", "commit (amend): c2"];
    assert_eq!(
        the_answers_git_gave(
            "keep commit: c1\nwould prune  commit (amend): c2\n",
            &messages
        ),
        Ok(Some(vec![true, false]))
    );
    assert_eq!(
        the_answers_git_gave(
            "keep commit: c1\nwould prune commit (amend): c2\n",
            &messages
        ),
        Ok(Some(vec![true, false]))
    );
    assert_eq!(
        the_answers_git_gave("prune  commit: c1\nprune  commit (amend): c2\n", &messages),
        Ok(Some(vec![false, false]))
    );
    assert_eq!(
        the_answers_git_gave("keep commit: c1\n", &messages),
        Ok(None)
    );
    assert_eq!(
        the_answers_git_gave("keep commit: c1\nkeep commit: c3\n", &messages),
        Ok(None)
    );
    let refused: Result<Option<Vec<bool>>, String> =
        the_answers_git_gave("dropped commit: c1\n", &messages);
    assert!(
        refused
            .expect_err("a word Git does not write keeps the worktree")
            .contains("neither keeping nor pruning"),
    );
}

/// What:
///  More references than one question may name are asked about in portions,
///  and no one question's arguments hold all of them.
/// Why:
///  Issue 7320 measured one command line of 7,318 refs at 676,529 characters;
///  Git's `--all` cannot replace the names because it also reads other worktrees' logs and orphan logs,
///  so the same references are asked in bounded portions and their answers keep the entries' order.
#[test]
fn more_references_than_one_question_names_are_asked_about_in_portions() {
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_entries_gits_own_expiry_keeps::{
        REFERENCES_PER_EXPIRY_CALL,
        expiry_call_arguments,
        portions_of_references,
    };
    let count: usize = REFERENCES_PER_EXPIRY_CALL.saturating_add(1);
    let references: Vec<String> = (0..count)
        .map(|index| return format!("refs/heads/topic-{index}"))
        .collect();
    let asked: Vec<&str> = references.iter().map(String::as_str).collect();
    let portions = portions_of_references(asked.as_slice());
    assert!(
        portions.len() > 1,
        "more references than one question names take more than one question"
    );
    let mut asked_again: Vec<String> = Vec::new();
    for portion in portions {
        let arguments: Vec<std::ffi::OsString> =
            expiry_call_arguments(Path::new("/repo/.git"), &asked[portion.clone()]);
        let reference_words: Vec<String> = arguments
            .iter()
            .map(|word| return word.to_string_lossy().into_owned())
            .filter(|word| return word.starts_with("refs/"))
            .collect();
        assert!(
            reference_words.len() <= REFERENCES_PER_EXPIRY_CALL,
            "one question names at most the bound: {}",
            reference_words.len()
        );
        assert!(
            reference_words.len() < asked.len(),
            "one question never names every reference"
        );
        asked_again.extend(reference_words);
    }
    assert_eq!(
        asked_again, references,
        "every reference is asked about once, in its order"
    );
}

/// What:
///  A repository and a linked worktree whose branch's commit has landed on `main`.
/// Why:
///  The proof lets such a worktree go,
///  and both controls here delete its branch between the reference listing and a Git question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = aLandedWorktreeWithItsBranch('ref-gone-reflog-expiry');
/// ```
struct ALandedWorktree {
    /// The fixture root the control removes when it ends.
    root: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The linked worktree on `feature`.
    worktree: PathBuf,
    /// The linked worktree's own Git directory.
    admin: PathBuf,
}

/// What:
///  The repository every control here starts from:
///  an empty commit on `main`,
///  a linked worktree on `feature` with one commit,
///  and `main` fast-forwarded onto that commit.
/// Why:
///  The commit is reachable from `main` after the branch is deleted,
///  so the second round of the proof proves it needs no surviving reference of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLandedWorktreeWithItsBranch(name: string): ALandedWorktree;
/// ```
fn a_landed_worktree_with_its_branch(name: &str) -> ALandedWorktree {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "repo");
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "feature", "../linked"],
    );
    let worktree: PathBuf =
        std::fs::canonicalize(root.join("linked")).expect("the linked worktree's path");
    std::fs::write(worktree.join("feature.txt").as_path(), b"feature\n")
        .expect("a tracked file in the worktree");
    git(worktree.as_path(), &["add", "--", "feature.txt"]);
    git(
        worktree.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=feature",
            "--",
            "feature.txt",
        ],
    );
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let common: PathBuf =
        std::fs::canonicalize(main.join(".git")).expect("the common Git directory");
    let admin: PathBuf = common.join("worktrees").join("linked");
    return ALandedWorktree {
        root,
        common,
        worktree,
        admin,
    };
}

/// What:
///  A Git context whose program deletes `branch` right before a named Git question runs the real Git,
///  and records every start.
/// Why:
///  The moment a branch disappears between the proof's listing and its question is brought about
///  with no sleeping and no racing loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = aGitDeletingTheBranchBefore(made, 'expire', branch, log, standIn);
/// ```
fn a_git_deleting_the_branch_before(
    made: &ALandedWorktree,
    question_word: &str,
    branch: &str,
    log: &Path,
    program: &Path,
) -> GitContext {
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nfor word in \"$@\"; do\n  if [ \"$word\" = \"{question_word}\" ]; then\n    '{REAL_GIT}' --git-dir '{}' update-ref -d '{branch}'\n  fi\ndone\nexec '{REAL_GIT}' \"$@\"\n",
        log.display(),
        made.common.display(),
    );
    executable(program, script.as_bytes());
    let mut context: GitContext = git_context();
    context.real_git = program.to_path_buf();
    return context;
}

/// What:
///  The lines the stand-in Git recorded naming one of the question's words.
/// Why:
///  A green control shows the proof listed the references again and asked the failed question a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = startsNaming(log, 'rev-list'); expect(asked).toBeGreaterThanOrEqual(2);
/// ```
fn starts_naming(
    log: &Path,
    word: &str,
) -> usize {
    let recorded: String = std::fs::read_to_string(log).unwrap_or_default();
    return recorded
        .lines()
        .filter(|line| return line.split_ascii_whitespace().any(|one| return one == word))
        .count();
}

/// What:
///  A branch deleted before `git reflog expire --dry-run` is listed again and asked again,
///  and the worktree holding a commit only the amended branch's record names may be removed.
/// Why:
///  The reflog expiry question named a reference from the listing before it,
///  and Git refused the whole question once that reference was gone;
///  a second listing and question prove the worktree holds nothing unreachable.
///  The commit an amend took off the branch is reached by no reference,
///  so the second step asks the reflog expiry question.
#[test]
fn a_branch_deleted_before_the_reflog_expiry_question_is_listed_and_asked_again() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("ref-gone-reflog-expiry");
    an_amended_away_commit(made.worktree.as_path());
    git(
        made.worktree.as_path(),
        &["update-ref", "refs/heads/gone", "HEAD"],
    );
    let log: PathBuf = made.root.join("git-starts.log");
    let program: PathBuf = made.root.join("git-deleting-before-expiry");
    let context: GitContext = a_git_deleting_the_branch_before(
        &made,
        "expire",
        "refs/heads/gone",
        log.as_path(),
        program.as_path(),
    );
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    let asked: usize = starts_naming(log.as_path(), "expire");
    remove(made.root.as_path());
    assert_eq!(
        said, None,
        "the worktree whose branch disappeared during the proof may go: {said:?}"
    );
    assert!(
        asked >= 2,
        "the proof asked reflog expiry again after the branch went: {asked}"
    );
}

/// What:
///  A branch deleted before `git rev-list --objects` is listed again and asked again,
///  and the worktree whose branch landed may be removed.
/// Why:
///  The reachability question named a surviving reference from the listing before it,
///  and Git refused the whole question once that reference was gone;
///  a second listing and question prove the worktree holds nothing unreachable.
/// What:
///  A Git context whose program records every start and then runs the real Git.
/// Why:
///  A control counts the questions the proof asks by reading that record,
///  so the proof runs against a real repository under the recording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context = aGitRecordingEveryStart(logPath, programPath);
/// ```
fn a_git_recording_every_start(
    log: &Path,
    program: &Path,
) -> GitContext {
    // What:     a shell program that writes its arguments to the record and then runs the real Git with them.
    // Why:      every start the proof makes is one line of the record, whatever question it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(program, `#!/bin/sh\nprintf '%s\\n' "$*" >> '${log}'\nexec '${REAL_GIT}' "$@"\n`);
    // ```
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        REAL_GIT,
    );
    executable(program, script.as_bytes());
    let mut context: GitContext = git_context();
    context.real_git = program.to_path_buf();
    return context;
}

/// What:
///  The reference words one recorded start names after the word `expire`,
///  over every recorded start.
/// Why:
///  The count a removal answers for is the references its expiry question names,
///  and a question that names none of another branch's references takes no lock on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = expiryReferenceWords(logPath); // ['refs/heads/feature', ...]
/// ```
fn expiry_reference_words(log: &Path) -> Vec<String> {
    let recorded: String = std::fs::read_to_string(log).unwrap_or_default();
    let mut asked: Vec<String> = Vec::new();
    for line in recorded.lines() {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        if !words.iter().any(|one| return *one == "expire") {
            continue;
        }
        for word in words {
            if word.starts_with("refs/") || word == "HEAD" {
                asked.push(word.to_owned());
            }
        }
    }
    return asked;
}

/// What:
///  The branch names `refs/heads/many-0` to `refs/heads/many-59` added to a repository,
///  each at the commit its worktree's `HEAD` names.
/// Why:
///  A repository with many branches is the state the audit measured,
///  where an expiry question over every reference grows with the branch count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addManyBranches(worktreePath); // 60 branches
/// ```
fn add_many_branches(worktree: &Path) {
    for index in 0..60 {
        git(
            worktree,
            &[
                "update-ref",
                format!("refs/heads/many-{index}").as_str(),
                "HEAD",
            ],
        );
    }
}

/// What:
///  A proof over a repository with sixty other branches starts no `reflog expire` question at all,
///  and names no reference of them.
/// Why:
///  `git reflog expire` locks every reference it is given,
///  dry run included
///  (`files_reflog_expire` in Git 2.98.0's `refs/files-backend.c` locks the reference before it reads an entry),
///  so a removal that asks it over every branch takes a lock on a reference of anybody else and grows with the
///  branch count.
///  The landed worktree's commits are named by the branch that landed them,
///  so no log entry needs asking about to let it go.
#[test]
fn a_removal_proof_over_many_branches_starts_no_reflog_expiry_question() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("many-branches-no-expiry");
    add_many_branches(made.worktree.as_path());
    let log: PathBuf = made.root.join("git-starts.log");
    let program: PathBuf = made.root.join("git-recording-starts");
    let context: GitContext = a_git_recording_every_start(log.as_path(), program.as_path());
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    let asked: Vec<String> = expiry_reference_words(log.as_path());
    let starts: usize = std::fs::read_to_string(log.as_path())
        .unwrap_or_default()
        .lines()
        .count();
    remove(made.root.as_path());
    assert_eq!(said, None, "the landed worktree may go: {said:?}");
    assert!(
        starts >= 3,
        "the proof asked its other questions: {starts} starts recorded"
    );
    assert!(
        asked.is_empty(),
        "no reflog expiry question names a reference: {asked:?}"
    );
}

/// What:
///  A lock file standing on another branch,
///  as a commit of that branch makes while it runs,
///  stops neither the proof nor,
///  once it goes,
///  that branch's next update.
/// Why:
///  The lock file is the state a concurrent `git update-ref` holds:
///  while it stands the update is refused,
///  which the first arm proves,
///  and a proof that took no lock on that reference answers the same with it standing as without it.
#[test]
fn a_lock_on_another_branch_stops_neither_the_proof_nor_its_next_update() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("other-branch-locked");
    add_many_branches(made.worktree.as_path());
    let lock: PathBuf = made.common.join("refs/heads/many-0.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock file a concurrent update holds");
    let refused: std::process::Output = git_output(
        made.worktree.as_path(),
        &["update-ref", "refs/heads/many-0", "HEAD"],
    );
    let said: Option<String> = git_work_it_would_destroy(
        &git_context(),
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    std::fs::remove_file(lock.as_path()).expect("the lock file goes");
    git(
        made.worktree.as_path(),
        &["update-ref", "refs/heads/many-0", "HEAD"],
    );
    remove(made.root.as_path());
    assert!(
        !refused.status.success(),
        "the standing lock refuses an update of that branch: {}",
        String::from_utf8_lossy(refused.stderr.as_slice())
    );
    assert_eq!(
        said, None,
        "the proof answers the same with another branch locked: {said:?}"
    );
}

/// What:
///  The text one Git start printed,
///  trimmed and owned.
/// Why:
///  Fixtures read each object name Git prints the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPrintedObjectName(output: Output): string { return output.stdout.trim(); }
/// ```
fn a_printed_object_name(output: std::process::Output) -> String {
    let shown: Vec<u8> = output.stdout;
    return String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
}

/// What:
///  The commit an amend in the linked worktree took off its branch,
///  and that branch's tip after the amend.
/// Why:
///  The amended-away commit is named by the worktree's own `HEAD` log,
///  which dies with it,
///  and by the branch's log in the common directory,
///  which outlives it,
///  so a control states its name from the worktree itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = anAmendedAwayCommit(worktreePath);
/// ```
fn an_amended_away_commit(worktree: &Path) -> String {
    let tracked: PathBuf = worktree.join("feature.txt");
    std::fs::write(tracked.as_path(), b"before the amend\n").expect("an edit to a tracked file");
    git(worktree, &["add", "--", "feature.txt"]);
    git(
        worktree,
        &[
            "commit",
            "--quiet",
            "--message=before the amend",
            "--",
            "feature.txt",
        ],
    );
    let shown: Vec<u8> = git(worktree, &["rev-parse", "HEAD"]).stdout;
    let commit: String = String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
    std::fs::write(tracked.as_path(), b"after the amend\n").expect("an edit to a tracked file");
    git(
        worktree,
        &[
            "commit",
            "--quiet",
            "--all",
            "--amend",
            "--message=the amended commit",
        ],
    );
    return commit;
}

/// What:
///  A commit an amend took off the worktree's branch,
///  which the branch's own log still names inside Git's expiry,
///  lets the worktree go.
/// Why:
///  The branch log outlives the removal and Git's collection keeps what a kept entry names,
///  so the commit is saved elsewhere however the removal answers about the worktree's own logs.
#[test]
fn a_commit_a_live_branch_log_entry_names_lets_the_worktree_go() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("amended-commit-live-entry");
    let commit: String = an_amended_away_commit(made.worktree.as_path());
    let log: PathBuf = made.root.join("git-starts.log");
    let program: PathBuf = made.root.join("git-recording-starts");
    let context: GitContext = a_git_recording_every_start(log.as_path(), program.as_path());
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    let asked: Vec<String> = expiry_reference_words(log.as_path());
    remove(made.root.as_path());
    assert_eq!(
        said, None,
        "a live entry of the branch log names it past the removal: {commit}"
    );
    assert!(
        asked.iter().any(|one| return one == "refs/heads/feature"),
        "the second step asked the branch's reflog expiry: {asked:?}"
    );
}

/// What:
///  The same commit under a pattern expiry of `all` for its branch keeps the worktree,
///  and the reason names the commit.
/// Why:
///  Git's expiry for `refs/heads/feature` then takes every entry of its log,
///  so the entry names nothing a collection keeps:
///  the pattern setting must count as Git counts it,
///  or the removal destroys the only name that outlives it.
#[test]
fn a_commit_a_pattern_expiry_of_all_takes_keeps_the_worktree() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("amended-commit-pattern-expiry");
    let commit: String = an_amended_away_commit(made.worktree.as_path());
    git(
        made.worktree.as_path(),
        &["config", "gc.refs/heads/feature.reflogExpire", "all"],
    );
    let log: PathBuf = made.root.join("git-starts.log");
    let program: PathBuf = made.root.join("git-recording-starts");
    let context: GitContext = a_git_recording_every_start(log.as_path(), program.as_path());
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    let asked: Vec<String> = expiry_reference_words(log.as_path());
    remove(made.root.as_path());
    assert!(
        asked.iter().any(|one| return one == "refs/heads/feature"),
        "the second step asked the branch's reflog expiry: {asked:?}"
    );
    let reason: String = said.expect("an expiry of all takes the only surviving entry");
    assert!(
        reason.contains(&commit[..12]),
        "the reason names the commit: {reason}"
    );
}

/// What:
///  A commit a branch's log names only through a descendant,
///  and the worktree whose detached HEAD names the ancestor.
/// Why:
///  Reachability keeps an ancestor of a name a log holds even when no line names the ancestor itself;
///  a proof that compared object names alone would strand it.
#[test]
fn a_commit_a_branch_log_names_only_by_a_descendant_lets_the_worktree_go() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("log-descendant-names-commit");
    let base: String = a_printed_object_name(git(made.worktree.as_path(), &["rev-parse", "HEAD"]));
    let tree: String =
        a_printed_object_name(git(made.worktree.as_path(), &["rev-parse", "HEAD^{tree}"]));
    let ancestor: String = a_printed_object_name(git(
        made.worktree.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            base.as_str(),
            "-m",
            "the ancestor a record does not name",
        ],
    ));
    let descendant: String = a_printed_object_name(git(
        made.worktree.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            ancestor.as_str(),
            "-m",
            "the descendant a branch log names",
        ],
    ));
    git(
        made.worktree.as_path(),
        &[
            "update-ref",
            "refs/heads/feature",
            descendant.as_str(),
            base.as_str(),
        ],
    );
    git(
        made.worktree.as_path(),
        &[
            "update-ref",
            "refs/heads/feature",
            base.as_str(),
            descendant.as_str(),
        ],
    );
    git(
        made.worktree.as_path(),
        &["checkout", "--quiet", "--detach", ancestor.as_str()],
    );
    let said: Option<String> = git_work_it_would_destroy(
        &git_context(),
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    remove(made.root.as_path());
    assert_eq!(
        said, None,
        "a log entry on a descendant of {ancestor} keeps it past the removal: {descendant}"
    );
}

#[test]
fn a_branch_deleted_before_the_reachability_question_is_listed_and_asked_again() {
    let made: ALandedWorktree = a_landed_worktree_with_its_branch("ref-gone-reachability");
    let log: PathBuf = made.root.join("git-starts.log");
    let program: PathBuf = made.root.join("git-deleting-before-rev-list");
    let context: GitContext = a_git_deleting_the_branch_before(
        &made,
        "rev-list",
        "refs/heads/feature",
        log.as_path(),
        program.as_path(),
    );
    let said: Option<String> = git_work_it_would_destroy(
        &context,
        made.common.as_path(),
        made.worktree.as_path(),
        made.admin.as_path(),
        false,
    );
    let asked: usize = starts_naming(log.as_path(), "rev-list");
    remove(made.root.as_path());
    assert_eq!(
        said, None,
        "the worktree whose branch disappeared during the proof may go: {said:?}"
    );
    assert!(
        asked >= 2,
        "the proof asked reachability again after the branch went: {asked}"
    );
}

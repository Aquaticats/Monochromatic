//! What:
//!  Controls of the commit a worktree's `HEAD` names:
//!  the three shapes one record has in a repository whose references are files,
//!  the shape a reftable repository writes in that record for a detached `HEAD`,
//!  and the Git start each shape costs.
//! Why:
//!  The reading of one record decides whether a worktree is kept or destroyed,
//!  so each shape it accepts or refuses is stated by a control of its own:
//!  a `HEAD` on a branch is no stranded commit,
//!  a `HEAD` naming a commit is read in the case Git prints,
//!  a `HEAD` naming neither stops the removal,
//!  the line a reftable repository writes in a linked worktree is the commit Git names,
//!  and a placeholder Git cannot name a commit for stops the removal too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(detachedHead(context, root, admin)).toBe('0f1af2e0f295'); // and the refusals, and the read that starts no Git
//! ```

use super::detached_head;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy;
use std::path::PathBuf;

/// What:
///  A directory that stands for one worktree's own Git directory,
///  with the one record a control writes in it.
/// Why:
///  The reading takes a Git directory and asks it for `HEAD`,
///  so a control of the record's own shapes writes that one file and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const admin = anAdminWithHead('detached-head', `${'a'.repeat(40)}\n`);
/// ```
fn an_admin_with_head(
    name: &str,
    recorded: &str,
) -> PathBuf {
    let admin: PathBuf = fixture(name);
    std::fs::write(admin.join("HEAD").as_path(), recorded.as_bytes())
        .expect("the record a worktree's HEAD names");
    return admin;
}

/// What:
///  A `HEAD` that names a branch is no commit only the worktree names.
/// Why:
///  The branch outlives the removal and holds whatever that worktree was on,
///  so a question that kept a worktree for such a `HEAD` would keep every linked worktree of every repository.
#[test]
fn a_head_that_names_a_branch_is_no_detached_commit() {
    let admin: PathBuf =
        an_admin_with_head("keeps-git-work-branch-head", "ref: refs/heads/feature\n");
    assert_eq!(
        detached_head(&git_context(), admin.as_path(), admin.as_path()),
        Ok(None)
    );
}

/// What:
///  Reading such a record costs no Git start.
/// Why:
///  The ordinary removal of a worktree on a branch is the case this reading must keep free,
///  and a Git start there would be paid by every removal of a finished worktree.
///  The program this control hands the reading does not exist,
///  so a read that started it would answer a refusal rather than "not detached".
#[test]
fn a_head_that_names_a_branch_costs_no_git_start() {
    let admin: PathBuf = an_admin_with_head(
        "keeps-git-work-branch-head-no-git",
        "ref: refs/heads/feature\n",
    );
    let mut context: GitContext = git_context();
    // A program that is nowhere: a Git start from this reading would fail on it.
    context.real_git = admin.join("no-git-program-at-this-path");
    assert_eq!(
        detached_head(&context, admin.as_path(), admin.as_path()),
        Ok(None)
    );
}

/// What:
///  A `HEAD` that names a commit is read as Git prints object names,
///  whichever case its record was written in.
/// Why:
///  Git reads both cases as the same object,
///  and a text comparison dropped a commit whose record was written in capitals,
///  which a collection then took.
#[test]
fn a_head_that_names_a_commit_is_read_in_the_case_git_prints_it() {
    // Forty hexadecimal digits, which is the length one object name has in a SHA-1 repository, written in capitals as a
    // record a person or a tool may hold it.
    let written: String = format!("{}0F1A", String::from("0F1AF2E0F295").repeat(3));
    let admin: PathBuf = an_admin_with_head(
        "keeps-git-work-capital-head",
        format!("{written}\n").as_str(),
    );
    assert_eq!(
        detached_head(&git_context(), admin.as_path(), admin.as_path()),
        Ok(Some(written.to_ascii_lowercase()))
    );
}

/// What:
///  A `HEAD` that names neither a branch nor a commit is the reason nothing is removed.
/// Why:
///  A killed writer can leave a torn record,
///  and it may name a commit this program cannot see:
///  answering "not detached" there would delete the only name it has.
#[test]
fn a_head_that_names_neither_is_the_reason_nothing_is_removed() {
    let admin: PathBuf = an_admin_with_head("keeps-git-work-torn-head", "0f1af2\n");
    let refused: Result<Option<String>, String> =
        detached_head(&git_context(), admin.as_path(), admin.as_path());
    let said: String = refused.expect_err("a record that names neither keeps the worktree");
    assert!(
        said.contains("names neither a branch nor a commit"),
        "{said}"
    );
}

/// What:
///  A commit only a detached `HEAD` of a reftable repository names keeps the worktree,
///  and the reason names the commit and the one command that gives it a name outliving the worktree.
/// Why:
///  That backend writes a line no branch answers to in the worktree's own `HEAD` file,
///  so a reader taking every `ref: ` line for a branch never asks about the commit,
///  the removal deletes the only name it has,
///  and one collection then takes the commit.
///  The state the control is about is asserted here too:
///  the record holds that line,
///  and `git symbolic-ref --quiet HEAD` there exits nonzero,
///  which is Git saying the worktree is detached.
#[test]
fn a_commit_only_a_reftable_detached_head_names_keeps_the_worktree() {
    let fixture: WorktreeFixture =
        a_reftable_repository_with_a_detached_worktree("reftable-detached-head-stranded-commit");
    let recorded: String = std::fs::read_to_string(fixture.admin().join("HEAD"))
        .expect("the worktree's own HEAD record");
    // Git 2.56.1's own spelling of that line in a linked worktree of a reftable repository, recorded in
    // `package/git-policy/cli/doc/object-database-and-a-reftable-ref-store.md`.
    assert_eq!(
        recorded.trim_end(),
        "ref: refs/heads/.invalid",
        "a reftable repository keeps this line in a linked worktree's own HEAD file"
    );
    let symbolic: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            fixture.worktree.as_path(),
            &["symbolic-ref", "--quiet", "HEAD"],
        );
    assert!(
        !symbolic.status.success(),
        "Git says the worktree is detached: {}",
        String::from_utf8_lossy(symbolic.stdout.as_slice())
    );
    let said: Option<String> = git_work_it_would_destroy(
        &git_context(),
        fixture.common.as_path(),
        fixture.worktree.as_path(),
        fixture.admin().as_path(),
        false,
    );
    let why: String = said.expect("a commit only this worktree's own state names keeps it");
    assert!(
        why.contains(&fixture.commit[..12]),
        "the reason names the commit: {why}"
    );
    assert!(
        why.contains("detached HEAD"),
        "the reason names what holds the commit: {why}"
    );
    assert!(
        why.contains("git branch"),
        "the reason gives the one command that gives the commit a name: {why}"
    );
}

/// What:
///  A worktree of a reftable repository that is on a branch still lets the removal go.
/// Why:
///  The arm that must not change:
///  that backend writes the same line in the record for a worktree on a branch,
///  which Git answers as the branch rather than as a detached `HEAD`,
///  so a reader that refused that line would keep every ordinary worktree of such a repository,
///  and the commit the record stands for is the branch's own,
///  which outlives the removal.
#[test]
fn a_worktree_of_a_reftable_repository_on_a_branch_lets_the_removal_go() {
    let fixture: WorktreeFixture =
        a_reftable_repository_with_a_worktree_on_a_branch("reftable-branch-worktree-lets-go");
    let recorded: String = std::fs::read_to_string(fixture.admin().join("HEAD"))
        .expect("the worktree's own HEAD record");
    assert_eq!(
        recorded.trim_end(),
        "ref: refs/heads/.invalid",
        "a reftable repository keeps the same line in the record of a worktree on a branch"
    );
    let symbolic: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            fixture.worktree.as_path(),
            &["symbolic-ref", "--quiet", "HEAD"],
        );
    assert!(
        symbolic.status.success(),
        "Git names the branch this worktree is on: {}",
        String::from_utf8_lossy(symbolic.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(symbolic.stdout.as_slice()).trim(),
        "refs/heads/feature",
        "the worktree is on the branch the fixture added"
    );
    let said: Option<String> = git_work_it_would_destroy(
        &git_context(),
        fixture.common.as_path(),
        fixture.worktree.as_path(),
        fixture.admin().as_path(),
        false,
    );
    assert_eq!(said, None, "an ordinary worktree of that backend may go");
}

/// What:
///  That line,
///  in a repository whose references are files,
///  where Git cannot name a commit for it,
///  keeps the worktree.
/// Why:
///  A record a person or a killed writer wrote may hold that line and no commit,
///  and the reading must then refuse rather than answer "not detached":
///  a commit it could not see would otherwise go with the worktree.
#[test]
fn a_line_a_reftable_repository_writes_that_git_names_no_commit_for_keeps_the_worktree() {
    let fixture: WorktreeFixture =
        a_files_repository_with_a_worktree_on_a_branch("files-repository-written-placeholder");
    // The line a reftable repository writes, put into a files repository's record by hand, where Git resolves it to no
    // commit at all: measured with Git 2.56.1, `rev-parse HEAD` there answers `fatal: ambiguous argument 'HEAD'`.
    std::fs::write(
        fixture.admin().join("HEAD").as_path(),
        b"ref: refs/heads/.invalid\n",
    )
    .expect("a written record");
    let refused: Result<Option<String>, String> = detached_head(
        &git_context(),
        fixture.worktree.as_path(),
        fixture.admin().as_path(),
    );
    let said: String = refused.expect_err("a line Git names no commit for keeps the worktree");
    assert!(
        said.contains("could not name the commit it stands for"),
        "{said}"
    );
}

/// A repository,
/// one linked worktree of it,
/// and the commit that worktree's `HEAD` names.
struct WorktreeFixture {
    /// The main checkout.
    main: PathBuf,
    /// The common Git directory.
    common: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
    /// The commit the worktree's `HEAD` names,
    /// which is empty for a worktree on a branch of the repository's own commit.
    commit: String,
}

impl WorktreeFixture {
    /// The registration of the linked worktree.
    fn admin(&self) -> PathBuf {
        return self.common.join("worktrees").join("topic");
    }
}

/// What:
///  A reftable repository with one commit,
///  and one linked worktree detached onto a commit of its own.
/// Why:
///  This is the state the reading is about:
///  the backend writes its placeholder in the worktree's own `HEAD`,
///  and the commit made there is named by that record alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRefTableRepositoryWithADetachedWorktree('name'); // { main, common, worktree, commit }
/// ```
fn a_reftable_repository_with_a_detached_worktree(name: &str) -> WorktreeFixture {
    let mut fixture: WorktreeFixture = a_reftable_repository(name);
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            fixture.worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let tracked: PathBuf = fixture.worktree.join("README.md");
    std::fs::write(
        tracked.as_path(),
        b"# fixture, edited on a detached head of a reftable repository\n",
    )
    .expect("an edit to a tracked file");
    age(tracked.as_path());
    git(fixture.worktree.as_path(), &["add", "--", "README.md"]);
    git(
        fixture.worktree.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=a commit only this worktree's own state names",
        ],
    );
    let shown: Vec<u8> = git(fixture.worktree.as_path(), &["rev-parse", "HEAD"]).stdout;
    fixture.commit = String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
    return fixture;
}

/// What:
///  That repository with its linked worktree on a branch of its own,
///  and no commit made there.
/// Why:
///  The arm that must not change is a worktree whose `HEAD` names a branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = withAWorktreeOnABranch(aRefTableRepository('name'));
/// ```
fn a_reftable_repository_with_a_worktree_on_a_branch(name: &str) -> WorktreeFixture {
    return with_a_worktree_on_a_branch(a_reftable_repository(name));
}

/// What:
///  A repository whose references are files,
///  with its linked worktree on a branch of its own.
/// Why:
///  The placeholder is put into such a repository's record by a hand,
///  where Git resolves it to no commit at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = withAWorktreeOnABranch(aFilesRepository('name'));
/// ```
fn a_files_repository_with_a_worktree_on_a_branch(name: &str) -> WorktreeFixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = root.join("main");
    std::fs::create_dir(main.as_path()).expect("the main checkout's folder");
    git(
        main.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        main.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    let common: PathBuf =
        std::fs::canonicalize(main.join(".git")).expect("the common Git directory");
    let fixture: WorktreeFixture = WorktreeFixture {
        main,
        common,
        worktree: root.join("topic"),
        commit: String::new(),
    };
    return with_a_worktree_on_a_branch(fixture);
}

/// What:
///  `fixture` with a linked worktree added on a branch of its own.
/// Why:
///  Both stores can hold a worktree on a branch,
///  and the two arms about one are the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.worktree = addWorktreeOnABranch(fixture.main, 'feature', fixture.worktree)
/// ```
fn with_a_worktree_on_a_branch(fixture: WorktreeFixture) -> WorktreeFixture {
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            fixture.worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    return fixture;
}

/// What:
///  A repository keeping its references in reftable tables,
///  with one commit on `main`.
/// Why:
///  Every control about that backend's placeholder asks about a worktree of such a repository,
///  so the repository is made once and each control adds the worktree shape it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRefTableRepository('name'); // { main, common, worktree, commit: '' }
/// ```
fn a_reftable_repository(name: &str) -> WorktreeFixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = root.join("main");
    std::fs::create_dir(main.as_path()).expect("the main checkout's folder");
    git(
        main.as_path(),
        &[
            "init",
            "--quiet",
            "--ref-format=reftable",
            "--initial-branch=main",
        ],
    );
    let tracked: PathBuf = main.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture\n").expect("a tracked file");
    age(tracked.as_path());
    git(main.as_path(), &["add", "--", "README.md"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
    let common: PathBuf =
        std::fs::canonicalize(main.join(".git")).expect("the common Git directory");
    return WorktreeFixture {
        main,
        common,
        worktree: root.join("topic"),
        commit: String::new(),
    };
}

/// A record that names a branch is believed only where no variable names another store.
#[test]
fn a_worktrees_record_is_left_to_git_under_a_store_variable() {
    crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::tests::under_each_variable_that_names_another_store(
        "extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_detached_head::tests::a_worktrees_record_is_left_to_git_under_a_store_variable",
        || {
            let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("store-variable-detached-head");
            std::fs::write(root.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
            return root;
        },
        |admin, moved| {
            // A Git that cannot be started answers nothing, so an error shows that the reader asked Git.
            let mut context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
            context.real_git = std::path::PathBuf::from("/nonexistent/git");
            assert_eq!(
                detached_head(&context, admin.as_path(), admin.as_path()).is_err(),
                moved
            );
        },
    );
}

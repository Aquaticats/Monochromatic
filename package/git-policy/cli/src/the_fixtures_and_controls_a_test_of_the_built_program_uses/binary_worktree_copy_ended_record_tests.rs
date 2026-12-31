//! What:
//!  Which worktree a line about a worktree whose ignored-state copy ended is said in,
//!  through the built executable:
//!  a command in another worktree says nothing about it,
//!  the command run in that worktree is the one that says what is missing,
//!  and a creating command in the main checkout says nothing about another worktree's record
//!  while it finishes the copy its own add owes.
//! Why:
//!  Issue 6339 owes "one stale worktree should not put a warning on every command of every other session":
//!  the line is longer than the answer of the command that prints it,
//!  it arrives on standard error before that answer,
//!  and it names a worktree the reader is not in.
//!  These controls start the program a person runs as `git`,
//!  so the reach of the line is checked through that program and not only through a library call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const said = run(wrapped, other, ['rev-parse', '--is-inside-work-tree']); expect(said.stderr).not.toContain('holds less than');
//! ```

use super::support::dead_copy_owner;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// The shared fixtures and the bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    repository,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity;
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::{
    OwedCopy,
    OwedSelection,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::ensure_journal_root;
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::{
    claim_stage_for_add_as_owing,
    stage_claims_exist,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled;
use git_policy_cli::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::unfilled_path_of;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The words the line about a worktree whose copy ended carries,
/// which every later command printed before this change.
const THE_LINE: &str = "holds less than";

/// The ignored entry the main checkout hands to a worktree it creates,
/// and the bytes it holds.
const IGNORED_ENTRY: &str = "cache/data";
/// The bytes of the ignored entry,
/// which a worktree the copy filled holds and one it did not does not.
const IGNORED_BYTES: &[u8] = b"payload";

/// A repository with an ignored entry and two linked worktrees made without a copy,
/// with the common directory.
/// Why:
///  The controls need two worktrees of one repository,
///  neither of which received the ignored state,
///  so the record one of them would leave is planted instead of raced for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repository(fixture, 'repo'); write(repo, '.gitignore', 'cache/\n'); write(repo, 'cache/data', 'payload');
/// add(repo, ['--no-worktree-copy', 'one']); add(repo, ['--no-worktree-copy', 'two']);
/// ```
fn repository_with_two_worktrees(name: &str) -> (Fixture, PathBuf, PathBuf, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"cache/\n").expect("the ignored rule");
    std::fs::create_dir_all(repo.join("cache")).expect("the ignored folder");
    std::fs::write(repo.join(IGNORED_ENTRY), IGNORED_BYTES).expect("the ignored entry");
    for worktree in ["one", "two"] {
        let added: Observed = run_wrapped(
            &fixture,
            repo.as_path(),
            &[
                "worktree",
                "add",
                "--no-worktree-copy",
                "--quiet",
                "-b",
                worktree,
                format!("../{worktree}").as_str(),
            ],
        );
        assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    }
    let one: PathBuf = std::fs::canonicalize(fixture.root.join("one")).expect("canonical one");
    let two: PathBuf = std::fs::canonicalize(fixture.root.join("two")).expect("canonical two");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    return (fixture, repo, one, two, common);
}

/// The record of a copy into `worktree` that ended,
/// written where a killed copy writes it,
/// with a dead owner.
/// Why:
///  A record whose owner still runs belongs to a copy in progress and is named by no command,
///  so the control needs the record a copy that ended leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberUnfilled({ journal: join(await ensureJournalRoot(common), `${token}.json`), destination, identity: await pathIdentity(destination), source, owner: deadCopyOwner().token() });
/// ```
fn an_ended_copy_record(
    common: &Path,
    worktree: &Path,
    source: &Path,
    token: &str,
) -> PathBuf {
    let root: PathBuf = ensure_journal_root(common).expect("the records folder");
    let journal: PathBuf = root.join(format!("{token}.json"));
    let identity = path_identity(worktree).expect("the worktree's identity");
    remember_unfilled(
        journal.as_path(),
        worktree,
        identity,
        source,
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("the record of the copy that ended");
    return unfilled_path_of(journal.as_path());
}

/// What:
///  A command in another worktree says nothing about a worktree whose copy ended,
///  and the record that names it stays for that worktree's own command.
/// Why:
///  The line names a worktree the reader is not in,
///  and it is longer than the answer of the command that prints it;
///  nothing is lost by saying it only where it is actionable,
///  because the worktree's own command still says what is missing and what settles it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await anEndedCopyRecord(common, one, repo, '8f14e45f');
/// const said = run(wrapped, two, ['rev-parse', '--is-inside-work-tree']);
/// expect(said.code).toBe(0); expect(said.stderr).not.toContain('holds less than'); expect(exists(record)).toBe(true);
/// ```
#[test]
fn a_command_in_another_worktree_names_no_worktree_whose_copy_ended() {
    let (fixture, repo, one, two, common) = repository_with_two_worktrees("ended-record-other");
    let record: PathBuf =
        an_ended_copy_record(common.as_path(), one.as_path(), repo.as_path(), "8f14e45f");
    let said: Observed = run_wrapped(
        &fixture,
        two.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    let told: String = stderr_of(&said);
    assert_eq!(said.code, Some(0), "{told}");
    assert!(
        !told.contains(THE_LINE),
        "a command in another worktree names no worktree whose copy ended: {told}"
    );
    assert!(
        !told.contains(one.to_string_lossy().as_ref()),
        "and it does not name that worktree's path: {told}"
    );
    assert!(
        record.exists(),
        "the record stays, because the worktree it names still stands"
    );
    remove(&fixture);
}

/// What:
///  The command run in the worktree the record names is the one that says what is missing there,
///  with the way that loses nothing and who tries the copy again.
/// Why:
///  The control above must not pass because every line went away:
///  a person working in that worktree still learns that it holds less than its source ignores,
///  and what settles it.
///  The record the helper plants is one a kill cut off,
///  so its line promises the next command in that worktree tries the copy again and names no removal,
///  which is the record's own answer and not the pass's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = run(wrapped, one, ['rev-parse', '--is-inside-work-tree']);
/// expect(said.stderr).toContain('holds less than'); expect(said.stderr).toContain(one); expect(said.stderr).toContain('tries that copy again');
/// ```
#[test]
fn a_command_in_the_worktree_a_record_names_says_what_is_missing() {
    let (fixture, repo, one, _two, common) = repository_with_two_worktrees("ended-record-own");
    let record: PathBuf =
        an_ended_copy_record(common.as_path(), one.as_path(), repo.as_path(), "9e3779b9");
    let said: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    let told: String = stderr_of(&said);
    assert_eq!(said.code, Some(0), "{told}");
    assert!(
        told.contains(THE_LINE),
        "the worktree the record names is named to its own command: {told}"
    );
    assert!(
        told.contains(one.to_string_lossy().as_ref()),
        "the line names the worktree: {told}"
    );
    assert!(
        told.contains("tries that copy again"),
        "and who tries the copy again: {told}"
    );
    assert!(record.exists(), "the record stands while the worktree does");
    remove(&fixture);
}

/// What:
///  A creating command in the main checkout says nothing about another worktree's record,
///  and still hands its own new worktree the ignored state it owes it.
/// Why:
///  The main checkout takes the lifecycle for a command that creates a worktree,
///  so it is one place the old line reached;
///  narrowing it must not cost the copy the add makes,
///  which is the work that command owes its own destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await anEndedCopyRecord(common, one, repo, '45c48cce');
/// const added = run(wrapped, repo, ['worktree', 'add', '--quiet', '-b', 'three', '../three']);
/// expect(added.code).toBe(0); expect(added.stderr).not.toContain('holds less than'); expect(read(three, 'cache/data')).toEqual('payload'); expect(exists(record)).toBe(true);
/// ```
#[test]
fn a_creating_command_in_the_main_checkout_names_no_other_worktrees_record() {
    let (fixture, repo, one, _two, common) = repository_with_two_worktrees("ended-record-main-add");
    let record: PathBuf =
        an_ended_copy_record(common.as_path(), one.as_path(), repo.as_path(), "45c48cce");
    let added: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "three", "../three"],
    );
    let told: String = stderr_of(&added);
    assert_eq!(added.code, Some(0), "{told}");
    assert!(
        !told.contains(THE_LINE),
        "a creating command in the main checkout names no other worktree's record: {told}"
    );
    assert!(
        !told.contains(one.to_string_lossy().as_ref()),
        "and it does not name that worktree's path: {told}"
    );
    let three: PathBuf =
        std::fs::canonicalize(fixture.root.join("three")).expect("canonical three");
    assert_eq!(
        std::fs::read(three.join(IGNORED_ENTRY)).expect("the add's copy of the ignored entry"),
        IGNORED_BYTES,
        "the add still receives the ignored state its copy owes it"
    );
    assert!(
        record.exists(),
        "the record of the other worktree is settled by no command that does not run there"
    );
    remove(&fixture);
}

/// What:
///  A command in another worktree says nothing of the copy an interrupted add still owes there,
///  and `doctor` names the worktree and the way on.
/// Why:
///  The worktree fills itself at its first command,
///  so whoever reads a line in another worktree can do nothing about it and needs to do nothing;
///  `doctor` is where a person reads which worktree is short of its source's ignored state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimStageForAddAsOwing(...); expect(stderr(run(two, ['rev-parse']))).toBe('');
/// expect(stderr(run(two, ['monochromatic-git-policy-cli', 'doctor']))).toContain(one);
/// ```
#[test]
fn a_command_in_another_worktree_says_nothing_of_an_owed_copy_and_doctor_names_it() {
    let (fixture, repo, one, two, common) =
        repository_with_two_worktrees("owed-copy-other-doctor");
    let source: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical source");
    let owed: OwedCopy = OwedCopy {
        source,
        selection: OwedSelection::MainCheckout,
    };
    let claim = claim_stage_for_add_as_owing(
        common.as_path(),
        one.as_path(),
        &dead_copy_owner(),
        Some(&owed),
    )
    .expect("the claim an interrupted add leaves");
    // The process dies here: the claim is neither released nor dropped cleanly.
    std::mem::forget(claim);
    let said: Observed = run_wrapped(
        &fixture,
        two.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    let told: String = stderr_of(&said);
    assert_eq!(said.code, Some(0), "{told}");
    assert_eq!(
        told, "",
        "a command in another worktree says nothing of the copy owed there: {told}"
    );
    let diagnosed: Observed = run_wrapped(
        &fixture,
        two.as_path(),
        &["monochromatic-git-policy-cli", "doctor"],
    );
    let diagnosis: String = stderr_of(&diagnosed);
    assert_eq!(diagnosed.code, Some(0), "{diagnosis}");
    assert!(
        diagnosis.contains(one.to_string_lossy().as_ref()),
        "doctor names the worktree whose copy is owed: {diagnosis}"
    );
    assert!(
        diagnosis.contains("the first command run in that worktree makes it"),
        "doctor names the way on: {diagnosis}"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "doctor changes nothing: {diagnosis}"
    );
    remove(&fixture);
}

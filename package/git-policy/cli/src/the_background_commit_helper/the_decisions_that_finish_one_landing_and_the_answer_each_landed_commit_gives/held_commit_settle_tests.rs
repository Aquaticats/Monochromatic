//! What:
//!  Controls for moving the branch of a held commit once nothing stands in the way,
//!  with real Git in disposable repositories:
//!  the lock that still stands,
//!  the branch that did not move,
//!  and the branch that another session moved while the lock stood.
//! Why:
//!  These are the three states the settlement decides between,
//!  and each one is a promise about a person's commit:
//!  it is kept and named,
//!  it lands exactly once with its own bytes,
//!  and it lands on the branch as it is now without losing the other session's work.
//!  The decisions read real references,
//!  real objects and the real index,
//!  so no stand-in can show them.

use super::{
    all,
    one,
};
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Holding,
    hold,
    path_of,
};

use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::held_commit_settle_move::kept_reference;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing;
use crate::the_background_commit_helper::landing_commits::service_land_start::witness_of;
use crate::the_background_commit_helper::landing_commits::service_journal::{
    write_intent,
    write_start,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    OPEN_EXTENSION,
    batch_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::{
    Path,
    PathBuf,
};

/// The file the held commit changes.
const EDITED: &str = "edited.txt";

/// The file another session changes while the lock stands.
const OTHER: &str = "other.txt";

/// The file a `git stash pop` conflicts in while the commit is held.
const CONFLICT: &str = "conflict.txt";

/// The subject of the commit a held batch lands.
const HELD_SUBJECT: &str = "the held edit";

/// The subject of the commit another session lands while the lock stands.
const OTHER_SUBJECT: &str = "another session";

/// A repository of this control's own,
/// with one commit,
/// and the Git context that runs Git in it.
fn repository(name: &str) -> (PathBuf, PathBuf, GitContext) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    let git_dir: PathBuf = repo.join(".git");
    let context: GitContext = GitContext {
        real_git: PathBuf::from("/usr/bin/git"),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: Some(git_dir.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    return (root, repo, context);
}

/// The commit the branch names.
fn head_of(repo: &Path) -> String {
    return git_text(repo, &["rev-parse", "HEAD"]).trim().to_string();
}

/// The subjects of the newest commits,
/// newest first.
fn subjects(
    repo: &Path,
    count: usize,
) -> String {
    let format: String = format!("--format=%s");
    let max: String = format!("--max-count={count}");
    return git_text(repo, &["log", format.as_str(), max.as_str(), "HEAD"]);
}

/// What:
///  A commit made on the branch and taken back off it,
///  kept on the side reference the landing names,
///  with a journal and a held record exactly as a landing that met a lock leaves them.
/// Why:
///   The state a settlement reads is what a killed landing or a held write leaves,
///  and this control makes it the same way:
///  the objects exist,
///  the branch is at the base,
///  the side reference holds the commit,
///  and the intent and the record name the two branch values.
fn held_batch(
    root: &Path,
    repo: &Path,
    context: &GitContext,
) -> Held {
    let base: String = head_of(repo);
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit");
    git(repo, &["add", "--", EDITED]);
    git(repo, &["commit", "--quiet", "--message", HELD_SUBJECT]);
    let held_commit: String = head_of(repo);
    // The branch goes back to the base, so the commit is only on the side reference, as a branch write a lock held off leaves it.
    git(
        repo,
        &[
            "update-ref",
            "--no-deref",
            kept_reference(1).as_str(),
            held_commit.as_str(),
        ],
    );
    git(repo, &["reset", "--hard", "--quiet", base.as_str()]);
    // The person's worktree still holds the bytes the commit captured: the commit took them and the branch has not moved.
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit stays in the worktree");
    return record_held(root, repo, base.as_str(), held_commit.as_str(), context);
}

/// What:
///  A held commit whose object carries a signature header,
///  on a branch that has not moved.
/// Why:
///  A signed commit cannot be written again with its signature,
///  so a moved branch must leave it kept and name the command that lands it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = heldSignedBatch(root, repo); // held.new has a gpgsig header
/// ```
fn held_signed_batch(
    root: &Path,
    repo: &Path,
    context: &GitContext,
) -> Held {
    let base: String = head_of(repo);
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit");
    git(repo, &["add", "--", EDITED]);
    git(repo, &["commit", "--quiet", "--message", HELD_SUBJECT]);
    let unsigned: String = head_of(repo);
    let raw: String = git_text(repo, &["cat-file", "commit", unsigned.as_str()]);
    let Some((header, message)) = raw.split_once("\n\n") else {
        panic!("the commit object has a header and a message");
    };
    let signed: String = format!(
        "{header}\ngpgsig -----BEGIN PGP SIGNATURE-----\n -----END PGP SIGNATURE-----\n\n{message}\n"
    );
    let object: PathBuf = repo.join(".git/signed-commit-object");
    std::fs::write(object.as_path(), signed.as_bytes()).expect("the signed commit object");
    let held_commit: String = git_text(
        repo,
        &[
            "hash-object",
            "-t",
            "commit",
            "-w",
            "--",
            object.to_str().expect("UTF-8 path"),
        ],
    );
    let _removed: std::io::Result<()> = std::fs::remove_file(object.as_path());
    git(
        repo,
        &[
            "update-ref",
            "--no-deref",
            kept_reference(1).as_str(),
            held_commit.as_str(),
        ],
    );
    git(repo, &["reset", "--hard", "--quiet", base.as_str()]);
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit stays in the worktree");
    return record_held(root, repo, base.as_str(), held_commit.as_str(), context);
}

/// What:
///  The intent,
///  the start witness and the held record of a commit kept off the branch at `base`.
/// Why:
///  Both the unsigned and signed held-commit fixtures leave the same settlement state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = recordHeld(root, repo, base, heldCommit, context);
/// ```
fn record_held(
    root: &Path,
    repo: &Path,
    base: &str,
    held_commit: &str,
    context: &GitContext,
) -> Held {
    let git_dir: PathBuf = repo.join(".git");
    let intent: Intent = Intent {
        seq: 1,
        repository: repo.to_path_buf(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base.to_string(),
        new: held_commit.to_string(),
        ids: vec![String::from("request-1")],
        commits: vec![held_commit.to_string()],
        holders: vec![String::new()],
        paths: vec![EDITED.as_bytes().to_vec()],
        derived: false,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    let held: Held = hold_intent(root, repo, &intent);
    let _context = context;
    return held;
}

/// The intent,
/// the start witness and the held record of one commit kept off the branch at its old value.
fn hold_intent(
    root: &Path,
    repo: &Path,
    intent: &Intent,
) -> Held {
    let git_dir: PathBuf = repo.join(".git");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    write_intent(journal.as_path(), intent).expect("the intent");
    // The landing records the index file it saw under its lock before it writes the branch;
    // a settlement replays the index update only over that file.
    write_start(
        journal.as_path(),
        1,
        &witness_of(intent.index.as_path()).expect("the index file"),
    )
    .expect("the witness");
    let holding: Holding<'_> = Holding {
        journal: journal.as_path(),
        repository: repo,
        common_dir: git_dir.as_path(),
        git_dir: git_dir.as_path(),
        index: intent.index.as_path(),
        reference: &intent.reference,
        seq: 1,
        intent,
        locks: vec![git_dir.join("refs/heads/main.lock")],
        reflog: b"commit: the held edit".as_slice(),
        named_paths: Vec::new(),
    };
    return hold(holding).expect("the held record");
}

/// What:
///  A lock that stands keeps the branch exactly where it is,
///  and is named,
///  while the record and the commit stay.
/// Why:
///  Nothing proves that a Git process has ended,
///  so the lock is never removed and the commit waits for the person or for a proof.
#[test]
fn a_standing_lock_keeps_the_branch_without_losing_the_commit() {
    let (root, repo, context) = repository("held-settle-lock");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let base: String = head_of(repo.as_path());
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(lock.as_path(), "").expect("the lock a killed Git leaves");
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(settled, Settled::WaitsForLocks(vec![lock.clone()]));
    assert_eq!(head_of(repo.as_path()), base, "the branch has not moved");
    assert!(
        lock.exists(),
        "a lock nothing proves gone is left where it is"
    );
    assert!(
        path_of(held.git_dir.as_path(), 1).exists(),
        "the record stays while the lock does"
    );
    let kept: String = git_text(repo.as_path(), &["rev-parse", kept_reference(1).as_str()])
        .trim()
        .to_string();
    assert_eq!(kept, held.new, "the commit is kept on the side reference");
    remove(root.as_path());
}

/// What:
///  The lock gone,
///  the settlement moves the branch to the commit the batch made,
///  installs the index entries,
///  and takes the record and the side reference away.
/// Why:
///  This is the whole promise of the owner's "hold until lock goes":
///  the commit lands once,
///  with the bytes it captured,
///  and nothing of the settlement is left behind.
#[test]
fn a_held_commit_lands_once_the_lock_is_gone() {
    let (root, repo, context) = repository("held-settle-lands");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let settled: Vec<(Held, Settled)> = all(&context, held.git_dir.as_path(), Clearing::Never).0;
    assert_eq!(settled.len(), 1);
    assert_eq!(
        settled[0].1,
        Settled::Landed {
            commit: held.new.clone()
        }
    );
    let said: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::landed(
        &held,
        held.new.as_str(),
        false,
    );
    assert!(
        said.contains("its push goes out now") && !said.contains("not released"),
        "the settlement releases the push, so the line does not say it stays: {said}"
    );
    assert_eq!(
        head_of(repo.as_path()),
        held.new,
        "the branch names the commit the batch made"
    );
    let shown: String = git_text(repo.as_path(), &["show", format!("HEAD:{EDITED}").as_str()]);
    assert_eq!(shown, "the edit", "the bytes it captured are what landed");
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up"
    );
    assert!(
        !path_of(held.git_dir.as_path(), 1).exists(),
        "the record goes with the settlement"
    );
    let side: String = git_text(
        repo.as_path(),
        &["for-each-ref", kept_reference(1).as_str()],
    );
    assert_eq!(side, "", "the side reference goes with the branch move");
    assert!(
        !batch_path(held.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the intent is marked done"
    );
    remove(root.as_path());
}

/// What:
///  A branch another session moved while the lock stood takes the held commit on top of it,
///  and both changes are there.
/// Why:
///  No client is left to prepare the commit again,
///  so the change is merged onto the branch as it is now,
///  which is the rule a commit that lands on a moved branch follows
///  (`doc/decision/cli-git-concurrent-commits.md`).
#[test]
fn a_held_commit_lands_on_the_branch_another_session_moved() {
    let (root, repo, context) = repository("held-settle-moved");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other session's file");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    let settled: Vec<(Held, Settled)> = all(&context, held.git_dir.as_path(), Clearing::Never).0;
    assert!(
        matches!(settled[0].1, Settled::Landed { .. }),
        "the held commit landed: {:?}",
        settled[0].1
    );
    assert_eq!(
        subjects(repo.as_path(), 3),
        format!("{HELD_SUBJECT}\n{OTHER_SUBJECT}\nbase"),
        "it landed on top of the other session's commit"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", format!("HEAD:{EDITED}").as_str()]),
        "the edit"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", format!("HEAD:{OTHER}").as_str()]),
        "the other edit",
        "the other session's work is kept"
    );
    // The other session's commit rewrote the index after the landing saw it, so its entries are left as that program made them and
    //  the next commit in the worktree sets them (`service_land_finish.rs`, `Gate::Leave`): nothing is staged over another's work.
    assert!(
        matches!(settled[0].1, Settled::Landed { .. }),
        "the branch landed and what it owed is recorded: {:?}",
        settled[0].1
    );
    remove(root.as_path());
}

/// What:
///  A held commit whose change cannot be combined with the moved branch keeps its record and names the paths.
/// Why:
///  Nothing decides a conflict for the person,
///  and the commit must not be lost over one.
#[test]
fn a_held_commit_that_conflicts_keeps_its_record_and_names_the_paths() {
    let (root, repo, context) = repository("held-settle-conflict");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    // The other session rewrites the line the held commit wrote, from the same base.
    std::fs::write(repo.join(EDITED), b"a different edit\n").expect("the other session's edit");
    git(repo.as_path(), &["add", "--", EDITED]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    let settled: Settled = one(&context, &held, Clearing::Never);
    match settled {
        Settled::Conflicts {
            paths,
            ..
        } => assert_eq!(paths, vec![EDITED.as_bytes().to_vec()]),
        other => panic!("a change that does not combine is a conflict, and this was {other:?}"),
    }
    assert!(
        path_of(held.git_dir.as_path(), 1).exists(),
        "the record stays, so the commit is found again"
    );
    assert_eq!(
        subjects(repo.as_path(), 2),
        format!("{OTHER_SUBJECT}\nbase"),
        "the branch is left as the other session made it"
    );
    remove(root.as_path());
}

/// What:
///  A signed held commit lands on the branch it was made for,
///  moving the branch and installing its index entries as any held commit does.
/// Why:
///  A signature stops a commit being written again on a moved branch,
///  not the commit landing on the branch it was prepared on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = heldSignedBatch(root, repo); expect(one(held)).toEqual({ landed: held.new }); expect(status()).toBe('');
/// ```
#[test]
fn a_signed_held_commit_lands_on_the_branch_it_was_made_for() {
    let (root, repo, context) = repository("held-settle-signed-lands");
    let held: Held = held_signed_batch(root.as_path(), repo.as_path(), &context);
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(
        settled,
        Settled::Landed {
            commit: held.new.clone()
        }
    );
    assert_eq!(head_of(repo.as_path()), held.new);
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the index caught up with the signed commit"
    );
    remove(root.as_path());
}

/// What:
///  A signed held commit whose branch another session moved settles as kept without taking the index lock.
/// Why:
///  The settlement only refuses to carry the signed commit,
///  and holding the index lock while it reads blocks another command that waits for it
///  and can fail that command after Git wrote part of its own merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moveMain(); at('held-before-a-settlement-decides', () => sawLock = exists('index.lock')); expect(one(held)).toBeCannot('signed'); expect(sawLock).toBe(false);
/// ```
#[test]
fn a_signed_commit_that_cannot_be_carried_takes_no_index_lock() {
    let (root, repo, context) = repository("held-settle-signed-no-index-lock");
    let held: Held = held_signed_batch(root.as_path(), repo.as_path(), &context);
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other session's file");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    let other_head: String = head_of(repo.as_path());
    let index_lock: PathBuf = repo.join(".git/index.lock");
    let saw_lock: std::rc::Rc<std::cell::Cell<bool>> =
        std::rc::Rc::new(std::cell::Cell::new(false));
    let seen: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::clone(&saw_lock);
    let watched: PathBuf = index_lock.clone();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "held-before-a-settlement-decides",
        std::rc::Rc::new(move || {
            if watched.exists() {
                seen.set(true);
            }
        }),
    );
    let settled: Settled = one(&context, &held, Clearing::Never);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert!(
        matches!(&settled, Settled::Cannot { because, .. } if because.contains("is signed")),
        "the signed commit stays kept: {settled:?}"
    );
    assert!(
        !saw_lock.get(),
        "the settlement takes no index lock when it cannot land: {settled:?}"
    );
    assert!(
        !index_lock.exists(),
        "no index lock stands after the settlement refuses: {settled:?}"
    );
    assert_eq!(
        head_of(repo.as_path()),
        other_head,
        "the branch is left as the other session made it"
    );
    remove(root.as_path());
}

/// What:
///  A settlement that carries the batch onto a branch another session moved,
///  and then cannot record the commit it made,
///  names the commit a reference really keeps.
/// Why:
///  The carried commit exists only as an object:
///  the side reference still names the batch's own commit,
///  so `git gc --prune=now` may take the carried one away,
///  and a line calling it kept would be the only thing that says otherwise
///  (a Kimi K3.1 Pro review of this branch,
///  its finding that a replayed commit is called kept when no reference keeps it).
///  The journal is made unwritable after the batch was recorded,
///  which is the one step between the carried commit and the branch move
///  (`held_commit_settle.rs`,
///  `carry`).
#[test]
fn a_carry_that_cannot_be_recorded_names_the_commit_a_reference_keeps() {
    use std::os::unix::fs::PermissionsExt as _;
    let (root, repo, context) = repository("held-settle-unrecorded-carry");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    // Another session moves the branch, so the settlement carries the change onto it.
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other session's file");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    // The record of the carried commit cannot be written, and the carried commit is on no reference until it is.
    let journal: &Path = held.journal.as_path();
    std::fs::set_permissions(journal, std::fs::Permissions::from_mode(0o500))
        .expect("a journal that cannot be written");
    let settled: Settled = one(&context, &held, Clearing::Never);
    std::fs::set_permissions(journal, std::fs::Permissions::from_mode(0o700))
        .expect("the journal writes again");
    let Settled::Cannot {
        commit,
        because,
    } = settled
    else {
        panic!(
            "a record that cannot be written is a state this command cannot move, and this was {settled:?}"
        );
    };
    assert_eq!(
        commit, held.new,
        "the commit the line calls kept is the batch's own, which the side reference holds: {because}"
    );
    let side: String = git_text(repo.as_path(), &["rev-parse", kept_reference(1).as_str()])
        .trim()
        .to_string();
    assert_eq!(side, commit, "a reference keeps the commit the line names");
    remove(root.as_path());
}

/// The commit the branch names,
/// in a repository whose Git directory is not `<work_tree>/.git`.
fn head_beside(
    git_dir: &Path,
    work_tree: &Path,
) -> String {
    let git_dir_argument: String = format!("--git-dir={}", git_dir.display());
    let work_tree_argument: String = format!("--work-tree={}", work_tree.display());
    return git_text(
        work_tree,
        &[
            git_dir_argument.as_str(),
            work_tree_argument.as_str(),
            "rev-parse",
            "HEAD",
        ],
    )
    .trim()
    .to_string();
}

/// What:
///  A repository whose Git directory lies beside its work tree,
///  with one commit,
///  and the two paths a held record names.
/// Why:
///  A commit honours `--git-dir` and `--work-tree`,
///  and a record written for such a repository names both.
///  Git finds no repository from the work tree at all in this layout,
///  which is what shows that a settlement names the record's repository instead of hoping the
///  directory finds it (`repository_selection.rs`,
/// `of_paths`).
fn repository_beside_its_work_tree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let git_dir: PathBuf = root.join("git");
    let work_tree: PathBuf = root.join("work");
    std::fs::create_dir_all(work_tree.as_path()).expect("the work tree");
    let git_dir_text: String = git_dir.display().to_string();
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            git_dir_text.as_str(),
        ],
    );
    git(git_dir.as_path(), &["config", "core.bare", "false"]);
    let git_dir_argument: String = format!("--git-dir={git_dir_text}");
    let work_tree_argument: String = format!("--work-tree={}", work_tree.display());
    std::fs::write(work_tree.join("base.txt"), b"base\n").expect("the base file");
    git(
        root.as_path(),
        &[
            git_dir_argument.as_str(),
            work_tree_argument.as_str(),
            "add",
            "--",
            "base.txt",
        ],
    );
    git(
        root.as_path(),
        &[
            git_dir_argument.as_str(),
            work_tree_argument.as_str(),
            "commit",
            "--quiet",
            "--message=base",
        ],
    );
    return (root, git_dir, work_tree);
}

/// What:
///  A held commit lands in a repository whose Git directory is not `<work_tree>/.git`,
///  and so does one whose branch moved.
/// Why:
///  The record names the repository its batch was prepared in,
///  and a settlement that let the current directory find the repository would act on nothing here.
///  The context it is given carries no selection of its own,
///  as a plain `git status` in that work tree carries none.
#[test]
fn a_held_commit_lands_in_a_repository_whose_git_directory_is_beside_it() {
    let (root, git_dir, work_tree) = repository_beside_its_work_tree("held-settle-beside");
    let git_dir_argument: String = format!("--git-dir={}", git_dir.display());
    let work_tree_argument: String = format!("--work-tree={}", work_tree.display());
    let beside = |arguments: &[&str]| {
        let mut words: Vec<String> = vec![git_dir_argument.clone(), work_tree_argument.clone()];
        words.extend(arguments.iter().map(|word| {
            return (*word).to_string();
        }));
        let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
        return git_text(root.as_path(), borrowed.as_slice());
    };
    let base: String = head_beside(git_dir.as_path(), work_tree.as_path());
    std::fs::write(work_tree.join(EDITED), b"the edit\n").expect("the edit");
    beside(&["add", "--", EDITED]);
    beside(&["commit", "--quiet", "--message", HELD_SUBJECT]);
    let held_commit: String = head_beside(git_dir.as_path(), work_tree.as_path());
    beside(&[
        "update-ref",
        "--no-deref",
        kept_reference(1).as_str(),
        held_commit.as_str(),
    ]);
    beside(&["reset", "--hard", "--quiet", base.as_str()]);
    std::fs::write(work_tree.join(EDITED), b"the edit\n").expect("the edit stays in the work tree");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal");
    let intent: Intent = Intent {
        seq: 1,
        repository: work_tree.clone(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base.clone(),
        new: held_commit.clone(),
        ids: vec![String::from("request-1")],
        commits: vec![held_commit.clone()],
        holders: vec![String::new()],
        paths: vec![EDITED.as_bytes().to_vec()],
        derived: false,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    write_intent(journal.as_path(), &intent).expect("the intent");
    write_start(
        journal.as_path(),
        1,
        &witness_of(intent.index.as_path()).expect("the index file"),
    )
    .expect("the witness");
    let holding: Holding<'_> = Holding {
        journal: journal.as_path(),
        repository: work_tree.as_path(),
        common_dir: git_dir.as_path(),
        git_dir: git_dir.as_path(),
        index: intent.index.as_path(),
        reference: &intent.reference,
        seq: 1,
        intent: &intent,
        locks: vec![],
        reflog: b"commit: the held edit".as_slice(),
        named_paths: Vec::new(),
    };
    let held: Held = hold(holding).expect("the held record");
    // No global option names the repository here, exactly as a plain command in that work tree carries none.
    let context: GitContext = GitContext {
        real_git: PathBuf::from("/usr/bin/git"),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: Some(git_dir.clone()),
        step_record: CurrentStepRecord::nothing(),
    };
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(
        settled,
        Settled::Landed {
            commit: held_commit.clone()
        }
    );
    assert_eq!(
        head_beside(git_dir.as_path(), work_tree.as_path()),
        held_commit,
        "the branch names the commit the batch made"
    );
    let shown: String = beside(&["show", format!("HEAD:{EDITED}").as_str()]);
    assert_eq!(shown, "the edit", "the bytes it captured are what landed");
    let status: String = beside(&["status", "--porcelain=v1"]);
    assert_eq!(
        status, "",
        "the index caught up in the repository the record names"
    );
    assert!(
        !path_of(held.git_dir.as_path(), 1).exists(),
        "the record goes with the settlement"
    );
    remove(root.as_path());
}

/// What:
///  A second settlement of one record puts nothing on the branch,
///  when the first one landed the change in the instant between the record being read and the branch being decided from.
/// Why:
///  Every command of a worktree settles the records it finds,
///  so two commands can settle one record at once,
///  and the record is what each of them decides from.
///  A settlement that carries the change onto a moved branch rewrites the batch's record before it moves the branch
///  (`carry`),
///  so a decision taken from the value read before that rewrite puts the same change on the branch twice,
///  as two commits with the same tree
///  (a review of `aa7f601c6d`,
///  finding 3).
#[test]
fn a_second_settlement_of_one_record_lands_the_change_once() {
    /// Where the second settlement of the same record runs.
    const POINT: &str = "held-before-a-settlement-decides";
    let (root, repo, context) = repository("held-settle-two-settlers");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other session's file");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    let inside: GitContext = context.clone();
    let record: Held = held.clone();
    let ran: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        POINT,
        std::rc::Rc::new(move || {
            // Once: the settlement this one starts reaches the same instant, and settling that record again is what the
            //  first settlement would do on another command.
            if ran.replace(true) {
                return;
            }
            let other: Held = record.clone();
            let _settled: Settled = one(&inside, &other, Clearing::Never);
        }),
    );
    let settled: Settled = one(&context, &held, Clearing::Never);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert_eq!(
        subjects(repo.as_path(), 3),
        format!("{HELD_SUBJECT}\n{OTHER_SUBJECT}\nbase"),
        "the change is on the branch once: {settled:?}"
    );
    assert_eq!(
        git_text(repo.as_path(), &["rev-list", "--count", "HEAD"]).trim(),
        "3",
        "the branch carries the base, the other session's commit and the held change, and nothing else"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", format!("HEAD:{EDITED}").as_str()]),
        "the edit",
        "the change landed with its bytes"
    );
    assert!(
        !path_of(held.git_dir.as_path(), 1).exists(),
        "no settlement leaves the record behind"
    );
    remove(root.as_path());
}

/// What:
///  A record a kill leaves after its batch landed on a branch that moved is recognized,
///  reported as there,
///  and removed,
///  instead of being said for ever to name a commit the batch never landed.
/// Why:
///  The settlement writes the commit it made in the batch's record before it moves the branch
///  (`carry`),
///  and the finished record is written after the move:
///  a kill between them leaves a record whose `new` is the commit the batch started with,
///  while the branch names the commit made from it.
///  Comparing only the first value would keep the record and its warning for ever,
///  and the side reference it tells the person about is already gone
///  (a review of `aa7f601c6d`,
///  finding 4).
#[test]
fn a_record_left_by_a_kill_after_its_replayed_landing_is_recognized_and_removed() {
    let (root, repo, context) = repository("held-settle-killed-after-finish");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other session's file");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    let base_of_the_replay: String = head_of(repo.as_path());
    let replayed = crate::the_background_commit_helper::landing_commits::held_commit_replay::onto(
        &context,
        &held,
        base_of_the_replay.as_str(),
        repo.join(".git").as_path(),
    );
    let crate::the_background_commit_helper::landing_commits::held_commit_replay::Replay::Replayed {
        commits,
    } = replayed
    else {
        panic!("the change combines with the branch: {replayed:?}")
    };
    let landed: String = commits.last().cloned().expect("the replayed commit");
    let journal: &Path = held.journal.as_path();
    let open: std::path::PathBuf = batch_path(journal, 1, OPEN_EXTENSION);
    let mut written: Intent = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::parse_intent(
        std::fs::read_to_string(open.as_path())
            .expect("the record the landing wrote")
            .as_str(),
    )
    .expect("the record reads");
    written.new = landed.clone();
    written.commits = commits;
    write_intent(journal, &written).expect("the record names the commit made from the change");
    // The branch move, and the finished record written after it: the kill is after both, and before the record of the hold goes.
    git(
        repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            "refs/heads/main",
            landed.as_str(),
            base_of_the_replay.as_str(),
        ],
    );
    git(
        repo.as_path(),
        &["update-ref", "-d", "--no-deref", kept_reference(1).as_str()],
    );
    crate::the_background_commit_helper::landing_commits::service_journal::mark_done(journal, 1)
        .expect("the finished record");
    assert!(
        path_of(held.git_dir.as_path(), 1).exists(),
        "the kill left the record of the hold"
    );
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(
        settled,
        Settled::AlreadyThere {
            commit: landed.clone()
        },
        "the branch is shown to hold the commit the batch became"
    );
    assert!(
        !path_of(held.git_dir.as_path(), 1).exists(),
        "the record goes, so no command says it waits any more"
    );
    assert_eq!(
        head_of(repo.as_path()),
        landed,
        "the branch was not moved again"
    );
    remove(root.as_path());
}

/// What:
///  The line a restart writes about a held batch names the repository of that batch,
///  says the commit is kept,
///  and worded as a commit a lock holds,
/// never as one it refused.
/// Why:
///   The host run of the 0.6.1-alpha.10 release printed this line for a passing fixture,
///  and with no repository in it,
///  the coordinator read it as a commit on this repository's own `main` that failed.
///  The owner's rule is "Commits should never fail",
///  and a held commit does not:
///  it is kept,
/// waits for the lock and lands when the lock clears,
///  which is what every word of the line has to say.
#[test]
fn the_line_about_a_settled_hold_names_its_repository_and_says_the_commit_is_kept() {
    let (root, repo, context) = repository("held-settle-names-repository");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(lock.as_path(), "").expect("the lock a killed Git leaves");
    let intent_text: String =
        std::fs::read_to_string(batch_path(held.journal.as_path(), 1, OPEN_EXTENSION).as_path())
            .expect("the batch's intent");
    let intent: Intent =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::parse_intent(intent_text.as_str())
            .expect("the intent this control wrote");
    let mut report: Option<crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::RecoveryReport> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        report = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::settle_a_recorded_hold(
            &context,
            held.journal.as_path(),
            &intent,
        );
    });
    assert!(
        report.is_some(),
        "the batch still waits for the lock, so the restart reports it as held"
    );
    assert_eq!(
        entries.len(),
        1,
        "the settlement writes one line: {entries:?}"
    );
    let said: &str = entries[0].message.as_str();
    assert!(
        said.contains(format!("in the repository at {}", repo.display()).as_str()),
        "the line names the repository: {said}"
    );
    assert!(
        said.contains("is still held"),
        "the commit waits for the lock: {said}"
    );
    assert!(
        said.contains("is kept"),
        "the line says the commit is kept: {said}"
    );
    assert!(
        !said.contains("refus"),
        "a commit that is kept is not one that was refused: {said}"
    );
    remove(root.as_path());
}

/// What:
///  A lock on another reference does not keep a held commit from landing once the lock on its own branch is gone.
/// Why:
///   The settlement moves `refs/heads/main` and lets go of the batch's own side reference;
///  a lock on `refs/heads/unrelated` can refuse neither write,
///  and native Git commits on `main` under exactly that lock,
///  so a settlement that waits for it keeps a person's commit held for as long as another program's lock exists
///  (the owner's choice "Make it,
/// hold until lock goes" is about the lock that held this branch write).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// take('refs/heads/unrelated.lock'); one(held, Clearing.Never) // { landed: held.new }
/// ```
#[test]
fn a_lock_on_another_reference_does_not_keep_a_held_commit_from_landing() {
    let (root, repo, context) = repository("held-settle-unrelated-lock");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    // The lock that held this batch's branch write is gone, and a lock on another branch stands.
    let unrelated: PathBuf = repo.join(".git/refs/heads/unrelated.lock");
    std::fs::write(unrelated.as_path(), "").expect("a lock another program left on another branch");
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert!(
        unrelated.exists(),
        "a lock nothing proves gone is left where it is"
    );
    assert_eq!(
        settled,
        Settled::Landed {
            commit: held.new.clone()
        }
    );
    assert_eq!(
        head_of(repo.as_path()),
        held.new,
        "the branch names the commit the batch made"
    );
    remove(root.as_path());
}

/// What:
///  The line about a held commit names the lock that stands now,
/// and no lock of another reference.
/// Why:
///   A message names what really stops the command at the moment it is printed:
///  the record names the locks that stood when the commit was held,
///  and one of those is gone by the time the next command prints the line,
///  so a line worded from the record names a cause that is no longer true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// take('refs/heads/main.lock'); take('refs/heads/unrelated.lock'); words(one(held)) // names only main.lock
/// ```
#[test]
fn the_line_about_a_held_commit_names_only_the_locks_that_stand_now() {
    let (root, repo, context) = repository("held-settle-line-names-standing");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let standing: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::write(standing.as_path(), "").expect("the lock that holds this batch's branch write");
    let unrelated: PathBuf = repo.join(".git/refs/heads/unrelated.lock");
    std::fs::write(unrelated.as_path(), "").expect("a lock another program left on another branch");
    let settled: Settled = one(&context, &held, Clearing::Never);
    let Settled::WaitsForLocks(named) = &settled else {
        panic!("the branch's own lock holds this settlement: {settled:?}")
    };
    let logged: String =
        crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::settled_words(1, &held, &settled);
    remove(root.as_path());
    assert_eq!(
        named,
        &vec![standing.clone()],
        "only the lock that can refuse this branch write is named"
    );
    assert!(
        logged.contains("refs/heads/main.lock"),
        "the line names the lock that stands: {logged}"
    );
    assert!(
        !logged.contains("unrelated"),
        "the line names no lock of another reference: {logged}"
    );
}

/// A branch that another session moves in the instant between the settlement reading it and writing it
/// is read again and the held change lands on the moved branch.
#[test]
fn a_write_that_lost_the_branch_race_is_tried_again() {
    let (root, repo, context) = repository("held-settle-lost-race");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let base: String = held.old.clone();
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other edit");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", OTHER_SUBJECT],
    );
    let other_commit: String = head_of(repo.as_path());
    git(
        repo.as_path(),
        &["update-ref", "--no-deref", "refs/heads/main", base.as_str()],
    );
    let inside: PathBuf = repo.clone();
    let ran: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "held-before-the-branch-write",
        std::rc::Rc::new(move || {
            if ran.replace(true) {
                return;
            }
            git(inside.as_path(), &["update-ref", "--no-deref", "refs/heads/main", other_commit.as_str(), base.as_str()]);
        }),
    );
    let settled: Settled = one(&context, &held, Clearing::Never);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert!(
        matches!(
            settled,
            Settled::Landed { .. } | Settled::LandedTheIndexWaits { .. }
        ),
        "the settlement tried the write again and landed: {settled:?}"
    );
    assert_eq!(
        subjects(repo.as_path(), 4),
        format!("{HELD_SUBJECT}\n{OTHER_SUBJECT}\nbase"),
        "both the other session's commit and the held commit landed"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", format!("HEAD:{OTHER}").as_str()]),
        "the other edit",
        "the other session's work is kept"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", format!("HEAD:{EDITED}").as_str()]),
        "the edit",
        "the held change landed"
    );
    remove(root.as_path());
}

/// What:
///  A service ended after a replayed held commit moved the branch
///  and before its record went leaves one commit in the history when the next settlement runs,
///  not two.
/// Why:
///  The replayed commit has another id than the prepared one,
///  so only the id written in the record before the move tells the next settlement it already landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// killAt('held-after-the-branch-move'); const settled = one(held); expect(subjects()).toEqual(['the held edit', 'another session', 'base'])
/// ```
#[test]
fn a_replayed_held_commit_killed_after_the_move_lands_once() {
    let (root, repo, context) = repository("held-settle-killed-after-move");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    std::fs::write(repo.join(OTHER), b"the other edit\n").expect("the other edit");
    git(repo.as_path(), &["add", "--", OTHER]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=another session"],
    );
    let moved_before: String = head_of(repo.as_path());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "held-after-the-branch-move",
        std::rc::Rc::new(|| panic!("the service ended after the branch moved")),
    );
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return one(&context, &held, Clearing::Never);
    }));
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    assert!(killed.is_err(), "the service ended after the branch moved");
    let moved_to: String = head_of(repo.as_path());
    assert_ne!(
        moved_to, moved_before,
        "the branch moved to the replayed commit"
    );
    assert!(
        path_of(held.git_dir.as_path(), held.seq).exists(),
        "the record still stands when the service ends"
    );
    let _settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(
        subjects(repo.as_path(), 4),
        format!("the held edit\nanother session\nbase"),
        "the replayed commit is in the history once"
    );
    assert_eq!(
        head_of(repo.as_path()),
        moved_to,
        "the next settlement does not move the branch again"
    );
    remove(root.as_path());
}

/// What:
///  A held commit whose change another hand already put on the branch
///  lands as an empty commit with its own message and author,
///  instead of being dropped as already there.
/// Why:
///  The same tree on the branch does not mean the same commit:
///  dropping the held commit here takes its message and author out of the history,
///  which a person loses even though the bytes are there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// otherHandAppliesSameChange(); const settled = one(held); expect(settled).toMatchObject({ kind: 'landed' }); expect(subjects()).toContain('the held edit')
/// ```
#[test]
fn a_held_commit_whose_change_is_already_on_the_branch_keeps_its_message_and_author() {
    let (root, repo, context) = repository("held-settle-same-change-keeps-commit");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the other hand's edit");
    git(repo.as_path(), &["add", "--", EDITED]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--author=Other <other@example.invalid>",
            "--message=another hand",
        ],
    );
    let other: String = head_of(repo.as_path());
    let author_before: String = git_text(
        repo.as_path(),
        &["show", "-s", "--format=%an", held.new.as_str()],
    );
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert!(
        matches!(
            settled,
            Settled::Landed { .. } | Settled::LandedTheIndexWaits { .. }
        ),
        "the held commit lands as its own commit: {settled:?}"
    );
    assert_eq!(
        subjects(repo.as_path(), 3),
        format!("{}\nanother hand\nbase", HELD_SUBJECT),
        "the held commit's own message is in the history"
    );
    assert_eq!(
        parents_of(repo.as_path(), "HEAD")[0],
        other,
        "the held commit sits on the branch as it moved"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", "-s", "--format=%an", "HEAD"]),
        author_before,
        "the held commit keeps its own author"
    );
    remove(root.as_path());
}

/// The parents of one commit,
/// as object names.
fn parents_of(
    repo: &Path,
    commit: &str,
) -> Vec<String> {
    return git_text(repo, &["rev-list", "--parents", "-n", "1", commit])
        .split_whitespace()
        .skip(1)
        .map(String::from)
        .collect();
}

/// The pushed records a batch still holds,
/// counted by their files.
fn held_pushes(git_dir: &Path) -> usize {
    let work_dir: PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(git_dir);
    let held: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work_dir.as_path(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
        );
    let Ok(entries) = std::fs::read_dir(held.as_path()) else {
        return 0;
    };
    return entries.count();
}

/// What:
///  Two settlements of one record meet between the read of the branch and the write,
///  once with one holding the index lock and once with the other holding it:
///  the loser leaves the owed index record and the held push alone and answers already there.
/// Why:
///  The loser used to take back everything the batch owed while the winner still needed it,
///  and the person's index and push were lost.
#[test]
fn a_settlement_that_loses_the_branch_write_keeps_the_records_the_winner_needs() {
    use std::sync::mpsc;
    use std::time::Duration as Wait;
    let (root, repo, context) = repository("held-settle-loser-keeps-records");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let inside: GitContext = context.clone();
    let record: Held = held.clone();
    let (ready_sender, ready) = mpsc::channel::<()>();
    let (let_go, let_go_wait) = mpsc::channel::<()>();
    let (done_sender, done) = mpsc::channel::<()>();
    let second_settled: std::sync::Arc<std::sync::Mutex<Option<Settled>>> =
        std::sync::Arc::new(std::sync::Mutex::new(None));
    let second_result = std::sync::Arc::clone(&second_settled);
    std::thread::scope(|scope| {
        let second = scope.spawn(move || {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
                "held-after-readiness",
                std::rc::Rc::new(move || {
                    let _ = ready_sender.send(());
                    let _ = let_go_wait.recv_timeout(Wait::from_secs(20));
                }),
            );
            // This one stands for a settlement of an earlier release, which moves the branch without the index lock.
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::fail_at(
                "held-waits-for-the-index-lock",
            );
            let settled: Settled = one(&inside, &record, Clearing::Never);
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear_failures();
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
            *second_result.lock().expect("the second result") = Some(settled);
            let _ = done_sender.send(());
        });
        ready
            .recv_timeout(Wait::from_secs(20))
            .expect("the second settlement passed readiness");
        let (go_sender, go_wait) = mpsc::channel::<()>();
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
            "held-before-the-branch-write",
            std::rc::Rc::new(move || {
                let _ = go_sender.send(());
                let _ = let_go.send(());
                let _ = done.recv_timeout(Wait::from_secs(20));
            }),
        );
        // The first settlement takes the index lock, passes the branch read and stops before the write;
        //  the second settlement already passed readiness without the lock and moves the branch meanwhile.
        let settled: Settled = one(&context, &held, Clearing::Never);
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
        let _ = go_wait.recv_timeout(Wait::from_secs(20));
        second.join().expect("the second settlement ends");
        let owed: PathBuf =
            crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
                held.git_dir.as_path(),
                held.seq,
            );
        assert_eq!(
            head_of(repo.as_path()),
            held.new,
            "the branch names the commit once: {settled:?}"
        );
        assert!(
            held_pushes(held.git_dir.as_path()) > 0,
            "the held push the winner needs stays: {settled:?}"
        );
        assert!(
            owed.exists(),
            "the owed index record the winner still needs stays: {settled:?}"
        );
        assert_eq!(
            settled,
            Settled::AlreadyThere {
                commit: held.new.clone()
            },
            "the loser holding the lock answers that the commit is there already"
        );
        assert_eq!(
            git_text(repo.as_path(), &["ls-files", "--", EDITED]),
            "",
            "the index was not installed by the loser holding the lock"
        );
        remove(root.as_path());
    });
}

/// What:
///  With the first settlement holding the index lock and finishing before the second starts its write,
///  the second leaves the winner's records alone and answers already there.
/// Why:
///  The other order of who holds the index lock:
///  the second settlement passed readiness before the lock
///  and moves after the winner finished.
#[test]
fn a_settlement_that_finishes_after_the_index_lock_holder_keeps_its_records() {
    use std::sync::mpsc;
    use std::time::Duration as Wait;
    let (root, repo, context) = repository("held-settle-loser-after-lock");
    let held: Held = held_batch(root.as_path(), repo.as_path(), &context);
    let inside: GitContext = context.clone();
    let record: Held = held.clone();
    let (ready_sender, ready) = mpsc::channel::<()>();
    let (let_go, let_go_wait) = mpsc::channel::<()>();
    let second_settled: std::sync::Arc<std::sync::Mutex<Option<Settled>>> =
        std::sync::Arc::new(std::sync::Mutex::new(None));
    let second_result = std::sync::Arc::clone(&second_settled);
    std::thread::scope(|scope| {
        let second = scope.spawn(move || {
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
                "held-after-readiness",
                std::rc::Rc::new(move || {
                    let _ = ready_sender.send(());
                    let _ = let_go_wait.recv_timeout(Wait::from_secs(20));
                }),
            );
            let settled: Settled = one(&inside, &record, Clearing::Never);
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
            *second_result.lock().expect("the second result") = Some(settled);
        });
        ready
            .recv_timeout(Wait::from_secs(20))
            .expect("the second settlement passed readiness");
        let settled: Settled = one(&context, &held, Clearing::Never);
        let _ = let_go.send(());
        second.join().expect("the second settlement ends");
        let owed: PathBuf =
            crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
                held.git_dir.as_path(),
                held.seq,
            );
        assert_eq!(
            settled,
            Settled::Landed {
                commit: held.new.clone()
            },
            "the lock holder lands the commit"
        );
        let other = second_settled
            .lock()
            .expect("the second result")
            .take()
            .expect("second ran");
        assert_eq!(
            other,
            Settled::AlreadyThere {
                commit: held.new.clone()
            },
            "the later settlement answers that the commit is there already"
        );
        assert!(
            !owed.exists(),
            "the owed index record was settled by the winner"
        );
        assert_eq!(
            git_text(repo.as_path(), &["status", "--porcelain=v1"]),
            "",
            "the index shows the landed commit"
        );
        assert!(
            held_pushes(held.git_dir.as_path()) > 0,
            "the held push the winner needs stays"
        );
        remove(root.as_path());
    });
}

/// A repository whose `git stash pop` leaves `conflict.txt` with three conflict stages,
/// with a held commit kept off the branch,
/// changing only `edited.txt`.
fn held_batch_with_a_stash_pop_conflict(name: &str) -> (PathBuf, PathBuf, GitContext, Held) {
    let fixture_root: PathBuf = fixture(name);
    let repo: PathBuf = fixture_root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join(CONFLICT), b"base\n").expect("the conflict file");
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(repo.as_path(), &["add", "--", CONFLICT, "base.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join(CONFLICT), b"stashed\n").expect("the stashed conflict");
    git(
        repo.as_path(),
        &["stash", "push", "--quiet", "--", CONFLICT],
    );
    std::fs::write(repo.join(CONFLICT), b"branch\n").expect("the branch conflict");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=branch"],
    );
    let base: String = head_of(repo.as_path());
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit");
    git(repo.as_path(), &["add", "--", EDITED]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message", HELD_SUBJECT],
    );
    let held_commit: String = head_of(repo.as_path());
    git(
        repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            kept_reference(1).as_str(),
            held_commit.as_str(),
        ],
    );
    git(
        repo.as_path(),
        &["reset", "--hard", "--quiet", base.as_str()],
    );
    std::fs::write(repo.join(EDITED), b"the edit\n").expect("the edit stays in the worktree");
    let git_dir: PathBuf = repo.join(".git");
    let intent: Intent = Intent {
        seq: 1,
        repository: repo.clone(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old: base,
        new: held_commit.clone(),
        ids: vec![String::from("request-1")],
        commits: vec![held_commit],
        holders: vec![String::new()],
        paths: Vec::new(),
        derived: true,
        cleanup: None,
        index: git_dir.join("index"),
        git_dir: git_dir.clone(),
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    let held: Held = hold_intent(fixture_root.as_path(), repo.as_path(), &intent);
    let popped = git_output(repo.as_path(), &["stash", "pop"]);
    assert_ne!(popped.status.code(), Some(0), "the stash pop conflicts");
    assert_eq!(
        git_text(
            repo.as_path(),
            &[
                "ls-files",
                "--unmerged",
                "--format=%(stage)",
                "--",
                CONFLICT
            ]
        )
        .lines()
        .collect::<Vec<_>>(),
        vec!["1", "2", "3"],
        "all three stages stand before the settlement"
    );
    let context: GitContext = GitContext {
        real_git: PathBuf::from("/usr/bin/git"),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: Some(git_dir),
        step_record: CurrentStepRecord::nothing(),
    };
    return (fixture_root, repo, context, held);
}

/// What:
///  A held ordinary commit settles without touching a `git stash pop` conflict on a file it does not change.
/// Why:
///   The settlement's paths come from the commit it carries,
///  so a conflict somebody else made in between keeps all three stages.
#[test]
fn a_held_ordinary_commit_leaves_a_stash_pop_conflict_alone() {
    let (root, repo, context, held) = held_batch_with_a_stash_pop_conflict("held-settle-stash-pop");
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(
        settled,
        Settled::Landed {
            commit: held.new.clone()
        },
        "the held commit lands"
    );
    assert_eq!(
        head_of(repo.as_path()),
        held.new,
        "the branch names the held commit"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &[
                "ls-files",
                "--unmerged",
                "--format=%(stage)",
                "--",
                CONFLICT
            ]
        )
        .lines()
        .collect::<Vec<_>>(),
        vec!["1", "2", "3"],
        "all three stages of the stash pop's conflict stand"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", format!("HEAD:{EDITED}").as_str()]),
        "the edit",
        "the held commit's path takes its content"
    );
    remove(root.as_path());
}

/// What:
///  A held commit that concluded a merge clears the unmerged entry of a path it leaves as the old branch held it.
/// Why:
///   Only a commit that concluded an operation may clear its conflict stages,
///  and this control keeps that arm of the settlement green.
#[test]
fn a_held_commit_that_concluded_a_merge_clears_its_unmerged_entry() {
    let (root, repo, context) = repository("held-settle-concluded-unmerged");
    std::fs::write(repo.join("a.txt"), b"base\n").expect("write base");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["switch", "--quiet", "--create", "other"]);
    std::fs::write(repo.join("a.txt"), b"other\n").expect("write other");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=other"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("a.txt"), b"main\n").expect("write main");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=main"],
    );
    let old: String = head_of(repo.as_path());
    let tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let merged = git_output(
        repo.as_path(),
        &["merge", "--no-commit", "--no-ff", "other"],
    );
    assert_eq!(merged.status.code(), Some(1), "the merge conflicts");
    let new: String = git_text(
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old.as_str(),
            "-p",
            "other",
            "-m",
            "merge",
        ],
    );
    git(
        repo.as_path(),
        &[
            "update-ref",
            "--no-deref",
            kept_reference(1).as_str(),
            new.as_str(),
        ],
    );
    let git_dir: PathBuf = repo.join(".git");
    let scratch: PathBuf = root.join("scratch");
    let copies: PathBuf = scratch.join(crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::CONCLUSION_COPY_DIRECTORY);
    std::fs::create_dir_all(scratch.join("shadow").as_path()).expect("shadow");
    std::fs::create_dir_all(copies.as_path()).expect("copies");
    for name in ["MERGE_HEAD", "MERGE_MSG", "MERGE_MODE"] {
        let source: PathBuf = git_dir.join(name);
        if source.exists() {
            std::fs::copy(source.as_path(), copies.join(name).as_path()).expect("state copy");
        }
    }
    std::fs::write(
        copies.join(crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::conclusion_cleanup::STORE_RECORD_FILENAME),
        "{}\n",
    )
    .expect("store record");
    let cleanup = crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Cleanup {
        git_dir: git_dir.clone(),
        scratch,
        reftable: false,
    };
    let intent: Intent = Intent {
        seq: 1,
        repository: repo.clone(),
        common_dir: git_dir.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        old,
        new: new.clone(),
        ids: vec![String::from("request-1")],
        commits: vec![new.clone()],
        holders: vec![String::new()],
        paths: Vec::new(),
        derived: true,
        cleanup: Some(cleanup),
        index: git_dir.join("index"),
        git_dir,
        transports: Vec::new(),
        staging_index: None,
        captures: Vec::new(),
        corrections: Vec::new(),
    };
    assert!(
        crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::of_intent(
            &intent
        )
        .cleanup,
        "the owed record carries the commit's cleanup"
    );
    let held: Held = hold_intent(root.as_path(), repo.as_path(), &intent);
    let settled: Settled = one(&context, &held, Clearing::Never);
    assert_eq!(
        settled,
        Settled::Landed {
            commit: new.clone()
        },
        "the held commit lands"
    );
    assert_eq!(
        git_text(repo.as_path(), &["ls-files", "--unmerged"]),
        "",
        "no unmerged entry is left"
    );
    assert_eq!(
        git_text(repo.as_path(), &["show", ":a.txt"]),
        "main",
        "the path takes the commit's content"
    );
    remove(root.as_path());
}

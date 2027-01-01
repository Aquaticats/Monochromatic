//! Controls for a replay of a landing whose index update did not install:
//! it is made only over the index file the landing saw under its lock,
//! and every other index is left as its writers left it.

use super::tests::{
    World,
    built_request,
    land_with_failed_index,
    request,
    world,
};
use super::*;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::recover;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks;
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    DONE_EXTENSION,
    OPEN_EXTENSION,
    batch_path,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;

/// How long the child this control started is waited for when it is a program as short as `true`.
/// Why:
///  `FIXTURE_GIT_BOUND`,
///  the bound the crate gives one child a control waits on,
///  and the measurement that sizes it is the same one:
///  the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so sixty seconds is more than ten times it.
///  `true` is reaped at once,
///  so only a hang reaches this bound.
const A_CHILD_ENDS_WITHIN: std::time::Duration = FIXTURE_GIT_BOUND;

/// Commits `path` with `content` as the branch's tip,
/// so a landing starts from an index that has an entry for it.
fn commit_file(
    world: &World,
    path: &str,
    content: &str,
) {
    std::fs::write(world.repo.join(path), content).expect("write");
    git(world.repo.as_path(), &["add", "--", path]);
    git(
        world.repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message",
            format!("start {path}").as_str(),
        ],
    );
}

/// Stages `content` at `path` the way another session does:
/// the worktree file is written and added.
fn stage(
    world: &World,
    path: &str,
    content: &str,
) {
    std::fs::create_dir_all(world.repo.join(path).parent().expect("parent")).expect("directories");
    std::fs::write(world.repo.join(path), content).expect("write");
    git(world.repo.as_path(), &["add", "--", path]);
}

fn staged(
    world: &World,
    path: &str,
) -> String {
    return git_text(world.repo.as_path(), &["show", format!(":{path}").as_str()]);
}

/// The control that must move:
/// a replay over the index file the landing saw finishes the index update.
#[test]
fn a_replay_over_the_index_the_landing_saw_finishes_the_update() {
    let world: World = world("service-witness-untouched");
    commit_file(&world, "a.txt", "A\n");
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    land_with_failed_index(&world, 1, &[landed]);
    assert_eq!(
        staged(&world, "a.txt"),
        "A",
        "the index update did not install"
    );
    recover(&world.context);
    assert_eq!(
        staged(&world, "a.txt"),
        "B",
        "the replay finished the update"
    );
    assert!(batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists());
    remove(world.root.as_path());
}

/// A path staged back to exactly the entry the landing started from was staged by someone:
/// the same entry is not the same history,
/// so the replay does not put the landed content over it.
#[test]
fn a_path_staged_back_to_the_starting_entry_is_kept() {
    let world: World = world("service-witness-aba");
    commit_file(&world, "a.txt", "A\n");
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    land_with_failed_index(&world, 1, &[landed]);
    // Another session stages another version, then the version the landing started from.
    stage(&world, "a.txt", "C\n");
    stage(&world, "a.txt", "A\n");
    recover(&world.context);
    assert_eq!(staged(&world, "a.txt"), "A", "the later staging survives");
    assert!(
        batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists(),
        "and the batch is finished, with its index work left"
    );
    remove(world.root.as_path());
}

/// A commit Git built lists its paths only when it is finished,
/// and it is replayed like any other batch:
/// over the file the landing saw,
/// or not at all.
#[test]
fn a_commit_git_built_is_not_replayed_over_later_staging() {
    let world: World = world("service-witness-built");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let built: CommitRequest = built_request(&world, "built", "built.txt", &[base.as_str()]);
    land_with_failed_index(&world, 1, &[built]);
    stage(&world, "built.txt", "someone else's version\n");
    recover(&world.context);
    assert_eq!(
        staged(&world, "built.txt"),
        "someone else's version",
        "the later staging survives"
    );
    remove(world.root.as_path());
}

/// A batch with no start record (an older one,
/// or a landing that could not write it) is not replayed:
/// nothing says what the index was.
#[test]
fn a_batch_with_no_start_record_is_not_replayed() {
    let world: World = world("service-witness-no-record");
    commit_file(&world, "a.txt", "A\n");
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    land_with_failed_index(&world, 1, &[landed]);
    std::fs::remove_file(world.context.journal.join("1.start"))
        .expect("an older batch has no record");
    stage(&world, "a.txt", "C\n");
    recover(&world.context);
    assert_eq!(staged(&world, "a.txt"), "C", "the later staging survives");
    assert!(
        batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists(),
        "the batch is finished, its index work left"
    );
    remove(world.root.as_path());
}

/// A record that cannot be read now decides nothing:
/// the batch stays open and the index alone.
#[test]
fn a_start_record_that_cannot_be_read_leaves_the_batch_open() {
    let world: World = world("service-witness-unreadable");
    commit_file(&world, "a.txt", "A\n");
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    land_with_failed_index(&world, 1, &[landed]);
    std::fs::remove_file(world.context.journal.join("1.start")).expect("remove");
    // A directory where the record belongs is present and cannot be read.
    std::fs::create_dir(world.context.journal.join("1.start")).expect("an unreadable record");
    recover(&world.context);
    assert_eq!(staged(&world, "a.txt"), "A", "the index was left alone");
    assert!(
        batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "the batch stays open"
    );
    remove(world.root.as_path());
}

/// The write footprint of a reset is more than the names it was given:
/// a file landed at `a` is reset by replacing every entry under `a/`.
/// A directory another session staged where the landed file is must survive the replay.
#[test]
fn a_directory_staged_where_the_landed_file_is_survives_the_replay() {
    let world: World = world("service-witness-footprint");
    let landed: CommitRequest = request(&world, "landed", "a", "a file\n");
    land_with_failed_index(&world, 1, &[landed]);
    std::fs::remove_file(world.repo.join("a")).expect("remove the file");
    stage(&world, "a/b", "below\n");
    recover(&world.context);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-files", "--stage", "--", "a", "a/b"]
        )
        .split_whitespace()
        .last(),
        Some("a/b"),
        "the staged descendant is still staged"
    );
    remove(world.root.as_path());
}

/// The inverse:
/// a file staged where the landed directory's entries are.
#[test]
fn a_file_staged_where_the_landed_directory_is_survives_the_replay() {
    let world: World = world("service-witness-footprint-inverse");
    commit_file(&world, "a", "a file\n");
    std::fs::remove_file(world.repo.join("a")).expect("remove the file");
    git(
        world.repo.as_path(),
        &["rm", "--cached", "--quiet", "--", "a"],
    );
    let landed: CommitRequest = request(&world, "landed", "a/b", "below\n");
    land_with_failed_index(&world, 1, &[landed]);
    std::fs::remove_dir_all(world.repo.join("a")).expect("remove the directory");
    stage(&world, "a", "a file again\n");
    recover(&world.context);
    assert_eq!(
        staged(&world, "a"),
        "a file again",
        "the staged file is still staged"
    );
    remove(world.root.as_path());
}

/// A landing stopped after its start record and before the branch moved leaves the branch and the index as they were,
/// and the restart forgets the batch with its record.
#[test]
fn a_landing_stopped_after_the_start_record_and_before_the_move_is_dropped() {
    let world: World = world("service-witness-before-ref");
    commit_file(&world, "a.txt", "A\n");
    let before: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    hooks::set(
        "before-ref",
        std::rc::Rc::new(|| {
            panic!("stopped before the branch moved");
        }),
    );
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return land_batch(&world.context, 1, &[landed]);
    }));
    assert!(stopped.is_err());
    assert!(
        world.context.journal.join("1.start").exists(),
        "the record was written before the branch moved"
    );
    recover(&world.context);
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        before,
        "the branch did not move"
    );
    assert_eq!(staged(&world, "a.txt"), "A");
    assert!(
        !world.context.journal.join("1.start").exists()
            && !batch_path(world.context.journal.as_path(), 1, OPEN_EXTENSION).exists(),
        "nothing of the batch is left"
    );
    remove(world.root.as_path());
}

/// A landing stopped after the branch moved and before the index was built is finished by the restart over the index it saw.
#[test]
fn a_landing_stopped_after_the_move_is_finished_by_the_restart() {
    let world: World = world("service-witness-after-ref");
    commit_file(&world, "a.txt", "A\n");
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    hooks::set(
        "after-ref",
        std::rc::Rc::new(|| {
            panic!("stopped after the branch moved");
        }),
    );
    let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return land_batch(&world.context, 1, &[landed]);
    }));
    assert!(stopped.is_err());
    assert_eq!(staged(&world, "a.txt"), "A");
    recover(&world.context);
    assert_eq!(staged(&world, "a.txt"), "B");
    remove(world.root.as_path());
}

/// A path staged since leaves every path of the batch as it is,
/// the untouched ones too:
/// whether a path was touched cannot be told from its entry,
/// and a reset of one path can rewrite the entries around it.
#[test]
fn a_changed_index_resets_no_path_of_the_batch() {
    let world: World = world("service-witness-whole-batch");
    commit_file(&world, "kept.txt", "A\n");
    commit_file(&world, "other.txt", "A\n");
    let batch: Vec<CommitRequest> = vec![
        request(&world, "kept", "kept.txt", "B\n"),
        request(&world, "other", "other.txt", "B\n"),
    ];
    land_with_failed_index(&world, 1, &batch);
    stage(&world, "kept.txt", "staged after the landing\n");
    recover(&world.context);
    assert_eq!(
        staged(&world, "kept.txt"),
        "staged after the landing",
        "the later staging is kept"
    );
    assert_eq!(
        staged(&world, "other.txt"),
        "A",
        "no path of the batch is reset over an index that may hold staging"
    );
    assert!(
        batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists(),
        "the batch is finished"
    );
    remove(world.root.as_path());
}

/// A conflicted autostash apply left in a scratch repository:
/// the stash is stored there,
/// the commit's private index holds the three stages of `c.txt`,
/// and the copy of `MERGE_AUTOSTASH` names the stash.
/// Returns the record of the commit's cleanup.
fn conflicted_autostash(
    world: &World
) -> crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Cleanup{
    use std::io::Write as _;
    let scratch: PathBuf = world.root.join("scratch");
    let shadow: PathBuf = scratch.join("shadow");
    std::fs::create_dir_all(scratch.join("conclusion")).expect("directories");
    git(
        world.root.as_path(),
        &["init", "--quiet", "--bare", shadow.to_str().expect("UTF-8")],
    );
    // The scratch repository writes into the real repository's object store, as the commit's own scratch repository does.
    let alternates: PathBuf = shadow.join("objects/info/alternates");
    std::fs::create_dir_all(alternates.parent().expect("parent")).expect("info directory");
    std::fs::write(
        &alternates,
        format!("{}\n", world.repo.join(".git/objects").display()),
    )
    .expect("alternates");
    let tree: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let stash: String = git_text(
        world.repo.as_path(),
        &["commit-tree", tree.as_str(), "-m", "autostash"],
    );
    git(
        shadow.as_path(),
        &["update-ref", "refs/stash", stash.as_str()],
    );
    std::fs::write(
        scratch.join("conclusion/MERGE_AUTOSTASH"),
        format!("{stash}\n"),
    )
    .expect("copy of MERGE_AUTOSTASH");
    let mut lines: String = String::new();
    for (stage, text) in ["base", "ours", "theirs"].iter().enumerate() {
        let path: PathBuf = world.root.join(format!("blob-{text}"));
        std::fs::write(&path, format!("{text}\n")).expect("blob file");
        let blob: String = git_text(
            world.repo.as_path(),
            &["hash-object", "-w", "--", path.to_str().expect("UTF-8")],
        );
        lines.push_str(format!("100644 {blob} {}\tc.txt\n", stage + 1).as_str());
    }
    let mut command = std::process::Command::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    command
        .current_dir(world.repo.as_path())
        .env("GIT_INDEX_FILE", scratch.join("commit.index"))
        .args(["update-index", "--index-info"])
        .stdin(std::process::Stdio::piped());
    let mut child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("update-index");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(lines.as_bytes())
        .expect("stages");
    // What: the child is the `git update-index` this control started and fed on its standard input, so it is waited for
    //       by `wait_within` under the crate's bound for one query of a control.
    // Why: a `Command` handed whole to `output_of_within_bound` cannot be fed while it runs, and a child waited on with no
    //      end would hold the control.
    assert!(
        wait_within(child, FIXTURE_GIT_BOUND)
            .expect("update-index ends")
            .success()
    );
    return crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Cleanup {
        git_dir: world.root.join("no-such-git-dir"),
        scratch,
        reftable: false,
    };
}

/// The files a conflicted autostash apply left unmerged are unmerged in the index a replay installs,
/// as in the landing's own.
#[test]
fn a_replay_over_the_index_the_landing_saw_carries_the_conflict_stages() {
    let world: World = world("service-witness-stages");
    let mut landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    landed.cleanup = Some(conflicted_autostash(&world));
    land_with_failed_index(&world, 1, &[landed]);
    recover(&world.context);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-files", "--unmerged", "--format=%(stage)", "--", "c.txt"]
        )
        .lines()
        .collect::<Vec<_>>(),
        vec!["1", "2", "3"]
    );
    remove(world.root.as_path());
}

/// Once another session staged the path the autostash conflicted in,
/// the saved stages are not put over its staging:
/// a replay
///  that is not made over the index the landing saw carries nothing either.
#[test]
fn saved_conflict_stages_are_not_put_over_later_staging() {
    let world: World = world("service-witness-stages-later");
    let mut landed: CommitRequest = request(&world, "landed", "landed.txt", "landed\n");
    landed.cleanup = Some(conflicted_autostash(&world));
    land_with_failed_index(&world, 1, &[landed]);
    stage(&world, "c.txt", "resolved and staged by someone\n");
    recover(&world.context);
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-files", "--unmerged", "--", "c.txt"]
        ),
        "",
        "no conflict stage came back"
    );
    assert_eq!(staged(&world, "c.txt"), "resolved and staged by someone");
    remove(world.root.as_path());
}

/// A killed service's lock is removed by the restart and taken again a moment later;
/// a foreign session that stages through its whole `git add` in between,
/// back to the entry the landing started from,
/// is not overwritten.
#[test]
fn a_session_that_stages_between_the_stale_lock_and_the_restart_is_kept() {
    let world: World = world("service-witness-handoff");
    commit_file(&world, "a.txt", "A\n");
    let landed: CommitRequest = request(&world, "landed", "a.txt", "B\n");
    land_with_failed_index(&world, 1, &[landed]);
    // The killed service's lock, as it stays after a kill: its marker names a process that is gone.
    let child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut std::process::Command::new("true"))
            .expect("a short process");
    let dead: u32 = child.id();
    wait_within(child, A_CHILD_ENDS_WITHIN).expect("reaped");
    std::fs::write(
        world.repo.join(".git/index.lock"),
        format!(
            "{}{}1 {dead} gone\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::LOCK_MARKER,
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::MARKER_VERSION
        ),
    )
    .expect("stale lock");
    let repo: PathBuf = world.repo.clone();
    hooks::set(
        "restart-unlocked",
        std::rc::Rc::new(move || {
            std::fs::write(repo.join("a.txt"), "C\n").expect("write");
            git(repo.as_path(), &["add", "--", "a.txt"]);
            std::fs::write(repo.join("a.txt"), "A\n").expect("write");
            git(repo.as_path(), &["add", "--", "a.txt"]);
        }),
    );
    recover(&world.context);
    assert_eq!(
        staged(&world, "a.txt"),
        "A",
        "the staging made between the removal and the lock survives"
    );
    assert!(
        batch_path(world.context.journal.as_path(), 1, DONE_EXTENSION).exists(),
        "the restart took the lock and finished the batch, so the stale lock was removed"
    );
    remove(world.root.as_path());
}

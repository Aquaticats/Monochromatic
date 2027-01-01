//! Controls for the stat data of the index a landing installs:
//! a stale entry the batch does not change is refreshed there,
//! a refresh that fails or is interrupted costs the landing its time and never its result,
//! a refresh never hides an unstaged change,
//! and an index that already describes the worktree costs no Git at all.

use super::tests::{
    World,
    request,
    world,
};
use super::*;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_inode::renew_inode;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};

/// The file a control makes stale before it lands:
/// a committed path no request of the batch names.
const STALE_FILE: &str = "stale.txt";

/// The ceiling a control gives every step of its landing:
/// short enough that a Git which never returns is ended in a moment,
/// and long enough for the steps of a fixture this size.
const STEP_CEILING: std::time::Duration = std::time::Duration::from_secs(3);

/// Commits `name` with `content` to the world's branch,
/// through Git alone.
fn commit_into(
    world: &World,
    name: &str,
    content: &str,
) {
    std::fs::write(world.repo.join(name), content).expect("write");
    git(world.repo.as_path(), &["add", "--", name]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=before"],
    );
}

/// What `git ls-files --debug` prints for `name` in the world's real index.
fn recording(
    world: &World,
    name: &str,
) -> String {
    return git_text(
        world.repo.as_path(),
        &["--no-optional-locks", "ls-files", "--debug", "--", name],
    );
}

/// The inode `name` has now,
/// as `ls-files --debug` prints it.
fn inode_of(
    world: &World,
    name: &str,
) -> u64 {
    return std::os::unix::fs::MetadataExt::ino(
        &std::fs::metadata(world.repo.join(name)).expect("the file"),
    );
}

/// The world's index made to record stat data its worktree no longer has,
/// as the move to another disk left every worktree,
/// with `STALE_FILE` as the path no request names.
fn make_the_index_stale(world: &World) {
    // The file is made old before it is committed: a landing records nothing for a file written in the very second its
    //  refresh began, and a fixture runs within that second.
    std::fs::write(world.repo.join(STALE_FILE), "stale\n").expect("write");
    age(world.repo.join(STALE_FILE).as_path());
    git(world.repo.as_path(), &["add", "--", STALE_FILE]);
    git(
        world.repo.as_path(),
        &["commit", "--quiet", "--message=before"],
    );
    renew_inode(world.repo.join(STALE_FILE).as_path());
    let before: String = recording(world, STALE_FILE);
    assert!(
        !before.contains(format!("ino: {}", inode_of(world, STALE_FILE)).as_str()),
        "the fixture's index must be stale, or this control proves nothing: {before}"
    );
}

/// What:
///  The same world whose landings run a Git that answers the stat refresh with `answering`,
///  passing every other command to the real Git.
/// Why:
///  Git cannot be made to fail at one step on demand,
/// and a shell is the only way to name that step's outcome.
fn with_a_shimmed_git(
    world: World,
    answering: &str,
) -> World {
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" update-index --refresh \"*) {answering} ;;\n  *) exec '{REAL_GIT}' \"$@\";;\nesac\n"
    );
    return with_a_git_script(world, script.as_str());
}

/// The same world whose landings run `script` as their Git.
fn with_a_git_script(
    world: World,
    script: &str,
) -> World {
    let shim: PathBuf = world.root.join("shim-git");
    executable(shim.as_path(), script.as_bytes());
    let context: LandContext = LandContext {
        git: GitContext {
            real_git: shim,
            ..git_context()
        },
        journal: world.context.journal.clone(),
        on_objects_written: None,
        lock_ceiling: world.context.lock_ceiling,
    };
    return World {
        root: world.root,
        repo: world.repo,
        context,
    };
}

/// The stat data of an entry the batch does not change is refreshed in the index the landing installs,
/// so the commit after this one copies an index that already describes the worktree:
///  the landing holds the real index lock anyway,
/// so this is the one place a batch may pay for the refresh.
#[test]
fn a_landing_keeps_the_stat_data_of_a_stale_entry_it_does_not_change() {
    let world: World = world("service-land-index-stat-kept");
    make_the_index_stale(&world);
    let inode: u64 = inode_of(&world, STALE_FILE);
    let outcomes = land_batch(
        &world.context,
        1,
        &[request(&world, "one", "one.txt", "one\n")],
    )
    .expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    let after: String = recording(&world, STALE_FILE);
    assert!(
        after.contains(format!("ino: {inode}").as_str()),
        "the installed index must record the inode the file has now, {inode}: {after}"
    );
    remove(world.root.as_path());
}

/// A refresh Git refuses is a refresh that was not kept:
/// the landing installs the index it built anyway,
/// and the commit lands.
#[test]
fn a_landing_whose_refresh_fails_still_installs_its_index() {
    let world: World = world("service-land-index-stat-refused");
    make_the_index_stale(&world);
    let shimmed: World = with_a_shimmed_git(world, "exit 128");
    let outcomes = land_batch(
        &shimmed.context,
        1,
        &[request(&shimmed, "one", "one.txt", "one\n")],
    )
    .expect("a refresh Git refused must not fail the landing");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert_eq!(
        git_text(shimmed.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    remove(shimmed.root.as_path());
}

/// A refresh whose Git was killed is the same outcome reached the other way:
/// the landing installs its index and the commit lands.
#[test]
fn a_landing_whose_refresh_is_killed_still_installs_its_index() {
    let world: World = world("service-land-index-stat-killed");
    make_the_index_stale(&world);
    let shimmed: World = with_a_shimmed_git(world, "kill -9 $$");
    let outcomes = land_batch(
        &shimmed.context,
        1,
        &[request(&shimmed, "one", "one.txt", "one\n")],
    )
    .expect("a refresh that was killed must not fail the landing");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert_eq!(
        git_text(shimmed.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    remove(shimmed.root.as_path());
}

/// A refresh the step's ceiling ends is a refresh that was not kept:
/// the landing installs the index it built and the commit lands.
///  The completion is the assertion:
/// the Git the shim starts sleeps for longer than the whole run may show no progress,
/// so a landing that waited for it instead of ending it at the ceiling could not finish.
#[test]
fn a_landing_whose_refresh_is_ended_at_its_ceiling_still_installs_its_index() {
    let world: World = world("service-land-index-stat-ceiling");
    make_the_index_stale(&world);
    let shimmed: World = with_a_shimmed_git(world, "sleep 600");
    crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::STEP_CEILING_FOR_THIS_THREAD.with(|cell| {
        cell.set(Some(STEP_CEILING));
    });
    let answered = land_batch(
        &shimmed.context,
        1,
        &[request(&shimmed, "one", "one.txt", "one\n")],
    );
    crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::how_long_a_git_step_is_waited_for::STEP_CEILING_FOR_THIS_THREAD.with(|cell| {
        cell.set(None);
    });
    let outcomes = answered.expect("a refresh the ceiling ended must not fail the landing");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert_eq!(
        git_text(shimmed.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    remove(shimmed.root.as_path());
}

/// What Git reads while it refreshes is never waited for under the index lock:
/// the Git of the world records whether the lock stands when it is asked for a refresh.
///  A read that is slow there delays the commit that asked for it,
///  and not the commits queued behind it.
#[test]
fn a_landing_asks_for_no_refresh_while_it_holds_the_index_lock() {
    let world: World = world("service-land-index-stat-before-the-lock");
    make_the_index_stale(&world);
    let asked: PathBuf = world.root.join("refresh-asked");
    let held: PathBuf = world.root.join("refresh-asked-under-the-lock");
    let lock: PathBuf = world.repo.join(".git/index.lock");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" update-index --refresh \"*|*\" add --refresh \"*)\n    : > '{}'\n    if [ -e '{}' ]; then : > '{}'; fi ;;\nesac\nexec '{REAL_GIT}' \"$@\"\n",
        asked.display(),
        lock.display(),
        held.display()
    );
    let shimmed: World = with_a_git_script(world, script.as_str());
    let outcomes = land_batch(
        &shimmed.context,
        1,
        &[request(&shimmed, "one", "one.txt", "one\n")],
    )
    .expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert!(asked.exists(), "the stale entry is refreshed by Git");
    assert!(
        !held.exists(),
        "Git was asked to refresh while the landing held the index lock"
    );
    remove(shimmed.root.as_path());
}

/// A refresh never records stat data for a path whose bytes the commit does not hold:
/// the person's unstaged change is still a change after the landing,
/// in `git status` and in `git diff`.
#[test]
fn a_landing_whose_refresh_meets_an_unstaged_change_keeps_it_visible() {
    let world: World = world("service-land-index-stat-unstaged");
    make_the_index_stale(&world);
    std::fs::write(world.repo.join(STALE_FILE), "edited but not staged\n")
        .expect("an unstaged change");
    let outcomes = land_batch(
        &world.context,
        1,
        &[request(&world, "one", "one.txt", "one\n")],
    )
    .expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    let status: String = git_text(world.repo.as_path(), &["status", "--short"]);
    assert!(
        status.contains(STALE_FILE),
        "the unstaged change is still a change: {status}"
    );
    let difference: String = git_text(world.repo.as_path(), &["diff", "--", STALE_FILE]);
    assert!(
        difference.contains("edited but not staged"),
        "the worktree bytes are the person's: {difference}"
    );
    remove(world.root.as_path());
}

/// An index that already describes the worktree costs the landing no Git start at all:
/// the Git of the world leaves a file behind when it is asked for a refresh,
/// and a landing that asked would leave it.
#[test]
fn a_landing_over_an_index_that_describes_the_worktree_starts_no_refresh() {
    let world: World = world("service-land-index-stat-fresh");
    commit_into(&world, STALE_FILE, "stale\n");
    let asked: PathBuf = world.root.join("refresh-asked");
    let shimmed: World = with_a_shimmed_git(world, format!(": > '{}'", asked.display()).as_str());
    let outcomes = land_batch(
        &shimmed.context,
        1,
        &[request(&shimmed, "one", "one.txt", "one\n")],
    )
    .expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert!(
        !asked.exists(),
        "an index that describes the worktree must cost no Git start, but the refresh was asked for"
    );
    assert_eq!(
        git_text(shimmed.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    remove(shimmed.root.as_path());
}

/// The modification time of the world's live index.
fn index_time(world: &World) -> std::time::SystemTime {
    return std::fs::metadata(world.repo.join(".git/index"))
        .expect("the live index")
        .modified()
        .expect("a modification time");
}

/// A landing installs its copy with the times the live index had,
/// even when its own refresh rewrote that copy,
/// so the entries whose recorded stat data is as new as the file are still entries Git reads again:
///  a stat check compares the fields it reads only to the second,
/// so an edit made in the same second as the stat the live index records differs from it in nothing Git compares,
///  and only the entry being as new as the index makes Git read the file at all.
///  A copy written a moment ago would be newer than every entry,
/// Git would answer from the recorded stat,
/// and the edit would reach neither the next commit nor `git status`.
#[test]
fn a_landing_installs_its_copy_with_the_live_index_times() {
    let world: World = world("service-land-index-stat-times");
    make_the_index_stale(&world);
    let stamped: String = recording(&world, STALE_FILE);
    let before: std::time::SystemTime = index_time(&world);
    let outcomes = land_batch(
        &world.context,
        1,
        &[request(&world, "one", "one.txt", "one\n")],
    )
    .expect("landed");
    assert!(
        matches!(outcomes[0], Outcome::Landed { .. }),
        "{outcomes:?}"
    );
    assert_ne!(
        recording(&world, STALE_FILE),
        stamped,
        "the fixture must make the landing's refresh write the copy"
    );
    assert_eq!(
        index_time(&world),
        before,
        "the installed index must keep the time the live index had, or Git trusts stat data it would read again"
    );
    remove(world.root.as_path());
}

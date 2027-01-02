//! Controls for the stat data of the index a landing installs:
//! an unchanged entry is carried over from the live index,
//! the landing starts no stat refresh,
//! an unstaged change stays visible,
//! and the installed copy keeps the live index's times.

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
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;

/// The file a control makes stale before it lands:
/// a committed path no request of the batch names.
const STALE_FILE: &str = "stale.txt";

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
    //  copy was written, and a fixture runs within that second.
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

/// The stat data of an entry the batch does not change is carried over from the live index:
/// the landing reads no unchanged file,
/// and `git status` still sees the same bytes as unchanged.
#[test]
fn a_landing_carries_the_unchanged_entrys_record_over_from_the_live_index() {
    let world: World = world("service-land-index-stat-kept");
    make_the_index_stale(&world);
    let before: String = recording(&world, STALE_FILE);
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
    assert_eq!(
        recording(&world, STALE_FILE),
        before,
        "the unchanged entry keeps the record the live index held"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "a stale record of unchanged content is no change"
    );
    remove(world.root.as_path());
}

/// An unchanged entry whose record matches its file is carried over unchanged,
/// so `git status` after the landing has no reason to read its contents.
#[test]
fn a_landing_carries_a_fresh_entry_over_and_leaves_status_clean() {
    let world: World = world("service-land-index-stat-fresh-carried");
    commit_into(&world, STALE_FILE, "stale\n");
    let stamped: String = recording(&world, STALE_FILE);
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
    assert_eq!(
        recording(&world, STALE_FILE),
        stamped,
        "the unchanged entry keeps the record the live index held"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing and no change to the unchanged file"
    );
    remove(world.root.as_path());
}

/// A landing starts no stat refresh at all:
/// the Git of the world records every `update-index --refresh` or `add --refresh` it is asked for,
/// and a landing asks for none.
#[test]
fn a_landing_starts_no_stat_refresh() {
    let world: World = world("service-land-index-stat-before-the-lock");
    make_the_index_stale(&world);
    let asked: PathBuf = world.root.join("refresh-asked");
    let script: String = format!(
        "#!/bin/sh\ncase \" $* \" in\n  *\" update-index --refresh \"*|*\" add --refresh \"*)\n    : > '{}' ;;\nesac\nexec '{REAL_GIT}' \"$@\"\n",
        asked.display()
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
    assert!(
        !asked.exists(),
        "the landing asks no Git for a stat refresh"
    );
    assert_eq!(
        git_text(shimmed.repo.as_path(), &["status", "--short"]),
        "",
        "the index shows the landing"
    );
    remove(shimmed.root.as_path());
}

/// A landing never records stat data for a path whose bytes the commit does not hold:
/// the person's unstaged change is still a change after the landing,
/// in `git status` and in `git diff`.
#[test]
fn a_landing_keeps_an_unstaged_change_visible() {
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
/// even when it wrote that copy,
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
    let bytes_before: Vec<u8> =
        std::fs::read(world.repo.join(".git/index")).expect("the live index");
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
    let bytes_after: Vec<u8> =
        std::fs::read(world.repo.join(".git/index")).expect("the live index");
    assert_ne!(bytes_after, bytes_before, "the landing writes the copy");
    assert_eq!(
        recording(&world, STALE_FILE),
        stamped,
        "the unchanged entry keeps the record the live index held"
    );
    assert_eq!(
        index_time(&world),
        before,
        "the installed index must keep the time the live index had, or Git trusts stat data it would read again"
    );
    remove(world.root.as_path());
}

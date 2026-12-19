//! The tests of mechanism B and of the removal protocol under it:
//! a stale unit is removed,
//! a unit or a folder in use is never removed,
//! and every refusal leaves the files where they were.

/// Files,
/// processes and locks.
use std::{
    fs,
    fs::File,
    os::unix::fs::PermissionsExt,
    os::unix::fs::symlink,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
    },
};

/// The lock a build takes.
use rustix::fs::{
    FlockOperation,
    flock,
};

use crate::lean_identity::Deadline;
use crate::lean_policy::IN_TREE_PROFILE_CAP_BYTES;
use crate::lean_removal::{
    Item,
    claim_into_trash,
    item_of,
};
/// The place a listed profile directory sits,
/// which decides whether the age rule reaches it.
use crate::lean_run::unit_profile_listing::ProfilePlace;
use crate::lean_run_steps::{
    UnitsPass,
    sweep_and_cap,
};
use crate::lean_sweep_plan::OlderCompilerSweep;
use crate::lean_test_support::{
    BUILD_LOCK,
    DAY,
    HOUR,
    NOW,
    add_incremental,
    add_new_unit,
    add_old_unit,
    compile_a_sleeping_program,
    make_pipe,
    make_profile,
    real_environment,
    within,
};
use crate::lean_unit_removal::{
    ProfileOutcome,
    apply_removals,
};
use crate::test_scratch::scratch;

/// The compiler of the old units.
const OLD_COMPILER: u64 = 111;

/// The compiler of the current units.
const NEW_COMPILER: u64 = 222;

/// The grace period of these tests.
const GRACE: i64 = 2 * DAY;

/// A child process that is stopped when the guard drops,
/// however the test ends.
struct Sleeper {
    /// The running child.
    child: Child,
}

impl Sleeper {
    /// Starts `sleep` with the given working directory.
    fn in_directory(directory: &Path) -> Sleeper {
        let child: Child = Command::new("sleep")
            .arg("120")
            .current_dir(directory)
            .spawn()
            .expect("start sleep");
        return Sleeper {
            child,
        };
    }
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
/// Runs the sweep for real on a profile directory.
fn sweep(profile: &Path) -> ProfileOutcome {
    return sweep_reporting(profile).0;
}

/// Runs the sweep for real on a profile directory and keeps the lines it wrote.
fn sweep_reporting(profile: &Path) -> (ProfileOutcome, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        profile,
        &OlderCompilerSweep {
            grace_seconds: GRACE,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &mut log,
    );
    return (outcome, log);
}

/// A profile with one stale old-layout unit and one current one.
fn stale_and_current(root: &Path) -> (PathBuf, Vec<PathBuf>, Vec<PathBuf>) {
    let profile: PathBuf = make_profile(root, "debug");
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 10 * DAY,
    );
    let current: Vec<PathBuf> = add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    return (profile, stale, current);
}

#[test]
fn a_stale_unit_is_removed_whole_and_the_current_unit_stays() {
    let root = scratch();
    let (profile, stale, current) = stale_and_current(root.path());
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!(outcome.skipped, None);
    assert_eq!(outcome.units, 1);
    for path in &stale {
        assert!(!path.exists(), "{} should be gone", path.display());
    }
    for path in &current {
        assert!(path.exists(), "{} should stay", path.display());
    }
    assert!(outcome.bytes > 0, "freed bytes are reported");
    assert!(
        profile.join(".cargo-build-lock").exists(),
        "the lock file is never removed"
    );
    assert!(
        !profile.join(".cargo-shadow-trash").exists(),
        "the trash is emptied and removed"
    );
}

#[test]
fn a_stale_unit_of_the_new_layout_is_removed_whole() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let stale: PathBuf = add_new_unit(
        &profile,
        "gamma",
        "00000000000000cc",
        OLD_COMPILER,
        NOW - 9 * DAY,
    );
    let current: PathBuf = add_new_unit(
        &profile,
        "delta",
        "00000000000000dd",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!(outcome.units, 1);
    assert!(!stale.exists());
    assert!(current.exists());
}

#[test]
fn a_unit_a_process_uses_is_kept_whole_and_the_rest_is_still_swept() {
    let root = scratch();
    let (profile, stale, _current) = stale_and_current(root.path());
    let other_stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "epsilon",
        "00000000000000ee",
        OLD_COMPILER,
        NOW - 12 * DAY,
    );
    // A process whose working directory is inside the build directory of the stale unit `alpha`.
    let _holder: Sleeper = Sleeper::in_directory(&stale[1]);
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!(outcome.kept_in_use, 1, "{outcome:?}");
    for path in &stale {
        assert!(path.exists(), "{} is in use and must stay", path.display());
    }
    for path in &other_stale {
        assert!(!path.exists(), "{} is not in use and goes", path.display());
    }
}

/// A unit a process is running a program from stays,
/// even when the profile directory is named through a symbolic link.
/// Why:
/// `/proc` names the program a process runs with every link resolved,
/// so a root reached through a link matched none of those names and the sweep removed the unit
/// (measured 2026-11-11 in a throwaway build folder:
/// a unit whose `out/` held the program a live process was running went with `0 uses under the roots`,
/// and the same fixture named without the link kept it).
#[test]
fn a_unit_a_process_runs_a_program_from_is_kept_even_through_a_link() {
    let root = scratch();
    let real: PathBuf = root.path().join("real");
    fs::create_dir_all(&real).expect("the real directory");
    let linked: PathBuf = root.path().join("link");
    symlink(&real, &linked).expect("a link to the real directory");
    let profile: PathBuf = make_profile(&real, "debug");
    let stale: PathBuf = add_new_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 10 * DAY,
    );
    add_new_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let program: PathBuf = compile_a_sleeping_program(&stale.join("out"));
    let child: Child = Command::new(&program)
        .arg("120")
        .spawn()
        .expect("start the program the unit holds");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let outcome: ProfileOutcome = sweep(&linked.join("debug"));
    assert_eq!(
        outcome.units, 0,
        "a unit a process runs a program from was removed: {outcome:?}"
    );
    assert_eq!(outcome.kept_in_use, 1, "{outcome:?}");
    assert!(
        stale.exists(),
        "{} holds a running program and must stay",
        stale.display()
    );
    assert!(
        program.exists(),
        "{} is running and must stay",
        program.display()
    );
}

#[test]
fn a_profile_whose_build_lock_is_held_is_skipped_and_nothing_is_removed() {
    let root = scratch();
    let (profile, stale, _current) = stale_and_current(root.path());
    let lock: File = File::open(profile.join(".cargo-build-lock")).expect("open the lock");
    flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take the lock like a build");
    let outcome: ProfileOutcome = sweep(&profile);
    assert!(
        outcome.skipped.as_deref().is_some_and(|reason| {
            return reason.starts_with("busy");
        }),
        "{outcome:?}"
    );
    for path in &stale {
        assert!(
            path.exists(),
            "{} must stay while a build holds the lock",
            path.display()
        );
    }
    drop(lock);
    assert_eq!(
        sweep(&profile).units,
        1,
        "once the build ends the sweep goes ahead"
    );
}

#[test]
fn a_directory_with_no_lock_file_is_skipped() {
    let root = scratch();
    let (profile, stale, _current) = stale_and_current(root.path());
    fs::remove_file(profile.join(".cargo-build-lock")).expect("remove the lock file");
    let outcome: ProfileOutcome = sweep(&profile);
    assert!(outcome.skipped.is_some());
    assert!(stale[0].exists());
}

#[test]
fn one_compiler_group_alone_is_left_untouched_however_old() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let only: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 40 * DAY,
    );
    add_incremental(&profile, "alpha-1", NOW - 40 * DAY);
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!((outcome.units, outcome.incremental), (0, 0));
    assert!(only[0].exists());
}

#[test]
fn an_older_compiler_within_the_grace_period_is_kept() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let recent_old: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - DAY,
    );
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!(outcome.units, 0);
    assert!(
        recent_old[0].exists(),
        "a second toolchain used a day ago may still be in use"
    );
}

#[test]
fn incremental_state_older_than_the_newest_compiler_goes_and_newer_stays() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let old_incremental: PathBuf = add_incremental(&profile, "alpha-1", NOW - 20 * DAY);
    let new_incremental: PathBuf = add_incremental(&profile, "beta-1", NOW - HOUR);
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!(outcome.incremental, 1);
    assert!(!old_incremental.exists());
    assert!(new_incremental.exists());
}

#[test]
fn a_fingerprint_with_no_readable_compiler_is_never_removed() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let odd: PathBuf = profile.join(".fingerprint").join("odd-00000000000000ff");
    fs::create_dir_all(&odd).expect("odd fingerprint");
    fs::write(odd.join("lib-odd.json"), b"not json").expect("odd json");
    let outcome: ProfileOutcome = sweep(&profile);
    assert_eq!(outcome.units, 1);
    assert!(odd.exists());
}

#[test]
fn a_directory_in_no_known_layout_is_left_untouched() {
    let root = scratch();
    let profile: PathBuf = root.path().join("strange");
    fs::create_dir_all(&profile).expect("directory");
    fs::write(profile.join(".cargo-build-lock"), b"").expect("lock");
    fs::write(profile.join("keep.txt"), b"data").expect("data");
    let outcome: ProfileOutcome = sweep(&profile);
    assert!(outcome.skipped.as_deref().is_some_and(|reason| {
        return reason.starts_with("unknown layout");
    }));
    assert!(profile.join("keep.txt").exists());
}

#[test]
fn a_dry_run_removes_nothing_and_reports_what_would_go() {
    let root = scratch();
    let (profile, stale, _current) = stale_and_current(root.path());
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &OlderCompilerSweep {
            grace_seconds: GRACE,
        },
        &real_environment(),
        NOW,
        true,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &mut log,
    );
    assert_eq!(outcome.units, 1);
    assert!(outcome.bytes > 0);
    for path in &stale {
        assert!(path.exists());
    }
}

#[test]
fn each_removal_logs_the_lock_and_process_proof() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let mut log: Vec<String> = Vec::new();
    apply_removals(
        &profile,
        &OlderCompilerSweep {
            grace_seconds: GRACE,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &mut log,
    );
    let line: &String = log
        .iter()
        .find(|line| {
            return line.starts_with("removed unit alpha");
        })
        .expect("a removal line for the stale unit");
    assert!(line.contains("exclusive flock on"), "{line}");
    assert!(line.contains("/proc scan:"), "{line}");
}

/// A tree claimed into a profile directory's trash the way a stopped pass leaves one,
/// and where it now is.
fn claimed_leftover(
    root: &Path,
    profile: &Path,
    name: &str,
) -> PathBuf {
    let tree: PathBuf = root.join(name);
    fs::create_dir_all(tree.join("unit")).expect("a unit of the tree");
    fs::write(tree.join("unit").join("file"), b"claimed earlier").expect("file");
    let item: Item = item_of(&tree).expect("identity");
    return claim_into_trash(&item, &profile.join(".cargo-shadow-trash"), 1).expect("claim");
}

/// What:
/// `fn spare_time() -> Deadline` is a deadline no fixture of these tests comes near.
/// Why:
/// Every removal and sweep takes the run's deadline,
/// and the cases that are not about it want one the loops never meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spareTime = (): Deadline => deadlineAfter(60_000);
/// ```
fn spare_time() -> Deadline {
    return Deadline::after(std::time::Duration::from_secs(60));
}

#[test]
fn what_an_earlier_stopped_run_left_in_the_trash_is_deleted_by_the_next_sweep() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let leftover: PathBuf = claimed_leftover(root.path(), &profile, "unit-claimed-earlier");
    sweep(&profile);
    assert!(!leftover.exists());
}

/// A profile directory with nothing left to sweep still finishes what a stopped pass claimed there:
/// the trash of a profile the sweep has no reason to judge must not keep a dead entry forever.
#[test]
fn a_stopped_passs_claim_is_finished_in_a_profile_with_nothing_else_to_remove() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let leftover: PathBuf = claimed_leftover(root.path(), &profile, "unit-claimed-earlier");
    let outcome: ProfileOutcome = sweep(&profile);
    assert!(outcome.refusals.is_empty(), "{outcome:?}");
    assert!(
        !leftover.exists(),
        "the next pass finishes the claim it did not make: {outcome:?}"
    );
    assert!(
        !profile.join(".cargo-shadow-trash").exists(),
        "the emptied trash goes too"
    );
}

#[test]
fn a_sweep_deletes_a_claimed_name_and_leaves_a_name_that_records_no_judgement() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let trash: PathBuf = profile.join(".cargo-shadow-trash");
    // One entry a claim wrote, with the identity it was judged at in its name, and the names this tool never writes.
    let claimed: PathBuf = claimed_leftover(root.path(), &profile, "some-unit");
    fs::create_dir_all(claimed.join("inner")).expect("a claimed unit that was never deleted");
    // What: the names that record no judgement are a note named by a date, a tool's name whose second run of digits is a date, and
    // a name of the older claim shape that carries no device and inode.
    // Why: a name of three runs of digits and a rest was taken for a claim's, so `2026-11-28-notes` was deleted and reported as a
    // finished claim; and a directory somebody made can be named anything at all, so only a name that records the identity an entry
    // was judged at may be deleted (Low 3 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const foreign = [join(trash, '2026-11-28-notes'), join(trash, '1700000000-20261128-7-meeting'), join(trash, '4242-1712345678901234567-1-some-unit')];
    // ```
    let foreign: PathBuf = trash.join("2026-11-28-notes");
    let foreign_tool: PathBuf = trash.join("1700000000-20261128-7-meeting");
    let older_claim: PathBuf = trash.join("4242-1712345678901234567-1-some-unit");
    fs::create_dir_all(&foreign).expect("a directory nothing claimed");
    fs::create_dir_all(&foreign_tool).expect("a directory another tool names");
    fs::create_dir_all(&older_claim).expect("a name of the older claim shape");
    let sweep = crate::lean_removal::empty_trash(&trash, &spare_time());
    // What: the claimed entry is deleted and named, and the entries that record no judgement are left and named with the reason.
    // Why: the sweep used to delete every entry of the trash and print a line only when it widened a directory's mode, so an entry a
    // person had been told would stay for them went silently (Low 9 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(sweep.deleted, [claimed]); assert.deepEqual(sweep.left, [foreign]); assert.ok(!existsSync(claimed) && existsSync(foreign));
    // ```
    assert!(
        sweep.deleted.iter().any(|line| {
            return line.contains(&claimed.display().to_string());
        }),
        "{sweep:?}"
    );
    for left in [&foreign, &foreign_tool, &older_claim] {
        assert!(
            sweep.left.iter().any(|line| {
                return line.contains(&left.display().to_string());
            }),
            "{left:?} is not among the entries left: {sweep:?}"
        );
        assert!(left.exists(), "the entry that records no judgement stays");
    }
    assert!(!claimed.exists(), "the claimed entry went");
}

#[test]
fn a_leftover_with_a_directory_this_user_may_not_write_is_removed_by_the_next_sweep() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let claimed: PathBuf = claimed_leftover(root.path(), &profile, "unit-claimed-earlier");
    let closed: PathBuf = claimed.join("build").join("closed");
    fs::create_dir_all(closed.join("inner")).expect("a claimed unit that was never deleted");
    fs::write(closed.join("inner").join("file"), b"claimed earlier").expect("file");
    fs::write(closed.join("file"), b"claimed earlier").expect("file");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o555)).expect("mode");
    fs::set_permissions(closed.join("inner"), fs::Permissions::from_mode(0o500)).expect("mode");
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &OlderCompilerSweep {
            grace_seconds: GRACE,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(std::time::Duration::from_secs(60)),
        &mut log,
    );
    assert!(outcome.refusals.is_empty(), "{outcome:?}");
    assert!(
        !claimed.exists(),
        "the sweep finished what the stopped run could not"
    );
    let line: &String = log
        .iter()
        .find(|line| {
            return line.starts_with("finished an earlier run's deletion in ")
                && line.contains("mode changed on 2 directories");
        })
        .unwrap_or_else(|| panic!("no line names the changed modes: {log:#?}"));
    assert!(line.contains(&claimed.display().to_string()), "{line}");
}

/// Low 3 of the alpha.22 read:
/// the units pass read the sweep's counts and printed neither what it deleted nor what it left,
/// so an entry this tool finished went silently and an entry it refused to touch went without a reason.
/// The control is the same profile with nothing in its trash,
/// whose pass prints neither line.
#[test]
fn the_units_pass_names_what_the_sweep_deleted_and_what_it_left() {
    let root = scratch();
    let (profile, _stale, _current) = stale_and_current(root.path());
    let trash: PathBuf = profile.join(".cargo-shadow-trash");
    let claimed: PathBuf = claimed_leftover(root.path(), &profile, "unit-claimed-earlier");
    let foreign: PathBuf = trash.join("2026-11-28-notes");
    fs::create_dir_all(&foreign).expect("a note a person left");
    let (_outcome, log) = sweep_reporting(&profile);
    assert!(
        log.iter().any(|line| {
            return line.starts_with("finished an earlier run's claim in ")
                && line.contains(&claimed.display().to_string());
        }),
        "the entry the sweep deleted is named: {log:?}"
    );
    assert!(
        log.iter().any(|line| {
            return line.starts_with("left ") && line.contains(&foreign.display().to_string());
        }),
        "the entry the sweep refused is named with the reason: {log:?}"
    );
    // The control: a profile whose trash holds nothing prints neither line.
    let (second, _a, _b) = stale_and_current(&root.path().join("second"));
    let (_other, quiet) = sweep_reporting(&second);
    assert!(
        quiet.iter().all(|line| {
            return !line.starts_with("finished an earlier run's claim in ")
                && !line.starts_with("left ");
        }),
        "a sweep with nothing to do says nothing about the trash: {quiet:?}"
    );
}

/// Low 1 of the alpha.22 read,
/// the units pass:
/// a profile directory with no Cargo lock file cannot be locked,
/// so the pass skips it with the sentence `lean_guard::NO_LOCK_FILE` and removes nothing from it,
/// although its stale unit is one the same pass removes when the lock file is there.
#[test]
fn the_units_pass_skips_a_profile_directory_with_no_lock_file() {
    let root = scratch();
    let (profile, stale, _current) = stale_and_current(root.path());
    let _with_a_lock: ProfileOutcome = sweep(&profile);
    assert!(
        stale.iter().all(|path| {
            return !path.exists();
        }),
        "the control: the stale unit goes while the lock file is there"
    );
    let (lockless, lockless_stale, _lockless_current) =
        stale_and_current(&root.path().join("second"));
    fs::remove_file(lockless.join(BUILD_LOCK)).expect("the lock file goes");
    let without_a_lock: ProfileOutcome = sweep(&lockless);
    assert_eq!(
        without_a_lock.skipped.as_deref(),
        Some(crate::lean_guard::NO_LOCK_FILE),
        "the pass says why it skipped the directory: {without_a_lock:?}"
    );
    assert!(
        lockless_stale.iter().all(|path| {
            return path.exists();
        }),
        "nothing under a directory it could not lock was removed"
    );
}

/// What:
/// `fn a_pipe_at_a_fingerprint_json_is_reported_and_holds_nothing()` is the control that a build tree's fingerprint file is opened
/// by the rule that never waits.
/// Why:
/// A build tree is a directory other commands write,
/// so a pipe at the name Cargo writes holds a plain open until a writer arrives,
/// and the run's deadline is an instant checked between items and cannot cut a syscall.
/// The unit is left untouched and named,
/// and the rest of the profile directory is still swept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pipe at a fingerprint json is reported and holds nothing', () => { ... });
/// ```
#[test]
fn a_pipe_at_a_fingerprint_json_is_reported_and_holds_nothing() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 10 * DAY,
    );
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let pipe_holder: PathBuf = profile.join(".fingerprint").join("gamma-00000000000000cc");
    fs::create_dir_all(&pipe_holder).expect("fingerprint directory");
    make_pipe(&pipe_holder.join("lib-gamma.json"));
    let judged_profile: PathBuf = profile.clone();
    let outcome: ProfileOutcome = within(move || {
        return sweep(&judged_profile);
    });
    let named: bool = outcome.refusals.iter().any(|reason| {
        return reason.starts_with(
            "gamma-00000000000000cc is a fingerprint directory this reader could not read",
        );
    });
    assert!(
        named,
        "the pass names the fingerprint it could not read: {outcome:?}"
    );
    for path in &stale {
        assert!(
            !path.exists(),
            "the rest of the profile directory is still swept: {}",
            path.display()
        );
    }
    assert!(
        pipe_holder.exists(),
        "what could not be read is left untouched"
    );
}

/// What:
/// `fn a_pipe_at_a_build_lock_is_skipped_and_removes_nothing()` is the control that the probe of a profile directory's build locks
/// never waits.
/// Why:
/// A profile directory is recognised by a lock name existing,
/// which a pipe satisfies,
/// so a pipe named `.cargo-build-lock` held the open until a writer arrived and the run outlived its own deadline.
/// The profile directory is skipped with a reason that names the pipe,
/// and nothing in it is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pipe at a build lock is skipped and removes nothing', () => { ... });
/// ```
#[test]
fn a_pipe_at_a_build_lock_is_skipped_and_removes_nothing() {
    let root = scratch();
    let profile: PathBuf = make_profile(root.path(), "debug");
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - 10 * DAY,
    );
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let lock: PathBuf = profile.join(BUILD_LOCK);
    fs::remove_file(&lock).expect("the regular lock file the fixture wrote");
    make_pipe(&lock);
    let judged_profile: PathBuf = profile.clone();
    let outcome: ProfileOutcome = within(move || {
        return sweep(&judged_profile);
    });
    let named: bool = outcome.skipped.as_deref().is_some_and(|reason| {
        return reason.contains("cannot be locked here") && reason.contains("not a regular file");
    });
    assert!(
        named,
        "the pass says why it skipped the profile directory: {outcome:?}"
    );
    for path in &stale {
        assert!(
            path.exists(),
            "nothing is removed from a profile directory whose lock was not taken: {}",
            path.display()
        );
    }
}

/// What:
/// `fn a_pass_with_no_time_left_reads_nothing_and_removes_nothing()` is the control that the deadline reaches the read of a profile
/// directory and not only the space between two of them.
/// Why:
/// A read that starts with less time left than its own cost runs past the run's bound,
/// and a list a walk did not finish is not the list of what the directory holds,
/// so it is reported as a skip rather than judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a pass with no time left reads nothing and removes nothing', () => { ... });
/// ```
#[test]
fn a_pass_with_no_time_left_reads_nothing_and_removes_nothing() {
    let root = scratch();
    let (profile, stale, _current) = stale_and_current(root.path());
    let mut log: Vec<String> = Vec::new();
    let outcome: ProfileOutcome = apply_removals(
        &profile,
        &OlderCompilerSweep {
            grace_seconds: GRACE,
        },
        &real_environment(),
        NOW,
        false,
        &Deadline::after(std::time::Duration::ZERO),
        &mut log,
    );
    let named: bool = outcome.skipped.as_deref().is_some_and(|reason| {
        return reason.starts_with("the deadline passed while reading the profile directory");
    });
    assert!(
        named,
        "the pass says it did not read the profile directory: {outcome:?}"
    );
    for path in &stale {
        assert!(
            path.exists(),
            "nothing is removed from a profile directory the pass did not read: {}",
            path.display()
        );
    }
}

/// What:
/// `fn a_folder_both_mechanisms_leave_alone_is_named_once()` is the control that a folder the two mechanisms of the units pass both
/// leave alone is named once.
/// Why:
/// The mechanisms read the same profile directories,
/// so the same skip or the same refusal is written by each and a report that prints them all says everything twice;
/// the installed service's own pass logged 48 'left alone ... unknown layout' lines where 24 folders were meant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a folder both mechanisms leave alone is named once', () => { ... });
/// ```
#[test]
fn a_folder_both_mechanisms_leave_alone_is_named_once() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let profile: PathBuf = root.path().join("strange");
    fs::create_dir_all(&profile).expect("directory");
    fs::write(profile.join(BUILD_LOCK), b"").expect("lock");
    let pass: UnitsPass = sweep_and_cap(
        &[(
            profile.clone(),
            IN_TREE_PROFILE_CAP_BYTES,
            ProfilePlace::Shared,
        )],
        None,
        None,
        false,
        &spare_time(),
        &real_environment(),
    );
    let named: usize = pass
        .lines
        .iter()
        .filter(|line| {
            return line.contains("left alone") && line.contains(&profile.display().to_string());
        })
        .count();
    assert_eq!(named, 1, "one folder, one line: {:#?}", pass.lines);
}

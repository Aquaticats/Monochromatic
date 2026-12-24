//! What:
//!     The live arms where the commit service dies while it proves a gone worktree's clone at the private slot.
//! Why:
//!     A dead service leaves the clone's slot property naming the private slot,
//!     and these arms show what the next pass and the next `git worktree add` do with that.

/// Import the starter of a test in a process of its own.
/// What:
///     `started` runs one test of this test program in a new process;
///     `ChildTest` names that test and what the process is given.
/// Why:
///     Only a process of its own can be killed while the test goes on,
///     and this is the one place the repository starts a test program from itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildTest, started } from './child-test-process';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    started,
};
/// Import the helper that starts a command the test run owns.
/// What:
///     `spawn_owned` starts a `Command` and ties the child's life to the test run.
/// Why:
///     A child left running would hold the run's output open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnOwned } from './test-process-owner';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// Import the name of the switch that stops the proof.
/// What:
///     `SETTLE_STOP_VARIABLE` is the environment variable a test build reads.
/// Why:
///     The child process is told where to die.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SETTLE_STOP_VARIABLE } from './settling-proof-mounted-at-a-private-slot';
/// ```
use git_policy_cli::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::settling_proof_mounted_at_a_private_slot::SETTLE_STOP_VARIABLE;
/// Import the pass the commit service runs.
/// What:
///     `settle_the_live_proof_refused_clones` settles every gone clone of one repository
///     on the live pool and answers one line each.
/// Why:
///     The child runs it and dies inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleTheLiveProofRefusedClones } from './the-live-settling-proof-refused-clones';
/// ```
use git_policy_cli::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::the_live_settling_proof_refused_clones::settle_the_live_proof_refused_clones;
/// Import the signal reader of an exit status.
/// What:
///     `ExitStatusExt` adds `.signal()` to an exit status on Unix.
///     `as _` brings the method in without a name of its own.
/// Why:
///     The child must be seen to have died by `SIGKILL`,
/// not to have failed some other way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `child.signalCode`.
/// ```
use std::os::unix::process::ExitStatusExt as _;
/// Import the text type of the operating system.
/// What:
///     `OsStr` is borrowed text as the operating system holds it,
///     which need not be UTF-8.
///     Its sibling is the always-UTF-8 `str`.
/// Why:
///     A child's environment is given in this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::ffi::OsStr;
/// Import the type of a file path.
/// What:
///     `PathBuf` is an owned path,
/// the sibling of the borrowed `Path`.
/// Why:
///     The private slot folder is built from the slot's parent and kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;
/// Import the types that describe a child process.
/// What:
///     `Child` is a running process,
/// `Command` describes one to start,
///     `Output` is what it answered,
/// and `Stdio` says where its streams go.
/// Why:
///     The service that dies and the add that follows are both children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildProcess, spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// Import the fixture and helpers of the file that includes this one.
/// What:
///     `super::` is the module one level up.
/// Why:
///     These arms prepare the same gone clone on the same pool as the arm that settles it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture, guest, prepareAProofRefusedGoneClone } from './binary-zfs-add-guest-tests';
/// ```
use super::{
    Fixture,
    ProofRefusedGoneClone,
    guest,
    output_of_the_started_child,
    prepare_a_proof_refused_gone_clone,
    run_one_service_pass,
    the_guest_pools_objects,
};

/// What:
///     The variable that turns this test program into the service that dies.
/// Why:
///     Only a process of its own can be killed while the test goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_VARIABLE = 'CLI_GIT_ZFS_ADD_SETTLE_CHILD';
/// ```
const CHILD_VARIABLE: &str = "CLI_GIT_ZFS_ADD_SETTLE_CHILD";

/// What:
///     The ZFS property the root handler reads to know which slot a clone belongs to.
/// Why:
///     It is the thing a dead service leaves changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOT_PROPERTY = 'org.monochromatic:git-worktree-clone-slot';
/// ```
const SLOT_PROPERTY: &str = "org.monochromatic:git-worktree-clone-slot";

/// What:
///     The ZFS property that holds what is asked of the root handler for a clone:
///     mount or unmount.
/// Why:
///     It is where a request that nobody served stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESIRED_STATE_PROPERTY = 'org.monochromatic:git-worktree-clone-mount-desired-state';
/// ```
const DESIRED_STATE_PROPERTY: &str = "org.monochromatic:git-worktree-clone-mount-desired-state";

/// What:
///     `std::env::var_os` reads one environment variable,
///     `Option<OsString>`:
///     `Some` when it is set.
///     `if let Some(common) = ...` runs the block only then.
/// Why:
///     In the child it runs the pass,
///     which dies inside;
///     in the test it answers `false` so the test goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ranAsTheDyingService(): boolean
/// ```
fn ran_as_the_dying_service() -> bool {
    if let Some(common) = std::env::var_os(CHILD_VARIABLE) {
        // `PathBuf::from` turns the variable's text into a path; `&` lends it to the pass.
        let lines: Vec<String> = settle_the_live_proof_refused_clones(&PathBuf::from(common));
        // Reached only when no stop point was hit; the parent then sees no signal.
        println!("the pass ended without dying: {lines:?}");
        return true;
    }
    return false;
}

/// What:
///     Prepare a gone clone and let a child service die at `point` while it proves it.
///     Answers the clone and the private slot folder it left.
///     `(ProofRefusedGoneClone, PathBuf)` is a pair,
///     like a TS tuple.
/// Why:
///     Every arm here starts from that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function letTheServiceDie(fixture, test, name, point): [ProofRefusedGoneClone, string]
/// ```
fn let_the_service_die(
    fixture: &Fixture,
    test: &str,
    name: &str,
    point: &str,
) -> (ProofRefusedGoneClone, PathBuf) {
    fixture.clear_the_slot(name);
    let gone: ProofRefusedGoneClone = prepare_a_proof_refused_gone_clone(fixture, name, false);
    // `.as_os_str()` views a path as the text type of the operating system, without copying it.
    let common: PathBuf = fixture.common();
    // What:     `ChildTest { ..., ..ChildTest::default() }` fills the named fields
    //           and takes every other one from the default.
    // Why:      The child gets the repository to settle and the point to die at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = started({ ...childTestDefaults, exactTest: test, environment });
    // ```
    let child: Child = started(ChildTest {
        exact_test: test,
        environment: &[
            (CHILD_VARIABLE, common.as_os_str()),
            // `OsStr::new` views ordinary text as the operating system's text type.
            (SETTLE_STOP_VARIABLE, OsStr::new(point)),
        ],
        standard_output: Stdio::piped(),
        standard_error: Stdio::piped(),
        ..ChildTest::default()
    });
    fixture.serve_the_real_handler_until_end(&child);
    let output: Output = output_of_the_started_child(child);
    assert_eq!(
        output.status.signal(),
        // `Some(...)` is the "there is a signal" variant.
        Some(libc::SIGKILL),
        "the service died at {point}: {} {}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let private: String = fixture.zfs_value(SLOT_PROPERTY, gone.clone.as_str());
    assert!(
        private.starts_with("cli-git-settle-"),
        "the dead service left the slot property naming the private slot: {private}"
    );
    let folder: PathBuf = fixture
        .slot(name)
        .parent()
        .expect("a slot has a parent folder")
        .join(private.as_str());
    assert!(folder.is_dir(), "the private slot folder stands");
    assert_eq!(
        fixture.mounted_at(folder.as_path()),
        point == "mounted",
        "whether the clone is mounted at the private slot after dying at {point}"
    );
    // A pair is written as its two values in parentheses.
    return (gone, folder);
}

/// What:
///     The next service pass after a death settles the clone and leaves no private slot.
///     `#[test]` marks a function the test runner calls.
/// Why:
///     Nothing else would ever take the clone and the folder away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the next pass settles a clone a dead service left at its private slot', () => {});
/// ```
#[test]
fn the_next_pass_settles_a_clone_a_dead_service_left_at_its_private_slot() {
    if ran_as_the_dying_service() || !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let test: &str = "zfs_add_guest::settle_death::the_next_pass_settles_a_clone_a_dead_service_left_at_its_private_slot";
    // `[a, b]` is a fixed list; the loop runs once for each point the service can die at.
    for (name, point) in [("died-mounted", "mounted"), ("died-unmounted", "unmounted")] {
        let (gone, folder) = let_the_service_die(&fixture, test, name, point);
        let before: Vec<String> = the_guest_pools_objects(&fixture);
        let lines: Vec<String> = run_one_service_pass(&fixture);
        println!("after dying at {point}, the next pass said: {lines:?}");
        assert!(
            lines.iter().any(|line| {
                return line.contains("settled the proof-refused clone of the gone worktree");
            }),
            "the next pass settled the clone: {lines:?}"
        );
        // `.filter(...)` keeps the names this closure answers `true` for; `.collect()` makes a list again.
        let expected: Vec<String> = before
            .iter()
            .filter(|object| {
                return !(object.starts_with(gone.clone.as_str())
                    || object.as_str() == gone.record.origin_snapshot);
            })
            .cloned()
            .collect();
        assert_eq!(the_guest_pools_objects(&fixture), expected);
        assert!(!folder.exists(), "the private slot folder is gone");
        assert!(fixture.binding(name).is_none(), "the binding is removed");
    }
}

/// What:
///     A file written into the clone while a dead service's mount stood keeps the clone.
/// Why:
///     The next pass unmounts that leftover mount,
///     and only its fresh comparison may decide what goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a write into the clone a dead service left mounted is kept', () => {});
/// ```
#[test]
fn a_write_into_the_clone_a_dead_service_left_mounted_is_kept() {
    if ran_as_the_dying_service() || !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let test: &str =
        "zfs_add_guest::settle_death::a_write_into_the_clone_a_dead_service_left_mounted_is_kept";
    let name: &str = "died-then-written";
    let (gone, folder) = let_the_service_die(&fixture, test, name, "mounted");
    std::fs::write(
        folder.join("plain.txt"),
        b"written after the service died\n",
    )
    .expect("the person's file writes");
    let before: Vec<String> = the_guest_pools_objects(&fixture);
    let lines: Vec<String> = run_one_service_pass(&fixture);
    println!("after a write into the leftover mount, the next pass said: {lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("left the proof-refused clone")),
        "the written clone is kept: {lines:?}"
    );
    assert_eq!(the_guest_pools_objects(&fixture), before);
    assert!(fixture.binding(name).is_some(), "the binding stands");
    assert!(!folder.exists(), "the private slot folder is put away");
    for snapshot in &gone.snapshots {
        fixture.zfs_ok(&["destroy", snapshot.as_str()]);
    }
    fixture.clear_the_slot(name);
}

/// What:
///     `git worktree add` at the gone slot after a death refuses and destroys nothing,
///     and the pass after it still settles the clone.
///     The same add with no death before it is run first,
///     to compare.
/// Why:
///     The add names the slot property back to the real slot,
///     and the service has to cope with that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the next add keeps the clone and the next pass settles it', () => {});
/// ```
#[test]
fn the_next_add_after_a_dead_service_keeps_the_clone_and_the_next_pass_settles_it() {
    if ran_as_the_dying_service() || !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let test: &str = "zfs_add_guest::settle_death::the_next_add_after_a_dead_service_keeps_the_clone_and_the_next_pass_settles_it";
    for (name, point) in [
        ("add-no-death", None),
        ("add-mounted", Some("mounted")),
        ("add-unmounted", Some("unmounted")),
    ] {
        // `match` picks the arm with or without a death; both arms answer the gone clone.
        let gone: ProofRefusedGoneClone = match point {
            Some(at) => let_the_service_die(&fixture, test, name, at).0,
            None => {
                fixture.clear_the_slot(name);
                prepare_a_proof_refused_gone_clone(&fixture, name, false)
            }
        };
        let before: Vec<String> = the_guest_pools_objects(&fixture);
        let mut command: Command = fixture.add_command(name, None);
        let child: Child = spawn_owned(&mut command).expect("the add starts");
        fixture.serve_the_real_handler_until_end(&child);
        let output: Output = output_of_the_started_child(child);
        let said: std::borrow::Cow<'_, str> = String::from_utf8_lossy(output.stderr.as_slice());
        println!("{name}: the next add said: {said}");
        assert!(!output.status.success(), "the add refuses: {said}");
        assert!(said.contains("the settle of"), "{said}");
        for object in &before {
            assert!(
                the_guest_pools_objects(&fixture).contains(object),
                "the add destroyed {object}"
            );
        }
        assert!(fixture.binding(name).is_some(), "the binding stands");
        let lines: Vec<String> = run_one_service_pass(&fixture);
        println!("{name}: the pass after the add said: {lines:?}");
        assert!(
            !fixture.dataset_stands(gone.clone.as_str()),
            "the pass settled the clone: {lines:?}"
        );
        assert!(fixture.binding(name).is_none(), "the binding is removed");
    }
}

/// What:
///     A mount that did not come leaves no mount request on the clone.
///     The handler is not run while the pass proves the changed clone,
///     so the wait runs out.
/// Why:
///     A request left standing is served whenever the handler runs next,
///     by then with the slot property naming a slot somebody uses again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mount that did not come leaves no request behind', () => {});
/// ```
#[test]
fn a_mount_that_never_came_leaves_no_request_behind() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    fixture.prepare_the_real_handler();
    let name: &str = "mount-never-came";
    fixture.clear_the_slot(name);
    // `true`: something was written into the clone, so the pass has to mount it to compare.
    let gone: ProofRefusedGoneClone = prepare_a_proof_refused_gone_clone(&fixture, name, true);
    // The pass is run with nobody serving the handler; `&` lends the path to it.
    let lines: Vec<String> = settle_the_live_proof_refused_clones(&fixture.common());
    println!("with no handler serving, the pass said: {lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("did not mount the clone")),
        "the mount did not come: {lines:?}"
    );
    let asked: String = fixture.zfs_value(DESIRED_STATE_PROPERTY, gone.clone.as_str());
    println!("the clone's desired state afterwards: {asked}");
    // `.ends_with(...)` reads the last word of the request.
    assert!(
        asked.ends_with(":unmount"),
        "no mount request stands: {asked}"
    );
    for snapshot in &gone.snapshots {
        fixture.zfs_ok(&["destroy", snapshot.as_str()]);
    }
    fixture.clear_the_slot(name);
}

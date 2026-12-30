//! What:
//!  The forced act's guest arm:
//!  every kernel call the act makes,
//!  run by the route's own code in one throwaway guest,
//!  phase by phase,
//!  for every kind of holder the earlier arm measured,
//!  and the mount namespace no task holds,
//!  which this round's walk reaches by `listns` and its id's own namespace file
//!  handle where the kernel lists namespaces,
//!  and refuses `holder-unendable` where it does not.
//! Why:
//!  The design's measurements owed are the build's evidence
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "Measurements owed",
//!  and the plan's step 17),
//!  and the calls are mounts,
//!  unmounts,
//!  a move and two handle calls,
//!  which no host test may make.
//!  Each phase runs the route's own code against a file-backed pool:
//!  `setns` into the holder's namespace,
//!  `name_to_handle_at` and `open_by_handle_at` on the add's handle,
//!  `mount(MS_SLAVE)` on the parent,
//!  `move_mount` onto the reserved directory,
//!  `umount2` at the copy and at the destination,
//!  the directory's removal,
//!  `NS_GET_USERNS` on the holder's namespace,
//!  and the pinned `SIGTERM`,
//!  wait and `SIGKILL` of the signal stage.
//!  The wait and the heartbeat here are a harness's provisional values,
//!  recorded with the run and shipped by nothing,
//!  and the release's own are `forced_arm_numbers.rs`'s.
//!  A run on this machine prints one `SKIPPED` line,
//!  which the recipe reads as a failure when it meant the arm to run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('the forced act guest arms', () => { for (const phase of PHASES) expect(phase()).toMatch(/ok/); });
//! ```

use super::the_forced_act_guest_fixture::{
    Fixture,
    variables,
    SLOT,
    a_row,
    end_now,
    holds_the_copy_at,
    in_a_private_namespace,
    in_the_namespace_the_units_see,
    make_the_checkout_a_slave,
    make_the_checkout_shared,
    phase_line,
    the_table,
    the_table_of_the_process,
    the_versions,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::{
    Blocker,
    EndResult,
    SignalStage,
    TheRequestThatEndsHolders,
    end_the_blockers,
    end_the_holders_the_request_names,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::descriptor_calls::open_directory;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::{
    Ending,
    HolderKind,
    KindEvidence,
    ending_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::{
    AHolderProvedEndable,
    ForcedPlan,
    PreflightReads,
    Route,
    plan_the_forced_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::namespace_owner::{
    NamespaceOwner,
    read_the_owner,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::receiver_closure::{
    MountRow,
    NamespaceTable,
    ReceiverSet,
    plan_the_receivers,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::recorded_handle::{
    RecordedHandle,
    name_the_handle,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::taskless_namespace_walk::{
    TasklessNamespace,
    find_the_taskless_namespaces_holding,
    the_ids_no_task_holds,
    the_ids_this_machines_tasks_hold,
    the_table_of_namespace,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_copy_taken_out_of_a_namespace::{
    NamespaceCopy,
    Ready,
    WayOut,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_mount_table_the_act_reads::topmost_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_namespace_listing::the_mount_namespaces_on_this_machine;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_sentences_of_the_stops::THE_WORDS_OF_A_STOPPED_UNIT;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_structural_stage::make_the_way_ready;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unmount_stage::take_the_copy_out;
// What: the read and the descriptor conversion this file's own holder needs.
// Why: the holder's ready byte and its namespace descriptor are read by hand, since no library call makes a namespace
// and hands its descriptor over.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Read, FromRawFd } from 'node:...';   // no TS equivalent: a descriptor is a number in Rust
// ```
use std::io::Read;
use std::os::fd::FromRawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::Duration;

/// The wait between `SIGTERM` and `SIGKILL` a run of this arm uses,
/// which is the harness's provisional value and not a shipped one.
const A_HARNESSES_TERMINATION_WAIT: Duration = Duration::from_secs(10);
/// The heartbeat one run of this arm uses,
/// which is the harness's provisional value and not a shipped one.
const A_HARNESSES_HEARTBEAT: Duration = Duration::from_secs(1);
/// The wait one command this arm runs in the guest is given,
/// which only stops a hang:
///  the guest's own `systemctl` answers at once,
///  and no promise of the release's sizes this wait.
const A_HARNESSES_COMMAND_DEADLINE: Duration = Duration::from_secs(30);
/// The reserved name way 7's directory carries here,
/// which the release derives from the clone's GUID.
const THE_RESERVED_NAME: &str = ".git-worktree-clone-removal-0";

/// What:
///  One holder the phase started,
///  which the phase ends on every path.
/// Why:
///  A holder that outlived its phase would hold a copy in a namespace the next phase cannot see,
///  and the release's own rule is that a child is ended by what started it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolder = { pid: number; kind: string };
/// ```
pub(crate) struct AHolder {
    pub(crate) pid: libc::pid_t,
}

impl AHolder {
    /// Whether the kernel still answers for the holder's number.
    pub(crate) fn alive(&self) -> bool {
        // SAFETY: signal 0 asks for the process's existence and reaches nothing.
        return unsafe { libc::kill(self.pid, 0) } == 0;
    }

    /// End the holder and reap it,
    /// which every phase does whatever it proved.
    pub(crate) fn end(self) {
        // SAFETY: the pid is this phase's own child, and signal 9 ends it.
        let _sent: libc::c_int = unsafe { libc::kill(self.pid, libc::SIGKILL) };
        let mut status: libc::c_int = 0;
        // SAFETY: the status word is this call's own and the child is this phase's.
        let _waited: libc::pid_t = unsafe { libc::waitpid(self.pid, &mut status, 0) };
    }
}

/// What:
///  The shape of one holder's own namespaces.
/// Why:
///  The design's kinds are told apart by where the copy lives:
///  a working directory in a session of its own,
///  a copy in a mount namespace of its own,
///  and a copy in a namespace the kernel locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AShape = 'own-session' | 'own-namespace' | 'own-namespace-and-shared' | 'own-user-namespace';
/// ```
#[derive(Clone, Copy)]
pub(crate) enum AShape {
    /// A task in a session of its own,
    /// with its working directory inside the clone.
    SessionOfItsOwn,
    /// A mount namespace of its own,
    /// copied after the clone was mounted.
    NamespaceOfItsOwn,
    /// A mount namespace of its own whose checkout is shared with a group of its own,
    /// which is the shape systemd leaves a unit's parent.
    NamespaceOfItsOwnAndShared,
    /// A mount namespace of its own whose checkout is a slave of the host's group,
    /// which is the shape a unit started while the checkout was shared keeps.
    NamespaceOfItsOwnAsSlave,
    /// A user namespace and a mount namespace of its own,
    /// the shape `unshare --user --map-root-user --mount` makes.
    UserNamespaceOfItsOwn,
}

/// What:
///  Start one holder in a session of its own,
///  with its working directory inside the clone where the shape says so.
/// Why:
///  A holder in the caller's own session is the protected set the act never ends,
///  so every holder here is outside it by its own session,
///  which is the shape the earlier arm measured.
pub(crate) fn hold(
    shape: AShape,
    checkout: &Path,
    slot: &Path,
    ignores_the_ask: bool,
) -> AHolder {
    // SAFETY: `fork` takes no argument, and the child below returns through `_exit` only.
    let child: libc::pid_t = unsafe { libc::fork() };
    assert!(
        child >= 0,
        "the holder's fork: {}",
        std::io::Error::last_os_error()
    );
    if child > 0 {
        return AHolder {
            pid: child,
        };
    }
    // SAFETY: every one of these takes numbers and reads numbers; none touches memory of ours.
    let (child_pid, parent, group, session_before): (
        libc::pid_t,
        libc::pid_t,
        libc::pid_t,
        libc::pid_t,
    ) = unsafe {
        (
            libc::getpid(),
            libc::getppid(),
            libc::getpgid(0),
            libc::getsid(0),
        )
    };
    eprintln!("HOLDER-ENTER pid={child_pid} ppid={parent} pgid={group} sid={session_before}");
    // SAFETY: `prctl` reads its four words and touches no memory of ours.
    let _death: libc::c_int =
        unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) };
    // SAFETY: `getppid` takes no argument and reads one number.
    if unsafe { libc::getppid() } == 1 {
        end_now(1);
    }
    if ignores_the_ask {
        // SAFETY: the disposition of this child's own process is its to set and nothing else in the phase is touched.
        let _ignored: libc::sighandler_t = unsafe { libc::signal(libc::SIGTERM, libc::SIG_IGN) };
    }
    // SAFETY: `setsid` takes no argument and makes this child a session leader of its own.
    let session: libc::pid_t = unsafe { libc::setsid() };
    // SAFETY: `getpid` takes no argument and reads one number; in this child it is the pid the parent knows.
    let mine: libc::pid_t = unsafe { libc::getpid() };
    // SAFETY: `getsid` reads one pid and writes nothing of ours.
    let now: libc::pid_t = unsafe { libc::getsid(0) };
    eprintln!(
        "HOLDER-AFTER setsid={session} sid={now} pid={mine} errno={}",
        std::io::Error::last_os_error()
    );
    assert_eq!(
        session,
        mine,
        "the holder's own session: {}",
        std::io::Error::last_os_error()
    );
    match shape {
        AShape::SessionOfItsOwn => {}
        AShape::NamespaceOfItsOwn
        | AShape::NamespaceOfItsOwnAndShared
        | AShape::NamespaceOfItsOwnAsSlave => {
            // SAFETY: `unshare` reads one flag word and touches no memory of ours.
            let made: libc::c_int = unsafe { libc::unshare(libc::CLONE_NEWNS) };
            assert_eq!(
                made,
                0,
                "the holder's own mount namespace: {}",
                std::io::Error::last_os_error()
            );
        }
        AShape::UserNamespaceOfItsOwn => {
            // The user and mount namespaces are made in one call, so the mount namespace is owned by the new user
            // namespace and the kernel locks every mount it copied: the shape bubblewrap and a sandboxing unit make.
            // SAFETY: `unshare` reads one flag word and touches no memory of ours.
            let made: libc::c_int =
                unsafe { libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNS) };
            assert_eq!(
                made,
                0,
                "the holder's own user and mount namespace: {}",
                std::io::Error::last_os_error()
            );
            // This process is root in the parent user namespace, which is what lets it write its own map after the
            // call; an unprivileged caller needs a helper for it.
            for (path, mapping) in [
                ("/proc/self/setgroups", "deny"),
                ("/proc/self/uid_map", "0 0 1"),
                ("/proc/self/gid_map", "0 0 1"),
            ] {
                std::fs::write(path, mapping.as_bytes())
                    .unwrap_or_else(|error| panic!("the holder's own {path}: {error}"));
            }
        }
    }
    match shape {
        AShape::NamespaceOfItsOwnAndShared => make_the_checkout_shared(checkout)
            .expect("the holder makes its own checkout a group of its own"),
        AShape::NamespaceOfItsOwnAsSlave => make_the_checkout_a_slave(checkout)
            .expect("the holder makes its own checkout a slave of the host's group"),
        AShape::SessionOfItsOwn | AShape::NamespaceOfItsOwn | AShape::UserNamespaceOfItsOwn => {}
    }
    // The working directory is this forked child's own and never the crate's test process's, so the call is the
    // kernel's and not the library call the crate forbids anywhere. A namespace holder keeps the copy in its mount
    // namespace only, so only a session holder works inside the clone.
    let working: &Path = match shape {
        AShape::SessionOfItsOwn => slot,
        AShape::NamespaceOfItsOwn
        | AShape::NamespaceOfItsOwnAndShared
        | AShape::NamespaceOfItsOwnAsSlave
        | AShape::UserNamespaceOfItsOwn => Path::new("/"),
    };
    let inside: std::ffi::CString =
        std::ffi::CString::new(working.as_os_str().as_encoded_bytes()).expect("no NUL in the path");
    // SAFETY: the path is this call's own and outlives it; the child becomes a holder whose working directory is the
    // clone, which is exactly what a path holder holds.
    let moved: libc::c_int = unsafe { libc::chdir(inside.as_ptr()) };
    assert_eq!(
        moved,
        0,
        "the holder's working directory is inside the clone: {}",
        std::io::Error::last_os_error()
    );
    loop {
        // SAFETY: `pause` waits for one signal and touches no memory of ours.
        let _paused: libc::c_int = unsafe { libc::pause() };
    }
}

/// Wait for one period without holding a thread's clock or spinning.
pub(crate) fn pause(period: Duration) {
    let (_sender, receiver) = std::sync::mpsc::channel::<()>();
    let _timed_out: Result<(), std::sync::mpsc::RecvTimeoutError> = receiver.recv_timeout(period);
}

/// The signal stage's own window,
/// with the harness's provisional values.
fn a_harness_window() -> TimeoutWindow {
    return TimeoutWindow::at(A_HARNESSES_TERMINATION_WAIT, A_HARNESSES_HEARTBEAT);
}

/// What:
///  Start one job in the caller's own session and keep it alive to the phase's end,
///  which every phase checks.
/// Why:
///  The design's one promise to the person is that the caller's session's other jobs live through the act,
///  and a phase that did not have one could not show it.
pub(crate) fn a_job_of_the_callers_session() -> AHolder {
    // SAFETY: `fork` takes no argument, and the child below returns through `_exit` only.
    let child: libc::pid_t = unsafe { libc::fork() };
    assert!(
        child >= 0,
        "the caller's other job: {}",
        std::io::Error::last_os_error()
    );
    if child == 0 {
        // SAFETY: `prctl` reads its four words and touches no memory of ours; the job stays in the phase's session.
        let _death: libc::c_int =
            unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) };
        loop {
            // SAFETY: `pause` waits for one signal and touches no memory of ours.
            let _paused: libc::c_int = unsafe { libc::pause() };
        }
    }
    return AHolder {
        pid: child,
    };
}

/// Mount the checkout's own dataset at its path in this namespace.
pub(crate) fn mount_the_checkout(fixture: &Fixture) -> PathBuf {
    let checkout: PathBuf = fixture.checkout_path();
    std::fs::create_dir_all(checkout.as_path()).expect("the checkout's own path");
    let (worked, said) = fixture.ask(
        "mount",
        &[
            "-t",
            "zfs",
            fixture.checkout().as_str(),
            checkout.to_str().expect("the checkout path is text"),
        ],
    );
    assert!(worked, "the checkout is mounted: {said}");
    return checkout;
}

/// Mount the clone at the slot in this namespace,
/// over the underlay directory a removal would delete.
pub(crate) fn mount_the_clone(
    fixture: &Fixture,
    slot: &Path,
) {
    std::fs::create_dir_all(slot).expect("the slot's underlay");
    let (worked, said) = fixture.ask(
        "mount",
        &[
            "-t",
            "zfs",
            fixture.clone().as_str(),
            slot.to_str().expect("the slot path is text"),
        ],
    );
    assert!(worked, "the clone is mounted at its slot: {said}");
}

/// The mount table's row at the slot,
/// or a panic naming what the table held.
fn the_copy(
    fixture: &Fixture,
    rows: &[MountRow],
    slot: &Path,
) -> MountRow {
    let Some(row) = topmost_at(rows, slot) else {
        panic!("no mount sits at {}: the rows are {rows:?}", slot.display());
    };
    assert_eq!(
        row.source,
        fixture.clone(),
        "the topmost mount at the slot is the clone and not `{}`",
        row.source
    );
    return row;
}

/// What one mount's propagation tags say it is,
/// in the words the phases judge by.
fn propagation_of(one: Option<&MountRow>) -> &'static str {
    let Some(row) = one else {
        return "absent";
    };
    if row.master.is_some() {
        return "slave";
    }
    if !row.shared.is_empty() {
        return "shared";
    }
    return "private";
}

/// Unmount the slot in this namespace,
/// answering the errno the call gave.
pub(crate) fn unmount_the_slot(slot: &Path) -> Result<(), std::io::Error> {
    let named: std::ffi::CString = std::ffi::CString::new(slot.as_os_str().as_encoded_bytes())
        .expect("no NUL in the slot path");
    // SAFETY: the path outlives the call and no flag asks for force or lazy detach.
    let taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), 0) };
    if taken != 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// Destroy the clone's head and answer whether it went.
fn destroy_the_clone(fixture: &Fixture) -> bool {
    let (worked, _said) = fixture.ask("zfs", &["destroy", fixture.clone().as_str()]);
    return worked;
}

/// What:
///  One phase of the arm:
///  its line and the checks it made.
/// Why:
///  The recipe greps one line per phase,
///  and a phase that returned without its line would read as a passing arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = runAPhase('path-holder-asked', () => { … return phaseLine(…); });
/// ```

#[test]
#[ignore = "live: needs the mvm guest fixture; run it through the package's e2e recipe"]
fn the_forced_act_guest_arm_tests() {
    let Some(fixture) = Fixture::from_environment("the_forced_act_guest_arm_tests", &variables())
    else {
        return;
    };
    println!("FORCEDACT {}", the_versions(&fixture));
    fixture.build_the_pool();

    // Phase 1: a path holder in a session of its own, asked out, and the host's unmount accepted.
    let asked: String = in_a_private_namespace("path-holder-asked", &|| {
        return phase_path_holder(&fixture, false);
    });
    println!("{asked}");
    assert!(
        asked.contains("end=exited-after-the-ask"),
        "the phase's line says how the holder ended: {asked}"
    );
    assert!(
        asked.contains("unmount=accepted"),
        "the host's unmount is accepted once no task holds the clone: {asked}"
    );
    assert!(
        asked.contains("destroy=gone"),
        "the head destroy answers gone: {asked}"
    );
    assert!(
        asked.contains("caller-job=alive"),
        "the caller's session's other job lived through the act: {asked}"
    );
    assert!(
        asked.contains("ms="),
        "the phase's own timing is in the line: {asked}"
    );

    // Phase 2: the same, for a holder that ignores the ask and is killed after the wait.
    let killed: String = in_a_private_namespace("path-holder-killed", &|| {
        return phase_path_holder(&fixture, true);
    });
    println!("{killed}");
    assert!(
        killed.contains("end=killed"),
        "a holder that ignores the ask is killed at the wait's end: {killed}"
    );
    assert!(
        killed.contains("destroy=gone"),
        "the head destroy answers gone after the kill: {killed}"
    );
    assert!(
        killed.contains("caller-job=alive"),
        "the caller's session's other job lived through the kill: {killed}"
    );

    // Phase 3: way 8, in place by the add's handle, in the shape systemd leaves a unit's parent.
    let way8: String = in_a_private_namespace("namespace-way8-systemd-shape", &|| {
        return phase_way_8(&fixture);
    });
    println!("{way8}");
    assert!(
        way8.contains("parent=shared"),
        "the holder's parent shares with a group of its own: {way8}"
    );
    assert!(
        way8.contains("holders-copy=gone") && way8.contains("hosts-copy=stays"),
        "way 8 takes the holder's copy and leaves the host's: {way8}"
    );
    assert!(
        way8.contains("holder=alive"),
        "the holder's own process is not ended by way 8: {way8}"
    );
    assert!(
        way8.contains("unmount=accepted") && way8.contains("destroy=gone"),
        "the host's unmount and the head destroy follow: {way8}"
    );

    // Phase 4: the peer shape, where the closure names the host as a receiver and the act falls to way 7.
    let peer: String = in_a_private_namespace("namespace-way8-peer-sent-to-way7", &|| {
        return phase_peer(&fixture);
    });
    println!("{peer}");
    assert!(
        peer.contains("way-eight=false") && peer.contains("outside=the-host"),
        "the closure names the host as an outside receiver: {peer}"
    );
    assert!(
        peer.contains("route=slave-move-and-unmount"),
        "so the act takes way 7: {peer}"
    );
    assert!(
        peer.contains("parent-after=slave"),
        "the parent is a slave of its former group: {peer}"
    );
    assert!(
        peer.contains("holders-copy=gone") && peer.contains("hosts-copy=stays"),
        "way 7 takes the holder's copy and leaves the host's: {peer}"
    );
    assert!(
        peer.contains("directory=removed"),
        "way 7's directory is removed: {peer}"
    );

    // Phase 5: way 7 where the holder's parent shares with no group of its own.
    let repaired: String = in_a_private_namespace("namespace-way7-repaired", &|| {
        return phase_way_7(&fixture, false);
    });
    println!("{repaired}");
    assert!(
        repaired.contains("parent-before=private") && repaired.contains("way-eight=false"),
        "a private parent seeds no group, so the act takes way 7: {repaired}"
    );
    assert!(
        repaired.contains("route=slave-move-and-unmount"),
        "and the route is way 7: {repaired}"
    );
    assert!(
        repaired.contains("parent-after=private"),
        "way 7's slave change on a private parent reads as private, which is way 3 there: {repaired}"
    );
    assert!(
        repaired.contains("holders-copy=gone") && repaired.contains("hosts-copy=stays"),
        "the copy goes and the host's stays: {repaired}"
    );
    assert!(
        repaired.contains("directory=removed"),
        "way 7's directory is removed after the unmount: {repaired}"
    );
    assert!(
        repaired.contains("destroy=gone"),
        "the head destroy answers gone: {repaired}"
    );

    // Phase 6: way 7 with the checkout shared, so the parent is a peer of the host's.
    let shared: String = in_a_private_namespace("namespace-way7-shared", &|| {
        return phase_way_7(&fixture, true);
    });
    println!("{shared}");
    assert!(
        shared.contains("parent-before=slave"),
        "the holder's parent is a slave of the host's group: {shared}"
    );
    assert!(
        shared.contains("parent-after=slave"),
        "it stays a slave of that group after the change: {shared}"
    );
    assert!(
        shared.contains("hosts-copy=stays") && shared.contains("holders-copy=gone"),
        "the holder's copy goes and the host's stays: {shared}"
    );
    assert!(
        shared.contains("directory=removed"),
        "way 7's directory is removed after the unmount: {shared}"
    );
    assert!(
        shared.contains("destroy=gone"),
        "the head destroy answers gone: {shared}"
    );

    // Phase 7: a holder in a user namespace of its own is refused before any signal.
    let locked: String =
        in_a_private_namespace("locked-holder-refused", &|| return phase_locked(&fixture));
    println!("{locked}");
    assert!(
        locked.contains("owner=another"),
        "the read names a user namespace of its own: {locked}"
    );
    assert!(
        locked.contains("way8=holder-locked") && locked.contains("way7=holder-locked"),
        "both ways are refused with the design's word: {locked}"
    );
    assert!(
        locked.contains("holders-copy=stays"),
        "nothing was unmounted: {locked}"
    );
    assert!(
        locked.contains("end=exited-after-the-ask"),
        "the act's own stage ends the locked namespace's task after the ask: {locked}"
    );
    assert!(
        locked.contains("hosts-copy=stays"),
        "the host's own copy is untouched: {locked}"
    );
    assert!(
        locked.contains("unmount-after=accepted") && locked.contains("destroy-after=gone"),
        "once the holder ended, the host's unmount and the head destroy follow: {locked}"
    );
    assert!(
        locked.contains("caller-job=alive"),
        "the caller's session's other job lived through it: {locked}"
    );

    // Phase 8: a mount namespace no task holds, found by the kernel's own listing and ended by the act's stages.
    let taskless: String = in_a_private_namespace("taskless-namespace", &|| {
        return phase_taskless(&fixture);
    });
    println!("{taskless}");
    if taskless.contains("listns=ENOSYS") {
        // A kernel without the call is the owner's country: the kind is refused with the design's word, and the arm's
        // own table says the same word.
        assert!(
            taskless.contains("refusal=holder-unendable"),
            "a kernel without listns refuses with the design's word: {taskless}"
        );
        assert!(
            taskless.contains("ending=enter-and-take-the-copy-out"),
            "the row names the ending this build has for a kernel that lists: {taskless}"
        );
        assert!(
            taskless.contains("caller-job=alive"),
            "the caller's session's other job lived through the refusal: {taskless}"
        );
    } else {
        assert!(
            taskless.contains("holders-before=0") && taskless.contains("holders=1"),
            "the walk finds no holder before the namespace is made and one after: {taskless}"
        );
        assert!(
            taskless.contains("control=busy"),
            "the copy in the namespace no task holds keeps the dataset busy until the act: {taskless}"
        );
        assert!(
            taskless.contains("holders-copy=gone") && taskless.contains("hosts-copy=stays"),
            "the act takes the holder's copy and leaves the host's: {taskless}"
        );
        assert!(
            taskless.contains("unmount=accepted") && taskless.contains("destroy=gone"),
            "the host's unmount and the head destroy follow: {taskless}"
        );
        assert!(
            taskless.contains("caller-job=alive"),
            "the caller's session's other job lived through the act: {taskless}"
        );
    }

    // Phase 9: the same locked shape, but the holder is a service unit of the guest account's own user manager, so the
    // manager's stop ends the unit, its control group and its namespace, and the removal then goes on.
    let stopped_unit: String =
        in_a_private_namespace("locked-holder-stopped-through-its-unit", &|| {
            return super::the_forced_act_guest_arms_locked_unit::the_locked_holders_unit_phase(
                &fixture,
            );
        });
    println!("{stopped_unit}");
    assert!(
        stopped_unit.contains("owner=another"),
        "the read names a user namespace of its own: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("unit=forced-act-holder.service"),
        "the holder runs in the account's own manager's unit: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("way8=holder-locked"),
        "way 8's unmount is refused with the locked holder's word: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("way7=holder-locked")
            || stopped_unit.contains("way7=holder-structural"),
        "way 7 refuses too, at its unmount or at the stage before it: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("holders-copy=stays") && stopped_unit.contains("hosts-copy=stays"),
        "nothing was unmounted before the stop: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("stop-wait=a-value"),
        "the release's own stop wait has a value: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("stopped=forced-act-holder.service"),
        "the manager's stop named the unit it stopped: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("namespace-after=gone") && stopped_unit.contains("tasks-after=gone"),
        "the unit's namespace and control group went with it: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("unmount-after=accepted")
            && stopped_unit.contains("destroy-after=gone"),
        "the removal's own unmount and the head destroy follow the stop: {stopped_unit}"
    );
    assert!(
        stopped_unit.contains("caller-job=alive"),
        "the caller's session's other job lived through the stop: {stopped_unit}"
    );

    // Phase 9a: the act's own stop of that unit, with the two lines it leaves and the journal entry behind them, read
    // back from the guest's own journal.
    let report: String = in_a_private_namespace("locked-unit-report-names-the-stop", &|| {
        return super::the_forced_act_guest_arms_the_stops_report::the_stops_the_report_names_phase(
            &fixture,
        );
    });
    println!("{report}");
    assert!(
        report.contains("manager=running") || report.contains("manager=degraded"),
        "the guest account's own manager runs: {report}"
    );
    assert!(
        report.contains("unit=forced-act-report.service"),
        "the holder runs in a service unit of the account's own manager: {report}"
    );
    assert!(
        report.contains(THE_WORDS_OF_A_STOPPED_UNIT) && report.contains("systemctl --user start"),
        "the act's own stop named the unit it stopped and the line that starts it again: {report}"
    );
    assert!(
        report.contains("journal-line=forced-removal unit-stopped"),
        "the line the journal keeps is the one the stop built: {report}"
    );
    assert!(
        report.contains("journal-entry=found") || report.contains("journal-entry=none"),
        "the journal read answered one of its two states: {report}"
    );
    assert!(
        report.contains("journal-unit-field=found"),
        "a journal a person reads holds the entry's own unit field: {report}"
    );
    assert!(
        report.contains("namespace-after=gone") && report.contains("tasks-after=gone"),
        "the unit's namespace and control group went with the stop: {report}"
    );
    assert!(
        report.contains("holders-copy=stays") && report.contains("hosts-copy=stays"),
        "nothing was unmounted before the stop: {report}"
    );
    assert!(
        report.contains("unmount-after=accepted") && report.contains("destroy-after=gone"),
        "the removal's own unmount and the head destroy follow the stop, so the worktree is gone: {report}"
    );
    assert!(
        report.contains("caller-job=alive"),
        "the caller's session's other job lived through the stop: {report}"
    );

    // Phase 9b: the stop's fallback, where the manager's stop did not end the unit. A unit whose own stop ends it is
    // never signalled, and a unit the manager refused to stop, a unit whose task stayed past the stop and a unit the
    // manager brought back each have their tasks ended through the signal stage, with the pool read afterwards.
    let fallback: String = in_a_private_namespace("locked-unit-fallback", &|| {
        return super::the_forced_act_guest_arms_locked_unit_fallback::the_stops_fallback_phase(
            &fixture,
        );
    });
    println!("{fallback}");
    assert!(
        fallback.contains("stop-wait=a-value"),
        "the release's own stop wait has a value: {fallback}"
    );
    assert!(
        fallback.contains("stops-why=no-fallback") && fallback.contains("stops-ended=none"),
        "a unit whose stop ends it takes no fallback, which is the red this phase shows first: {fallback}"
    );
    assert!(
        fallback.contains("stops-task=gone"),
        "the manager's own stop ended that unit's task: {fallback}"
    );
    assert!(
        fallback.contains("refused-stop=refused:holder-locked"),
        "a unit the manager refused to stop is the stop's own refusal: {fallback}"
    );
    assert!(
        fallback.contains("refused-why=the-stop-was-refused"),
        "and the fallback names that state: {fallback}"
    );
    assert!(
        fallback.contains("refused-ended=") && !fallback.contains("refused-ended=none"),
        "its task is ended through the signal stage: {fallback}"
    );
    assert!(
        fallback.contains("kept-why=the-unit-stayed"),
        "a unit whose task stayed past its stop is that state: {fallback}"
    );
    assert!(
        fallback.contains("kept-ended=") && !fallback.contains("kept-ended=none"),
        "and its task is ended too: {fallback}"
    );
    assert!(
        fallback.contains("returning-why=the-unit-came-back"),
        "a unit the manager brought back is that state: {fallback}"
    );
    assert!(
        fallback.contains("returning-ended=") && !fallback.contains("returning-ended=none"),
        "and the task it came back with is ended: {fallback}"
    );
    assert!(
        fallback.contains("returning-state=inactive")
            || fallback.contains("returning-state=failed"),
        "the timer was cleared, so the unit the manager brought back stays down: {fallback}"
    );
    assert!(
        fallback.contains("hosts-copy=stays")
            && fallback.contains("unmount-after=accepted")
            && fallback.contains("destroy-after=gone"),
        "the pool is read after the fallbacks: the host's copy stayed, its unmount was accepted and the head destroy answered gone: {fallback}"
    );
    assert!(
        fallback.contains("caller-job=alive"),
        "the caller's session's other job lived through the fallbacks: {fallback}"
    );

    // Phase 10: a task of another account. The pin and the signals are the handler's, because that account's task
    // answers an unprivileged caller `EPERM`; the phase stands in the handler and ends only the task it started.
    let other_account: String = in_a_private_namespace("other-account-task-ended", &|| {
        return phase_another_accounts_task(&fixture);
    });
    println!("{other_account}");
    assert!(
        other_account.contains("account=another"),
        "the holder runs as an account of its own: {other_account}"
    );
    assert!(
        other_account.contains("control=refused"),
        "the host's unmount is refused while that task holds the copy: {other_account}"
    );
    assert!(
        other_account.contains("end=exited-after-the-ask"),
        "the request ends that task after the ask: {other_account}"
    );
    assert!(
        other_account.contains("unmount=accepted") && other_account.contains("destroy=gone"),
        "the host's unmount and the head destroy follow: {other_account}"
    );
    assert!(
        other_account.contains("caller-job=alive"),
        "the caller's session's other job lived through the act: {other_account}"
    );

    // Phase 11: a task of a system unit. The phase runs in the namespace the manager's own tree stands in, because a
    // unit's task descends from process 1 and can never see a mount another namespace made, and the phase's unmount is
    // asked there too, where the copy stands.
    let units_task: String = in_the_namespace_the_units_see("system-unit-task-ended", &|| {
        return phase_a_system_units_task(&fixture);
    });
    println!("{units_task}");
    assert!(
        units_task.contains("unit=forced-act-system-holder"),
        "the holder is a transient unit of the guest's system manager: {units_task}"
    );
    assert!(
        units_task.contains("manager=system"),
        "the unit belongs to the system manager and not the account's: {units_task}"
    );
    assert!(
        units_task.contains("copy-in=the-namespace-the-units-see")
            && units_task.contains("unmount-asked-in=the-namespace-the-units-see"),
        "the copy and the unmount the phase asks are in one namespace, which is the one the unit's task stands in: {units_task}"
    );
    assert!(
        units_task.contains("control=refused-errno-16"),
        "the unmount is refused with `EBUSY` while that unit's task holds the copy, which is the refusal the phase is about and not another error: {units_task}"
    );
    assert!(
        units_task.contains("end=exited-after-the-ask"),
        "the request ends that task after the ask: {units_task}"
    );
    assert!(
        units_task.contains("unit-after=gone"),
        "no manager restored the unit inside the phase: {units_task}"
    );
    assert!(
        units_task.contains("unmount=accepted") && units_task.contains("destroy=gone"),
        "the host's unmount and the head destroy follow: {units_task}"
    );
    assert!(
        units_task.contains("caller-job=alive"),
        "the caller's session's other job lived through the act: {units_task}"
    );

    // The count this closing line states is how many phases the arm ran, and the driver's own guard reads it against
    // the phase names these sources write (`e2e/forced-act-driver-marker-lines.unit.test.ts`, "the arm states the number
    // of phases this reading finds"); a phase added above moves it, and nothing else in the crate reads it.
    println!(
        "{}",
        phase_line(
            "arm-finished",
            &[("phases", "13"), ("result", "every-phase-held")]
        )
    );
    fixture.teardown();
}

/// What:
///  Wait,
///  bounded,
///  until the holder has the namespaces and the session its shape promises.
/// Why:
///  `fork` returns in the parent before the child has run a line,
///  so a phase that read the holder's session at once would read the caller's:
///  the arm's own log shows the parent printing the caller's session before the child had moved,
///  and the child then killed by its own recheck because the parent had gone.
///  A holder that never gets there is a failure with what it waited for.
pub(crate) fn wait_for_the_holder(
    shape: AShape,
    holder: &AHolder,
) -> bool {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        // SAFETY: `getsid` reads one pid and writes nothing of ours.
        let session: libc::pid_t = unsafe { libc::getsid(holder.pid) };
        if session == holder.pid {
            let namespace_of = |path: String| -> u64 {
                use std::os::unix::fs::MetadataExt;
                return std::fs::metadata(path.as_str())
                    .expect("the holder's own namespace link")
                    .ino();
            };
            let ours: u64 = namespace_of(String::from("/proc/self/ns/mnt"));
            let theirs: u64 = namespace_of(format!("/proc/{}/ns/mnt", holder.pid));
            let namespace_ready: bool = match shape {
                AShape::SessionOfItsOwn => true,
                AShape::NamespaceOfItsOwn
                | AShape::NamespaceOfItsOwnAndShared
                | AShape::NamespaceOfItsOwnAsSlave => theirs != ours,
                AShape::UserNamespaceOfItsOwn => {
                    theirs != ours
                        && namespace_of(format!("/proc/{}/ns/user", holder.pid))
                            != namespace_of(String::from("/proc/self/ns/user"))
                }
            };
            if namespace_ready {
                return true;
            }
        }
        pause(Duration::from_millis(20));
    }
    return false;
}

/// The guest account a task of another account runs as.
/// Why:
///  The kind's own privilege is what an unprivileged pin cannot reach,
///  so the guest keeps one account beside root and the phase makes it once.
const THE_OTHER_ACCOUNTS_NAME: &str = "forced-act-other";

/// The transient unit of the guest's system manager whose task holds the clone.
const THE_SYSTEM_UNITS_NAME: &str = "forced-act-system-holder";

/// What:
///  The guest's second account and its ids,
///  made by the first phase that needs it.
/// Why:
///  A task of another account is a kind no unprivileged caller may signal,
///  so the arm needs an account that is not root's,
///  and the account is made once and reused by every run of the arm.
fn the_other_accounts_ids(fixture: &Fixture) -> (libc::uid_t, libc::gid_t) {
    let (read, said) = fixture.ask("id", &["-u", THE_OTHER_ACCOUNTS_NAME]);
    if !read {
        // The account is not made yet, and the arm makes it: a kind whose task belongs to nobody would show nothing.
        let (made, why) = fixture.ask(
            "useradd",
            &[
                "--no-create-home",
                "--no-user-group",
                THE_OTHER_ACCOUNTS_NAME,
            ],
        );
        assert!(made, "the guest makes the second account: {why} {said}");
    }
    let (read_uid, uid_text) = fixture.ask("id", &["-u", THE_OTHER_ACCOUNTS_NAME]);
    let (read_gid, gid_text) = fixture.ask("id", &["-g", THE_OTHER_ACCOUNTS_NAME]);
    assert!(
        read_uid && read_gid,
        "the second account's two ids are read: {uid_text} {gid_text}"
    );
    let uid: libc::uid_t = uid_text.trim().parse().expect("a uid is a number");
    let gid: libc::gid_t = gid_text.trim().parse().expect("a gid is a number");
    return (uid, gid);
}

/// What:
///  Start one holder as another account,
///  in a session of its own,
///  with its working directory inside the clone.
/// Why:
///  The kind is told by whose task holds the clone,
///  and the account is what a pin needs a privilege this process has,
///  and that account's task does not grant it.
///  The child gives its group and its user up in that order,
///  because a process that has left root cannot take a group it is no member of.
fn hold_as_another_account(
    slot: &Path,
    uid: libc::uid_t,
    gid: libc::gid_t,
) -> AHolder {
    // SAFETY: `fork` takes no argument, and the child below returns through `_exit` only.
    let child: libc::pid_t = unsafe { libc::fork() };
    assert!(
        child >= 0,
        "the other account's holder: {}",
        std::io::Error::last_os_error()
    );
    if child > 0 {
        return AHolder {
            pid: child,
        };
    }
    // SAFETY: every one of these takes numbers and reads numbers; none touches memory of ours.
    let _death: libc::c_int =
        unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) };
    // SAFETY: `setsid` takes no argument and makes this child a session leader of its own.
    let session: libc::pid_t = unsafe { libc::setsid() };
    // SAFETY: `getpid` takes no argument and reads one number.
    if session != unsafe { libc::getpid() } {
        end_now(1);
    }
    // SAFETY: the two calls take one number each and change this child's own ids, in the order a process must.
    let group_changed: libc::c_int = unsafe { libc::setgid(gid) };
    if group_changed != 0 {
        end_now(2);
    }
    // SAFETY: as above, and this one gives up the privilege the pin needs, which is the point of the shape.
    let user_changed: libc::c_int = unsafe { libc::setuid(uid) };
    if user_changed != 0 {
        end_now(3);
    }
    let inside: std::ffi::CString =
        std::ffi::CString::new(slot.as_os_str().as_encoded_bytes()).expect("no NUL in the path");
    // SAFETY: the path is this call's own and outlives it; the child becomes a holder whose working directory is the
    // clone, which is exactly what a path holder holds.
    let moved: libc::c_int = unsafe { libc::chdir(inside.as_ptr()) };
    if moved != 0 {
        end_now(4);
    }
    loop {
        // SAFETY: `pause` waits for one signal and touches no memory of ours.
        let _paused: libc::c_int = unsafe { libc::pause() };
    }
}

/// What:
///  The number and start time of the process that asks,
///  which a request carries as its authority.
/// Why:
///  The phase stands in the root handler that a removal's request reaches,
///  and the stage reads that process before every signal.
fn the_phases_own_process() -> Blocker {
    let number: i32 = i32::try_from(std::process::id()).expect("this process's number fits");
    return Blocker::read(number).expect("this process has a record");
}

/// What:
///  What became of the one holder a phase's request named,
///  in the words the arm's own lines carry.
/// Why:
///  A phase greps one word per ending,
///  and the stage's own answers are the whole of what it proved.
fn the_request_end(
    stage: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::SignalStage
) -> &'static str {
    return match stage
        .endings
        .first()
        .map(|(_blocker, result)| return *result)
    {
        Some(EndResult::ExitedAfterTheAsk) => "exited-after-the-ask",
        Some(EndResult::Killed) => "killed",
        Some(EndResult::Survived) => "survived",
        Some(EndResult::Gone) => "gone",
        Some(EndResult::Unproven) => "unproven",
        None => "nothing",
    };
}

/// What:
///  The arm's phase for a task of another account:
///  the copy refuses the host's unmount while that task holds it,
///  the request ends the task,
///  and the host's unmount and the head destroy follow.
/// Why:
///  This is one of the two kinds the two-forces design's fourth round gave one mechanism,
///  and no round had ended a task of this kind at all.
///  What makes it this kind rather than this account's own is the account its task runs as,
///  so the phase gives the holder the guest's second account,
///  and lets the request's own read name it.
fn phase_another_accounts_task(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    mount_the_clone(fixture, slot.as_path());
    let (uid, gid) = the_other_accounts_ids(fixture);
    let holder: AHolder = hold_as_another_account(slot.as_path(), uid, gid);
    // The holder's own session must be outside the caller's, or this phase would measure the protected set instead.
    assert!(
        wait_for_the_holder(AShape::SessionOfItsOwn, &holder),
        "the other account's holder leads a session of its own"
    );
    fields.push(("account", "another"));
    let control: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push((
        "control",
        if control == "accepted" {
            "unexpectedly-accepted"
        } else {
            "refused"
        },
    ));
    let held: Blocker = Blocker::read(holder.pid).expect("the holder's own record is read");
    let holders: [AHolderProvedEndable; 1] = [AHolderProvedEndable {
        kind: HolderKind::OtherAccountTask,
        pid: held.pid,
        started: held.started,
    }];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_phases_own_process(),
        holders: &holders,
    };
    let stage = end_the_holders_the_request_names(&request, a_harness_window(), pause)
        .expect("the request names one holder of a kind the stage ends");
    fields.push(("end", the_request_end(&stage)));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    holder.end();
    caller_job.end();
    assert!(
        alive,
        "the caller's session's other job lived through the phase"
    );
    return phase_line("other-account-task-ended", fields.as_slice());
}

/// What:
///  The number of the task a unit of the guest's system manager runs,
///  read with a bound.
/// Why:
///  A transient unit's main process is made after the start returns,
///  so a phase that read it once would read `0` and name no holder.
fn the_system_units_task(unit: &str) -> i32 {
    let deadline: std::time::Instant = std::time::Instant::now() + Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        // What: the question this look puts to the guest's manager, run under the arm's own command wait.
        // Why:  a manager that never answered would hold the phase, and the wait's bound is what ends it instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command('systemctl', ['show', '--property=MainPID', '--value', unit]);
        // ```
        let mut command: Command = Command::new("systemctl");
        command.args(["show", "--property=MainPID", "--value", unit]);
        let (read, text) = output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE)
            .map(|answer| {
                return (
                    answer.status.success(),
                    String::from_utf8_lossy(answer.stdout.as_slice())
                        .trim()
                        .to_string(),
                );
            })
            .unwrap_or((false, String::new()));
        if read {
            let pid: i32 = text.parse().unwrap_or(0);
            if pid > 0 {
                return pid;
            }
        }
        pause(Duration::from_millis(20));
    }
    panic!("the unit {unit} names a main process within the phase's bound");
}

/// What:
///  Whether the guest's system manager still lists the unit as active.
/// Why:
///  A unit whose task was killed may be restored by its own `Restart=`,
///  and the kind's cost says so,
///  so the phase states whether the manager brought it back inside the phase.
fn the_unit_is_active(unit: &str) -> bool {
    // What: whether the manager still lists the unit as active, asked under the arm's own command wait.
    // Why:  a manager that never answered would hold the phase, and a control waits for its child with a bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('systemctl', ['is-active', unit]);
    // ```
    let mut command: Command = Command::new("systemctl");
    command.args(["is-active", unit]);
    let answer = output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE)
        .expect("the guest's systemctl answers");
    return String::from_utf8_lossy(answer.stdout.as_slice()).trim() == "active";
}

/// What:
///  The arm's phase for a task of a system unit:
///  the copy is mounted in the namespace the manager's own tree stands in,
///  a transient unit of that manager holds it,
///  the request ends the unit's task,
///  and the unmount the phase asks in that same namespace,
///  and the head destroy after it,
///  follow.
/// Why:
///  The owner's answer of 2026-11-28 ends a system unit's task by the same mechanism,
///  which is the one another account's task takes,
///  and no arm had ended a task of either kind.
///  A unit's task descends from process 1,
///  so the copy has to be in that namespace for the task to hold it at all,
///  and the phase asks its unmount and its destroy there too:
///  an unmount asked in a namespace that holds no copy of the mount answers ///  `ENOENT` whatever the holder does,
///  which is a control that cannot fail for the reason it was written for
///  (the alpha.58 read's ninth finding,
///  and the line `unmount=errno 2` the arm printed from 2026-11-30).
///  No manager is asked to stop anything:
///  the request's own pinned signals are the whole act,
///  and the phase reads afterwards whether the manager restored the unit.
fn phase_a_system_units_task(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    mount_the_clone(fixture, slot.as_path());
    // What: every call below is asked in the namespace this phase runs in, which is the namespace the guest's own
    //       system manager and its units stand in, and the line says so.
    // Why:  an unmount asked anywhere else names a mount this phase never made, and its answer then says nothing about
    //       the unit's task.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fields.push(['copy-in', 'the-namespace-the-units-see']);
    // fields.push(['unmount-asked-in', 'the-namespace-the-units-see']);
    // ```
    fields.push(("copy-in", "the-namespace-the-units-see"));
    fields.push(("unmount-asked-in", "the-namespace-the-units-see"));
    fields.push(("manager", "system"));
    fields.push(("unit", THE_SYSTEM_UNITS_NAME));
    fields.push(("hold", "working-directory"));
    let working: String = format!("--property=WorkingDirectory={}", slot.display());
    let (started, started_said) = fixture.ask(
        "systemd-run",
        &[
            "--unit",
            THE_SYSTEM_UNITS_NAME,
            // The manager answers a unit of this type once its program runs,
            // which is after it entered the working directory:
            // a unit of the ordinary type may still stand outside it,
            // and the unmount below then meets no holder.
            "--service-type=exec",
            working.as_str(),
            "/usr/bin/sleep",
            "infinity",
        ],
    );
    assert!(
        started,
        "the system manager starts the unit: {started_said}"
    );
    let number: i32 = the_system_units_task(THE_SYSTEM_UNITS_NAME);
    // What: the refusal the holder makes, named by the errno the kernel answers, which is `EBUSY` while a task of the
    //       unit works in the mount and `ENOENT` for a path this namespace does not hold.
    // Why:  a control that printed `refused` for every error could not fail for the reason it was written for, and the
    //       arm's assertion reads this number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = unmountTheSlot(slot); // => 'accepted' | 'refused-errno-16'
    // ```
    let control: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("refused-errno-{}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("control", control.as_str()));
    let held: Blocker = Blocker::read(number).expect("the unit's task record is read");
    let holders: [AHolderProvedEndable; 1] = [AHolderProvedEndable {
        kind: HolderKind::UnitTask,
        pid: held.pid,
        started: held.started,
    }];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_phases_own_process(),
        holders: &holders,
    };
    let stage = end_the_holders_the_request_names(&request, a_harness_window(), pause)
        .expect("the request names one holder of a kind the stage ends");
    fields.push(("end", the_request_end(&stage)));
    fields.push((
        "unit-after",
        if the_unit_is_active(THE_SYSTEM_UNITS_NAME) {
            "back"
        } else {
            "gone"
        },
    ));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    // The unit is the phase's own, and a manager that left it failed would hold the next phase's clone, so it is
    // stopped here whether the request ended its task or not.
    let _stopped: (bool, String) = fixture.ask("systemctl", &["stop", THE_SYSTEM_UNITS_NAME]);
    // What: the checkout's own mount goes last, in this same namespace, so the next phase meets the machine it expects.
    // Why:  a mount this phase left standing would be a mount the next phase's own checkout mount hides under, and the
    //       fixture's pool cannot go while a mount of it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unmountTheSlot(checkout);
    // ```
    let checkout_unmounted: Result<(), std::io::Error> = unmount_the_slot(checkout.as_path());
    assert!(
        checkout_unmounted.is_ok(),
        "the phase takes its own checkout mount down: {:?}",
        checkout_unmounted
    );
    caller_job.end();
    assert!(
        alive,
        "the caller's session's other job lived through the phase"
    );
    return phase_line("system-unit-task-ended", fields.as_slice());
}

/// What:
///  The path holder's phase:
///  the control refuses,
///  the signal stage ends the holder,
///  the host's unmount is accepted and the head destroy answers `gone`.
/// Why:
///  This is the kind the table's path-holder row names,
///  and the arm's first two phases are its two endings.
fn phase_path_holder(
    fixture: &Fixture,
    ignores_the_ask: bool,
) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    mount_the_clone(fixture, slot.as_path());
    let holder: AHolder = hold(
        AShape::SessionOfItsOwn,
        checkout.as_path(),
        slot.as_path(),
        ignores_the_ask,
    );
    // The holder's own session must be outside the caller's, or this phase would measure the protected set instead.
    assert!(
        wait_for_the_holder(AShape::SessionOfItsOwn, &holder),
        "the holder leads a session of its own"
    );
    let control: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push((
        "control",
        if control == "accepted" {
            "unexpectedly-accepted"
        } else {
            "refused"
        },
    ));
    let blocker: Blocker = Blocker::read(holder.pid).expect("the holder's own record is read");
    let stage = end_the_blockers(&[blocker], a_harness_window(), pause, || {
        return holder.alive();
    });
    let ended: &'static str = match stage
        .endings
        .first()
        .map(|(_blocker, result)| return *result)
    {
        Some(EndResult::ExitedAfterTheAsk) => "exited-after-the-ask",
        Some(EndResult::Killed) => "killed",
        Some(_other) => "other",
        None => "nothing",
    };
    fields.push(("end", ended));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    holder.end();
    caller_job.end();
    assert!(
        alive,
        "the caller's session's other job lived through the phase"
    );
    return phase_line(
        if ignores_the_ask {
            "path-holder-killed"
        } else {
            "path-holder-asked"
        },
        fields.as_slice(),
    );
}

/// What:
///  One holder namespace's copy,
///  its own descriptor and the tables the arm reads.
/// Why:
///  The act takes the namespace's descriptor and the identity the report names,
///  and the descriptor must be dropped when the phase's act is over:
///  it is a reference to that namespace,
///  and a namespace kept alive keeps its mounts and the dataset their superblock holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = aCopyInTheHolder(...); const copy = held.named(...);
/// ```
struct AHeldCopy {
    namespace: std::fs::File,
    identity: String,
    dataset: String,
    deeper: NamespaceTable,
    receivers: ReceiverSet,
}

impl AHeldCopy {
    /// The act's own view of the copy,
    /// borrowed from the descriptor this value owns.
    fn named<'a>(
        &'a self,
        checkout: &'a Path,
        slot: &'a Path,
        handle: &'a RecordedHandle,
    ) -> NamespaceCopy<'a> {
        return NamespaceCopy {
            namespace: &self.namespace,
            identity: self.identity.as_str(),
            checkout,
            slot,
            dataset: self.dataset.as_str(),
            handle,
            directory: THE_RESERVED_NAME,
        };
    }
}

/// What:
///  Read one holder namespace's copy through its own table,
///  with the host's table beside it for the closure.
/// Why:
///  The closure needs both namespaces' rows and each namespace's topmost mount at the slot,
///  and the identity is the one the journal and the report name.
fn a_copy_in_the_holder(
    fixture: &Fixture,
    slot: &Path,
    holder: &AHolder,
) -> AHeldCopy {
    let mut deeper: NamespaceTable = the_table_of_the_process(holder.pid);
    deeper.at_the_slot = topmost_at(deeper.rows.as_slice(), slot);
    let host_rows: Vec<MountRow> = the_table();
    let ours: NamespaceTable = NamespaceTable {
        namespace: String::from("the host's"),
        at_the_slot: topmost_at(host_rows.as_slice(), slot),
        rows: host_rows,
    };
    let copy_row: MountRow = the_copy(fixture, deeper.rows.as_slice(), slot);
    let tables: Vec<NamespaceTable> = vec![deeper.clone(), ours];
    // The act handles the holder's namespace and never the host's, so a host that receives the unmount is the
    // outside receiver the design's closure names.
    let handled: Vec<String> = vec![deeper.namespace.clone()];
    let receivers: ReceiverSet = plan_the_receivers(
        &deeper,
        &copy_row,
        tables.as_slice(),
        fixture.pool.as_str(),
        handled.as_slice(),
    );
    let namespace: std::fs::File = std::fs::File::open(format!("/proc/{}/ns/mnt", holder.pid))
        .expect("the holder's namespace is opened");
    return AHeldCopy {
        namespace,
        identity: deeper.namespace.clone(),
        dataset: fixture.clone(),
        deeper,
        receivers,
    };
}

/// What:
///  Way 8's phase:
///  the holder's parent shares with a group of its own,
///  the closure names no outside receiver,
///  the unmount in place takes the holder's copy and the host's stays.
fn phase_way_8(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    let underlay: std::fs::File = open_directory(slot.as_path()).expect("the underlay is opened");
    let handle: RecordedHandle = name_the_handle(&underlay)
        .expect("the underlay's handle is taken before the clone is mounted");
    mount_the_clone(fixture, slot.as_path());
    // The holder's copy is a private copy of the host's tree, and its own checkout is made a group of its own, which
    // is the shape systemd leaves a unit's parent.
    let holder: AHolder = hold(
        AShape::NamespaceOfItsOwnAndShared,
        checkout.as_path(),
        slot.as_path(),
        false,
    );
    assert!(
        wait_for_the_holder(AShape::NamespaceOfItsOwnAndShared, &holder),
        "the holder's own namespace and session are there"
    );
    let held: AHeldCopy = a_copy_in_the_holder(fixture, slot.as_path(), &holder);
    let copy: NamespaceCopy<'_> = held.named(checkout.as_path(), slot.as_path(), &handle);
    let receivers: ReceiverSet = held.receivers.clone();
    fields.push((
        "parent",
        if held.deeper.rows.iter().any(|row| {
            return row.mount_point == checkout.to_string_lossy() && !row.shared.is_empty();
        }) {
            "shared"
        } else {
            "not-shared"
        },
    ));
    fields.push((
        "way-eight",
        if receivers.way_eight { "true" } else { "false" },
    ));
    let ready: Ready = make_the_way_ready(Route::InPlaceByTheHandle, &copy)
        .expect("the handle is proved and the copy is the topmost mount at the slot");
    let taken = take_the_copy_out(&ready, &copy).expect("the unmount by the handle is accepted");
    let after_theirs: Vec<MountRow> = the_table_of_the_process(holder.pid).rows;
    let after_ours: Vec<MountRow> = the_table();
    fields.push((
        "mount",
        Box::leak(taken.mount_id.to_string().into_boxed_str()),
    ));
    fields.push((
        "holders-copy",
        if holds_the_copy_at(
            after_theirs.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push((
        "hosts-copy",
        if holds_the_copy_at(
            after_ours.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push(("holder", if holder.alive() { "alive" } else { "gone" }));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    holder.end();
    caller_job.end();
    assert!(taken.mount_id > 0);
    return phase_line("namespace-way8-systemd-shape", fields.as_slice());
}

/// What:
///  The peer shape:
///  the checkout is shared before the holder unshares,
///  so its copy is a peer of the host's,
///  the closure names the host and the act falls to way 7.
fn phase_peer(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    let underlay: std::fs::File = open_directory(slot.as_path()).expect("the underlay is opened");
    let handle: RecordedHandle = name_the_handle(&underlay)
        .expect("the underlay's handle is taken before the clone is mounted");
    mount_the_clone(fixture, slot.as_path());
    make_the_checkout_shared(checkout.as_path())
        .expect("the host makes the checkout a group of its own");
    let holder: AHolder = hold(
        AShape::NamespaceOfItsOwn,
        checkout.as_path(),
        slot.as_path(),
        false,
    );
    pause(Duration::from_millis(200));
    let held: AHeldCopy = a_copy_in_the_holder(fixture, slot.as_path(), &holder);
    let copy: NamespaceCopy<'_> = held.named(checkout.as_path(), slot.as_path(), &handle);
    let receivers: ReceiverSet = held.receivers.clone();
    fields.push((
        "way-eight",
        if receivers.way_eight { "true" } else { "false" },
    ));
    fields.push((
        "outside",
        if receivers.outside.is_empty() {
            "none"
        } else {
            "the-host"
        },
    ));
    let route: Route = if receivers.way_eight {
        Route::InPlaceByTheHandle
    } else {
        Route::SlaveMoveAndUnmount
    };
    fields.push(("route", route.word()));
    let ready: Ready = make_the_way_ready(route, &copy)
        .expect("the parent is made a slave and way 7's directory is made");
    let taken = take_the_copy_out(&ready, &copy)
        .expect("the move and the unmount at the destination are accepted");
    let after_theirs: Vec<MountRow> = the_table_of_the_process(holder.pid).rows;
    let after_ours: Vec<MountRow> = the_table();
    let parent_now: Option<MountRow> = after_theirs
        .iter()
        .find(|row| return row.mount_point == checkout.to_string_lossy())
        .cloned();
    fields.push(("parent-after", propagation_of(parent_now.as_ref())));
    fields.push((
        "holders-copy",
        if holds_the_copy_at(
            after_theirs.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push((
        "hosts-copy",
        if holds_the_copy_at(
            after_ours.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push((
        "directory",
        if checkout.join(THE_RESERVED_NAME).exists() {
            "left"
        } else {
            "removed"
        },
    ));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    holder.end();
    caller_job.end();
    assert!(
        taken.directory.is_some(),
        "way 7 is the route the closure sends this shape to"
    );
    return phase_line("namespace-way8-peer-sent-to-way7", fields.as_slice());
}

/// What:
///  Way 7's phase,
///  in the repaired shape and with the checkout shared:
///  the parent's tags before and after,
///  the move,
///  the unmount at the destination and the directory's removal.
fn phase_way_7(
    fixture: &Fixture,
    shared_here: bool,
) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    let underlay: std::fs::File = open_directory(slot.as_path()).expect("the underlay is opened");
    let handle: RecordedHandle = name_the_handle(&underlay)
        .expect("the underlay's handle is taken before the clone is mounted");
    mount_the_clone(fixture, slot.as_path());
    let shape: AShape = if shared_here {
        make_the_checkout_shared(checkout.as_path()).expect("the host shares the checkout");
        AShape::NamespaceOfItsOwnAsSlave
    } else {
        // The repaired state: the checkout is private, so the holder's copy of it is private too, and its seed group
        // is empty.
        AShape::NamespaceOfItsOwn
    };
    let holder: AHolder = hold(shape, checkout.as_path(), slot.as_path(), false);
    assert!(
        wait_for_the_holder(shape, &holder),
        "the holder's own namespace and session are there"
    );
    let held: AHeldCopy = a_copy_in_the_holder(fixture, slot.as_path(), &holder);
    let copy: NamespaceCopy<'_> = held.named(checkout.as_path(), slot.as_path(), &handle);
    let receivers: ReceiverSet = held.receivers.clone();
    let parent_before: Option<MountRow> = held
        .deeper
        .rows
        .iter()
        .find(|row| return row.mount_point == checkout.to_string_lossy())
        .cloned();
    fields.push(("parent-before", propagation_of(parent_before.as_ref())));
    let route: Route = if receivers.way_eight {
        Route::InPlaceByTheHandle
    } else {
        Route::SlaveMoveAndUnmount
    };
    fields.push((
        "way-eight",
        if receivers.way_eight { "true" } else { "false" },
    ));
    fields.push(("route", route.word()));
    let ready: Ready = make_the_way_ready(Route::SlaveMoveAndUnmount, &copy)
        .expect("the parent is made a slave and the directory is made");
    let taken = take_the_copy_out(&ready, &copy)
        .expect("the move and the unmount at the destination are accepted");
    let after_theirs: Vec<MountRow> = the_table_of_the_process(holder.pid).rows;
    let after_ours: Vec<MountRow> = the_table();
    let parent_after: Option<MountRow> = after_theirs
        .iter()
        .find(|row| return row.mount_point == checkout.to_string_lossy())
        .cloned();
    fields.push(("parent-after", propagation_of(parent_after.as_ref())));
    fields.push((
        "holders-copy",
        if holds_the_copy_at(
            after_theirs.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push((
        "hosts-copy",
        if holds_the_copy_at(
            after_ours.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push((
        "directory",
        if checkout.join(THE_RESERVED_NAME).exists() {
            "left"
        } else {
            "removed"
        },
    ));
    fields.push((
        "mount",
        Box::leak(taken.mount_id.to_string().into_boxed_str()),
    ));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    holder.end();
    caller_job.end();
    assert!(
        a_row(after_theirs.as_slice(), taken.mount_id).is_none(),
        "the copy's mount id is gone from the holder's table"
    );
    return phase_line(
        if shared_here {
            "namespace-way7-shared"
        } else {
            "namespace-way7-repaired"
        },
        fields.as_slice(),
    );
}

/// What:
///  The locked holder's phase:
///  the owner read names a user namespace of its own,
///  and both ways are refused before any signal,
///  and the act's own stage ends the holder's task,
///  which is what frees the copy.
/// Why:
///  The two-forces design's third decision gives a locked namespace that is no
///  service unit of the account's own manager to the signal stage,
///  and the phase is the one place that can watch the copy go with the namespace,
///  and the act's own unmount and destroy follow.
///  Round 10 is what runs it.
///  The act's own unmount needs a real pool,
///  and issue 6673 capped that.
///  The issue is closed and merged since.
fn phase_locked(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    let underlay: std::fs::File = open_directory(slot.as_path()).expect("the underlay is opened");
    let handle: RecordedHandle = name_the_handle(&underlay)
        .expect("the underlay's handle is taken before the clone is mounted");
    mount_the_clone(fixture, slot.as_path());
    let holder: AHolder = hold(
        AShape::UserNamespaceOfItsOwn,
        checkout.as_path(),
        slot.as_path(),
        false,
    );
    assert!(
        wait_for_the_holder(AShape::UserNamespaceOfItsOwn, &holder),
        "the holder's own user namespace and session are there"
    );
    let owner: NamespaceOwner =
        read_the_owner(Path::new(format!("/proc/{}/ns/mnt", holder.pid).as_str()))
            .expect("the holder's namespace owner is read");
    fields.push(("owner", if owner.locked() { "another" } else { "ours" }));
    let held: AHeldCopy = a_copy_in_the_holder(fixture, slot.as_path(), &holder);
    let copy: NamespaceCopy<'_> = held.named(checkout.as_path(), slot.as_path(), &handle);
    // Way 8's structural stage only opens the handle, which a locked namespace still allows; its unmount is where the
    // kernel refuses, so the phase takes the copy out and reports the word that stopped it.
    let way8: String = match make_the_way_ready(Route::InPlaceByTheHandle, &copy) {
        Ok(ready) => match take_the_copy_out(&ready, &copy) {
            Ok(_taken) => String::from("accepted"),
            Err(refusal) => String::from(refusal.word.word()),
        },
        Err(refusal) => String::from(refusal.word.word()),
    };
    let way7: String = match make_the_way_ready(Route::SlaveMoveAndUnmount, &copy) {
        Ok(ready) => match take_the_copy_out(&ready, &copy) {
            Ok(_taken) => String::from("accepted"),
            Err(refusal) => String::from(refusal.word.word()),
        },
        Err(refusal) => String::from(refusal.word.word()),
    };
    fields.push(("way8", way8.as_str()));
    fields.push(("way7", way7.as_str()));
    let after_theirs: Vec<MountRow> = the_table_of_the_process(holder.pid).rows;
    fields.push((
        "holders-copy",
        if holds_the_copy_at(
            after_theirs.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    // What: the holder's task as the endability read proves it, with the kind that names a locked namespace nothing of
    //  this account's manager owns.
    // Why: the stage's request names a task by its number, its start time and its kind, and the kind is what decides
    //  whether the table gives that task an ending at this stage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const task = Blocker.read(holder.pid);
    // const holders = [{ kind: 'locked-holder', pid: task.pid, started: task.started }];
    // ```
    let task: Blocker = Blocker::read(holder.pid).expect("the holder's own record is read");
    let holders: [AHolderProvedEndable; 1] = [AHolderProvedEndable {
        kind: HolderKind::LockedHolder,
        pid: task.pid,
        started: task.started,
    }];
    let request: TheRequestThatEndsHolders<'_> = TheRequestThatEndsHolders {
        requester: the_phases_own_process(),
        holders: &holders,
    };
    // What: the act's own stage, spending the harness's short wait rather than the shipped one.
    // Why: the phase is not measuring the wait, and a control or a phase must not spend the shipped window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stage = endTheHoldersTheRequestNames({ requester, holders }, aHarnessWindow(), pause);
    // ```
    let stage: SignalStage = end_the_holders_the_request_names(&request, a_harness_window(), pause)
        .expect("the request names one holder of a kind the stage ends");
    fields.push(("end", the_request_end(&stage)));
    // No destroy is tried while the copy stands: `zfs destroy` unmounts the dataset from the caller's own namespace on
    // its way, so it is no non-destructive control. The act's own descriptor is a reference to the holder's namespace,
    // so it is dropped before the holder's task is waited for, or the namespace and its copy would outlive the process.
    drop(held);
    holder.end();
    pause(Duration::from_millis(200));
    let after_ending: Vec<MountRow> = the_table();
    fields.push((
        "hosts-copy",
        if holds_the_copy_at(
            after_ending.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    let ended: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount-after", ended.as_str()));
    fields.push((
        "destroy-after",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    caller_job.end();
    assert!(
        owner.locked(),
        "the holder's namespace is owned by a user namespace of its own"
    );
    return phase_line("locked-holder-refused", fields.as_slice());
}

/// What:
///  One mount namespace this arm made and left,
///  with no task in it and a copy of the clone at the slot,
///  kept alive only by the descriptor this call answers.
/// Why:
///  The kind the design calls a taskless namespace is exactly this:
///  a namespace whose tasks are gone and whose mounts stay,
///  and the descriptor is the one thing that keeps it from being freed
///  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
///  F13).
///  The child makes its checkout a group of its own before it goes,
///  which is the shape way 8 fits,
///  so the act has a route to measure.
fn a_namespace_no_task_holds(checkout: &Path) -> std::fs::File {
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `ends` is a live two-element array the call fills with the two descriptors it makes.
    let piped: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    assert_eq!(
        piped,
        0,
        "the holder's ready pipe: {}",
        std::io::Error::last_os_error()
    );
    // SAFETY: `fork` takes no argument, and the child below returns through `_exit` only.
    let child: libc::pid_t = unsafe { libc::fork() };
    assert!(
        child >= 0,
        "the holder's fork: {}",
        std::io::Error::last_os_error()
    );
    if child == 0 {
        // SAFETY: the read end is the parent's and this child closes its own copy exactly once.
        unsafe { libc::close(ends[0]) };
        // SAFETY: `prctl` reads its four words and touches no memory of ours.
        let _death: libc::c_int =
            unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) };
        // SAFETY: `getppid` takes no argument and reads one number.
        if unsafe { libc::getppid() } == 1 {
            end_now(1);
        }
        // SAFETY: `unshare` reads one flag word and touches no memory of ours.
        let made: libc::c_int = unsafe { libc::unshare(libc::CLONE_NEWNS) };
        assert_eq!(
            made,
            0,
            "the holder's own mount namespace: {}",
            std::io::Error::last_os_error()
        );
        make_the_checkout_shared(checkout)
            .expect("the holder makes its own checkout a group of its own");
        // What: the one byte that says this child's namespace is ready.
        // Why: the parent opens the namespace only once it is the shape this phase measures.
        let ready: [u8; 1] = [1];
        // SAFETY: the byte is this call's own and the write end is this child's.
        let _said: libc::ssize_t =
            unsafe { libc::write(ends[1], ready.as_ptr().cast::<libc::c_void>(), ready.len()) };
        loop {
            // SAFETY: `pause` waits for one signal and touches no memory of ours.
            let _paused: libc::c_int = unsafe { libc::pause() };
        }
    }
    // SAFETY: the write end is the child's and this parent closes its own copy exactly once.
    unsafe { libc::close(ends[1]) };
    // SAFETY: the read end is this call's own and nothing else reads it.
    let mut ready_pipe: std::fs::File = unsafe { std::fs::File::from_raw_fd(ends[0]) };
    let mut ready: [u8; 1] = [0; 1];
    let _read: std::io::Result<usize> = Read::read(&mut ready_pipe, &mut ready);
    drop(ready_pipe);
    assert_eq!(ready[0], 1, "the holder's namespace is ready");
    // The namespace is opened while the child still lives, because a task's own link is the only path one has, and
    // this descriptor is what keeps the namespace after the child goes.
    let namespace: std::fs::File = std::fs::File::open(format!("/proc/{child}/ns/mnt"))
        .expect("the holder's own namespace link");
    // SAFETY: the number is this phase's own child and signal 9 ends it.
    let _ended: libc::c_int = unsafe { libc::kill(child, libc::SIGKILL) };
    let mut status: libc::c_int = 0;
    // SAFETY: the status word is this call's own and the child is this phase's.
    let _waited: libc::pid_t = unsafe { libc::waitpid(child, &mut status, 0) };
    return namespace;
}

/// What:
///  The namespace a walk found holding the clone,
///  as the act's own shapes name it.
/// Why:
///  The act reads the checkout's mount,
///  the slot's own dentry and the add's handle inside that namespace,
///  and a taskless namespace has no `/proc/<pid>` path to read them beside,
///  so the walk's own descriptor is the one the stages use.
fn the_copy_a_walk_found<'a>(
    found: &'a TasklessNamespace,
    checkout: &'a Path,
    slot: &'a Path,
    dataset: &'a str,
    handle: &'a RecordedHandle,
) -> NamespaceCopy<'a> {
    return NamespaceCopy {
        namespace: &found.namespace,
        identity: found.identity.as_str(),
        checkout,
        slot,
        dataset,
        handle,
        directory: THE_RESERVED_NAME,
    };
}

/// What:
///  The taskless namespace's phase:
///  the walk finds the namespace no task holds,
///  the preflight accepts it,
///  and the act takes its copy out while the host's copy stays.
/// Why:
///  This is the measurement the owner's answer of 2026-11-26 waited for:
///  the kind is ended where the kernel lists namespaces,
///  and on a kernel without `listns` the same phase reports the refusal `holder-unendable` instead.
fn phase_taskless(fixture: &Fixture) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    // What: the clone's dataset name as text, made once.
    // Why: the act's own shapes borrow it for the whole phase, and a value made inside a call would be dropped at the
    // end of that statement.
    let dataset: String = fixture.clone();
    let caller_job: AHolder = a_job_of_the_callers_session();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    let underlay: std::fs::File = open_directory(slot.as_path()).expect("the underlay is opened");
    let handle: RecordedHandle = name_the_handle(&underlay)
        .expect("the underlay's handle is taken before the clone is mounted");
    mount_the_clone(fixture, slot.as_path());
    // The walk's first half on this kernel, which is what a kernel of 6.18 or older refuses outright. It is asked
    // before any namespace is made, because a kernel without the call ends the phase here and there is then nothing
    // to make.
    let listed: Vec<u64> = match the_mount_namespaces_on_this_machine() {
        Ok(ids) => ids,
        Err(refusal) => {
            // The owner's answer kept this refusal until a kernel of `6.19` or newer measured the walk, and this
            // phase is what says on which kernel the refusal is still the whole answer: a kernel without the call.
            assert_eq!(
                refusal.errno,
                libc::ENOSYS,
                "the listing refused this kernel with an errno that is not `ENOSYS`: {refusal}"
            );
            fields.push(("listns", "ENOSYS"));
            fields.push(("refusal", RefusalWord::HolderUnendable.word()));
            // What: the same refusal the arm's own table answers for this kind where no walk is possible.
            // Why: the row and the walk must say one word, or a person reads two different reasons.
            let row: KindEvidence =
                ending_of(HolderKind::TasklessNamespace).expect("the taskless row");
            fields.push((
                "ending",
                match row.ending {
                    Ending::EnterAndTakeTheCopyOut => "enter-and-take-the-copy-out",
                    _ => "other",
                },
            ));
            let alive: bool = caller_job.alive();
            fields.push(("caller-job", if alive { "alive" } else { "gone" }));
            caller_job.end();
            assert!(
                alive,
                "the caller's session's other job lived through the phase"
            );
            return phase_line("taskless-namespace-unlistable", fields.as_slice());
        }
    };
    // What: how many taskless namespaces held this copy before this phase made one.
    // Why: the walk must answer none here, or the one it finds after would prove nothing.
    let before: usize =
        find_the_taskless_namespaces_holding(Path::new("/proc"), dataset.as_str(), slot.as_path())
            .expect("the walk answers on this kernel")
            .len();
    let holding: std::fs::File = a_namespace_no_task_holds(checkout.as_path());
    let identity_of_the_holder: String = format!(
        "mnt:[{}]",
        std::os::unix::fs::MetadataExt::ino(
            &holding
                .metadata()
                .expect("the holder's descriptor is described")
        )
    );
    let held: std::collections::BTreeSet<u64> =
        the_ids_this_machines_tasks_hold(Path::new("/proc")).expect("this guest's own /proc reads");
    let taskless: Vec<u64> = the_ids_no_task_holds(listed.as_slice(), &held);
    fields.push((
        "listns",
        Box::leak(listed.len().to_string().into_boxed_str()),
    ));
    fields.push(("held", Box::leak(held.len().to_string().into_boxed_str())));
    fields.push((
        "taskless",
        Box::leak(taskless.len().to_string().into_boxed_str()),
    ));
    fields.push((
        "holders-before",
        Box::leak(before.to_string().into_boxed_str()),
    ));
    let mut found: Vec<TasklessNamespace> =
        find_the_taskless_namespaces_holding(Path::new("/proc"), dataset.as_str(), slot.as_path())
            .expect("the walk answers on this kernel");
    fields.push((
        "holders",
        Box::leak(found.len().to_string().into_boxed_str()),
    ));
    assert_eq!(
        found.len(),
        1,
        "the walk found the one namespace no task holds and nothing else: {:?}",
        found
            .iter()
            .map(|one| return one.identity.clone())
            .collect::<Vec<String>>(),
    );
    let one: TasklessNamespace = found.remove(0);
    fields.push(("id", Box::leak(one.id.to_string().into_boxed_str())));
    fields.push(("identity", one.identity.as_str()));
    assert_eq!(
        one.identity, identity_of_the_holder,
        "the walk's descriptor names the namespace the phase kept"
    );
    // The control the act's premise rests on: while the copy stands in that namespace the dataset is busy, and the
    // same destroy is accepted once the act took the copy out. It is asked in a namespace of its own, because
    // `zfs destroy` unmounts the dataset from its caller's own namespace on its way even when it refuses.
    let control: String = in_a_private_namespace("taskless-namespace-control", &|| {
        return phase_line(
            "taskless-namespace-control",
            &[(
                "destroy",
                if destroy_the_clone(fixture) {
                    "accepted"
                } else {
                    "busy"
                },
            )],
        );
    });
    fields.push((
        "control",
        if control.contains("destroy=busy") {
            "busy"
        } else {
            "accepted"
        },
    ));
    let copy: NamespaceCopy<'_> = the_copy_a_walk_found(
        &one,
        checkout.as_path(),
        slot.as_path(),
        dataset.as_str(),
        &handle,
    );
    // What: the table the walk read for that namespace, as the preflight's own rows.
    // Why: a taskless namespace has no `/proc/<pid>/mountinfo`, so the walk's read is the only table the preflight
    // can have of it.
    let deeper: NamespaceTable = NamespaceTable {
        namespace: one.identity.clone(),
        at_the_slot: topmost_at(one.rows.as_slice(), slot.as_path()),
        rows: one.rows.clone(),
    };
    let host_rows: Vec<MountRow> = the_table();
    let ours: NamespaceTable = NamespaceTable {
        namespace: String::from("the host's"),
        at_the_slot: topmost_at(host_rows.as_slice(), slot.as_path()),
        rows: host_rows,
    };
    let tables: Vec<NamespaceTable> = vec![deeper.clone(), ours];
    let handled: Vec<String> = vec![one.identity.clone()];
    let Some(copy_row) = deeper.at_the_slot.clone() else {
        panic!(
            "the walk's own table has no mount at the slot: {:?}",
            one.rows
        );
    };
    let reads: PreflightReads<'_> = PreflightReads {
        dataset: dataset.as_str(),
        tables: tables.as_slice(),
        acting: one.identity.as_str(),
        copy: &copy_row,
        handled: handled.as_slice(),
        protected: None,
        // The guest arm asks the preflight the way the act's own caller does and never the way the detached child does.
        detached: false,
        // The guest arm states a scan that read every namespace, so the preflight's blind list is empty.
        blind: &[],
        unenterable: &[],
        locked: &[],
        parents_not_the_checkout: &[],
        structural: &[],
        unendable: &[],
        // The walk's own namespace has no task the endability read proved, so the request names none.
        proved_endable: &[],
        no_destination: &[],
        handle_proved: true,
    };
    let plan: ForcedPlan = plan_the_forced_removal(&reads)
        .expect("a namespace no task holds is a holder the preflight accepts");
    fields.push(("route", plan.route.word()));
    let ready: Ready = make_the_way_ready(plan.route, &copy)
        .expect("the act's structural stage runs inside the namespace the walk opened");
    let taken: WayOut = take_the_copy_out(&ready, &copy)
        .expect("the act's unmount stage takes the copy out of the namespace no task holds");
    fields.push((
        "mount",
        Box::leak(taken.mount_id.to_string().into_boxed_str()),
    ));
    let after_theirs: Vec<MountRow> = the_table_of_namespace(one.identity.as_str(), &one.namespace)
        .expect("the namespace's own table is read after the act");
    let after_ours: Vec<MountRow> = the_table();
    fields.push((
        "holders-copy",
        if holds_the_copy_at(
            after_theirs.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    fields.push((
        "hosts-copy",
        if holds_the_copy_at(
            after_ours.as_slice(),
            slot.as_path(),
            fixture.clone().as_str(),
        ) {
            "stays"
        } else {
            "gone"
        },
    ));
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno {}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("unmount", unmounted.as_str()));
    fields.push((
        "destroy",
        if destroy_the_clone(fixture) {
            "gone"
        } else {
            "refused"
        },
    ));
    let alive: bool = caller_job.alive();
    fields.push(("caller-job", if alive { "alive" } else { "gone" }));
    drop(holding);
    caller_job.end();
    assert!(
        alive,
        "the caller's session's other job lived through the act"
    );
    return phase_line("taskless-namespace", fields.as_slice());
}

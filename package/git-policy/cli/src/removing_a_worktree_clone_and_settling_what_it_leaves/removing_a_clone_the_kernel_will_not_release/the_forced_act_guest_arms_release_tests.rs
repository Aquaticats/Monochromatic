//! What:
//!  The guest arm's phase for the destroy the act asks again after the last holder has left:
//!  one holder of each kind the act ends,
//!  ended by each of the two signals,
//!  a destroy asked while the holder still held,
//!  and the time to the first destroy the pool took.
//! Why:
//!  `T_release` bounds how long the act keeps asking,
//!  and the design's own four readings all answered `gone` at the first ask,
//!  so no reading of its own set the bound
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "The values").
//!  A mount's last reference can be released from a delayed work item
//!  (`fs/namespace.c`'s `mntput_no_expire`,
//!  the branch that schedules `delayed_mntput_work` at one jiffy),
//!  so the act's own code is the thing to run against a real pool:
//!  the phase asks the pool through `ask_the_destroy_again`,
//!  which is the release's own loop with the release's own numbers,
//!  and prints how many asks it took and how long they took.
//!  The positive control is the same call made while the holder still holds:
//!  a phase whose probe could not see a refusal would show nothing when the release comes.
//!  No settle sleep stands between the exit and the first ask,
//!  because a sleep would be the guess this bound exists to replace.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = releasePhase({ kind: 'cwd', signal: 'term' });
//! // FORCEDACT phase=release-cwd-term while-held=refused tries=1 answer=gone to-accepted-ms=12.3 ms=140
//! ```

use super::the_forced_act_guest_arms::{
    AHolder,
    AShape,
    hold,
    mount_the_checkout,
    mount_the_clone,
    pause,
    unmount_the_slot,
    wait_for_the_holder,
};
use super::the_forced_act_guest_fixture::{
    Fixture,
    release_variables,
    SLOT,
    end_now,
    in_a_private_namespace,
    phase_line,
    the_table,
    the_versions,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::{
    RELEASE_ASK_PAUSE,
    the_release_wait,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::receiver_closure::MountRow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_mount_table_the_act_reads::topmost_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::{
    DatasetDestroyDevice,
    TheDestroyAwaited,
    TheDestroyReAsk,
    ask_the_destroy_again,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What one mount row's presence says,
/// in the words the phase's line carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = row === undefined ? 'absent' : 'present';
/// ```
fn word_of(row: Option<MountRow>) -> &'static str {
    return match row {
        Some(_one) => "present",
        None => "absent",
    };
}

/// The file the open-file holder keeps open inside the clone,
/// written after the clone is mounted so it lives in the clone's own dataset.
const THE_HELD_FILES_NAME: &str = "held-open";

/// What:
///  The three shapes this phase holds the clone with,
///  as the design's sentence names them.
/// Why:
///  The act ends a task wherever its copy of the mount lives,
///  and a deferred release is a property of the mount and not of the kind,
///  so a kind that never showed one is a kind this reading says nothing about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHeldShape = 'cwd' | 'open-file' | 'own-namespace';
/// ```
#[derive(Clone, Copy)]
pub(crate) enum AHeldShape {
    /// A task whose working directory is inside the clone.
    WorkingDirectoryInTheClone,
    /// A task with a file of the clone open.
    AFileOfTheCloneOpen,
    /// A task that unshared a mount namespace after the clone was mounted there.
    AMountNamespaceOfItsOwn,
}

impl AHeldShape {
    /// The word the phase's line and the run's record name it by.
    pub(crate) fn word(self) -> &'static str {
        return match self {
            AHeldShape::WorkingDirectoryInTheClone => "cwd",
            AHeldShape::AFileOfTheCloneOpen => "open-file",
            AHeldShape::AMountNamespaceOfItsOwn => "own-namespace",
        };
    }
}

/// What:
///  The signal that ends the holder,
///  which the design's act sends twice.
/// Why:
///  A release the kernel defers is deferred whichever signal ended the task,
///  so each kind is measured under both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnEnding = 'term' | 'kill';
/// ```
#[derive(Clone, Copy)]
pub(crate) enum AnEnding {
    /// `SIGTERM`,
    /// which a cooperating holder takes.
    TheAsk,
    /// `SIGKILL`,
    /// which no holder can refuse.
    TheKill,
}

impl AnEnding {
    /// The word the phase's line names it by.
    pub(crate) fn word(self) -> &'static str {
        return match self {
            AnEnding::TheAsk => "term",
            AnEnding::TheKill => "kill",
        };
    }

    /// The signal this ending sends.
    fn signal(self) -> libc::c_int {
        return match self {
            AnEnding::TheAsk => libc::SIGTERM,
            AnEnding::TheKill => libc::SIGKILL,
        };
    }
}

/// What:
///  The holder ends and the phase reads the moment the kernel reported it.
/// Why:
///  The design's reading asks the destroy "at the instant the exit is reported",
///  so the clock starts at the `waitpid` that answered,
///  which is after the kernel ran the exiting task's own release,
///  and never before the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reported = endTheHolder(pid, signal);
/// ```
fn end_the_holder(
    pid: libc::pid_t,
    ending: AnEnding,
) -> Instant {
    // SAFETY: the number is this phase's own child and the signal is the one the ending names.
    let _sent: libc::c_int = unsafe { libc::kill(pid, ending.signal()) };
    let mut status: libc::c_int = 0;
    // SAFETY: the status word is this call's own and the child is this phase's.
    let waited: libc::pid_t = unsafe { libc::waitpid(pid, &mut status, 0) };
    assert_eq!(waited, pid, "the phase's own holder is the one reaped");
    assert!(
        libc::WIFSIGNALED(status) || libc::WIFEXITED(status),
        "the holder ended: status {status}"
    );
    return Instant::now();
}

/// What:
///  Start a task that opens a file inside the clone and holds it open,
///  which is the second kind the design names.
/// Why:
///  An open file's own path holds the mount,
///  so this holder keeps the clone busy without a working directory there and without a namespace of its own,
///  which is what makes it a kind of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = holdTheFileOpen(path.join(slot, NAME));
/// ```
fn hold_the_file_open(file: &Path) -> AHolder {
    // What: the child says it holds the descriptor through a pipe of its own, so the phase never asks the pool before
    //  the shape it is about stands.
    // Why:  a holder that had not opened the file yet would leave the phase measuring our own mount's refusal and
    //  reading it as the holder's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [theChildTells, theParentHears] = aPipe();
    // ```
    let mut ends: [libc::c_int; 2] = [0; 2];
    // SAFETY: `ends` is a live two-element array the call fills with the two descriptors it makes.
    let piped: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    assert_eq!(
        piped,
        0,
        "the open-file holder's pipe: {}",
        std::io::Error::last_os_error()
    );
    let read_end: std::os::fd::RawFd = ends[0];
    let write_end: std::os::fd::RawFd = ends[1];
    // SAFETY: `fork` takes no argument, and the child below returns through `_exit` only.
    let child: libc::pid_t = unsafe { libc::fork() };
    assert!(
        child >= 0,
        "the open-file holder's fork: {}",
        std::io::Error::last_os_error()
    );
    if child > 0 {
        // SAFETY: the write end belongs to the child and this parent closes its own copy exactly once.
        unsafe { libc::close(write_end) };
        let mut said: [u8; 1] = [0];
        // SAFETY: the read end is this call's own, the buffer is its own byte, and the child writes the other end.
        let _read: libc::ssize_t =
            unsafe { libc::read(read_end, said.as_mut_ptr().cast(), said.len()) };
        // SAFETY: the read end is this call's own and nothing else reads it.
        unsafe { libc::close(read_end) };
        return AHolder {
            pid: child,
        };
    }
    // SAFETY: the read end belongs to the parent and this child closes its own copy exactly once.
    unsafe { libc::close(read_end) };
    // SAFETY: `prctl` reads its four words and touches no memory of ours.
    let _death: libc::c_int =
        unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) };
    // SAFETY: `getppid` takes no argument and reads one number.
    if unsafe { libc::getppid() } == 1 {
        end_now(1);
    }
    // What: the holder leads a session of its own, as every holder this arm starts does, so the phase's wait for its
    //  shape has the same two facts to read and the act's protected set does not swallow it.
    // Why:  a holder inside the phase's own session is the set the act never ends, so the phase would measure the
    //  protected set instead of a release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setsid() !== getpid()) process.exit(1);
    // ```
    let session: libc::pid_t = unsafe { libc::setsid() };
    let mine: libc::pid_t = unsafe { libc::getpid() };
    if session != mine {
        eprintln!(
            "the open-file holder's own session: {}",
            std::io::Error::last_os_error()
        );
        end_now(1);
    }
    // The descriptor is this child's own and lives until the task ends, which is the whole of what it holds.
    let held: std::io::Result<std::fs::File> = std::fs::File::open(file);
    let Ok(_kept) = held else {
        eprintln!(
            "the open-file holder's open: {}",
            held.expect_err("the arm that is an error")
        );
        end_now(1);
    };
    // What: one byte says the descriptor is open, and the parent's read returns when this child writes it or ends.
    // Why:  the phase's positive control is about the holder and not about our own mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeSync(theChildTells, Buffer.from([1]));
    // ```
    let told: [u8; 1] = [1];
    // SAFETY: the write end is this child's, the buffer is its own byte, and the parent reads the other end.
    let _wrote: libc::ssize_t = unsafe { libc::write(write_end, told.as_ptr().cast(), told.len()) };
    // SAFETY: the write end is this child's and it is closed once the parent has its byte.
    unsafe { libc::close(write_end) };
    // What: `_kept` is the descriptor itself, which lives until the task does and is closed by the kernel then.
    // Why:  a holder that closed it before the signal would hold nothing at the moment the destroy is asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) pause();   // the descriptor is held for the life of the process
    // ```
    loop {
        // SAFETY: `pause` waits for one signal and touches no memory of ours.
        let _paused: libc::c_int = unsafe { libc::pause() };
    }
}

/// What:
///  One holder of one shape stands,
///  the pool is asked while it holds,
///  it is ended by its signal,
///  and the destroy is asked again from the moment the kernel reported the exit.
/// Why:
///  The refusal under the holder is the positive control:
///  a reading whose probe could not see one would read `gone` at the first ask
///  whether the release were deferred or not.
///  The count of asks after the end is what tells a deferred release from a release that had already happened.
///
/// # Throws
/// A panic where the holder never reaches its shape,
/// where the pool took a destroy while the holder held it,
/// or where the count's own answers disagree with the requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = releaseOf({ shape, ending });
/// ```
pub(crate) fn a_release_measurement(
    fixture: &Fixture,
    shape: AHeldShape,
    ending: AnEnding,
) -> String {
    let mut fields: Vec<(&str, &str)> = Vec::new();
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    let held_in: AShape = match shape {
        AHeldShape::WorkingDirectoryInTheClone => AShape::SessionOfItsOwn,
        AHeldShape::AFileOfTheCloneOpen => AShape::SessionOfItsOwn,
        AHeldShape::AMountNamespaceOfItsOwn => AShape::NamespaceOfItsOwn,
    };
    mount_the_clone(fixture, slot.as_path());
    // What: a file the open-file holder keeps open is written into the clone's own dataset after its mount, so the
    //  descriptor names a file of that dataset and not of the underlay.
    // Why:  a file of the underlay would hold the checkout's mount and not the clone's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(join(slot, NAME), 'held');
    // ```
    let file: PathBuf = slot.join(THE_HELD_FILES_NAME);
    std::fs::write(
        file.as_path(),
        b"held open by the forced act's guest measurement\n",
    )
    .expect("the held file is written inside the clone");
    let holder: AHolder = match shape {
        AHeldShape::AFileOfTheCloneOpen => hold_the_file_open(file.as_path()),
        AHeldShape::WorkingDirectoryInTheClone | AHeldShape::AMountNamespaceOfItsOwn => {
            hold(held_in, checkout.as_path(), slot.as_path(), false)
        }
    };
    assert!(
        wait_for_the_holder(held_in, &holder),
        "the holder reached its shape before the pool was asked: {}",
        shape.word()
    );
    let device: ZfsDevice = ZfsDevice::open().expect("the guest's own OpenZFS device opens");
    let probe: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader =
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader::open()
            .expect("the guest's own pool answers its reads");
    let clone: String = fixture.clone();
    // What: the positive control is the release's own request, made while the holder holds, and it must be refused.
    // Why:  a phase that could not see a refusal would report a first-ask answer whatever the kernel did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const control = device.destroyTheDataset(clone); // must be refused
    // ```
    let control: std::result::Result<
        Option<monochromatic_zfs_request_to_openzfs_kernel_device::NvList>,
        monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError,
    > = device.destroy_the_dataset(clone.as_str());
    let control_word: String = match control {
        Ok(_taken) => String::from("accepted"),
        Err(error) => format!("refused-errno-{}", error.errno().unwrap_or(0)),
    };
    fields.push(("while-held", control_word.as_str()));
    let ours_while_held: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno-{}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("our-unmount-while-held", ours_while_held.as_str()));
    // What: whether a mount of ours still sits at the slot, read from the kernel's own table before and after the
    //  holder ends.
    // Why:  the pool's destroy is a call that unmounts the dataset in the caller's namespace on its way, which is what
    //  the arm's locked phase already records, so an unmount that answers `EINVAL` afterwards is a mount that went and
    //  not a step that failed. The line says which.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = topmostAt(theTable(), slot) !== undefined; const after = ...;
    // ```
    fields.push((
        "slot-mount-while-held",
        word_of(topmost_at(the_table().as_slice(), slot.as_path())),
    ));
    let start: Instant = end_the_holder(holder.pid, ending);
    let unmounted: String = match unmount_the_slot(slot.as_path()) {
        Ok(()) => String::from("accepted"),
        Err(error) => format!("errno-{}", error.raw_os_error().unwrap_or(0)),
    };
    fields.push(("our-unmount-after", unmounted.as_str()));
    let after_holds_a_mount: &str = word_of(topmost_at(the_table().as_slice(), slot.as_path()));
    fields.push(("slot-mount-after", after_holds_a_mount));
    let wait: Duration = the_release_wait().expect("the act's own bound has a value");
    let asked: TheDestroyAwaited = ask_the_destroy_again(&TheDestroyReAsk {
        device: &device,
        probe: &probe,
        clone: clone.as_str(),
        // What: the clone's GUID as the pool answered it, which the arm reads before every ask.
        // Why:  the phase's own clone is a dataset the arm made, and its GUID is the one the name must
        //  still hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guid = DatasetGuid.parse(theGuidThePoolAnswered(clone));
        // ```
        clone_guid: {
            let (_answered, guid_word) =
                fixture.ask("zfs", &["list", "-H", "-o", "guid", clone.as_str()]);
            crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid::parse(
                guid_word.as_str(),
            )
            .expect("the arm's own clone GUID")
        },
        wait,
        pause: RELEASE_ASK_PAUSE,
        sleep: &pause,
    });
    let took: Duration = start.elapsed();
    let answer: &str = if asked.it_answered() { "gone" } else { "held" };
    fields.push(("answer", answer));
    let tries: String = asked.asks.to_string();
    fields.push(("tries", tries.as_str()));
    let to_accepted: String = format!("{:.3}", took.as_secs_f64() * 1_000.0);
    fields.push(("to-accepted-ms", to_accepted.as_str()));
    let wait_word: String = wait.as_millis().to_string();
    fields.push(("wait-ms", wait_word.as_str()));
    let (still_listed, _said) = fixture.ask("zfs", &["list", "-H", "-o", "name", clone.as_str()]);
    fields.push((
        "pool-answers-the-clone",
        if still_listed { "yes" } else { "no" },
    ));
    assert!(
        control_word.starts_with("refused"),
        "the pool refuses a destroy while the holder holds: {control_word}"
    );
    assert!(
        unmounted == "accepted" || after_holds_a_mount == "absent",
        "the holder's copy is gone and no mount of ours is left at the slot: unmount {unmounted}, row {after_holds_a_mount}"
    );
    assert_eq!(
        answer, "gone",
        "the pool takes the destroy after the last holder left, in {} asks: {}",
        asked.asks, asked.said
    );
    return phase_line(
        format!("release-{}-{}", shape.word(), ending.word()).as_str(),
        fields.as_slice(),
    );
}

/// What:
///  The six `release-*` phases,
///  one per shape and signal,
///  each in a private mount namespace of its own.
/// Why:
///  The reading `T_release` is sized from is these six and nothing else,
///  and the arm's own test stops at its first failing phase,
///  so a test of its own is what keeps this reading from standing behind a phase of another round.
///  A run on this machine returns without a line and prints one `SKIPPED` line the
///  recipe reads as a failure when it meant the phase to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the forced act guest arm release tests', () => { for (const phase of PHASES) expect(phase()).toContain('answer=gone'); });
/// ```
#[test]
#[ignore = "live: needs the mvm guest fixture; run it through the package's e2e recipe"]
fn the_forced_act_guest_arm_release_tests() {
    let Some(fixture) = Fixture::from_environment(
        "the_forced_act_guest_arm_release_tests",
        &release_variables(),
    ) else {
        return;
    };
    println!("FORCEDACT {}", the_versions(&fixture));
    fixture.build_the_pool();
    for (shape, ending) in [
        (AHeldShape::WorkingDirectoryInTheClone, AnEnding::TheAsk),
        (AHeldShape::WorkingDirectoryInTheClone, AnEnding::TheKill),
        (AHeldShape::AFileOfTheCloneOpen, AnEnding::TheAsk),
        (AHeldShape::AFileOfTheCloneOpen, AnEnding::TheKill),
        (AHeldShape::AMountNamespaceOfItsOwn, AnEnding::TheAsk),
        (AHeldShape::AMountNamespaceOfItsOwn, AnEnding::TheKill),
    ] {
        let phase: String = format!("release-{}-{}", shape.word(), ending.word());
        let released: String = in_a_private_namespace(phase.as_str(), &|| {
            return a_release_measurement(&fixture, shape, ending);
        });
        println!("{released}");
        assert!(
            released.contains("while-held=refused"),
            "the pool refuses a destroy while the holder still holds: {released}"
        );
        assert!(
            released.contains("answer=gone"),
            "the pool takes the destroy once the last holder has left: {released}"
        );
        assert!(
            released.contains("tries=") && released.contains("to-accepted-ms="),
            "the phase's own count and its time to the first accepted destroy are in the line: {released}"
        );
        assert!(
            released.contains("pool-answers-the-clone=no"),
            "the pool no longer answers the clone: {released}"
        );
    }
    fixture.teardown();
}

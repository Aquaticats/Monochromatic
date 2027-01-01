//! What:
//! What the stop reports when a cgroup kill write fails.
//! Why:
//! A build printed `signalling the members one by one` before checking
//! whether any remained.
//! The build log alone did not say whether it signalled one.
//! Reproduce the write and the observation independently.
//! A directory in place of the file gives a real write error.
//! A test switch supplies the kernel's `ENODEV` at that same write.
//! A second switch supplies it at the open of `cgroup.events`.
//! A child runs the real stop so its parent can read standard error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { stderr } = await runStopInChild({ writeError, events });
//! expect(stderr).toEqual(messageFor(writeError, events));
//! ```

/// Count the reads the stop makes through a shared reference.
use std::cell::Cell;
/// Only the fixture's files supply the simulated group.
use std::fs;
/// The write refusal and a failed population read have separate causes.
use std::io;
/// Check which signal ended the only real process in the fixture.
use std::os::unix::process::ExitStatusExt;
/// Pass the fixture directory to the child without sharing a control group.
use std::path::{
    Path,
    PathBuf,
};
/// Start a process that is safe to signal and reap.
use std::process::{
    Child,
    Command,
};
/// Keep the stop clock independent of scheduling.
use std::time::{
    Duration,
    Instant,
};

/// The platform supplies both the error number and the signal number.
use rustix::io::Errno;
use rustix::process::Signal;

/// The production stop and its answers.
use super::{
    StopReading,
    report::StopReport,
    report::members::MemberStanding,
};
/// The stop uses its ordinary bound.
/// The sleeper must outlive the test.
use crate::bounded_run::{
    QUIESCE_BOUND,
    STALL_CEILING,
};
/// Use the same observation bound as the real cgroup tests.
use crate::cgroup_test_support::STATE_WAIT;
/// Exercises the production group's stop in a private directory.
use crate::control_group::ControlGroup;
/// The ordinary bounded wait for a child this control started.
use crate::control_group_route_child_runs::{
    Reap,
    reap_within,
};
/// Alter either the kill write or the proof of absence in the child.
use crate::failpoints::{
    Point,
    arm,
};
/// Read the standard error of a single repeat of the current test.
use crate::test_scratch::probe_test_in_a_child::{
    is_the_child,
    the_same_test_in_a_child,
};
/// A fresh parent directory keeps the tests independent.
use crate::test_scratch::scratch;

/// The parent tells its child which group to observe.
const FIXTURE_DIRECTORY: &str = "CARGO_SHADOW_STOP_FIXTURE";
/// Only a child started with this switch sees the kernel's missing-device error.
const INJECT_NO_DEVICE: &str = "CARGO_SHADOW_NO_DEVICE_AT_KILL";
/// Only a child started with this switch sees the missing-device error at the events open.
const INJECT_NO_DEVICE_AT_OPEN: &str = "CARGO_SHADOW_NO_DEVICE_AT_OPEN";
/// The two records the kernel supplies in `cgroup.events`.
const EMPTY: &str = "populated 0\n";
/// The kernel still sees a member.
const POPULATED: &str = "populated 1\n";
/// The part of the warning that promises a per-member pass.
const FALLBACK: &str = "signalling the members one by one";

/// What:
/// Own the one real process the fixture can signal.
/// Why:
/// Even an assertion failure must reap the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using member = new Member(spawn("sleep", [String(stallCeiling)]));
/// ```
struct Member(Child);

/// Clean up the sleeper on every exit from its test.
impl Drop for Member {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What:
/// Model the kernel notification on the first wait after signalling.
/// Why:
/// The group files are ordinary files.
/// Polling them cannot observe a cgroup change.
/// The parent checks the actual signal separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observation = { events, at: performance.now(), waited: false };
/// ```
struct Observation {
    events: PathBuf,
    at: Instant,
    waited: Cell<bool>,
}

/// One deterministic wake-up is enough to observe the stop.
impl StopReading for Observation {
    fn now(&self) -> Instant {
        return self.at;
    }

    fn standing(
        &self,
        _pid: i32,
        _deadline: Instant,
    ) -> MemberStanding {
        panic!("an immediately empty group needs no straggler inspection")
    }

    fn wait(
        &self,
        _events: &fs::File,
        _span: Duration,
    ) -> io::Result<()> {
        assert!(
            !self.waited.replace(true),
            "waited again after the empty notification"
        );
        return fs::write(&self.events, EMPTY);
    }
}

/// What:
/// Represent the same group in both halves of a test.
/// Why:
/// The real proof of absence reads the parent's identity and namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scope = makeGroupIn(root, "cargo-shadow-fixture");
/// ```
fn scope_in(root: &Path) -> ControlGroup {
    return ControlGroup::made_in(root.to_path_buf(), String::from("cargo-shadow-fixture"))
        .expect("plan a group inside this test's directory");
}

/// What:
/// Put a directory where the kill file should be.
/// Why:
/// Opening that directory for writing fails even as root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(scope.directory, "cgroup.kill"), { recursive: true });
/// ```
fn refuse_kill(root: &Path) -> ControlGroup {
    let scope = scope_in(root);
    fs::create_dir_all(scope.directory().join("cgroup.kill"))
        .expect("put a directory in the way of the real kill write");
    return scope;
}

/// What:
/// Run a single stop and check whether it waited for a member.
/// Why:
/// No entry in a missing or empty group should send the stop to its wait.
/// The parent also checks the child's standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await scope.stop(reading);
/// expect(reading.waited).toBe(expectWait);
/// ```
fn stop_in_child(expect_wait: bool) -> io::Result<StopReport> {
    let root = std::env::var_os(FIXTURE_DIRECTORY).expect("the parent supplied a group");
    let scope = scope_in(Path::new(&root));
    if std::env::var(INJECT_NO_DEVICE).as_deref() == Ok("yes") {
        arm(Point::KillFileNoDevice);
    }
    if std::env::var(INJECT_NO_DEVICE_AT_OPEN).as_deref() == Ok("yes") {
        super::events_open::arm_events_open_no_device();
    }
    let reading = Observation {
        events: scope.directory().join("cgroup.events"),
        at: Instant::now(),
        waited: Cell::new(false),
    };
    let result = scope.stop_reading(QUIESCE_BOUND, &reading);
    assert_eq!(reading.waited.get(), expect_wait);
    return result;
}

/// What:
/// Read the stop's diagnostic for a known write error.
/// Why:
/// The two errors must take the same cleanup path even though verified
/// emptiness makes only the missing-device error routine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderr = await runChild({ directory, injectNoDevice });
/// ```
fn hear_stop(
    root: &Path,
    no_device: bool,
) -> String {
    let directory = root
        .to_str()
        .expect("the test's temporary directory is text");
    let mode = if no_device { "yes" } else { "no" };
    return the_same_test_in_a_child(
        STATE_WAIT,
        &[(FIXTURE_DIRECTORY, directory), (INJECT_NO_DEVICE, mode)],
    );
}

/// What:
/// Read the stop's diagnostic when the open of its events file meets the kernel's missing-device error.
/// Why:
/// The kernel removes a group at the same moment it takes its files away,
/// so the open can meet the race the kill write meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderr = await runChild({ directory, injectOpenNoDevice: true });
/// ```
fn hear_stop_at_open(
    root: &Path,
    no_device_at_kill: bool,
) -> String {
    let directory = root
        .to_str()
        .expect("the test's temporary directory is text");
    let mode = if no_device_at_kill { "yes" } else { "no" };
    return the_same_test_in_a_child(
        STATE_WAIT,
        &[
            (FIXTURE_DIRECTORY, directory),
            (INJECT_NO_DEVICE, mode),
            (INJECT_NO_DEVICE_AT_OPEN, "yes"),
        ],
    );
}

/// What:
/// Check the OS error and path independently of the code that formats the line.
/// Why:
/// The diagnostic can change without affecting the stop's result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stderr).toContain(error.message);
/// expect(stderr).toContain(scope.directory);
/// ```
fn check_failure(
    heard: &str,
    scope: &ControlGroup,
    no_device: bool,
) {
    let refused = if no_device {
        io::Error::from_raw_os_error(Errno::NODEV.raw_os_error())
    } else {
        fs::OpenOptions::new()
            .write(true)
            .open(scope.directory().join("cgroup.kill"))
            .expect_err("a directory cannot be opened for writing")
    };
    let prefix = format!(
        "cgroup.kill of {} could not be written ({refused})",
        scope.directory().display()
    );
    assert_eq!(heard.matches(&prefix).count(), 1, "{heard}");
}

/// What:
/// A group the kernel removes while its events file is opened is answered gone.
/// Why:
/// A run met the kernel taking the group apart between the kill write and the open,
/// and a stop that passed that error on refused a command that did nothing wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await stopWithOpenNoDevice()).toEqual(goneReport)
/// ```
#[test]
fn a_group_removed_while_its_events_file_is_opened_counts_as_gone() {
    if is_the_child() {
        let report = stop_in_child(false).expect("a group removed at the open is gone");
        let root = std::env::var_os(FIXTURE_DIRECTORY).expect("the parent supplied a group");
        let scope = scope_in(Path::new(&root));
        let said: String = report.sentence(scope.directory());
        assert!(
            report.empty(),
            "the stop did not answer the group gone: {said}"
        );
        assert!(
            said.contains("was gone when the stop looked"),
            "the report does not say the group was gone: {said}"
        );
        return;
    }
    for no_device_at_kill in [false, true] {
        let root = scratch();
        let scope = refuse_kill(root.path());
        fs::write(scope.directory().join("cgroup.events"), EMPTY)
            .expect("write the events of a group that was there");
        let heard = hear_stop_at_open(root.path(), no_device_at_kill);
        if no_device_at_kill {
            assert!(!heard.contains("cgroup.kill"), "{heard}");
        } else {
            check_failure(&heard, &scope, false);
        }
        assert!(!heard.contains(FALLBACK), "{heard}");
    }
}

/// What:
/// Another error at the open of the events file still refuses the stop.
/// Why:
/// Only the deactivation of the group's node says the group is gone,
/// and a file that cannot be opened for another reason leaves it unproven.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(stopWithUnreadableEvents()).rejects.toThrow(loopError)
/// ```
#[test]
fn another_error_at_the_open_of_the_events_file_still_refuses_the_stop() {
    if is_the_child() {
        let refused = match stop_in_child(false) {
            Err(error) => error,
            Ok(_report) => {
                panic!(
                    "a link loop is not a group the kernel removed, and the stop answered it empty"
                )
            }
        };
        assert_eq!(
            refused.raw_os_error(),
            Some(Errno::LOOP.raw_os_error()),
            "the stop refused the open with another error than the file gave: {refused}"
        );
        return;
    }
    let root = scratch();
    let scope = refuse_kill(root.path());
    std::os::unix::fs::symlink("cgroup.events", scope.directory().join("cgroup.events"))
        .expect("make the events file a link to itself");
    let heard = hear_stop(root.path(), false);
    check_failure(&heard, &scope, false);
    assert!(!heard.contains(FALLBACK), "{heard}");
}

/// What:
/// A verified absence makes the missing-device race quiet.
/// Why:
/// The same absence must still expose an unrelated write failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await stopWhenAbsent()).not.toMentionSignalling();
/// ```
#[test]
fn a_verified_absence_silences_only_the_missing_device_error() {
    if is_the_child() {
        assert!(stop_in_child(false).expect("verified absence").empty());
        return;
    }
    let root = scratch();
    let scope = refuse_kill(root.path());
    check_quiet_race(root.path(), &scope);
}

/// What:
/// A kernel reading of `populated 0` also makes this race quiet.
/// Why:
/// Opening an existing events file follows a different path from proving absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await stopWhenEmpty()).not.toMentionSignalling();
/// ```
#[test]
fn a_confirmed_empty_group_silences_only_the_missing_device_error() {
    if is_the_child() {
        assert!(stop_in_child(false).expect("confirmed empty group").empty());
        return;
    }
    let root = scratch();
    let scope = refuse_kill(root.path());
    fs::write(scope.directory().join("cgroup.events"), EMPTY).expect("report no members");
    check_quiet_race(root.path(), &scope);
}

/// The ordinary race is quiet.
/// The other error survives without a claim of signals.
fn check_quiet_race(
    root: &Path,
    scope: &ControlGroup,
) {
    let refused = hear_stop(root, false);
    check_failure(&refused, scope, false);
    assert!(!refused.contains(FALLBACK), "{refused}");
    let gone = hear_stop(root, true);
    assert!(!gone.contains("cgroup.kill"), "{gone}");
    assert!(!gone.contains(FALLBACK), "{gone}");
}

/// What:
/// Stop with an error when absence cannot be verified.
/// Why:
/// No write error proves the group absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(stopWithoutProof()).rejects.toThrow("cannot be verified");
/// ```
#[test]
fn an_unverified_absence_keeps_either_write_error_and_refuses_the_stop() {
    if is_the_child() {
        arm(Point::AbsenceUnverifiable);
        let result = stop_in_child(false);
        assert!(matches!(result, Err(error) if error.to_string().contains("cannot be verified")));
        return;
    }
    let root = scratch();
    let scope = refuse_kill(root.path());
    for no_device in [false, true] {
        let heard = hear_stop(root.path(), no_device);
        check_failure(&heard, &scope, no_device);
        assert!(!heard.contains(FALLBACK), "{heard}");
    }
}

/// What:
/// A malformed events file leaves the stop unproven.
/// Why:
/// An unreadable answer must neither count as absence nor trigger a false announcement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(stopWithBadEvents()).rejects.toThrow("populated");
/// ```
#[test]
fn unreadable_population_keeps_the_kill_error_and_propagates_the_read_error() {
    if is_the_child() {
        let result = stop_in_child(false);
        assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::InvalidData));
        return;
    }
    let root = scratch();
    let scope = refuse_kill(root.path());
    fs::write(scope.directory().join("cgroup.events"), "frozen 0\n").expect("omit the population");
    for no_device in [false, true] {
        let heard = hear_stop(root.path(), no_device);
        check_failure(&heard, &scope, no_device);
        assert!(!heard.contains(FALLBACK), "{heard}");
    }
}

/// What:
/// A populated group triggers a real signal after either error.
/// Why:
/// A warning by itself cannot prove that cleanup still works.
/// Each child lists only the sleeper this test owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await member.signalCode).toBe("SIGKILL");
/// expect(stderr).toContain(fallback);
/// ```
#[test]
fn a_populated_group_keeps_the_warning_and_signals_the_member_after_either_error() {
    if is_the_child() {
        assert!(stop_in_child(true).expect("the member exited").empty());
        return;
    }
    for no_device in [false, true] {
        let root = scratch();
        let scope = refuse_kill(root.path());
        fs::write(scope.directory().join("cgroup.events"), POPULATED)
            .expect("report a live member");
        let mut member = Member(
            Command::new("sleep")
                .arg(STALL_CEILING.as_secs().to_string())
                .spawn()
                .expect("start a member the stop can signal"),
        );
        fs::write(
            scope.directory().join("cgroup.procs"),
            format!("{}\n", member.0.id()),
        )
        .expect("list only the sleeper in this group");
        let heard = hear_stop(root.path(), no_device);
        check_failure(&heard, &scope, no_device);
        assert_eq!(heard.matches(FALLBACK).count(), 1, "{heard}");
        assert!(matches!(
            reap_within(&mut member.0, Instant::now() + STATE_WAIT),
            Reap::Reaped
        ));
        let status = member
            .0
            .wait()
            .expect("read the cached status of the reaped child");
        assert_eq!(status.signal(), Some(Signal::KILL.as_raw()));
    }
}

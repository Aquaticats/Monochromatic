//! What:
//! Controls for the end of a run's scope unit (issue 6578):
//! the last look at the scope,
//! the one question to the manager it may call for,
//! and what the run says when it leaves a unit alone.
//! Why:
//! The leftover unit is rare in nature (a process that is already exiting when the manager writes its id into the scope,
//! 12 of 11360 starts on this host on 2026-11-27),
//! so the controls do not wait for that race:
//! they plant the state it leaves,
//! deterministically,
//! by adopting a zombie process into a scope of their own,
//! on managers that accept it as attached without moving it.
//! Managers that reject the empty scope cannot supply this fixture.
//! An ordinary run asks the manager nothing,
//! and the control that says so is a scope whose program really ran:
//! the manager ends that unit on the empty change the kernel sent it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('control group retire', () => { it('retires a loaded empty scope', ...) })
//! ```

/// What:
/// `use std::fs;` imports the file system calls that read a process's `stat` file and write the stand-ins.
/// Why:
/// The planted process must be seen as a zombie before the manager is asked to adopt it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::io;` imports the standard library's input/output module so this file can name a read failure unqualified.
/// Why:
/// A group that is gone is read through the error the kernel answers,
/// and two of the controls build that error themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an I/O failure is an ordinary thrown Error in TS
/// ```
use std::io;
/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that sets a file's mode.
/// Why:
/// A stand-in program has to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The planted scope's directory is owned by the guard,
/// and the helpers that plant and record are lent a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a plain string in TS
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use std::process::{Child, Command};` imports a child handle and the command builder.
/// Why:
/// The planted process is a real child this test never reaps until the guard ends,
/// which is what keeps it a zombie at the moment of adoption,
/// and the scope that holds a member starts a real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildProcess, spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
};
/// What:
/// `use std::sync::atomic::{AtomicUsize, Ordering};` imports a counter that the parallel tests may share safely.
/// Why:
/// Every planted unit needs its own name,
/// and two tests run at the same time on this suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let plantCount = 0
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a point on the clock.
/// Why:
/// The control of the one question's bound measures how long the step took,
/// and every wait here has a bound of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and a number of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use super::{group_gone_at_the_peak, is_the_group_being_gone};` imports the two decisions this file's fixtures drive:
/// what a failed `pids.peak` read means,
/// and which errors say the group is gone.
/// Why:
/// They are private to the module under test,
/// so the controls reach them as the child module they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { groupGoneAtThePeak, isTheGroupBeingGone } from './retire'
/// ```
use super::{
    group_gone_at_the_peak,
    is_the_group_being_gone,
};
/// The shared fixtures of a delegated scope (the route,
/// the waits and the not-run line).
use crate::cgroup_test_support::{
    delegated_route,
    start_in_scope,
    this_test_needs_a_delegated_scope,
    wait_up_to,
    NOT_RUN_PREFIX,
};
/// What:
/// `use crate::control_group::retire::{KILL_REAP_GRACE, RETIRE_BOUND, retire, retire_unit};` imports the step under
/// test,
/// its bound,
/// and the grace a killed request's reap may take.
/// Why:
/// Every control here exercises the same step the run takes at its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RETIRE_BOUND, retire, retireUnit } from 'crate/control_group/retire';
/// ```
use crate::control_group::retire::{
    retire,
    retire_unit,
    Emptiness,
    AN_EMPTY_LINE_WAS_READ_THEN,
    MAY_BE_LEFT_LOADED,
    NO_MEMBER_IS_SHOWN_LEFT,
    RETIRE_BOUND,
};
/// What:
/// `use crate::control_group::{ControlGroup, Membership, Record, Route, View, namespace_id, query, view_of};` imports the scope
/// the step acts on,
/// the record of a scope and the verdict on it,
/// and the reads that build both.
/// Why:
/// A control that asks the step about a scope names that scope itself,
/// and the recovery control builds the record a journal would hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ControlGroup, Membership, Record, Route, View, namespaceId, query, viewOf } from 'crate/control_group';
/// ```
use crate::control_group::{
    namespace_id,
    query,
    view_of,
    ControlGroup,
    Membership,
    Record,
    Route,
};
/// What:
/// `use crate::control_group_process_identity::parse_stat;` imports the reader of a `stat` file's state letter.
/// Why:
/// The planted process must be a zombie (`Z`) before it is adopted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseStat } from 'crate/control_group_process_identity';
/// ```
use crate::control_group_process_identity::parse_stat;
/// What:
/// `use crate::control_group_route_child_runs::KILL_REAP_GRACE;` imports how long a killed short program is given to be reaped.
/// Why:
/// The control of the one question's bound counts that grace as part of the answer it allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KILL_REAP_GRACE } from 'crate/control_group_route_child_runs';
/// ```
use crate::control_group_route_child_runs::KILL_REAP_GRACE;
/// `use crate::failpoints::retire_reads::{...}` imports the three switches of the last look's own reads,
/// with the question whether each was reached.
/// Why:
/// A group cannot be removed between the look's two reads from outside,
/// and a removed group's control file answers an error no path here answers,
/// so the reads are made to answer those states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { armPeakReadSeesTheGoneGroup, firesPeakReadSeesTheGoneGroup } from 'crate/failpoints/retire-reads';
/// ```
use crate::failpoints::retire_reads::{
    arm_absence_in_the_look_unverifiable,
    arm_directory_check_sees_the_gone_group,
    arm_peak_read_sees_the_gone_group,
    arm_populated_read_sees_an_empty_group,
    arm_populated_read_sees_the_gone_group,
    fires_absence_in_the_look_unverifiable,
    fires_directory_check_sees_the_gone_group,
    fires_peak_read_sees_the_gone_group,
    fires_populated_read_sees_an_empty_group,
    fires_populated_read_sees_the_gone_group,
};
/// What:
/// `use crate::failpoints::{Point, arm};` imports the test-only switches and how one is armed.
/// Why:
/// A scope's absence cannot be made unverifiable from outside,
/// so a failure is planted instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Point, arm } from 'crate/failpoints';
/// ```
use crate::failpoints::{
    arm,
    Point,
};

/// How long a planted unit is given to appear in the manager.
const PLANT_BOUND: Duration = Duration::from_secs(10);
/// How long a scope whose program ended is given to become empty.
const EMPTY_BOUND: Duration = Duration::from_secs(10);

/// The number the last planted unit was given,
/// so each name is unique across the tests that run at the same time.
static PLANTS: AtomicUsize = AtomicUsize::new(0);

/// What:
/// `fn not_run(reason: &str) -> !` fails the test with the line the suite's task reads as "this test did not run",
/// naming the test and the reason.
/// Why:
/// A host whose manager cannot adopt a zombie cannot run these controls,
/// and a test that returned quietly would be counted as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notRun(reason: string): never { throw new Error(reason) }
/// ```
fn not_run(reason: &str) -> ! {
    // What:     `std::thread::current().name()` gives the name the test runner gave this thread; `map(str::to_string)` turns the
    //           borrowed name into an owned `String` (the sibling of `&str`), and `unwrap_or_else` supplies a name when there is none.
    // Why:      The task leaves a test out by the exact name it printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const test = currentTestName() ?? '<a test the runner did not name>'
    // ```
    let test: String = std::thread::current()
        .name()
        .map(str::to_string)
        .unwrap_or_else(|| {
            return "<a test the runner did not name>".to_string();
        });
    panic!(
        "{NOT_RUN_PREFIX}{test}]: this host cannot adopt a zombie into a scope ({reason}). This control needs a manager that leaves an empty scope active after adoption."
    );
}

/// What:
/// `fn show_property(unit: &str, property: &str) -> String` asks the manager for one property of a unit,
/// trimmed.
/// Why:
/// The controls judge the unit's real state,
/// not a stand-in's idea of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showProperty(unit: string, property: string): string
/// ```
fn show_property(
    unit: &str,
    property: &str,
) -> String {
    let output = Command::new("systemctl")
        .args([
            "--user",
            "--no-ask-password",
            "show",
            unit,
            &format!("--property={property}"),
            "--value",
        ])
        .output()
        .unwrap_or_else(|error| {
            not_run(&format!("systemctl could not be started ({error})"));
        });
    return String::from_utf8_lossy(&output.stdout).trim().to_string();
}

/// What:
/// `fn pids_peak(path: &Path) -> String` is the `pids.peak` count of a control group.
/// Why:
/// The gate rests on that count,
/// so a control that judges it reads it from the kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pidsPeak(path: string): string
/// ```
fn pids_peak(path: &Path) -> String {
    return fs::read_to_string(path.join("pids.peak"))
        .map(|text| {
            return text.trim().to_string();
        })
        .unwrap_or_else(|error| {
            return format!("(unreadable: {error})");
        });
}

/// What:
/// `fn populated(path: &Path) -> String` is the `populated` line of a control group's `cgroup.events`.
/// Why:
/// The planted unit is only the leftover this issue is about when the kernel says no thread is in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function populated(path: string): string
/// ```
fn populated(path: &Path) -> String {
    let text: String = fs::read_to_string(path.join("cgroup.events")).unwrap_or_default();
    return text
        .lines()
        .find(|line| {
            return line.starts_with("populated ");
        })
        .unwrap_or("populated ?")
        .trim()
        .to_string();
}

/// What:
/// `fn group_of(route: &Route, unit: &str) -> ControlGroup` is the scope a run of this test would have made under `unit`.
/// Why:
/// The step under test is given a scope,
/// not a name,
/// and the fields it reads are the ones the planner fills in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupOf(route: Route, unit: string): ControlGroup
/// ```
fn group_of(
    route: &Route,
    unit: &str,
) -> ControlGroup {
    let Some(name) = unit.strip_suffix(".scope") else {
        panic!("{unit} is not a scope unit name");
    };
    return ControlGroup {
        name: name.to_string(),
        directory: route.slice_dir.join(unit),
        parent: route.slice_dir.clone(),
        parent_view: view_of(&route.slice_dir).expect("the slice's view"),
        namespace: namespace_id().expect("this cgroup namespace"),
    };
}

/// What:
/// `fn recording_systemctl(directory: &Path) -> (String, PathBuf)` writes a program that appends its arguments to a log and
/// answers that it cannot stop anything,
/// and answers the program and the log.
/// Why:
/// A control that requires the manager to be asked nothing cannot see that from the manager's state;
/// it sees it from a log that stays empty.
/// The program is a stand-in and no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordingSystemctl(dir: string): [string, string]
/// ```
fn recording_systemctl(directory: &Path) -> (String, PathBuf) {
    let program: PathBuf = directory.join("recording-systemctl");
    let log: PathBuf = directory.join("systemctl-calls");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexit 1\n",
        log = log.display()
    );
    fs::write(&program, text).expect("write the stand-in");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return (program.display().to_string(), log);
}

/// What:
/// `fn calls(log: &Path) -> String` is what the recording program logged.
/// Why:
/// An empty log is the claim that no question was asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function calls(log: string): string
/// ```
fn calls(log: &Path) -> String {
    return fs::read_to_string(log).unwrap_or_default();
}

/// A scope the test planted:
/// the manager adopted a zombie,
/// so the unit is `active (running)` and its control group is empty.
pub(crate) struct PlantedScope {
    /// The unit name the manager knows.
    pub(crate) unit: String,
    /// The scope's directory in the cgroup file system.
    pub(crate) path: PathBuf,
    /// The process that was adopted and is still this test's child.
    zombie: Child,
}

/// How the guard cleans up.
impl Drop for PlantedScope {
    /// What:
    /// `fn drop(&mut self)` asks the manager to stop the planted unit and reaps the zombie.
    /// Why:
    /// A failed assertion must leave neither a unit nor a process behind,
    /// and it stops only the unit its own test planted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void { stopPlantedUnit(); reapZombie() }
    /// ```
    fn drop(&mut self) {
        let _ = retire_unit("systemctl", &self.unit, RETIRE_BOUND);
        let _ = self.zombie.wait();
    }
}

/// What:
/// `pub(crate) fn plant_loaded_empty_scope(route: &Route) -> PlantedScope` adopts a zombie process into a new scope in `route`'s
/// slice through the user manager,
/// and returns once the manager shows the unit `active` with `populated 0`.
/// Why:
/// That is exactly the state a run leaves when the manager attaches a process that is already exiting:
/// the real leftover,
/// made on purpose and in a unit of the test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plantLoadedEmptyScope(route: Route): PlantedScope
/// ```
pub(crate) fn plant_loaded_empty_scope(route: &Route) -> PlantedScope {
    let count: usize = PLANTS.fetch_add(1, Ordering::SeqCst);
    let unit: String = format!("cargo-shadow-test-{}-{count}.scope", std::process::id());
    let zombie: Child = Command::new("true").spawn().unwrap_or_else(|error| {
        not_run(&format!(
            "a process to adopt could not be started ({error})"
        ));
    });
    let zombie_pid: i32 = i32::try_from(zombie.id()).unwrap_or(0);
    let stat_path: PathBuf = PathBuf::from(format!("/proc/{zombie_pid}/stat"));
    // What:     `state_of` is a closure that returns the process's state letter, or `?` when the file cannot be read. `&stat_path`
    //           lends the path to the read, and `.unwrap_or('?')` substitutes the question mark for a failed parse.
    // Why:      The wait asks the same question until the process shows `Z`, so it is written once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stateOf = (): string => { try { return readStat(statePath) } catch { return '?' } }
    // ```
    let state_of = || -> char {
        let text: String = fs::read_to_string(&stat_path).unwrap_or_default();
        return parse_stat(zombie_pid, &text)
            .map(|found| {
                return found.1;
            })
            .unwrap_or('?');
    };
    assert!(
        wait_up_to(PLANT_BOUND, &|| {
            return state_of() == 'Z';
        }),
        "the process to adopt was not a zombie in time"
    );
    // The property count is three (`PIDs`, `Description`, `CollectMode`), the signature is the manager's own
    // (`busctl introspect org.freedesktop.systemd1 /org/freedesktop/systemd1`).
    let adopted = Command::new("busctl")
        .args([
            "--user",
            "call",
            "org.freedesktop.systemd1",
            "/org/freedesktop/systemd1",
            "org.freedesktop.systemd1.Manager",
            "StartTransientUnit",
            "ssa(sv)a(sa(sv))",
            &unit,
            "fail",
            "3",
            "PIDs",
            "au",
            "1",
            &zombie_pid.to_string(),
            "Description",
            "s",
            "cargo-shadow test",
            "CollectMode",
            "s",
            "inactive-or-failed",
            // The empty auxiliary-units array of the signature (its last argument).
            "0",
        ])
        .output()
        .unwrap_or_else(|error| {
            not_run(&format!("busctl could not be started ({error})"));
        });
    if !adopted.status.success() {
        not_run(&format!(
            "the manager refused the adoption ({}; {})",
            adopted.status,
            String::from_utf8_lossy(&adopted.stderr).trim()
        ));
    }
    let path: PathBuf = route.slice_dir.join(&unit);
    // Keep the guard alive even when the manager cannot supply the test state.
    let planted = PlantedScope {
        unit,
        path,
        zombie,
    };
    if wait_up_to(PLANT_BOUND, &|| {
        return show_property(&planted.unit, "ActiveState") == "active"
            && populated(&planted.path) == "populated 0";
    }) {
        return planted;
    }
    // What:
    // systemd can accept the D-Bus request and refuse the start job later.
    // Why:
    // In systemd 262.3 scope_enter_running checks for an empty group after
    // attachment. Only a collected unit with its group gone and its zombie
    // still present proves that this test never reached the retirement code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (collected && !groupExists && stillZombie) unavailable();
    // else fail();
    // ```
    let active = show_property(&planted.unit, "ActiveState");
    let loaded = show_property(&planted.unit, "LoadState");
    if active == "inactive"
        && loaded == "not-found"
        && matches!(planted.path.try_exists(), Ok(false))
        && state_of() == 'Z'
    {
        not_run("the manager collected the empty scope while the zombie was still present");
    }
    panic!(
        "the planted unit did not become an active empty scope (state {active}, load {loaded}, {})",
        populated(&planted.path)
    );
}

/// The issue's first control:
/// a unit the manager left active with an empty control group that no process was ever counted in is stopped by the retire step,
/// and the manager then reports it `not-found` (collected).
/// The kernel's `pids.peak` of the planted group is 0,
/// which is what the step reads to know the manager was never told this group emptied.
#[test]
fn a_scope_that_never_held_a_process_is_retired() {
    let route: Route = delegated_route();
    let planted = plant_loaded_empty_scope(&route);
    let group: ControlGroup = group_of(&route, &planted.unit);
    assert_eq!(
        show_property(&planted.unit, "LoadState"),
        "loaded",
        "the planted unit should be loaded before the retire"
    );
    assert_eq!(
        pids_peak(&planted.path),
        "0",
        "the planted group must have held no process, or it is not the leftover this step exists for"
    );

    let word: Option<String> = retire(&group, &route.systemctl, RETIRE_BOUND);

    assert_eq!(word, None, "a retired unit is not a warning");
    assert!(
        wait_up_to(PLANT_BOUND, &|| {
            return show_property(&planted.unit, "LoadState") == "not-found";
        }),
        "the retire left the unit loaded as {}",
        show_property(&planted.unit, "LoadState")
    );
}

/// A second control:
/// a scope whose program really ran is left to the manager,
/// which ends the unit on the empty change the kernel sent it,
/// so the step asks the manager nothing.
#[test]
fn a_scope_that_held_a_process_is_left_to_the_manager() {
    this_test_needs_a_delegated_scope();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    let scope = start_in_scope(Command::new("sh").args(["-c", "sleep 0.1"]));
    let unit: String = scope.group.unit();
    assert!(
        wait_up_to(EMPTY_BOUND, &|| {
            return scope
                .group
                .populated()
                .map(|populated| {
                    return !populated;
                })
                .unwrap_or(true);
        }),
        "the scope did not become empty"
    );
    assert_ne!(
        pids_peak(scope.group.directory()),
        "0",
        "the scope held a process, so the manager was told it emptied"
    );

    let word: Option<String> = retire(&scope.group, &systemctl, RETIRE_BOUND);

    assert_eq!(
        word, None,
        "nothing is said about a unit left to the manager"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager about a unit the manager was already told about"
    );
    assert!(
        wait_up_to(EMPTY_BOUND, &|| {
            return show_property(&unit, "LoadState") == "not-found";
        }),
        "the manager did not collect {}: it reads {}",
        unit,
        show_property(&unit, "LoadState")
    );
}

/// A third control:
/// a scope that still holds a member keeps its unit,
/// and the run says why.
#[test]
fn a_scope_that_holds_a_member_keeps_its_unit_and_the_run_says_so() {
    this_test_needs_a_delegated_scope();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    let scope = start_in_scope(Command::new("sleep").arg("30"));
    let unit: String = scope.group.unit();

    let word: Option<String> = retire(&scope.group, &systemctl, RETIRE_BOUND);

    let said: String = word.expect("a unit left loaded is reported");
    assert!(said.contains(&unit), "{said}");
    assert!(
        said.contains("the kernel's `populated 1` line was read"),
        "the sentence does not say what was read about the members: {said}"
    );
    assert!(
        said.contains("was left loaded"),
        "the unit is certainly loaded with a member in it, and the run does not say so: {said}"
    );
    assert!(
        said.contains("so this step asked for no stop"),
        "the sentence does not say that this look asked for no stop: {said}"
    );
    assert!(
        !said.contains("stop this step makes") && !said.contains("killed by that stop"),
        "the sentence describes a stop this branch never makes: {said}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager to stop a scope that holds a member"
    );
    assert_eq!(
        show_property(&unit, "ActiveState"),
        "active",
        "the unit of a scope with a member must stay loaded"
    );
}

/// The control of the two steps that decide one absence (issue 6804):
/// the stop of a run's containment answers the check of this process's view through a switch of its own,
/// and the run's last look through another,
/// so neither step can spend the other's and a control that stages an unreadable view gets the same answer whichever step
/// reads it first.
/// Why this is a control of its own:
/// the two steps ask one check,
/// and before this control's fix the switch the look's warning was planted with was spent by the stop of the containment
/// that ran before it:
/// the run was then refused by its own stop,
/// its warning was never written,
/// and the control that judges that warning read whichever of the two states the machine's own schedule had left
/// (the two failures of issue 6804).
/// What each step answers here:
/// the stop refuses,
/// because a scope it cannot show gone may still hold a writer,
/// and the look warns that the unit may be left loaded.
#[test]
fn the_stop_of_a_run_and_the_look_after_it_answer_the_view_through_switches_of_their_own() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    let group: ControlGroup = an_absent_group(&route, "cargo-shadow-test-two-switches");
    arm(Point::AbsenceUnverifiable);
    arm_absence_in_the_look_unverifiable();

    // What:     `group.stop(QUIESCE_BOUND)` is the stop of a run's containment: it kills what the scope holds and waits for the
    //           kernel's own proof that nothing is left.
    // Why:      This is the step whose answer the look's warning must not depend on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = group.stop(QUIESCE_BOUND)
    // assert(!stopped.ok, 'a scope the process cannot show gone was shown gone')
    // ```
    let stopped = group.stop(crate::bounded_run::QUIESCE_BOUND);
    assert!(
        stopped.is_err(),
        "the stop answered a scope it could not show gone, where the check of this process's view failed: {}",
        stopped.map_or_else(
            |reason| {
                return format!("it answered {reason}");
            },
            |_report| {
                return "it answered an empty report".to_string();
            }
        )
    );
    assert!(
        !crate::failpoints::fires(Point::AbsenceUnverifiable),
        "the stop never asked the check of this process's view, so this control shows nothing about it"
    );

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert!(
        !fires_absence_in_the_look_unverifiable(),
        "the look never asked the check of this process's view, so the stop had answered the look's own switch"
    );
    let said: String = word.expect("a unit the look could not show empty is reported");
    assert!(
        said.contains(MAY_BE_LEFT_LOADED),
        "the warning about {} does not say the unit may be left loaded: {said}",
        group.unit()
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager to stop a unit whose emptiness it had not shown"
    );
}

/// A fourth control:
/// an absence that cannot be verified is not read as emptiness,
/// so the unit is kept and the run says so.
/// The absence is planted (a failpoint) because no run can make this process see another cgroup view.
#[test]
fn an_absence_that_cannot_be_verified_keeps_the_unit_and_the_run_says_so() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    let absent: String = format!("cargo-shadow-test-{}-absent.scope", std::process::id());
    let group: ControlGroup = group_of(&route, &absent);
    arm_absence_in_the_look_unverifiable();

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert!(
        !fires_absence_in_the_look_unverifiable(),
        "the look never asked the check of the scope's absence"
    );
    let said: String = word.expect("a unit kept because its absence was not shown is reported");
    assert!(said.contains(&absent), "{said}");
    assert!(
        said.contains("absence could not be read as emptiness"),
        "{said}"
    );
    assert!(
        said.contains("may be left loaded"),
        "the unit was never read as loaded, so the run must not say that it was: {said}"
    );
    // Nothing was read about this group's members: the `populated` read itself is the read that found the absence.
    assert!(
        said.contains("so it is not shown that no member is left"),
        "the warning does not say that nothing was read about the members: {said}"
    );
    assert!(
        !said.contains("`populated 0` line was read for it"),
        "the warning says an emptiness was read, where the read that failed is the one about the members: {said}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager to stop a unit whose emptiness it had not shown"
    );
}

/// A fifth control:
/// a scope whose `populated` line cannot be read is reported,
/// and its unit is kept:
/// nothing was shown about its members.
#[test]
fn a_populated_read_that_fails_is_reported() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    // A path that is a file, not a group directory: its `cgroup.events` cannot be read, and the error is neither a missing
    // group nor a removed one.
    let not_a_group: PathBuf = directory.path().join("not-a-group");
    fs::write(&not_a_group, "").expect("write the file the look is pointed at");
    let absent: String = format!("cargo-shadow-test-{}-unreadable.scope", std::process::id());
    let mut group: ControlGroup = group_of(&route, &absent);
    group.directory = not_a_group;

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    let said: String = word.expect("a scope that cannot be read is reported");
    assert!(
        said.contains("`populated` line could not be read"),
        "{said}"
    );
    assert!(
        said.contains("may be left loaded"),
        "nothing was read about the unit, so the run must not say that it was left loaded: {said}"
    );
    // What:     the tail is the half of the sentence this arm decides, so the control reads it too.
    // Why:      A failed read is the one arm that read nothing about the members; an edit that let it say an emptiness had
    //           been read would print a sentence about a line that was never read, and no other control looks at that word.
    assert!(
        said.contains(", so it is not shown that no member is left"),
        "the warning does not say that nothing was read about the members: {said}"
    );
    assert!(
        !said.contains("`populated 0` line was read for it"),
        "the warning says an emptiness was read, where the read that failed is the one about the members: {said}"
    );
    assert_eq!(calls(&log), "", "an unreadable scope is not stopped");
}

/// A sixth control:
/// the one question the step asks is bounded,
/// and the program it killed is reaped before the answer is built.
/// The `systemctl` here is a stand-in that never answers and not a real one;
/// no claim about a real manager rests on it.
#[test]
fn the_one_question_is_bounded_and_its_killed_program_is_reaped() {
    let directory = crate::test_scratch::scratch();
    let stand_in: PathBuf = directory.path().join("silent-systemctl");
    let pid_file: PathBuf = directory.path().join("pid");
    let fifo: PathBuf = directory.path().join("a-line-it-never-reads");
    let finished: PathBuf = directory.path().join("the-manager-ended-by-itself");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo")
            .success(),
        "mkfifo {fifo:?}"
    );
    // The stand-in waits inside bash without starting a child; `finished` appears only if its shell was waited for instead of killed at the bound.
    fs::write(
        &stand_in,
        format!(
            "#!/bin/bash\necho $$ > '{pid}'\nexec 3<> '{fifo}'\nread -r -t 5 -u 3 line\n: > '{finished}'\n",
            pid = pid_file.display(),
            fifo = fifo.display(),
            finished = finished.display(),
        ),
    )
    .expect("write the stand-in");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("make it executable");
    let bound: Duration = Duration::from_millis(200);
    let began: Instant = Instant::now();

    let refused: String = retire_unit(
        &stand_in.display().to_string(),
        "cargo-shadow-test-silent.scope",
        bound,
    )
    .expect_err("a request that does not answer is a warning");

    let elapsed: Duration = began.elapsed();
    assert!(
        elapsed >= bound,
        "the question answered after {elapsed:?}, before its bound of {bound:?}"
    );
    assert!(
        !finished.exists(),
        "the question waited for the silent manager to end by itself: {finished:?} appeared"
    );
    assert!(
        refused.contains("--no-ask-password"),
        "the warning does not name the command that ran: {refused}"
    );
    assert_eq!(
        refused.matches(&stand_in.display().to_string()).count(),
        1,
        "the warning names the command and then the program again: {refused}"
    );
    assert!(
        !refused.contains("could not be reaped"),
        "the killed stand-in was reaped, so the warning must not say otherwise: {refused}"
    );
    let pid: String = fs::read_to_string(&pid_file)
        .expect("the stand-in recorded its process id")
        .trim()
        .to_string();
    assert!(
        !PathBuf::from(format!("/proc/{pid}")).exists(),
        "the killed stand-in ({pid}) is still a process of this account, so it was not reaped"
    );
}

/// A seventh control:
/// a manager that refuses the stop is reported with the command that ran,
/// so the warning a person reads names the unit and can be pasted to see the same refusal.
/// The `systemctl` here is a stand-in that answers no program's real output;
/// no claim about a real manager rests on it.
#[test]
fn a_retire_the_manager_refuses_is_reported_with_the_command_that_ran() {
    let directory = crate::test_scratch::scratch();
    let stand_in: PathBuf = directory.path().join("refusing-systemctl");
    fs::write(
        &stand_in,
        "#!/bin/sh\necho 'the stand-in refuses' >&2\nexit 1\n",
    )
    .expect("write the stand-in");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("make it executable");
    let reason: String = retire_unit(
        &stand_in.display().to_string(),
        "cargo-shadow-test-x.scope",
        RETIRE_BOUND,
    )
    .expect_err("a refused retire is reported");
    assert!(reason.contains("cargo-shadow-test-x.scope"), "{reason}");
    assert!(
        reason.contains("--user --no-ask-password stop cargo-shadow-test-x.scope"),
        "the warning does not name the command that ran: {reason}"
    );
    assert!(reason.contains("the stand-in refuses"), "{reason}");
}

/// An eighth control:
/// a unit the manager already collected is not a refusal,
/// because the stop of a unit it does not load answers exit status 5.
#[test]
fn retiring_a_unit_the_manager_already_collected_is_not_a_refusal() {
    let route: Route = delegated_route();
    let absent: String = format!("cargo-shadow-test-{}-absent.scope", std::process::id());
    assert_eq!(show_property(&absent, "LoadState"), "not-found");
    retire_unit(&route.systemctl, &absent, RETIRE_BOUND).expect("an absent unit is not a refusal");
}

/// The issue's last control:
/// a recovery that meets a loaded unit whose control group is empty reads the scope as `Gone`,
/// because it asks the kernel's `populated` line and not the manager's active state.
#[test]
fn a_recovery_reads_a_loaded_empty_scope_as_gone() {
    let route: Route = delegated_route();
    let planted = plant_loaded_empty_scope(&route);
    let record: Record = Record::Scope {
        namespace: namespace_id().expect("this cgroup namespace"),
        parent_view: view_of(&route.slice_dir).expect("the slice's view"),
        path: planted.path.clone(),
    };
    let Record::Scope {
        namespace,
        parent_view,
        path,
    } = record
    else {
        panic!("the record of a scope was read as another kind");
    };

    let verdict: Membership = query(namespace, parent_view, &path);

    assert_eq!(
        show_property(&planted.unit, "ActiveState"),
        "active",
        "the unit should still be active while the recovery reads it"
    );
    assert_eq!(
        verdict,
        Membership::Gone,
        "a loaded but empty scope is gone for a recovery"
    );
}

/// What:
/// `fn answering_systemctl(directory: &Path) -> (String, PathBuf)` writes a program that appends its arguments to a log and
/// answers success,
/// and answers the program and the log.
/// Why:
/// The one question the step asks is a program start,
/// so a control that reads whether it was asked reads the log,
/// and this stand-in answers like a manager that ran the stop job,
/// which keeps the step's answer free of a warning.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answeringSystemctl(dir: string): [string, string]
/// ```
fn answering_systemctl(directory: &Path) -> (String, PathBuf) {
    let program: PathBuf = directory.join("answering-systemctl");
    let log: PathBuf = directory.join("answering-systemctl-calls");
    // The stand-in's script: log one line per call and answer that the request was carried out.
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexit 0\n",
        log = log.display()
    );
    fs::write(&program, text).expect("write the stand-in");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make it executable");
    return (program.display().to_string(), log);
}

/// What:
/// `fn fixture_group(route: &Route, directory: &Path, name: &str, events: &str, peak: Option<&str>) -> ControlGroup` writes a
/// directory holding the files the gate reads,
/// with the contents the control names,
/// and answers the scope pointed at it.
/// Why:
/// The gate is three reads of one directory,
/// and a real scope always holds a process and always has a `pids.peak` on this host,
/// so the states a kernel can present (a member,
/// a group that held nothing,
/// no `pids.peak` at all,
/// a read that failed) are made where nothing can change them between the reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureGroup(route: Route, dir: string, name: string, events: string, peak?: string): ControlGroup
/// ```
fn fixture_group(
    route: &Route,
    directory: &Path,
    name: &str,
    events: &str,
    peak: Option<&str>,
) -> ControlGroup {
    fs::create_dir_all(directory).expect("make the fixture's group directory");
    fs::write(directory.join("cgroup.events"), events).expect("write the kernel's populated line");
    // What:     `if let Some(text) = peak` runs the write only for a fixture that has a `pids.peak`; `None` leaves the file out.
    // Why:      A group without the file is the state on a kernel before 6.1, and it is one of the states under test.
    if let Some(text) = peak {
        fs::write(directory.join("pids.peak"), text).expect("write the kernel's peak");
    }
    return ControlGroup {
        name: name.to_string(),
        directory: directory.to_path_buf(),
        parent: route.slice_dir.clone(),
        parent_view: view_of(&route.slice_dir).expect("the slice's view"),
        namespace: namespace_id().expect("this cgroup namespace"),
    };
}

/// What:
/// `fn an_absent_group(route: &Route, name: &str) -> ControlGroup` is the scope whose directory the manager removed.
/// Why:
/// A group that is gone is read through the error the read answers,
/// and the absence check needs the parent it was planned in,
/// so the fixture lends the real slice and no directory of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anAbsentGroup(route: Route, name: string): ControlGroup
/// ```
fn an_absent_group(
    route: &Route,
    name: &str,
) -> ControlGroup {
    let unit: String = format!("{name}.scope");
    return ControlGroup {
        name: name.to_string(),
        directory: route.slice_dir.join(unit),
        parent: route.slice_dir.clone(),
        parent_view: view_of(&route.slice_dir).expect("the slice's view"),
        namespace: namespace_id().expect("this cgroup namespace"),
    };
}

/// The control of the kernel that has no `pids.peak` (before Linux 6.1):
/// a group that is there with no such file says nothing about a process having been counted in it,
/// so the step asks the manager once,
/// and that question is the whole cost on such a host.
#[test]
fn a_group_without_a_pids_peak_file_is_asked_about_once() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(directory.path());
    let group: ControlGroup = fixture_group(
        &route,
        &directory.path().join("peakless"),
        "cargo-shadow-test-peakless",
        "populated 0\nfrozen 0\n",
        None,
    );

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert_eq!(
        word, None,
        "a question the manager answers is not a warning"
    );
    assert_eq!(
        calls(&log),
        format!("--user --no-ask-password stop {}\n", group.unit()),
        "the step did not ask the manager about a group it cannot tell from the stuck scope"
    );
}

/// The control of the order of the gate's two reads:
/// a group that still holds a member keeps its unit,
/// whatever `pids.peak` says or fails to say,
/// and the run asks nothing.
/// A gate that read the peak first would ask about both of these,
/// and the stop would kill the member.
#[test]
fn a_member_is_read_before_the_peak_and_its_unit_is_kept() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(directory.path());
    let fixtures: [(&str, Option<&str>); 2] = [("a peak of 0", Some("0")), ("no peak file", None)];

    for (what, peak) in fixtures {
        let name: String = format!("cargo-shadow-test-member-{}", peak.unwrap_or("none"));
        let group: ControlGroup = fixture_group(
            &route,
            &directory.path().join(&name),
            &name,
            "populated 1\nfrozen 0\n",
            peak,
        );

        let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

        let said: String = word.unwrap_or_else(|| {
            return format!("the run said nothing about the member it read ({what})");
        });
        assert!(
            said.contains("the kernel's `populated 1` line was read"),
            "{what}: {said}"
        );
        assert_eq!(
            calls(&log),
            "",
            "{what}: the step asked the manager to stop a scope whose member it had read"
        );
    }
}

/// The control of a group the manager collected:
/// its directory is gone and the absence is verified,
/// so the unit is the manager's to free and the step asks nothing.
/// A `Collected` answer that asked would spend a program start on every run whose scope the manager took first.
#[test]
fn a_group_whose_directory_is_gone_is_not_asked_about() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(directory.path());
    let group: ControlGroup = an_absent_group(&route, "cargo-shadow-test-collected");
    assert!(
        !group.directory().exists(),
        "the fixture's group directory has to be gone for this control"
    );

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert_eq!(word, None, "a collected unit is not a warning");
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager about a unit the manager had already collected"
    );
}

/// The control of the decision a peak read's failure asks for:
/// a file that is not there in a directory that is is a kernel without the file,
/// which needs the question,
/// a directory that went away is a collected group,
/// which needs none,
/// and a group the kernel is removing is the kernel's own statement that the group is being taken apart,
/// which the sweep reads as a group that needs nothing either.
/// The race the third case comes from cannot be staged from outside,
/// so the decision is driven the way the refusal's decision is.
#[test]
fn a_peak_read_failure_tells_a_missing_file_from_a_group_that_went_away() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let there: ControlGroup = fixture_group(
        &route,
        &directory.path().join("there"),
        "cargo-shadow-test-peak-missing",
        "populated 0\nfrozen 0\n",
        None,
    );
    let gone: ControlGroup = an_absent_group(&route, "cargo-shadow-test-peak-gone");
    // The error a read answers for a file that is not there, which is also the error a group that went away answers.
    let no_entry: io::Error = io::Error::from_raw_os_error(rustix::io::Errno::NOENT.raw_os_error());

    let answered: Option<Emptiness> = group_gone_at_the_peak(&there, &no_entry);
    assert!(
        answered.is_none(),
        "a directory that is there was read as a group that went away, and its unit would be left loaded in silence"
    );
    let absent_answer: Option<Emptiness> = group_gone_at_the_peak(&gone, &no_entry);
    assert!(
        matches!(absent_answer, Some(Emptiness::Collected)),
        "a group whose directory went away was not read as collected: {absent_answer:?}"
    );
    // A failure that says nothing about the group's directory is a group that may still have a member, so it is not an absence.
    let refused: io::Error = io::Error::from_raw_os_error(rustix::io::Errno::PERM.raw_os_error());
    let refused_answer: Option<Emptiness> = group_gone_at_the_peak(&gone, &refused);
    assert!(
        refused_answer.is_none(),
        "a read failure that is not an absence was read as a collected group: {refused_answer:?}"
    );
    // What:     `theKernelIsRemovingTheGroup(there, noDevice)` is the row where the group's own file answers the error a
    //           kernel taking a group apart answers, with the directory still there.
    // Why:      The kernel answered about the group and not about a name, so the answer is `Drain`: the unit is the manager's
    //           to free and the look says nothing (issue 6804).
    let no_device: io::Error =
        io::Error::from_raw_os_error(rustix::io::Errno::NODEV.raw_os_error());
    let removing_answer: Option<Emptiness> = group_gone_at_the_peak(&there, &no_device);
    assert!(
        matches!(removing_answer, Some(Emptiness::Drain)),
        "a group the kernel is removing was not read as the kernel removing it: {removing_answer:?}"
    );
}

/// The control of the arm that reads a failed `pids.peak` as a collected group,
/// driven through `retire`:
/// a group whose directory went away between the look's two reads keeps its unit and asks nothing,
/// and a `populated` read that answers the error a removed group's file answers is read the same way.
/// Neither window can be held open from outside:
/// the manager removes a group the moment its last member leaves,
/// and a path that is gone answers `ENOENT` before a file in it is opened,
/// so a test build answers for the two reads.
/// The request is the guard:
/// a look that read such a failure as a group that never held a process asks the manager once,
/// and the log says so.
#[test]
fn the_look_reads_a_group_that_goes_away_between_its_reads_as_collected() {
    let route: Route = delegated_route();
    // The peak arm: `populated 0` was read, and then the group's directory went away.
    let vanishing = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(vanishing.path());
    let group: ControlGroup = fixture_group(
        &route,
        &vanishing.path().join("vanishing"),
        "cargo-shadow-test-vanishing",
        "populated 0\nfrozen 0\n",
        Some("0"),
    );
    arm_peak_read_sees_the_gone_group();
    arm_directory_check_sees_the_gone_group();

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    let reached_peak: bool = !fires_peak_read_sees_the_gone_group();
    let reached_check: bool = !fires_directory_check_sees_the_gone_group();
    assert!(
        reached_peak,
        "the peak read never answered the armed failure, so this control shows nothing about the arm that reads it"
    );
    assert!(
        reached_check,
        "the directory check after the peak read was never reached"
    );
    assert_eq!(
        word, None,
        "a group that went away between the two reads is a unit the manager collected, and the run says nothing about it"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager about a unit the manager had already collected"
    );

    // The first read: the group's own `cgroup.events` answered the error a removed group's file answers.
    let removed = crate::test_scratch::scratch();
    let (removed_systemctl, removed_log) = answering_systemctl(removed.path());
    let removed_group: ControlGroup = an_absent_group(&route, "cargo-shadow-test-removed-file");
    arm_populated_read_sees_the_gone_group();

    let removed_word: Option<String> = retire(&removed_group, &removed_systemctl, RETIRE_BOUND);

    assert!(
        !fires_populated_read_sees_the_gone_group(),
        "the `populated` read never answered the armed failure"
    );
    assert_eq!(
        removed_word, None,
        "`ENODEV` is one of the two errors a removed group answers, so the run says nothing about its unit"
    );
    assert_eq!(
        calls(&removed_log),
        "",
        "the step asked the manager about a unit whose `populated` read said the group is gone"
    );
}

/// The control of the warning a unit kept for an unverifiable absence carries on the peak arm:
/// the look read `populated 0` before the group's directory went away,
/// so the warning may not say that nothing was read about the members.
/// The absence is planted (a failpoint) because no run can make this process see another cgroup view.
#[test]
fn a_unit_kept_after_an_emptiness_was_read_says_what_the_look_read() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    let group: ControlGroup = fixture_group(
        &route,
        &directory.path().join("vanishing"),
        "cargo-shadow-test-vanishing-unproven",
        "populated 0\nfrozen 0\n",
        Some("0"),
    );
    arm_peak_read_sees_the_gone_group();
    arm_directory_check_sees_the_gone_group();
    arm_absence_in_the_look_unverifiable();

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert!(
        !fires_peak_read_sees_the_gone_group()
            && !fires_directory_check_sees_the_gone_group()
            && !fires_absence_in_the_look_unverifiable(),
        "the look did not walk the peak arm and its absence check, so this control shows nothing"
    );
    let said: String = word.expect("a unit kept because its absence was not shown is reported");
    assert!(said.contains("may be left loaded"), "{said}");
    assert!(
        said.contains("`populated 0` line was read for it"),
        "the warning does not say that an emptiness was read before the directory went away: {said}"
    );
    assert!(
        !said.contains("so it is not shown that no member is left"),
        "the warning denies the emptiness the same look read: {said}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager to stop a unit whose emptiness it had not shown"
    );
}

/// The control of the `ENOENT` half of the absence check:
/// a group's directory that is there without a `cgroup.events` in it answers `ENOENT`,
/// and a name that is not there is not the group's absence,
/// so the run says what it could not read rather than report a collected unit in silence.
/// This host's kernel is not shown to make that state for a group being created:
/// 3090 reads raced against 300 creations never answered `ENOENT` while the directory was there,
/// and every first sight of a new directory held `cgroup.events` in it.
/// The row the same check is live for is the peak read,
/// where a group whose parent does not enable the pids controller has no `pids.peak` at all
/// (`a_group_without_a_pids_peak_file_is_asked_about_once`),
/// so this control holds the answer for a state a kernel could present and this one is not seen to.
#[test]
fn a_directory_that_is_there_without_a_populated_line_is_not_read_as_collected() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(directory.path());
    let group: ControlGroup = fixture_group(
        &route,
        &directory.path().join("half-made"),
        "cargo-shadow-test-half-made",
        "populated 0\nfrozen 0\n",
        Some("0"),
    );
    fs::remove_file(group.directory().join("cgroup.events"))
        .expect("take the populated line out of the directory");

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    let said: String =
        word.expect("a group whose directory is there and whose members were not read is reported");
    assert!(
        said.contains("may be left loaded"),
        "the unit was never read as loaded, so the run must not say that it was: {said}"
    );
    assert!(
        said.contains("`populated` line could not be read"),
        "the warning does not say what could not be read: {said}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager about a group whose directory is there"
    );
}

/// The control of the one moment this host's kernel is measured to answer `ENODEV` for the `populated` read:
/// the group's own file was opened before the kernel took the group away and read after it,
/// and the group's directory is still there when the read is answered.
/// Measured on 2026-11-27:
/// 300 removals raced by this step's own read answered `ENODEV` 24 times,
/// and a directory check right after each of them found the directory there in 20.
/// The kernel removes a group only when it holds no task,
/// so the unit is the manager's to free:
/// the look says nothing and asks nothing.
#[test]
fn a_group_the_kernel_is_removing_is_read_as_collected() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(directory.path());
    let group: ControlGroup = fixture_group(
        &route,
        &directory.path().join("being-removed"),
        "cargo-shadow-test-being-removed",
        "populated 0\nfrozen 0\n",
        Some("0"),
    );
    assert!(
        group.directory().is_dir(),
        "the directory has to be there for the row this control stands for"
    );
    arm_populated_read_sees_the_gone_group();

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert!(
        !fires_populated_read_sees_the_gone_group(),
        "the `populated` read never answered the armed failure, so this control shows nothing"
    );
    assert_eq!(
        word, None,
        "a group the kernel is removing is a unit the manager is freeing, and the run says nothing about it: {word:?}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager about a unit the manager is already freeing"
    );
}

/// The control of the planted empty line (issue 6804):
/// the look's first read answers the kernel's `populated 0` line without reading the group,
/// and the peak read then loses the group,
/// so the warning says an empty line was read before the group's directory went away,
/// even though the manager had already removed the group when the look began.
/// Why the plant exists:
/// the manager removes the control group of a scope whose program has ended within a few milliseconds of that end
/// (measured on this host on 2026-12-01:
/// 1 of 20 groups had gone 4 ms after the program's exit,
/// 6 of 20 at 8 ms and 19 of 20 at 10 ms),
/// so a fixture that read the real group would judge the manager's timing and not the look's warning;
/// the plant answers the line the look would have read in the state the warning is about,
/// which is a group that was there and empty a moment before the peak read.
#[test]
fn a_planted_empty_line_is_the_emptiness_a_warning_about_a_group_that_went_away_reports() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = recording_systemctl(directory.path());
    // A scope whose directory is not there at all: the look's own `populated` read would answer the absence.
    let group: ControlGroup = an_absent_group(&route, "cargo-shadow-test-planted-empty-line");
    arm_populated_read_sees_an_empty_group();
    arm_peak_read_sees_the_gone_group();
    arm_directory_check_sees_the_gone_group();
    arm_absence_in_the_look_unverifiable();

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert!(
        !fires_populated_read_sees_an_empty_group(),
        "the look's `populated` read never answered the armed empty line, so this control shows nothing"
    );
    assert!(
        claimed(&word, AN_EMPTY_LINE_WAS_READ_THEN),
        "the warning does not say that an empty line was read before the group's directory went away: {word:?}"
    );
    assert!(
        !claimed(&word, NO_MEMBER_IS_SHOWN_LEFT),
        "the warning denies the emptiness the planted read gave: {word:?}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager to stop a unit whose emptiness it had not shown"
    );
}

/// What:
/// `fn claimed(word: &Option<String>, sentence: &str) -> bool` says whether the warning the look answered holds one of the
/// sentences a control judges.
/// Why:
/// `Option::is_some_and` takes the sentence by path instead of the closure each assertion would otherwise write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimed(word: string | undefined, sentence: string): boolean
/// ```
fn claimed(
    word: &Option<String>,
    sentence: &str,
) -> bool {
    return word.as_deref().is_some_and(|said| {
        return said.contains(sentence);
    });
}

/// The control of the `ENODEV` row where this process cannot verify an absence at all (issue 6804):
/// the `populated` read answers the error a group the kernel is removing answers,
/// and the check that the slice is seen as it was planned would fail,
/// and the look still says nothing and asks nothing.
/// Why the view cannot decide this row:
/// `ENODEV` is the kernel taking a group's own files away,
/// which it does only for a group that holds no task,
/// so the fact is about the group and not about the path this process sees;
/// the empty line was read before it,
/// and the unit is the manager's to free either way.
/// What this control held before:
/// the run kept the unit and warned that it "may be left loaded" with the group's directory possibly still there,
/// which told a person to look for a leftover of a unit the manager was freeing (issue 6804).
/// Why it exists:
/// `a_group_the_kernel_is_removing_is_read_as_collected` builds a group whose absence verifies,
/// so an edit that asked the view first would leave that one green and this one red.
/// The unreadable view is planted (a failpoint) because no run can make this process see another cgroup view.
#[test]
fn a_group_the_kernel_is_removing_is_read_without_the_view_where_the_view_cannot_be_confirmed() {
    let route: Route = delegated_route();
    let directory = crate::test_scratch::scratch();
    let (systemctl, log) = answering_systemctl(directory.path());
    let group: ControlGroup = fixture_group(
        &route,
        &directory.path().join("being-removed-unverified"),
        "cargo-shadow-test-being-removed-unverified",
        "populated 0\nfrozen 0\n",
        Some("0"),
    );
    arm_populated_read_sees_the_gone_group();
    arm_absence_in_the_look_unverifiable();

    let word: Option<String> = retire(&group, &systemctl, RETIRE_BOUND);

    assert!(
        !fires_populated_read_sees_the_gone_group(),
        "the `populated` read never answered the armed failure, so this control shows nothing"
    );
    // What:     `fires_absence_in_the_look_unverifiable()` answers whether the check of this process's view of the slice was
    //           reached at all; it disarms the plant as it asks.
    // Why:      The row this control stands for is that the kernel's own statement about the group is enough, so a look that
    //           asked the view would answer with a warning and would take the wrong answer here.
    assert!(
        fires_absence_in_the_look_unverifiable(),
        "the look asked this process's view of the slice about a group the kernel had already taken apart, and a read that says the kernel is removing the group was taken for a collection the view had to confirm"
    );
    assert_eq!(
        word, None,
        "a group the kernel is removing is a group whose last task left it, so the unit is the manager's to free and the run says nothing about it: {word:?}"
    );
    assert_eq!(
        calls(&log),
        "",
        "the step asked the manager to stop a unit the kernel had already emptied"
    );
}

/// The control of the two errors that say a group is gone:
/// a removed group's directory answers `ENOENT` and its files answer `ENODEV`,
/// and both are the group being gone rather than a group that may still have a member.
#[test]
fn a_removed_group_reads_as_gone_with_either_error() {
    let no_entry: io::Error = io::Error::from_raw_os_error(rustix::io::Errno::NOENT.raw_os_error());
    let no_device: io::Error =
        io::Error::from_raw_os_error(rustix::io::Errno::NODEV.raw_os_error());
    let refused: io::Error = io::Error::from_raw_os_error(rustix::io::Errno::PERM.raw_os_error());

    assert!(
        is_the_group_being_gone(&no_entry),
        "a group whose directory is gone was not read as gone"
    );
    assert!(
        is_the_group_being_gone(&no_device),
        "a removed group's file was not read as the group being gone, so its unit would be left loaded in silence"
    );
    assert!(
        !is_the_group_being_gone(&refused),
        "a refused read was read as a group that is gone"
    );
}

/// The bound the release promises a run spends on a manager that never answers,
/// in seconds.
/// The measurement beside `RETIRE_BOUND` rests on it:
/// five seconds only ends a manager that does not answer,
/// so a bound that grew past it would spend the run's time on a manager that is not answering.
const PROMISED_BOUND: Duration = Duration::from_secs(5);

/// The control of the bound the one question keeps:
/// a manager that never answers costs the bound the promise names,
/// not one raised to some other value.
/// The wall clock is what the control reads,
/// because the constant alone would agree with itself.
/// The `systemctl` here is a stand-in that never answers and not a real one;
/// no claim about a real manager rests on it.
#[test]
fn the_question_keeps_the_bound_it_promises() {
    assert!(
        RETIRE_BOUND <= PROMISED_BOUND,
        "the question's bound grew to {RETIRE_BOUND:?}, past the {PROMISED_BOUND:?} the release promises"
    );
    let directory = crate::test_scratch::scratch();
    let stand_in: PathBuf = directory.path().join("never-answering-systemctl");
    let fifo: PathBuf = directory.path().join("a-line-it-never-reads");
    let finished: PathBuf = directory.path().join("the-manager-ended-by-itself");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo")
            .success(),
        "mkfifo {fifo:?}"
    );
    // The stand-in waits inside bash without starting a child; `finished` appears only if its shell was waited for instead of killed at the bound.
    fs::write(
        &stand_in,
        format!(
            "#!/bin/bash\nexec 3<> '{fifo}'\nread -r -t 20 -u 3 line\n: > '{finished}'\n",
            fifo = fifo.display(),
            finished = finished.display(),
        ),
    )
    .expect("write the stand-in");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("make it executable");

    let began: Instant = Instant::now();
    let reason: String = retire_unit(
        &stand_in.display().to_string(),
        "cargo-shadow-test-bound.scope",
        RETIRE_BOUND,
    )
    .expect_err("a manager that never answers is a warning");
    let elapsed: Duration = began.elapsed();

    assert!(
        elapsed >= RETIRE_BOUND,
        "the question answered after {elapsed:?}, before the bound of {RETIRE_BOUND:?} it was given"
    );
    assert!(
        !finished.exists(),
        "the question waited for the silent manager to end by itself: {finished:?} appeared"
    );
    assert!(
        reason.contains(&format!("did not answer within {RETIRE_BOUND:?}")),
        "the warning does not name the bound the question was given: {reason}"
    );
    // What:     `retire_unit` on a program that is not there answers the runner's other kind of failure, and the program's
    //           name stands once in it: in the command text alone.
    // Why:      The timeout is one constructor's shape; a fix that handled only that one would leave the next naming the
    //           program twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missingReason = retireUnit('/nonexistent/systemctl', unit, bound)
    // assert(countOf(missingReason, '/nonexistent/systemctl') === 1)
    // ```
    let missing: String = directory
        .path()
        .join("no-such-systemctl")
        .display()
        .to_string();
    let missing_reason: String =
        retire_unit(&missing, "cargo-shadow-test-missing.scope", RETIRE_BOUND)
            .expect_err("a question that cannot be started is a warning");
    assert_eq!(
        missing_reason.matches(&missing).count(),
        1,
        "the warning names the program in the command and again in the reason: {missing_reason}"
    );
}

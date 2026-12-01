//! What:
//! Controls for the sweep that stops the empty scope units an earlier run left,
//! all of them over a stand-in manager and a stand-in slice of the cgroup file system,
//! with the clock handed in.
//! Why:
//! The real state is rare and cannot be timed from outside,
//! and the suite runs beside this account's own runs and its own tests,
//! so a sweep over the real account would stop other runs' scopes and other tests' plants
//! (the controls of `control_group_retire_tests.rs` plant loaded empty units with the same prefix).
//! Every name below is a stand-in and no claim about a real manager rests on one;
//! what a real manager does with the sweep is in `control_group_sweep_real_manager_tests.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('control group sweep', () => { it('stops a scope that held a process', ...) })
//! ```

/// What:
/// `use std::fs;` imports the file-system calls that write the stand-in manager and the stand-in groups.
/// Why:
/// Every fixture here is a file:
/// a program the sweep starts and the kernel's own files as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that sets a file's mode.
/// Why:
/// The stand-in manager has to be executable,
/// or the sweep reads it as a manager that cannot be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The fixtures are lent their directories and own the paths they build inside them.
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
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// The clock every control hands in is a span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `use super::{SCOPE_GLOB, SWEEP_BOUND, SWEEP_GRACE, SweepReport, SweepSettings, sweep, sweep_once, uptime_now};`
/// imports the step under test and the constants it decides with.
/// Why:
/// Every control drives the very `sweep` the run calls,
/// with its own manager and slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCOPE_GLOB, SWEEP_BOUND, SWEEP_GRACE, sweep, sweepOnce } from './control-group-sweep'
/// ```
use super::{
    SCOPE_GLOB,
    SWEEP_BOUND,
    SWEEP_GRACE,
    SweepReport,
    SweepSettings,
    sweep,
    sweep_once,
    uptime_now,
};
/// The crate's own scratch directory,
/// under the build directory and never `/tmp`.
use crate::test_scratch::scratch;

/// The uptime every control hands in,
/// taken from the machine's own file and only ever used as a number:
/// a unit is placed on it by its own stamp.
const NOW: Duration = Duration::from_secs(1_000);

/// A stand-in manager and the three files it reads and writes.
pub(crate) struct StandInManager {
    /// The program the sweep starts instead of `systemctl`.
    pub(crate) program: String,
    /// The units it lists,
    /// one `<name> <ActiveState> <microseconds>` per line.
    pub(crate) table: PathBuf,
    /// Every call it was given,
    /// as the arguments it saw.
    pub(crate) questions: PathBuf,
    /// Every unit it was asked to stop.
    pub(crate) stops: PathBuf,
    /// A file whose presence makes it answer like a manager that cannot be reached.
    pub(crate) unreachable: PathBuf,
    /// A file whose presence makes its stop answer exit status 5,
    /// which is a unit it does not load.
    pub(crate) not_loaded: PathBuf,
}

/// What:
/// `pub(crate) fn stand_in(directory: &Path) -> StandInManager` writes a program that answers the way `systemctl show
/// <glob> --property=...` and `systemctl --user --no-ask-password stop <unit>` answer,
/// and hands back where it keeps what it was asked.
/// Why:
/// The sweep decides from the manager's answer,
/// so a control states that answer as a table and reads the calls from a log.
/// The program filters its table by the glob it is given,
/// exactly as the manager does,
/// so a unit of another name is never listed here either.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standIn(directory: string): StandInManager
/// ```
pub(crate) fn stand_in(directory: &Path) -> StandInManager {
    let program: PathBuf = directory.join("a-stand-in-for-systemctl");
    let table: PathBuf = directory.join("the-units-it-lists");
    let questions: PathBuf = directory.join("the-calls-it-was-given");
    let stops: PathBuf = directory.join("the-units-it-was-asked-to-stop");
    let unreachable: PathBuf = directory.join("a-manager-that-cannot-be-reached");
    let not_loaded: PathBuf = directory.join("a-manager-that-loads-none-of-them");
    let text: String = format!(
        "#!/bin/sh\n\
         printf '%s\\n' \"$*\" >> '{questions}'\n\
         if [ -f '{unreachable}' ]; then\n\
         printf '%s\\n' 'Failed to connect to user scope bus via local transport: Argument list too long' >&2\n\
         exit 1\n\
         fi\n\
         verb=\n\
         pattern=\n\
         target=\n\
         for word in \"$@\"; do\n\
         case \"$word\" in\n\
         show) verb=show ;;\n\
         stop) verb=stop ;;\n\
         *) if [ \"$verb\" = show ] && [ \"$pattern\" = \"\" ]; then pattern=\"$word\"; fi\n\
         if [ \"$verb\" = stop ]; then target=\"$word\"; fi ;;\n\
         esac\n\
         done\n\
         if [ \"$verb\" = show ]; then\n\
         while read -r unit state stamp; do\n\
         case \"$unit\" in $pattern) printf 'Id=%s\\nActiveState=%s\\nActiveEnterTimestampMonotonic=%s\\n' \"$unit\" \"$state\" \"$stamp\" ;;\n\
         esac\n\
         done < '{table}'\n\
         fi\n\
         if [ \"$verb\" = stop ]; then printf '%s\\n' \"$target\" >> '{stops}'; fi\n\
         if [ \"$verb\" = stop ] && [ -f '{not_loaded}' ]; then exit 5; fi\n\
         exit 0\n",
        questions = questions.display(),
        unreachable = unreachable.display(),
        table = table.display(),
        stops = stops.display(),
        not_loaded = not_loaded.display(),
    );
    fs::write(&program, text).expect("write the stand-in manager");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
        .expect("make the stand-in manager executable");
    fs::write(&table, "").expect("start an empty table");
    return StandInManager {
        program: program.display().to_string(),
        table,
        questions,
        stops,
        unreachable,
        not_loaded,
    };
}

/// What:
/// `pub(crate) fn a_unit(manager: &StandInManager, unit: &str, active: &str, microseconds: u64)` adds one unit to the
/// stand-in manager's table.
/// Why:
/// The three fields are the three properties the sweep asks for,
/// and each control states them instead of arranging them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aUnit(manager: StandInManager, unit: string, active: string, microseconds: number): void
/// ```
pub(crate) fn a_unit(
    manager: &StandInManager,
    unit: &str,
    active: &str,
    microseconds: u64,
) {
    let line: String = format!("{unit} {active} {microseconds}\n");
    let mut table: String = fs::read_to_string(&manager.table).expect("read the table");
    table.push_str(&line);
    fs::write(&manager.table, table).expect("add a unit to the table");
}

/// What:
/// `pub(crate) fn a_group(slice: &Path, unit: &str, populated: u32, peak: u64)` writes one scope's directory as the
/// kernel writes it.
/// Why:
/// The sweep reads the kernel's own two files,
/// so the stand-in slice is a directory per unit holding exactly those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aGroup(slice: string, unit: string, populated: number, peak: number): void
/// ```
pub(crate) fn a_group(
    slice: &Path,
    unit: &str,
    populated: u32,
    peak: u64,
) {
    let directory: PathBuf = slice.join(unit);
    fs::create_dir_all(&directory).expect("make the group's directory");
    fs::write(
        directory.join("cgroup.events"),
        format!("populated {populated}\nfrozen 0\n"),
    )
    .expect("write the populated line");
    fs::write(directory.join("pids.peak"), format!("{peak}\n")).expect("write the peak");
}

/// What:
/// `pub(crate) fn settings(manager: &StandInManager, slice: &Path) -> SweepSettings` is one sweep's whole input.
/// Why:
/// A control names the manager,
/// the slice and the clock in one place,
/// and the grace and the bound are the ones the binary ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settings(manager: StandInManager, slice: string): SweepSettings
/// ```
pub(crate) fn settings(
    manager: &StandInManager,
    slice: &Path,
) -> SweepSettings {
    return SweepSettings {
        systemctl: manager.program.clone(),
        slice_dir: slice.to_path_buf(),
        uptime: NOW,
        grace: SWEEP_GRACE,
        bound: SWEEP_BOUND,
    };
}

/// What:
/// `pub(crate) fn asked(manager: &StandInManager) -> String` is what the stand-in manager was called with.
/// Why:
/// A control that says the manager was asked nothing,
/// or asked once,
/// reads that from the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asked(manager: StandInManager): string
/// ```
pub(crate) fn asked(manager: &StandInManager) -> String {
    return fs::read_to_string(&manager.questions).unwrap_or_default();
}

/// What:
/// `pub(crate) fn stopped(manager: &StandInManager) -> String` is the units the stand-in manager was asked to stop.
/// Why:
/// That is the step's one effect outside the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopped(manager: StandInManager): string
/// ```
pub(crate) fn stopped(manager: &StandInManager) -> String {
    return fs::read_to_string(&manager.stops).unwrap_or_default();
}

/// The first control:
/// an empty scope whose group once held a process is stopped at once,
/// and no grace decides it:
/// its unit is put down as one that was never active,
/// so the arm that needs the clock could not have stopped it.
#[test]
fn an_empty_scope_that_held_a_process_is_stopped_at_once() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-held-and-emptied.scope";
    a_unit(&manager, unit, "inactive", 0);
    a_group(&slice, unit, 0, 1);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        format!("{unit}\n"),
        "a group that held a process and holds none was not stopped"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
    assert!(
        report.lines[0].contains(unit) && report.lines[0].contains("held a process"),
        "the line does not name the unit and the fact it was judged by: {:?}",
        report.lines[0]
    );
}

/// A second control:
/// an empty scope that never held a process and is younger than the grace is left,
/// and nothing is said about it.
/// The measurement beside `SWEEP_GRACE` says what that shape is:
/// a leftover the manager was handed a moment ago,
/// because a run that is starting is not active yet,
/// and never reaches this arm.
#[test]
fn an_empty_scope_that_never_held_a_process_and_is_younger_than_the_grace_is_left() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-a-run-that-is-starting.scope";
    // The unit became active a quarter of the grace before the clock's reading: a unit this young and this empty
    // cannot be told from a leftover the manager was handed a moment ago, so the grace leaves it.
    let became_active: u64 = u64::try_from(
        (NOW - SWEEP_GRACE / 4).as_micros(),
    )
    .expect("the stamp fits");
    a_unit(&manager, unit, "active", became_active);
    a_group(&slice, unit, 0, 0);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a scope younger than the grace was stopped"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said something about a scope it left"
    );
}

/// A third control:
/// an empty scope that never held a process and is older than the grace is stopped,
/// and the line says which guess judged it.
#[test]
fn an_empty_scope_that_never_held_a_process_and_is_older_than_the_grace_is_stopped() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-left-by-a-killed-launcher.scope";
    let became_active: u64 = u64::try_from(
        (NOW - SWEEP_GRACE * 2).as_micros(),
    )
    .expect("the stamp fits");
    a_unit(&manager, unit, "active", became_active);
    a_group(&slice, unit, 0, 0);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        format!("{unit}\n"),
        "a scope older than the grace was not stopped"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
    assert!(
        report.lines[0].contains(unit)
            && report.lines[0].contains("never held a process")
            && report.lines[0].contains(&format!("{} s grace", SWEEP_GRACE.as_secs())),
        "the line does not name the unit and the grace that judged it: {:?}",
        report.lines[0]
    );
}

/// A fourth control:
/// a scope that holds a member is never stopped,
/// whatever its age and whatever its group has held.
#[test]
fn a_scope_that_holds_a_process_is_never_stopped_whatever_its_age() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let held: &str = "cargo-shadow-a-build-that-is-running.scope";
    let starting: &str = "cargo-shadow-a-build-that-is-starting.scope";
    a_unit(&manager, held, "active", 1);
    a_unit(&manager, starting, "inactive", 0);
    a_group(&slice, held, 1, 4);
    a_group(&slice, starting, 1, 1);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a scope that holds a member was stopped"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said something about a scope it left"
    );
}

/// A fifth control:
/// a scope whose unit the manager has not made active is left whatever its age,
/// because that is a run filling its own group
/// (`scope_enter_running` attaches the process and only then makes the unit active).
#[test]
fn a_scope_whose_unit_is_not_active_is_left_whatever_its_age() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-whose-launcher-is-being-attached.scope";
    a_unit(&manager, unit, "inactive", 1);
    a_group(&slice, unit, 0, 0);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a scope whose unit is not active was stopped"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said something about a scope it left"
    );
}

/// A sixth control:
/// a unit of another name is never listed and never stopped,
/// and the one question carries the pattern that keeps it out.
#[test]
fn a_unit_of_another_name_is_never_stopped() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let other_scope: &str = "another-tool-left.scope";
    let other_kind: &str = "cargo-shadow-a-lean-run.service";
    a_unit(&manager, other_scope, "active", 1);
    a_unit(&manager, other_kind, "active", 1);
    a_group(&slice, other_scope, 0, 2);
    a_group(&slice, other_kind, 0, 2);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a unit of another name was stopped"
    );
    assert_eq!(report.lines, Vec::<String>::new(), "the sweep said {:?}", report.lines);
    let calls: String = asked(&manager);
    assert_eq!(calls.lines().count(), 1, "the sweep asked {} times: {calls}", calls.lines().count());
    assert!(
        calls.contains(SCOPE_GLOB) && calls.contains("--user") && calls.contains("--no-ask-password"),
        "the one question does not ask for this package's scope units on this account's manager, and never for a \
         password: {calls}"
    );
}

/// A seventh control:
/// a manager that cannot be reached leaves every unit alone and says so in one line.
#[test]
fn the_manager_that_cannot_be_reached_leaves_every_unit_and_prints_one_line() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-nobody-can-ask-about.scope";
    a_unit(&manager, unit, "active", 1);
    a_group(&slice, unit, 0, 3);
    fs::write(&manager.unreachable, "").expect("make the manager unreachable");

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a unit was stopped by a manager that could not be asked"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
    assert!(
        report.lines[0].contains("were not looked for")
            && report.lines[0].contains("Argument list too long"),
        "the line does not say what was not done and what the manager answered: {:?}",
        report.lines[0]
    );
}

/// An eighth control,
/// which is the option's own example:
/// two runs start together,
/// and the second's sweep leaves the first's young scope alone while it stops the leftover beside it.
#[test]
fn two_runs_that_start_together_leave_the_first_s_young_scope_and_stop_the_leftover_beside_it() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let first: &str = "cargo-shadow-the-first-shell.scope";
    let leftover: &str = "cargo-shadow-what-a-killed-run-left.scope";
    let became_active: u64 = u64::try_from((NOW - SWEEP_GRACE / 2).as_micros()).expect("fits");
    a_unit(&manager, first, "active", became_active);
    a_unit(&manager, leftover, "inactive", 0);
    a_group(&slice, first, 0, 0);
    a_group(&slice, leftover, 0, 1);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        format!("{leftover}\n"),
        "the sweep did not leave the young scope and stop the leftover alone"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
    assert!(
        report.lines[0].contains(leftover),
        "the one line does not name the leftover: {:?}",
        report.lines[0]
    );
}

/// A ninth control:
/// a unit the manager lists whose group directory is gone is left without a line,
/// because there is nothing to judge and the manager is freeing it.
#[test]
fn a_unit_whose_group_is_gone_is_left_without_a_line() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    fs::create_dir_all(&slice).expect("make the slice");
    a_unit(&manager, "cargo-shadow-being-collected.scope", "active", 1);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(stopped(&manager), "", "a collected unit was stopped");
    assert_eq!(report.lines, Vec::<String>::new(), "the sweep said {:?}", report.lines);
}

/// A tenth control:
/// a unit the manager does not load any more was collected before this sweep's stop,
/// so the stop was asked and nothing was stopped:
/// no line claims one.
#[test]
fn a_scope_the_manager_had_already_collected_is_not_a_stop_the_sweep_reports() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-collected-a-moment-ago.scope";
    a_unit(&manager, unit, "inactive", 0);
    a_group(&slice, unit, 0, 1);
    fs::write(&manager.not_loaded, "").expect("make the manager load none of them");

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        format!("{unit}\n"),
        "the sweep did not ask for the stop of a unit it judged abandoned"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep claimed a stop it did not make: {:?}",
        report.lines
    );
}

/// An eleventh control:
/// the sweep asks the manager once per process,
/// which is what the decision's cost rests on.
#[test]
fn the_sweep_asks_the_manager_once_per_process() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    // The arm is the sweep's own once-per-process flag, and only a test may set it back.
    super::arm_sweep_for_test(Some(settings(&manager, &slice)));
    sweep_once(&settings(&manager, &slice));
    sweep_once(&settings(&manager, &slice));
    super::arm_sweep_for_test(None);

    let calls: String = asked(&manager);
    assert_eq!(
        calls.lines().count(),
        1,
        "two scope requests of one process asked the manager {} times: {calls}",
        calls.lines().count()
    );
}

/// A twelfth control:
/// the clock the ages are read on is the machine's own,
/// and a file that holds something else is no answer.
#[test]
fn the_age_of_a_unit_is_read_on_the_clock_this_machine_reports() {
    // A real capture of this host's `/proc/uptime`, taken 2026-11-30:
    // `95452.50 2221820.89`, seconds since boot and seconds of idle time.
    let read: Option<Duration> = super::uptime_from("95452.50 2221820.89\n");
    assert_eq!(read, Some(Duration::from_millis(95_452_500)));
    assert_eq!(super::uptime_from("not a number\n"), None);
    assert_eq!(super::uptime_from(""), None);
    assert!(uptime_now() > Duration::ZERO, "this machine's uptime read as zero");
}

/// A thirteenth control:
/// the run calls the sweep before it asks for a scope of its own,
/// which is the one wiring the binary has.
#[test]
fn a_run_sweeps_before_it_asks_for_its_own_scope() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-what-the-run-before-left.scope";
    a_unit(&manager, unit, "inactive", 0);
    a_group(&slice, unit, 0, 2);
    super::arm_sweep_for_test(Some(settings(&manager, &slice)));
    // The route is this host's own: `contain` finds it and then sweeps with the stand-ins above.
    crate::bounded_run::use_route_settings_for_test(Some(
        crate::control_group::RouteSettings::default(),
    ));

    let containment = crate::bounded_run::contain();
    crate::bounded_run::use_route_settings_for_test(None);
    super::arm_sweep_for_test(None);

    assert!(
        containment.is_ok(),
        "this host cannot give the control a route to a scope, so it proves nothing about the wiring"
    );
    assert_eq!(
        stopped(&manager),
        format!("{unit}\n"),
        "the run did not sweep the leftover before it asked for its own scope"
    );
}

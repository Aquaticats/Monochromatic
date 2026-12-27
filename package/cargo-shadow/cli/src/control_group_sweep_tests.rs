//! What:
//! Controls for the sweep that stops the empty scope units an earlier run left,
//! all of them over a stand-in manager and a stand-in slice of the cgroup file system,
//! with the clock handed in.
//! Why:
//! The real state is rare and cannot be timed from outside,
//! and the suite runs beside this account's own runs and its own tests,
//! so a sweep over the real account would stop other runs' scopes and other tests' plants
//! (the controls of `control_group_retire_tests.rs` plant loaded empty units with the same prefix).
//! Every name below is a stand-in and no claim about a real manager rests on one.
//! No arm of this suite runs a sweep over this account's manager:
//! the state a sweep clears is made by killing a run in one window,
//! and no control of this file touches this machine's manager,
//! because a control that did would stop other runs' scopes while the suite runs beside them.
//! What a real manager does with the sweep was measured by hand on 2026-11-30
//! (one empty unit's removal timed at 0.7 ms to 307 ms,
//! and one re-execution of the manager at 109 ms,
//! which is the measurement beside `SWEEP_GRACE`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('control group sweep', () => { it('stops a scope that held a process', ...) })
//! ```

/// What:
/// `use crate::bounded_run::{Bound, output_within};` imports a span a program may run in and the runner that enforces it.
/// Why:
/// The program started again here is one of this suite's own,
/// and one that never ended would hold the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bound, outputWithin } from 'crate/bounded_run';
/// ```
use crate::bounded_run::{
    Bound,
    output_within,
};
/// What:
/// `use crate::cgroup_test_support::NOT_RUN_PREFIX;` imports the text this package prints before a test that could not run.
/// Why:
/// A host that lets no time namespace cannot make the injected suspend,
/// and that is no defect of the code under test:
/// the `test` task reads this line and leaves the control out of its totals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOT_RUN_PREFIX } from 'crate/cgroup_test_support';
/// ```
use crate::cgroup_test_support::NOT_RUN_PREFIX;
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
/// `use std::process::{Command, Output, Stdio};` imports a recipe for starting a program,
/// what it wrote and how it ended,
/// and the names of its three streams.
/// Why:
/// The clock control starts this very test binary again,
/// inside a time namespace of its own where the kernel gives `CLOCK_BOOTTIME` and `CLOCK_MONOTONIC`
/// an offset no suspend on this machine has to make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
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
/// `use super::{SCOPE_GLOB, SWEEP_BOUND, SWEEP_GRACE, SWEEP_TOTAL_BOUND, SweepReport, SweepSettings, sweep, sweep_once};`
/// imports the step under test and the constants it decides with.
/// Why:
/// Every control drives the very `sweep` the run calls,
/// with its own manager and slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCOPE_GLOB, SWEEP_BOUND, SWEEP_GRACE, SWEEP_TOTAL_BOUND, sweep, sweepOnce } from './control-group-sweep'
/// ```
use super::{
    SCOPE_GLOB,
    SWEEP_BOUND,
    SWEEP_GRACE,
    SWEEP_TOTAL_BOUND,
    SweepReport,
    SweepSettings,
    settings_of,
    sweep,
    sweep_once,
};
/// The crate's own scratch directory,
/// under the build directory and never `/tmp`.
use crate::test_scratch::scratch;

/// The uptime every control hands in,
/// taken from the machine's own file and only ever used as a number:
/// a unit is placed on it by its own stamp.
const NOW: Duration = Duration::from_secs(1_000);

/// The last look a fixture's sweep makes when the control is not about that read:
/// the kernel's own read,
/// which is what the binary passes.
const THE_KERNEL_S_READ: super::LastLook = super::THE_KERNEL_S_READ;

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
    /// A file whose presence makes its stop never answer,
    /// which is a manager held up by whatever a stop waits on.
    pub(crate) stalled: PathBuf,
    /// The marker a stalled stop touches only if its shell ends by itself,
    /// so its absence at the sweep's return proves the stop was killed at the budget.
    pub(crate) stalled_finished: PathBuf,
    /// A file whose presence makes its stop answer a refusal with a reason,
    /// which is a manager that will not carry the stop out.
    pub(crate) refuses: PathBuf,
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
    let stalled: PathBuf = directory.join("a-manager-whose-stops-never-answer");
    let stalled_fifo: PathBuf = directory.join("a-stalled-stop-waits-here");
    let stalled_finished: PathBuf = directory.join("a-stalled-stop-ended-by-itself");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&stalled_fifo)
            .status()
            .expect("mkfifo")
            .success(),
        "mkfifo {stalled_fifo:?}"
    );
    let refuses: PathBuf = directory.join("a-manager-that-refuses-the-stop");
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
         if [ \"$verb\" = stop ] && [ -f '{stalled}' ]; then exec bash -c 'exec 3<> \"$1\"; read -r -t {hang} -u 3 line; : > \"$2\"' bash '{stalled_fifo}' '{stalled_finished}'; fi\n\
         if [ \"$verb\" = stop ] && [ -f '{refuses}' ]; then printf '%s\\n' 'Failed to stop unit: Access denied' >&2; exit 1; fi\n\
         exit 0\n",
        questions = questions.display(),
        unreachable = unreachable.display(),
        table = table.display(),
        stops = stops.display(),
        not_loaded = not_loaded.display(),
        stalled = stalled.display(),
        stalled_fifo = stalled_fifo.display(),
        stalled_finished = stalled_finished.display(),
        hang = crate::cgroup_test_support::STAND_IN_HANG_LIMIT.as_secs(),
        refuses = refuses.display(),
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
        stalled,
        stalled_finished,
        refuses,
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
/// and the three numbers a sweep decides with are the ones the binary ships.
/// The clock reads `NOW` and the last look is the kernel's own,
/// so a control that changes either goes through `settings_at`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settings(manager: StandInManager, slice: string): SweepSettings
/// ```
pub(crate) fn settings(
    manager: &StandInManager,
    slice: &Path,
) -> SweepSettings {
    return settings_at(manager, slice, NOW);
}

/// What:
/// `pub(crate) fn settings_at(manager: &StandInManager, slice: &Path, monotonic: Duration) -> SweepSettings`
/// is one sweep's whole input with the clock this machine is read on handed in as `monotonic`.
/// Why:
/// A control of the clock gives the sweep the very reading its binary takes,
/// so the age it computes is the one the shipping code computes,
/// and a control of any other fact keeps the made-up reading `NOW`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsAt(manager: StandInManager, slice: string, monotonicMs: number): SweepSettings
/// ```
pub(crate) fn settings_at(
    manager: &StandInManager,
    slice: &Path,
    monotonic: Duration,
) -> SweepSettings {
    return SweepSettings {
        systemctl: manager.program.clone(),
        slice_dir: slice.to_path_buf(),
        monotonic,
        last_look: THE_KERNEL_S_READ,
        grace: SWEEP_GRACE,
        bound: SWEEP_BOUND,
        total: SWEEP_TOTAL_BOUND,
    };
}

/// What:
/// `pub(crate) fn settings_within(manager: &StandInManager, slice: &Path, monotonic: Duration, total: Duration)`
/// is one sweep's whole input with its own budget for the whole step.
/// Why:
/// The budget is spent by wall time,
/// so a control of it hands in a span it can wait out instead of the ten seconds the binary ships,
/// and every other field is the one the binary uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsWithin(manager: StandInManager, slice: string, monotonicMs: number, totalMs: number): SweepSettings
/// ```
pub(crate) fn settings_within(
    manager: &StandInManager,
    slice: &Path,
    monotonic: Duration,
    total: Duration,
) -> SweepSettings {
    let mut settings: SweepSettings = settings_at(manager, slice, monotonic);
    settings.total = total;
    return settings;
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
    let became_active: u64 =
        u64::try_from((NOW - SWEEP_GRACE / 4).as_micros()).expect("the stamp fits");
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
    let became_active: u64 =
        u64::try_from((NOW - SWEEP_GRACE * 2).as_micros()).expect("the stamp fits");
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

    assert_eq!(stopped(&manager), "", "a unit of another name was stopped");
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said {:?}",
        report.lines
    );
    let calls: String = asked(&manager);
    assert_eq!(
        calls.lines().count(),
        1,
        "the sweep asked {} times: {calls}",
        calls.lines().count()
    );
    assert!(
        calls.contains(SCOPE_GLOB)
            && calls.contains("--user")
            && calls.contains("--no-ask-password"),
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
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said {:?}",
        report.lines
    );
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
/// the reading the sweep takes is `CLOCK_MONOTONIC`,
/// and a file that holds something else is no reading of that clock.
#[test]
fn the_age_of_a_unit_is_read_on_the_clock_this_machine_reports() {
    // The reading the binary takes, between two reads of the same clock here: a monotonic clock never steps backwards, so the reading lies between them whatever the machine's load does between the calls.
    let before: Duration = monotonic_now_in_the_test();
    let taken: Duration = super::monotonic_now();
    let after: Duration = monotonic_now_in_the_test();
    assert!(taken > Duration::ZERO, "this machine's clock read as zero");
    assert!(
        before <= taken && taken <= after,
        "the reading the sweep takes ({taken:?}) is not CLOCK_MONOTONIC (between {before:?} and {after:?}), which is the clock the manager stamps a unit on"
    );
    // A real capture of this host's `/proc/uptime`, taken 2026-11-30: `95452.50 2221820.89`, the boot-time clock and
    // the time spent idle.
    let boottime: Option<Duration> = super::boottime_from_uptime_text("95452.50 2221820.89\n");
    assert_eq!(boottime, Some(Duration::from_millis(95_452_500)));
    assert_eq!(super::boottime_from_uptime_text("not a number\n"), None);
    assert_eq!(super::boottime_from_uptime_text(""), None);
}

/// A thirteenth control:
/// the run calls the sweep before it asks for a scope of its own,
/// which is the one wiring the binary has.
#[test]
fn a_run_sweeps_before_it_asks_for_its_own_scope() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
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

//region the clock a unit's age is read on
// What the region covers:
// which clock the sweep reads "now" from on the binary's own path,
// shown by putting the two clocks of one boot an injected distance apart.

/// The variable that tells the helper process of the clock control where its stand-ins go.
/// Why:
/// The helper is this test binary started again inside a time namespace,
/// and it writes its stand-in manager and stand-in slice under the directory this control made,
/// so it touches no other test's folders.
const CLOCK_FIXTURE_DIRECTORY: &str = "CARGO_SHADOW_SWEEP_CLOCK_FIXTURE_DIRECTORY";

/// How many seconds of suspend the fixture's time namespace stands for.
/// Why:
/// A time namespace can put `CLOCK_BOOTTIME` (and so `/proc/uptime`) ahead of `CLOCK_MONOTONIC` by a number of seconds
/// without anything being suspended,
/// which is exactly the state a suspend of that length leaves behind,
/// and `man 2 clock_gettime` says `CLOCK_MONOTONIC` "does not count time that the system is suspended".
const FIXTURE_SUSPEND_SECONDS: u64 = 30;

/// How long the helper process of the clock control may take.
/// Why:
/// It starts one stand-in manager twice and reads two kernel files,
/// so this bound only ends a child that never ends.
const CLOCK_FIXTURE_DEADLINE: Duration = Duration::from_secs(120);

/// The line libtest prints for a run of one test that passed.
/// Why:
/// A name that matches no test ends successfully and runs nothing,
/// so only this line proves the child ran the test this control asked it for.
const ONE_TEST_PASSED: &str = "test result: ok. 1 passed; 0 failed";

/// What:
/// `fn monotonic_now_in_the_test() -> Duration` is `CLOCK_MONOTONIC` read the way the manager stamps a unit.
/// Why:
/// The control states the stamp of the unit it plants from this clock,
/// and it reads the same clock to prove the fixture's two clocks are apart,
/// so the pair it compares is the pair a real boot under a suspend has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function monotonicNowInTheTest(): number { const [s, ns] = clock_gettime(CLOCK_MONOTONIC); return s * 1000 + ns / 1e6 }
/// ```
fn monotonic_now_in_the_test() -> Duration {
    // What: `rustix::time::clock_gettime` is the kernel's `clock_gettime`, and `ClockId::Monotonic` is `CLOCK_MONOTONIC`.
    // Why: it is the safe wrapper this crate already depends on, so no raw pointer is written here.
    let read: rustix::time::Timespec =
        rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    // What: `u64::try_from(read.tv_sec)` is the whole seconds as an unsigned count, and `try_from` on the nanoseconds
    //  fits them into the field a `Duration` keeps them in.
    // Why: a negative reading is no age since boot, and this control states a reading it can place in a span.
    let seconds: u64 =
        u64::try_from(read.tv_sec).expect("a monotonic clock reads forward from boot");
    let nanoseconds: u32 = u32::try_from(read.tv_nsec).expect("a clock's nanoseconds fit a u32");
    return Duration::new(seconds, nanoseconds);
}

/// What:
/// `fn boottime_from_proc_uptime() -> Duration` is the first field of `/proc/uptime`,
/// which is `CLOCK_BOOTTIME` in seconds with two decimals.
/// Why:
/// This is the reading the production sweep takes on its own path before this change,
/// and the control keeps it as the arm that must stop the unit,
/// so the fixture is proven able to show the difference it is made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boottimeFromProcUptime(): number { return Number(readFileSync('/proc/uptime', 'utf8').split(' ')[0]) * 1000 }
/// ```
fn boottime_from_proc_uptime() -> Duration {
    let text: String = fs::read_to_string("/proc/uptime").expect("this machine's uptime");
    // What: `split(' ').next()` is the first field, `trim()` takes its line end off, and `parse::<f64>()` reads it.
    // Why: `man 5 proc_uptime` says the file holds two numbers and the first is the time since boot including suspend.
    let seconds: f64 = text
        .split(' ')
        .next()
        .expect("the file has a first field")
        .trim()
        .parse::<f64>()
        .expect("the first field is seconds since boot");
    return Duration::from_secs_f64(seconds);
}

/// What:
/// `fn the_running_test() -> String` is the name the runner gave this test thread.
/// Why:
/// The helper is started with `--exact` for the running test's own name,
/// taken from the thread instead of a second copy in the source that a rename would leave stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRunningTest(): string { const name = currentThreadName(); if (!name) throw new Error('no thread name'); return name }
/// ```
fn the_running_test() -> String {
    return std::thread::current()
        .name()
        .map(str::to_string)
        .unwrap_or_else(|| panic!("the runner named no thread for this control"));
}

/// What:
/// `fn this_host_lets_a_time_namespace(test: &str)` asks the kernel,
/// with `unshare` running `/bin/true`,
/// whether this account may make a user and a time namespace,
/// and panics with this package's not-run line where it may not.
/// Why:
/// A host without `CONFIG_TIME_NS`,
/// or one that refuses the namespace,
/// cannot make the injected suspend,
/// and that is a precondition this control did not get rather than a defect of the sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisHostLetsATimeNamespace(test: string): void  // throws with the not-run line
/// ```
fn this_host_lets_a_time_namespace(test: &str) {
    let mut command: Command = Command::new("unshare");
    command
        .args([
            "--user",
            "--map-root-user",
            "--time",
            "--boottime",
            &FIXTURE_SUSPEND_SECONDS.to_string(),
        ])
        .arg("/bin/true");
    let bound: Bound = Bound {
        limit: CLOCK_FIXTURE_DEADLINE,
        what: "unshare asked whether this host lets a user and a time namespace".to_string(),
        rerun: format!(
            "unshare --user --map-root-user --time --boottime {FIXTURE_SUSPEND_SECONDS} /bin/true"
        ),
    };
    let asked: Result<Output, crate::bounded_run::RunError> =
        output_within(&mut command, None, &bound);
    match asked {
        Ok(output) if output.status.success() => return,
        Ok(output) => panic!(
            "{NOT_RUN_PREFIX}{test}]: this host lets no user and time namespace, which is how this control injects \
             the difference a suspend makes without suspending anything ({}): {}",
            output.status,
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ),
        Err(error) => panic!(
            "{NOT_RUN_PREFIX}{test}]: unshare could not be run to ask this host for a user and time namespace ({error})"
        ),
    }
}

/// What:
/// `fn the_helper() -> String` is the name of the test that runs inside the time namespace.
/// Why:
/// The two halves are named once,
/// and the filter the control starts the helper with is that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theHelper = 'control_group::sweep::tests::the_clock_fixture_inside_a_time_namespace'
/// ```
const THE_HELPER: &str = "control_group::sweep::tests::the_clock_fixture_inside_a_time_namespace";

/// What:
/// The helper half of the clock control:
/// it runs inside a time namespace whose boot-time clock stands an injected suspend ahead of its monotonic clock,
/// and there it plants one empty active scope and sweeps it twice.
/// Why:
/// The two sweeps are the two clocks:
/// one with the reading the binary takes on its own path,
/// and one with `/proc/uptime`'s reading,
/// so the second proves the fixture can show the difference and the first is what this control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the clock fixture inside a time namespace', () => { ... })
/// ```
#[test]
#[ignore = "the helper process of the_clock_a_unit_s_age_is_read_on_does_not_count_a_suspend, started by that test inside a time namespace"]
fn the_clock_fixture_inside_a_time_namespace() {
    let Ok(directory) = std::env::var(CLOCK_FIXTURE_DIRECTORY) else {
        return;
    };
    let root: PathBuf = PathBuf::from(directory);
    // What: the two clocks of this namespace, read side by side.
    // Why: the control's whole fixture is that these two are apart by the injected suspend.
    let monotonic: Duration = monotonic_now_in_the_test();
    let boottime: Duration = boottime_from_proc_uptime();
    assert!(
        boottime >= monotonic + Duration::from_secs(FIXTURE_SUSPEND_SECONDS - 1),
        "the fixture did not take: /proc/uptime reads {boottime:?} and CLOCK_MONOTONIC {monotonic:?}, so no injected \
         suspend stands between the two clocks"
    );
    // What: the stamp of a unit that became active one second ago on the monotonic clock, in the microseconds the
    //  manager writes.
    // Why: it is the same instant on the clock the manager stamps, and a unit that young is inside every grace.
    let became_active: u64 = u64::try_from((monotonic - Duration::from_secs(1)).as_micros())
        .expect("the stamp fits in a u64");
    let unit: &str = "cargo-shadow-a-run-filling-its-own-group.scope";

    // What: arm one, the reading the binary itself takes, through `settings_at`.
    // Why: this is the arm the control is about; the unit must be left, because it is a second old.
    let production_directory: PathBuf = root.join("the-reading-the-binary-takes");
    fs::create_dir_all(&production_directory).expect("make the first arm's directory");
    let production: StandInManager = stand_in(&production_directory);
    let production_slice: PathBuf = production_directory.join("a-slice");
    a_unit(&production, unit, "active", became_active);
    a_group(&production_slice, unit, 0, 0);
    let production_report: SweepReport = sweep(&settings_at(
        &production,
        &production_slice,
        super::monotonic_now(),
    ));

    // What: arm two, the boot-time reading, which is what a suspend puts ahead of the monotonic clock.
    // Why: it must stop the same unit, which proves the fixture can show the difference at all.
    let boottime_directory: PathBuf = root.join("the-boot-time-reading");
    fs::create_dir_all(&boottime_directory).expect("make the second arm's directory");
    let boottime_manager: StandInManager = stand_in(&boottime_directory);
    let boottime_slice: PathBuf = boottime_directory.join("a-slice");
    a_unit(&boottime_manager, unit, "active", became_active);
    a_group(&boottime_slice, unit, 0, 0);
    let boottime_report: SweepReport =
        sweep(&settings_at(&boottime_manager, &boottime_slice, boottime));

    assert_eq!(
        stopped(&boottime_manager),
        format!("{unit}\n"),
        "the fixture did not show what it is for: a unit one second old on CLOCK_MONOTONIC is not past the grace when \
         its age is read from /proc/uptime, so nothing here separates the two clocks"
    );
    assert_eq!(
        stopped(&production),
        "",
        "the sweep stopped a scope that became active one second ago, because its age was read from a clock that counts \
         time the machine spent suspended: {:?}",
        production_report.lines
    );
    assert_eq!(
        production_report.lines,
        Vec::<String>::new(),
        "the sweep said something about a scope it should have left"
    );
    assert_eq!(
        boottime_report.lines.len(),
        1,
        "the arm that must stop the unit said {:?}",
        boottime_report.lines
    );
}

/// What:
/// `fn the_clock_a_unit_s_age_is_read_on_does_not_count_a_suspend()` is the control:
/// on a boot whose boot-time clock stands an injected suspend ahead of its monotonic clock,
/// the sweep leaves an empty scope that became active one second ago.
/// Why:
/// M-1 of the second pass:
/// `/proc/uptime` counts time spent in suspend and the manager's `ActiveEnterTimestampMonotonic` does not,
/// so a sweep that subtracts one from the other spends the grace of every active,
/// empty unit after any suspend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the clock a unit age is read on does not count a suspend', () => { ... })
/// ```
#[test]
fn the_clock_a_unit_s_age_is_read_on_does_not_count_a_suspend() {
    let test: String = the_running_test();
    this_host_lets_a_time_namespace(test.as_str());
    let root: tempfile::TempDir = scratch();
    let executable: PathBuf = std::env::current_exe().expect("this test binary's own path");
    let mut command: Command = Command::new("unshare");
    command
        .args([
            "--user",
            "--map-root-user",
            "--time",
            "--boottime",
            &FIXTURE_SUSPEND_SECONDS.to_string(),
        ])
        .arg(executable.as_path())
        .args([
            "--ignored",
            "--exact",
            THE_HELPER,
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CLOCK_FIXTURE_DIRECTORY, root.path())
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let bound: Bound = Bound {
        limit: CLOCK_FIXTURE_DEADLINE,
        what: format!("the test {THE_HELPER} inside a time namespace"),
        rerun: format!(
            "unshare --user --map-root-user --time --boottime {FIXTURE_SUSPEND_SECONDS} {} --ignored --exact {THE_HELPER} --nocapture --test-threads=1",
            executable.display()
        ),
    };
    let done: Output = match output_within(&mut command, None, &bound) {
        Ok(output) => output,
        Err(error) => panic!("the clock control could not be run inside a time namespace: {error}"),
    };
    let said: String = String::from_utf8_lossy(done.stdout.as_slice()).into_owned();
    let heard: String = String::from_utf8_lossy(done.stderr.as_slice()).into_owned();
    assert!(
        done.status.success(),
        "the clock control ran inside a time namespace and failed with {:?}:\n{said}\n{heard}",
        done.status.code()
    );
    assert!(
        said.contains(ONE_TEST_PASSED),
        "the clock control was started inside a time namespace, and the child ran no single passing test (a name that \
         matches no test ends successfully and runs nothing):\n{said}\n{heard}"
    );
}
//endregion

/// What:
/// `fn the_sweep_stops_asking_when_its_whole_budget_is_gone()` is the control:
/// a manager that answers the listing and then never answers a stop holds a sweep for its whole budget and no longer,
/// and the units it left unjudged are named in one line.
/// Why:
/// L-3 of the second pass:
/// each stop had a bound of its own and nothing bounded how many of them the number of leftover units could make,
/// so one run's first scoped call could be held for a stop's bound once per unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the sweep stops asking when its whole budget is gone', () => { ... })
/// ```
#[test]
fn the_sweep_stops_asking_when_its_whole_budget_is_gone() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    // Three leftovers, each of them the arm that needs no clock: a group that once held a process and holds none now.
    let leftovers: [&str; 3] = [
        "cargo-shadow-left-by-a-killed-run.scope",
        "cargo-shadow-left-by-another-killed-run.scope",
        "cargo-shadow-left-by-a-third-killed-run.scope",
    ];
    for unit in leftovers {
        a_unit(&manager, unit, "inactive", 0);
        a_group(&slice, unit, 0, 1);
    }
    fs::write(&manager.stalled, "").expect("make the manager's stops never answer");
    // A budget this control can wait out, and far shorter than the stop bound a sweep would otherwise spend per unit.
    let total: Duration = Duration::from_millis(300);
    let started: std::time::Instant = std::time::Instant::now();

    let report: SweepReport = sweep(&settings_within(&manager, &slice, NOW, total));
    let took: Duration = started.elapsed();

    assert!(
        took >= total,
        "a sweep with a budget of {total:?} answered in {took:?}, before its budget"
    );
    assert!(
        !manager.stalled_finished.exists(),
        "the sweep waited for the stalled stop to end by itself: {:?} appeared",
        manager.stalled_finished
    );
    assert_eq!(
        stopped(&manager).lines().count(),
        1,
        "the sweep asked for {} stops after its budget was gone: {:?}",
        stopped(&manager).lines().count(),
        report.lines
    );
    assert_eq!(
        report.lines.len(),
        2,
        "the sweep said {:?}, and one of those lines has to be its own stop and the other its giving up",
        report.lines
    );
    assert!(
        report.lines[1].contains("stopped looking") && report.lines[1].contains("2 of 3"),
        "the line about the budget does not say how many scopes were left: {:?}",
        report.lines[1]
    );
}

/// A fourteenth control:
/// a unit whose group has no `pids.peak` is left and nothing is said about it.
/// Why the read has no other answer:
/// the file is a non-root group's and exists only where the group's parent enables the pids controller,
/// so an older kernel and a parent without it leave a group the sweep cannot judge;
/// and the end-of-run step asks the manager in that state while this one says nothing (README,
/// the sweep bullet).
#[test]
fn a_unit_whose_group_has_no_peak_is_left_and_nothing_is_said() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-no-peak-file.scope";
    a_unit(&manager, unit, "active", 1);
    // The group's directory is there with its `populated` line and no `pids.peak` at all.
    let directory: PathBuf = slice.join(unit);
    fs::create_dir_all(&directory).expect("make the group's directory");
    fs::write(directory.join("cgroup.events"), "populated 0\nfrozen 0\n").expect("write events");

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(stopped(&manager), "", "a group with no peak was stopped");
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said something about a group it cannot judge: {:?}",
        report.lines
    );
}

/// A fifteenth control:
/// a unit whose own stamp the clock cannot place is left,
/// whether the stamp is later than the uptime read or the value `u64::MAX`,
/// which no reading of the clock has passed.
#[test]
fn a_unit_whose_stamp_the_clock_cannot_place_is_left() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let ahead: &str = "cargo-shadow-stamped-after-now.scope";
    let never_set: &str = "cargo-shadow-stamp-never-set.scope";
    let micros_now: u64 = u64::try_from(NOW.as_micros()).expect("the stamp fits");
    a_unit(&manager, ahead, "active", micros_now + 1_000_000);
    a_unit(&manager, never_set, "active", u64::MAX);
    a_group(&slice, ahead, 0, 0);
    a_group(&slice, never_set, 0, 0);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a unit whose stamp this machine's clock cannot place was stopped"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said {:?}",
        report.lines
    );
}

/// A seventeenth control:
/// a unit the manager answers for with a stamp of zero is left,
/// and the zero is the value this manager really answers with:
/// `systemctl --user --no-ask-password show <unit> --property=ActiveEnterTimestampMonotonic`
/// read `0` for a unit that had never been active,
/// measured on `systemd 262 (262.2-1-arch)`
/// (`doc/troubleshooting/systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md`).
/// Why the age must not be `now - 0`:
/// that is the machine's whole uptime,
/// so an active unit would read as older than every grace and be stopped at once,
/// which is the opposite of what a stamp this machine cannot place is supposed to do.
#[test]
fn a_unit_whose_stamp_is_the_zero_the_manager_writes_is_left() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let never_active: &str = "cargo-shadow-stamp-zero.scope";
    a_unit(&manager, never_active, "active", 0);
    a_group(&slice, never_active, 0, 0);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a unit whose stamp the manager answered as zero was stopped"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said {:?}",
        report.lines
    );
}

/// A sixteenth control:
/// a clock reading of zero is what `monotonic_now` answers for a read it cannot place,
/// which makes no unit old enough:
/// the sweep then stops only the groups the kernel proves have run.
/// Why the zero is handed in:
/// the reader itself cannot be made to fail here,
/// so the value it answers when the kernel's read does not fit is what a control can show.
#[test]
fn a_clock_reading_that_places_no_stamp_stops_only_the_groups_the_kernel_proves_have_run() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let old_and_empty: &str = "cargo-shadow-old-and-empty.scope";
    let held_and_empty: &str = "cargo-shadow-held-and-empty.scope";
    let micros_now: u64 = u64::try_from(NOW.as_micros()).expect("the stamp fits");
    a_unit(&manager, old_and_empty, "active", micros_now / 2);
    a_unit(&manager, held_and_empty, "inactive", 0);
    a_group(&slice, old_and_empty, 0, 0);
    a_group(&slice, held_and_empty, 0, 1);

    let report: SweepReport = sweep(&settings_at(&manager, &slice, Duration::ZERO));

    assert_eq!(
        stopped(&manager),
        format!("{held_and_empty}\n"),
        "a reading that places no stamp stopped something other than the group the kernel proves ran"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
}

/// A seventeenth control:
/// a stop the manager refuses is one warning naming the unit and the exact command that ran,
/// and it is not read as a stop.
#[test]
fn a_stop_the_manager_refuses_is_one_warning_naming_the_command_that_ran() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-a-stop-refused.scope";
    a_unit(&manager, unit, "inactive", 0);
    a_group(&slice, unit, 0, 3);
    fs::write(&manager.refuses, "").expect("make the manager refuse the stop");

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        report.lines.len(),
        1,
        "a refused stop is one line and no more: {:?}",
        report.lines
    );
    let said: &String = &report.lines[0];
    assert!(
        said.contains("warning: the scope")
            && said.contains(unit)
            && said.contains("may still be loaded"),
        "the line does not name the unit and say the stop is not shown to have happened: {said}"
    );
    assert!(
        said.contains("--user")
            && said.contains("--no-ask-password")
            && said.contains("stop")
            && said.contains(unit),
        "the line does not name the command that ran: {said}"
    );
    assert!(
        said.contains("Access denied"),
        "the line does not carry what the manager answered: {said}"
    );
}

/// An eighteenth control:
/// the look taken just before a stop is what keeps a member that arrived in that window,
/// and it carries that decision on its own:
/// with the look put back to the kernel's own (which reads the same text twice) the unit below is stopped.
#[test]
fn a_member_the_last_look_finds_is_not_stopped_over() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-a-member-arrived-at-the-end.scope";
    a_unit(&manager, unit, "inactive", 0);
    a_group(&slice, unit, 0, 2);
    let mut armed: SweepSettings = settings(&manager, &slice);
    // A group whose last look answers "one process" while the two reads before it answered 0 and 2. It is a stand-in
    // for the kernel's answer in the window the look exists for, and no claim about a real group rests on it.
    fn a_member_arrived(_directory: &Path) -> std::io::Result<bool> {
        return Ok(true);
    }
    armed.last_look = &a_member_arrived;

    let report: SweepReport = sweep(&armed);

    assert_eq!(
        stopped(&manager),
        "",
        "a unit the last look found a member in was stopped over"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said {:?}",
        report.lines
    );
}

/// A nineteenth control:
/// the settings the binary sweeps with are the route's own manager and slice,
/// this machine's own clock reading,
/// the kernel's own last look,
/// and the three shipped constants,
/// so a grace of zero or a slice the run's own scope is not in cannot pass unnoticed.
#[test]
fn the_settings_the_binary_sweeps_with_are_the_route_s_and_the_shipped_constants() {
    let slice: PathBuf = PathBuf::from("/a-slice-the-route-names");
    let route: crate::control_group::Route = crate::control_group::Route {
        systemd_run: "a-stand-in-for-systemd-run".to_string(),
        systemctl: "a-stand-in-for-systemctl".to_string(),
        slice: "app.slice".to_string(),
        slice_dir: slice.clone(),
        namespace: 1,
        slice_view: crate::control_group::View {
            mount: 1,
            inode: 2,
        },
        limits: std::sync::Arc::new(crate::inherited_limits::InheritedLimits::default()),
    };
    let before: Duration = super::monotonic_now();

    let from_the_route: SweepSettings = settings_of(&route);
    let after: Duration = super::monotonic_now();

    assert_eq!(
        from_the_route.systemctl, route.systemctl,
        "the sweep asks another program than the route's"
    );
    assert_eq!(
        from_the_route.slice_dir, slice,
        "the sweep reads a slice the run's own scope is not in"
    );
    assert!(
        from_the_route.monotonic >= before && from_the_route.monotonic <= after,
        "the sweep reads a clock of its own: {:?} is not between {before:?} and {after:?}",
        from_the_route.monotonic
    );
    assert_eq!(
        from_the_route.grace, SWEEP_GRACE,
        "the shipped grace is not what a run sweeps with"
    );
    assert_eq!(
        from_the_route.bound, SWEEP_BOUND,
        "the shipped bound is not what a run sweeps with"
    );
    assert_eq!(
        from_the_route.total, SWEEP_TOTAL_BOUND,
        "the shipped budget is not what a run sweeps with"
    );
    let a_directory_that_is_not_there: PathBuf = PathBuf::from("/a-directory-that-is-not-there");
    let from_the_binary: std::io::Result<bool> =
        (from_the_route.last_look)(&a_directory_that_is_not_there);
    let from_the_kernel: std::io::Result<bool> =
        crate::control_group_stop::populated_at(&a_directory_that_is_not_there);
    assert!(
        from_the_binary.is_err() && from_the_kernel.is_err(),
        "the binary's last look is not the kernel's own read: {from_the_binary:?} and {from_the_kernel:?}"
    );
}

/// What:
/// `fn the_sweep_the_binary_arms_stops_asking_when_the_shipped_budget_is_gone()` is the control of the budget the binary sweeps with:
/// the settings `settings_of` builds for a route,
/// three leftovers a manager never answers a stop about,
/// and the whole step run on them.
/// Why:
/// The production settings control above reads `total` and every other control builds its own settings,
/// so a shipped budget of
/// zero or of `Duration::MAX` left the suite green (M-2 of the second-pass read of `0.1.5-alpha.29`).
/// The step here is driven by the settings the binary itself would sweep with,
/// so the number the route is given is the number
/// that ends the step.
#[test]
fn the_sweep_the_binary_arms_stops_asking_when_the_shipped_budget_is_gone() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let leftovers: [&str; 3] = [
        "cargo-shadow-left-by-a-run.scope",
        "cargo-shadow-left-by-another-run.scope",
        "cargo-shadow-left-by-a-third-run.scope",
    ];
    for unit in leftovers {
        a_unit(&manager, unit, "inactive", 0);
        a_group(&slice, unit, 0, 1);
    }
    fs::write(&manager.stalled, "").expect("make the manager's stops never answer");
    // What: the route names the stand-in manager and the fixture's slice, so the settings are the binary's own and the manager is
    // this test's.
    // Why: a sweep over this account's manager would stop other runs' scopes while the suite runs beside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const route = aRouteThatSweepsWith(manager, slice); const armed = settingsOf(route);
    // ```
    let route: crate::control_group::Route = crate::control_group::Route {
        systemd_run: "a-stand-in-for-systemd-run".to_string(),
        systemctl: manager.program.clone(),
        slice: "app.slice".to_string(),
        slice_dir: slice.clone(),
        namespace: 1,
        slice_view: crate::control_group::View {
            mount: 1,
            inode: 2,
        },
        limits: std::sync::Arc::new(crate::inherited_limits::InheritedLimits::default()),
    };
    let armed: SweepSettings = settings_of(&route);
    let began: std::time::Instant = std::time::Instant::now();

    let report: SweepReport = sweep(&armed);
    let took: std::time::Duration = began.elapsed();

    // What: the sweep spent the whole budget it was armed with before it stopped asking.
    // Why: a sweep that answered sooner judged fewer units than the budget pays for, so the assertions below would say nothing
    // about the budget.
    //
    // In TS you'd write (pseudocode):
    // assert(took >= armed.total, report.lines)
    assert!(
        took >= armed.total,
        "the sweep answered in {took:?}, before the budget of {:?} the settings it was armed with carry: {:?}",
        armed.total,
        report.lines
    );
    assert_eq!(
        stopped(&manager).lines().count(),
        2,
        "the sweep asked for {} stops, and a budget of {:?} pays for two: {:?}",
        stopped(&manager).lines().count(),
        armed.total,
        report.lines
    );
    assert!(
        report.lines.iter().any(|line| {
            return line.contains("stopped looking")
                && line.contains(&format!("{} s budget", SWEEP_TOTAL_BOUND.as_secs()))
                && line.contains("1 of 3");
        }),
        "no line says the shipped budget was gone and names the scope it did not judge: {:?}",
        report.lines
    );
}

/// A twentieth control:
/// the line for a group that held a process says what the kernel showed and not whose run left the unit,
/// because a run that has just ended is stopped by the same arm as one that ended long ago.
/// Why a control of its own:
/// the sentence is the whole of what a person reads,
/// and the sweep cannot tell the two runs apart,
/// so a wording that claimed the older one is a false line about a neighbour's run.
#[test]
fn the_line_for_a_group_that_held_a_process_does_not_claim_whose_run_left_it() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let unit: &str = "cargo-shadow-a-run-that-just-ended.scope";
    a_unit(&manager, unit, "active", 1);
    a_group(&slice, unit, 0, 2);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        format!("{unit}\n"),
        "the unit was not stopped"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
    let said: &String = &report.lines[0];
    assert!(
        !said.contains("earlier") && !said.contains("left"),
        "the line claims to know which run left a unit only the kernel's files were read for: {said}"
    );
    assert!(
        said.contains("stopped the scope") && said.contains("held a process and holds none now"),
        "the line does not say what was done and what was read: {said}"
    );
}

/// A twenty-first control:
/// the manager's answer is read property by property inside one unit's record,
/// and a record is opened by its own `Id=` line,
/// which is the order `systemctl show` prints them in.
/// Why:
/// the parser's own sentence says which of the two it does not care about,
/// and a property printed before the first name belongs to no unit and is dropped:
/// that is the one order the parser does need,
/// and it is the manager's.
#[test]
fn the_answer_is_read_property_by_property_and_a_record_is_opened_by_its_own_id() {
    let micros_now: u64 = u64::try_from(NOW.as_micros()).expect("the stamp fits");
    // The properties of the first unit come in the other order than the question named them, and the second unit's
    // in a third order, and a state stands before the first name of all.
    let text: String = format!(
        "ActiveState=inactive\n\
         Id=cargo-shadow-stamp-before-state.scope\nActiveEnterTimestampMonotonic={}\nActiveState=active\n\
         Id=cargo-shadow-state-before-stamp.scope\nActiveState=inactive\nActiveEnterTimestampMonotonic={}\n",
        micros_now - 1_000_000,
        micros_now / 2
    );

    let listed: Vec<super::Listed> = super::parse_listing(&text, NOW);

    assert_eq!(
        listed.len(),
        2,
        "the answer was not read as two units: {listed:?}"
    );
    assert_eq!(listed[0].unit, "cargo-shadow-stamp-before-state.scope");
    assert!(
        listed[0].active,
        "an `active` state after the stamp was not read: {listed:?}"
    );
    assert_eq!(
        listed[0].active_for,
        Some(Duration::from_secs(1)),
        "the stamp read before the state gave the wrong age: {listed:?}"
    );
    assert_eq!(listed[1].unit, "cargo-shadow-state-before-stamp.scope");
    assert!(
        !listed[1].active,
        "an `inactive` state before the stamp was not read: {listed:?}"
    );
    assert_eq!(
        listed[1].active_for,
        Some(NOW - Duration::from_micros(micros_now / 2)),
        "the stamp after the state gave the wrong age: {listed:?}"
    );
}

/// A twenty-second control:
/// a unit of this shape is stopped whatever made it,
/// because the manager's answer is a pattern on the name and the sweep knows nothing of who started it.
/// Why a control of its own:
/// the exception is "stop only what you started" widened to every unit of that name in this account,
/// and the README now says so;
/// a name that only this package gives its own runs would be a narrower exception than the code makes.
#[test]
fn a_unit_of_this_shape_is_stopped_whatever_made_it() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    // A name of the shape the sweep asks for that no run of this program writes: a person's own scope, or a plant of
    // this crate's own suite (`plant_loaded_empty_scope` gives its units this shape on purpose).
    let planted: &str = "cargo-shadow-test-1234-0.scope";
    a_unit(&manager, planted, "inactive", 0);
    a_group(&slice, planted, 0, 1);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        format!("{planted}\n"),
        "a unit of the shape the sweep asks for was left because this package did not start it"
    );
    assert_eq!(report.lines.len(), 1, "the sweep said {:?}", report.lines);
}

/// A twenty-third control:
/// a unit of this shape in another slice is listed and left,
/// because the kernel's two files are read beside the slice this run is about to write in and nowhere else.
/// Why a control of its own:
/// the glob does not carry a slice,
/// so only the missing directory keeps another slice's unit out of this step,
/// and the README now says that it does.
#[test]
fn a_unit_of_this_shape_in_another_slice_is_listed_and_left() {
    let root: tempfile::TempDir = scratch();
    let manager: StandInManager = stand_in(root.path());
    let slice: PathBuf = root.path().join("a-slice");
    let elsewhere: PathBuf = root.path().join("another-slice");
    let unit: &str = "cargo-shadow-in-another-slice.scope";
    a_unit(&manager, unit, "inactive", 0);
    // The group is there, and one slice over from the one this run's settings name.
    a_group(&elsewhere, unit, 0, 3);

    let report: SweepReport = sweep(&settings(&manager, &slice));

    assert_eq!(
        stopped(&manager),
        "",
        "a unit whose group is in another slice was stopped"
    );
    assert_eq!(
        report.lines,
        Vec::<String>::new(),
        "the sweep said {:?}",
        report.lines
    );
    assert_eq!(
        asked(&manager).lines().count(),
        1,
        "the manager was not asked once: {}",
        asked(&manager)
    );
}

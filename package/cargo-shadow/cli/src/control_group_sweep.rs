//! What:
//! The sweep a run makes before it asks for a scope of its own:
//! it stops this account's `cargo-shadow-*.scope` units that a run which is gone left empty.
//! Why:
//! Two recorded states leave a scope unit `active (running)` with no process in it,
//! and both last until the manager is reloaded,
//! re-executed or restarted:
//! the shadow and its launcher are both killed before the manager attached the launcher,
//! and the run ends normally while the manager loses its "the group is empty" notification
//! (`doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md`).
//! The owner chose three clean-ups together on 2026-11-30
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "What clears a scope a `cargo-shadow` run leaves"),
//! and this file is the sweep:
//! nothing proves such a scope abandoned,
//! so it is an exception to "stop only what you started",
//! and the exception is cut as narrow as the kernel and the manager let it be cut.
//!
//! Two arms,
//! and each rests on its own fact:
//! - a scope whose control group once held a process and holds none now has run and ended.
//!   The kernel's `pids.peak` says it held one and its `populated` line says it holds none,
//!   which is the proof no clock can add to,
//!   so such a unit is stopped at once.
//! - a scope whose group never held a process is told from one a run is starting by the manager's own state.
//!   `scope_enter_running` attaches the process and only then makes the unit active
//!   (`src/core/scope.c` at v262.2,
//!   the version this host runs,
//!   attaching at line 399 and setting the state at line 412),
//!   so a scope that is empty and whose unit is not yet active is a run filling its own group,
//!   and it is left whatever the clock says.
//!   What is left after that is a unit the manager made active with a group that never held a process,
//!   which is the state it leaves when it adopts a process that has already exited
//!   (`doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md`),
//!   and no start measured here was ever in it:
//!   that is the state the grace waits out,
//!   and its value rests on the two measurements beside it.
//!
//! The manager is asked one question per run,
//! and it is a read:
//! `systemctl --user --no-ask-password show cargo-shadow-*.scope --property=Id --property=ActiveState
//! --property=ActiveEnterTimestampMonotonic`.
//! A manager that cannot be reached,
//! or that answers something that is not a success,
//! leaves every unit alone and prints one line saying so;
//! the run itself goes on,
//! because a control group is used "where available" and its absence must never
//! stop a cargo command (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`).
//! A unit is stopped only by `retire_unit`,
//! the same one-question stop the end of a run uses,
//! and a stop the manager refuses leaves the unit and prints one warning naming the command that ran.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control-group-sweep.ts
//! export const SWEEP_GRACE_MS = 10_000;
//! export function sweepScopes(route: Route): void;  // asks the manager once per process
//! export function sweep(settings: SweepSettings): SweepReport;
//! ```

/// What:
/// `use crate::control_group::Route;` imports the way this host can be given a scope:
/// the manager's programs,
/// the slice,
/// and its directory in the cgroup file system.
/// Why:
/// The sweep reads the groups of the slice the run itself will make its scope in,
/// and it asks the manager through the program the route already names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Route } from 'crate/control_group';
/// ```
use crate::control_group::Route;
/// What:
/// `use crate::control_group::retire::{RETIRE_BOUND, StopAnswer, command_text, first_line, retire_unit, without_the_program};`
/// imports the one-question stop of a scope unit,
/// its bound,
/// which of two ways a unit went,
/// and the words a refused or unanswered question is written with.
/// Why:
/// The sweep asks for exactly the stop the end of a run asks for and names it the same way,
/// and it prints a stopped scope only when the manager says it carried the stop out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RETIRE_BOUND, StopAnswer, commandText, firstLine, retireUnit, withoutTheProgram } from 'crate/control_group/retire';
/// ```
use crate::control_group::retire::{
    RETIRE_BOUND,
    StopAnswer,
    command_text,
    first_line,
    retire_unit,
    without_the_program,
};
/// What:
/// `use crate::control_group_route_child_runs::run_asking;` imports the short program runner the route discovery uses.
/// Why:
/// The one question to the manager is the same kind of bounded question that discovery asks,
/// and it answers a status and two streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAsking } from 'crate/control_group_route_child_runs';
/// ```
use crate::control_group_route_child_runs::run_asking;
/// What:
/// `use crate::control_group_stop::{pids_peak_at, populated_at};` imports the two kernel reads of a control group.
/// Why:
/// The kernel's own files are the proof for one arm and the refusal for the other,
/// so no manager question decides whether the group holds a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pidsPeakAt, populatedAt } from 'crate/control_group_stop';
/// ```
use crate::control_group_stop::{
    pids_peak_at,
    populated_at,
};
/// What:
/// `use std::fs;` imports the standard library's file-system module so this file can name it unqualified.
/// Why:
/// The machine's uptime is read from `/proc/uptime`,
/// which is the clock the manager's own timestamps are on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::path::PathBuf;` imports the owned path type (its sibling `&Path` is a borrowed view that owns nothing,
/// and a path is a plain string in TS,
/// which neither owns nor borrows).
/// Why:
/// The slice's directory is owned by the settings,
/// and each scope's directory is built from it and lent to the two kernel reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a plain string in TS
/// ```
use std::path::PathBuf;
/// What:
/// `use std::sync::atomic::{AtomicBool, Ordering};` imports a boolean that every thread may read and set,
/// and the ordering it is set with.
/// Why:
/// The sweep runs once per process,
/// so the first scope a run asks for pays for it and every later one does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let swept = false
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
/// `use std::time::Duration;` imports a span of time (its sibling `Instant` is a point on the clock).
/// Why:
/// The grace,
/// the bound and the uptime are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// How old an empty scope must be before a sweep stops it,
/// in seconds.
/// Why it is not zero:
/// the unit this arm stops is one the manager made active with a control group that never held a process,
/// which is the state a manager leaves when it adopts a process that has already exited
/// (`doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md`),
/// and a run that is starting is never in it:
/// `scope_enter_running` attaches the process and only then makes the unit active
/// (`src/core/scope.c` at v262.2,
/// the version this host runs,
/// attaching at line 399 and setting the state at line 412),
/// so a scope filling its own group is not active at all and the sweep leaves it whatever its age.
/// The first measurement beside it,
/// on 2026-11-30 on this host (kernel 7.3.6-3-cachyos,
/// systemd 262.2-1-arch,
/// load average 16.9 on 6 CPUs while other rounds built,
/// the machine's ordinary state),
/// is 300 real scope starts of a harmless program:
/// the group was seen with `populated 0` in 299 of them and became `populated 1`
/// 0.47 ms (shortest) to 15.1 ms (slowest) after that first sight,
/// median 1.03 ms and 9 in 10 under 10.1 ms;
/// a look every 15.2 µs made those readings,
/// so the true period is at most one look longer than each,
/// and the whole start,
/// from the launcher's spawn to the group holding its process,
/// was 4.3 ms to 163 ms,
/// with a median of 20.7 ms.
/// Ten seconds is 660 times the slowest empty period measured,
/// and 61 times the slowest whole start.
/// The table is `doc/the-empty-window-of-a-healthy-scope-measured-2026-11-30.tsv`.
/// The second measurement beside it,
/// 200 real scope starts on the same host the same day,
/// 150 of a half-second program and 50 of a program that ends at once,
/// with the manager's `ActiveState` asked 1370 times and every answer read beside that unit's `cgroup.events`
/// and `pids.peak`:
/// not one of those pairs was `active` with a group that held nothing and had never held anything,
/// the manager's own `ActiveEnterTimestampMonotonic` lay after the group had been seen holding its process
/// in 124 of the 200 starts (a median of 56.5 µs after it,
/// and at most 545 µs),
/// and its own broadcast of `ActiveState=active` arrived after that in 190;
/// in the other 76 and 10 the change fell in a span no reading of the group covered,
/// the machine having kept this process away for up to 23.5 ms,
/// so those readings say what they saw and not when.
/// The reads do see that pair where it exists:
/// a scope the manager adopts an already exiting process into answers `active` beside `populated 0`
/// and `pids.peak` 0,
/// six reads over a second and a half.
/// The tables are `doc/the-managers-state-beside-a-starting-scopes-group-measured-2026-11-30.tsv`,
/// `doc/the-managers-state-beside-a-starting-scopes-group-that-ends-at-once-measured-2026-11-30.tsv`,
/// `doc/the-readings-around-a-starting-scopes-first-process-measured-2026-11-30.tsv` and
/// `doc/a-scope-made-active-with-a-group-that-never-held-a-process-measured-2026-11-30.tsv`.
/// What it gives up:
/// a leftover whose group never held a process stays loaded until a run starts at least ten seconds
/// after its unit became active,
/// instead of being cleared by the very next run.
pub(crate) const SWEEP_GRACE: Duration = Duration::from_secs(10);

/// How long the manager is given to answer the one question a sweep asks it,
/// as one bound for the whole question.
/// A pick made under the owner's words for the session that holds them now
/// (`doc/handover/questions-for-the-owner.md`,
/// "For this session the owner said",
/// which follow the 2026-11-03 delegation `doc/planning/cli-git-delegated-picks-status.md` records
/// the owner ending on 2026-11-04),
/// veto open,
/// with the measurement beside `RETIRE_BOUND`:
/// a `systemctl --user show` of one slice answered in 4 ms to 11 ms on this host on 2026-11-27,
/// so five seconds only ends a manager that does not answer.
pub(crate) const SWEEP_BOUND: Duration = Duration::from_secs(5);

/// The units a sweep looks at:
/// this package's own scope prefix and the `.scope` suffix,
/// read by the manager itself,
/// so a unit of another name is never listed to the sweep.
pub(crate) const SCOPE_GLOB: &str = "cargo-shadow-*.scope";

/// The file this machine's uptime is read from.
/// Why:
/// its first field is the time since boot in seconds with two decimals,
/// on the same clock the manager's own timestamps are on;
/// the second field is idle time and is not an age.
const UPTIME_FILE: &str = "/proc/uptime";

/// Why a sweep judged a scope abandoned when its group once held a process:
/// the sentence a person reads beside the unit's name.
const HELD_A_PROCESS: &str = "its control group held a process and holds none now";

/// What one sweep is given.
#[derive(Clone, Debug)]
pub(crate) struct SweepSettings {
    /// The program that asks this account's manager.
    pub(crate) systemctl: String,
    /// The directory of the slice the scopes are made in.
    pub(crate) slice_dir: PathBuf,
    /// How long this machine has been up,
    /// as `/proc/uptime` reports it.
    /// It is handed in rather than read here,
    /// so a control can put a unit any age it likes without waiting for that age.
    pub(crate) uptime: Duration,
    /// How old an empty scope whose group never held a process must be before it is stopped.
    pub(crate) grace: Duration,
    /// How long the one question to the manager may take.
    pub(crate) bound: Duration,
}

/// What one sweep did,
/// as the lines a person reads:
/// one per scope it stopped,
/// one per manager it could not reach or stop asked of,
/// and none otherwise.
#[derive(Debug)]
pub(crate) struct SweepReport {
    /// The lines to print,
    /// in the order the sweep found them.
    pub(crate) lines: Vec<String>,
}

/// One unit as the manager listed it.
#[derive(Debug)]
struct Listed {
    /// The unit's name as the manager knows it,
    /// `.scope` suffix included.
    unit: String,
    /// Whether the manager reports the unit active;
    /// a scope filling its own group is not yet active
    /// (`scope_enter_running` at `src/core/scope.c` at v262.2 attaches and only then makes the unit active).
    active: bool,
    /// How long the unit has been active,
    /// or `None` when the manager gave no timestamp for it.
    active_for: Option<Duration>,
}

/// What:
/// `pub(crate) fn sweep(settings: &SweepSettings) -> SweepReport` stops the empty scopes an earlier run left
/// and answers what a person should read about it.
/// Why:
/// This is the whole step,
/// written once and driven by the run before its own scope and by every control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweep(settings: SweepSettings): SweepReport
/// ```
pub(crate) fn sweep(settings: &SweepSettings) -> SweepReport {
    // What: `units_the_manager_loads(settings)` asks the manager which units of this kind exist.
    // Why: a manager that cannot be asked leaves the line below and nothing else; no unit is guessed at.
    let listed: Vec<Listed> = match units_the_manager_loads(settings) {
        Ok(found) => found,
        Err(reason) => {
            return SweepReport {
                lines: vec![format!(
                    "cargo-shadow: warning: the scopes an earlier run may have left were not looked for ({reason})"
                )],
            };
        }
    };
    // What: `lines` collects one sentence per unit this sweep judged abandoned.
    // Why: the caller prints them as they are, so the words a person reads are built where the facts are.
    let mut lines: Vec<String> = Vec::new();
    for listed_unit in &listed {
        // What: `directory` is the unit's own directory in the cgroup file system.
        // Why: the kernel's two files are read from it and nowhere else.
        let directory: PathBuf = settings.slice_dir.join(&listed_unit.unit);
        // What: `populated_at(&directory)` reads the kernel's `populated` line; `Ok(false)` is a group with no thread
        // in it, and any other answer leaves this unit alone.
        // Why: a unit that holds a member is never stopped, whatever its age, and a group that is going away needs
        // nothing.
        let holds_a_member: bool = match populated_at(&directory) {
            Ok(found) => found,
            Err(_gone) => continue,
        };
        if holds_a_member {
            continue;
        }
        // What: `pids_peak_at(&directory)` reads how many processes the group has ever held.
        // Why: it is the one kernel statement that tells a group which ran from a group which never did.
        let peak: u64 = match pids_peak_at(&directory) {
            Ok(found) => found,
            Err(_gone) => continue,
        };
        // What: `why` is the reason this unit was judged abandoned, or `None` when nothing proves it old enough.
        // Why: the sentence is built from the arm that decided, so a reader learns which fact stopped the unit.
        let why: Option<String> = match peak {
            0 => past_the_grace(listed_unit, settings),
            _held_a_process => Some(HELD_A_PROCESS.to_string()),
        };
        let Some(reason) = why else {
            continue;
        };
        // What: the kernel is asked one last time, right before the stop, whether a member arrived.
        // Why: this is the narrowest the window can be made: only a process the manager attaches between this read
        // and the stop is missed, and the manager attaches one at the scope's creation and never again.
        match populated_at(&directory) {
            Ok(false) => {}
            _anything_else => continue,
        }
        // What: `stop_and_report(settings, &listed_unit.unit, &reason)` asks for the stop and answers the line a person
        // reads, or nothing when the manager says the unit was already gone.
        // Why: a line that claimed a stop this sweep did not make would be false, and a collected unit needs no line.
        if let Some(line) = stop_and_report(settings, &listed_unit.unit, &reason) {
            lines.push(line);
        }
    }
    return SweepReport {
        lines,
    };
}

/// What:
/// `fn units_the_manager_loads(settings: &SweepSettings) -> Result<Vec<Listed>, String>` asks the manager for every
/// `cargo-shadow-*.scope` unit it loads,
/// with the state and the age each one has.
/// Why:
/// One question per sweep is the whole price a run pays for it,
/// and the manager's own pattern matching is what keeps a unit of another name out of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitsTheManagerLoads(settings: SweepSettings): Listed[]  // throws the reason
/// ```
fn units_the_manager_loads(settings: &SweepSettings) -> Result<Vec<Listed>, String> {
    // What: the arguments are the whole command, and each flag is the one this machine's rules require of a
    // `systemctl` call: `--user` keeps it on this account's manager, and `--no-ask-password` never opens a password
    // dialog on a desktop.
    // Why: the pattern is the manager's own filter, and the three properties are all this sweep decides from.
    let arguments: [&str; 7] = [
        "--user",
        "--no-ask-password",
        "show",
        SCOPE_GLOB,
        "--property=Id",
        "--property=ActiveState",
        "--property=ActiveEnterTimestampMonotonic",
    ];
    return match run_asking(&settings.systemctl, &arguments, &[], settings.bound) {
        Ok(answered) if answered.status.success() => {
            // What: `String::from_utf8_lossy` reads the manager's answer as text, and `parse_listing` turns it into
            // one record per unit.
            // Why: a unit is judged from what the manager said about it and from nothing else.
            Ok(parse_listing(
                &String::from_utf8_lossy(&answered.out),
                settings.uptime,
            ))
        }
        // What: a manager that answered something other than success leaves its own first line as the reason.
        // Why: a person has to see what the manager said, not what this step expected.
        Ok(answered) => Err(format!(
            "`{}` failed ({})",
            command_text(&settings.systemctl, &arguments),
            first_line(&answered.err)
        )),
        // What: a program that could not be started or did not answer within the bound leaves the runner's reason.
        // Why: the manager being unreachable is the ordinary way this fails, and the run must still go on.
        Err(reason) => Err(format!(
            "`{}` {}",
            command_text(&settings.systemctl, &arguments),
            without_the_program(&settings.systemctl, reason)
        )),
    };
}

/// What:
/// `fn parse_listing(text: &str, uptime: Duration) -> Vec<Listed>` turns the manager's answer into one record per
/// unit.
/// Why:
/// The answer is the three properties written one after another for each unit,
/// and this reads them without guessing at the order they came in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseListing(text: string, uptimeMs: number): Listed[]
/// ```
fn parse_listing(
    text: &str,
    uptime: Duration,
) -> Vec<Listed> {
    // What: `found` holds the units read so far.
    // Why: a unit is complete when the next one starts, so the record being read is kept beside the list.
    let mut found: Vec<Listed> = Vec::new();
    // What: the three fields of the record being read, `None` while no unit has started.
    // Why: `Id=` opens a record and the other two properties fill it.
    let mut unit: Option<String> = None;
    // What: `active` is the manager's `ActiveState`, true only for `active`.
    // Why: a unit that is not active is a scope this manager has not finished making.
    let mut active: bool = false;
    // What: `since` is the manager's `ActiveEnterTimestampMonotonic` in microseconds.
    // Why: it is the unit's age on the clock the uptime is on.
    let mut since: Option<u64> = None;
    for line in text.lines() {
        // What: `strip_prefix("Id=")` matches the line that opens a unit's record.
        // Why: every property this sweep asked for starts with its own name.
        if let Some(name) = line.strip_prefix("Id=") {
            if let Some(previous) = unit.take() {
                found.push(listed_from(previous, active, since, uptime));
            }
            unit = Some(name.trim().to_string());
            active = false;
            since = None;
            continue;
        }
        if let Some(state) = line.strip_prefix("ActiveState=") {
            active = state.trim() == "active";
            continue;
        }
        if let Some(stamp) = line.strip_prefix("ActiveEnterTimestampMonotonic=") {
            // What: `parse::<u64>()` reads the microseconds, and `.ok()` drops a value that is not a number.
            // Why: a timestamp the manager did not set is not a number this sweep can use.
            since = stamp.trim().parse::<u64>().ok();
        }
    }
    if let Some(last) = unit.take() {
        found.push(listed_from(last, active, since, uptime));
    }
    return found;
}

/// What:
/// `fn listed_from(unit, active, since, uptime) -> Listed` completes one unit's record,
/// with its age on the uptime's clock.
/// Why:
/// Both exits of the walk above need the same three fields turned into one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedFrom(unit: string, active: boolean, since: number | undefined, uptimeMs: number): Listed
/// ```
fn listed_from(
    unit: String,
    active: bool,
    since: Option<u64>,
    uptime: Duration,
) -> Listed {
    // What: `began` is the moment the unit became active, as a span since boot;
    // `checked_sub` answers `None` when that moment is later than the uptime read (a unit whose stamp was never set
    // reads `18446744073709551615` microseconds, which is far past every uptime).
    // Why: a unit without an age this machine can place is one no grace can decide about.
    let active_for: Option<Duration> = since
        .map(Duration::from_micros)
        .and_then(|began| {
            return uptime.checked_sub(began);
        });
    return Listed {
        unit,
        active,
        active_for,
    };
}

/// What:
/// `fn past_the_grace(unit: &Listed, settings: &SweepSettings) -> Option<String>` says whether a scope whose group
/// never held a process is old enough to be stopped,
/// and why,
/// or `None` when it is not.
/// Why:
/// This is the arm the exception and the guess are both about:
/// a scope whose unit is not active may be a run filling its own group,
/// and a unit that is active with a group that never held a process is one whose adopted process the kernel
/// never counted,
/// which is what a manager leaves when it adopts a process that has already exited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pastTheGrace(unit: Listed, settings: SweepSettings): string | undefined
/// ```
fn past_the_grace(
    unit: &Listed,
    settings: &SweepSettings,
) -> Option<String> {
    if !unit.active {
        return None;
    }
    // What: `unit.active_for?` is the unit's age, and `?` returns `None` from this function for a unit without one.
    // Why: nothing proves a unit old whose own stamp cannot be placed on this machine's clock.
    let age: Duration = unit.active_for?;
    if age < settings.grace {
        return None;
    }
    return Some(format!(
        "its control group never held a process, and its unit became active {:.3} s ago, past the {} s grace",
        age.as_secs_f64(),
        settings.grace.as_secs()
    ));
}

/// What:
/// `fn stop_and_report(settings, unit, why) -> Option<String>` asks the manager to stop one unit once and answers the line a
/// person reads,
/// or `None` when the unit was already gone.
/// Why:
/// The stop is the same one question the end of a run asks,
/// so its refusals and its "already collected" answer are read the same way here,
/// and the line says a stop only when the manager carried one out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopAndReport(settings: SweepSettings, unit: string, why: string): string | undefined
/// ```
fn stop_and_report(
    settings: &SweepSettings,
    unit: &str,
    why: &str,
) -> Option<String> {
    return match retire_unit(&settings.systemctl, unit, RETIRE_BOUND) {
        // What: `Ok(StopAnswer::Stopped)` is the manager saying this request ended the unit.
        // Why: that is the one answer a line may claim a stop for.
        Ok(StopAnswer::Stopped) => {
            Some(format!("cargo-shadow: stopped the scope {unit} an earlier run left: {why}"))
        }
        // What: `Ok(StopAnswer::AlreadyNotLoaded)` is a unit the manager had collected before the request.
        // Why: nothing was stopped, and nothing is left to read, so the sweep says nothing.
        Ok(StopAnswer::AlreadyNotLoaded) => None,
        Err(reason) => Some(format!(
            "cargo-shadow: warning: the scope {unit} an earlier run left may still be loaded: {reason}"
        )),
    };
}

/// What:
/// `pub(crate) fn uptime_now() -> Duration` is how long this machine has been up.
/// Why:
/// The manager's `ActiveEnterTimestampMonotonic` is microseconds since boot,
/// so the age of a unit is the uptime minus that stamp,
/// and no wall clock that can jump is part of it.
/// A machine whose uptime cannot be read answers zero,
/// which makes no unit ever old enough:
/// the sweep then stops only the groups the kernel proves have run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function uptimeNow(): number
/// ```
pub(crate) fn uptime_now() -> Duration {
    let text: String = match fs::read_to_string(UPTIME_FILE) {
        Ok(found) => found,
        Err(_unreadable) => return Duration::ZERO,
    };
    // What: `unwrap_or(Duration::ZERO)` substitutes zero for an uptime that could not be read.
    // Why: the fallback above is one line deep, and this step must never fail a run.
    return uptime_from(&text).unwrap_or(Duration::ZERO);
}

/// What:
/// `fn uptime_from(text: &str) -> Option<Duration>` reads the first field of `/proc/uptime`.
/// Why:
/// The file's first field is seconds since boot with two decimals and its second is idle time,
/// and only the first is an age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uptimeFrom(text: string): number | undefined
/// ```
fn uptime_from(text: &str) -> Option<Duration> {
    // What: `split(' ').next()?` is the first field, and `parse::<f64>().ok()?` reads it as a number.
    // Why: a file that holds something else is no answer at all.
    let seconds: f64 = text.split(' ').next()?.trim().parse::<f64>().ok()?;
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    // What: `from_secs_f64(seconds)` is that number as a span.
    // Why: the timestamp it is subtracted from is a span too.
    return Some(Duration::from_secs_f64(seconds));
}

/// What:
/// `pub(crate) fn sweep_scopes(route: &Route)` sweeps this account's empty scope units once per process,
/// before the process asks for a scope of its own,
/// and prints what it did.
/// Why:
/// This is the only caller in the binary,
/// and it is called where a scope is asked for and nowhere else,
/// so a run that makes no scope pays nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepScopes(route: Route): void
/// ```
pub(crate) fn sweep_scopes(route: &Route) {
    let Some(settings) = settings_for(route) else {
        return;
    };
    sweep_once(&settings);
}

/// What:
/// `pub(crate) fn sweep_once(settings: &SweepSettings)` runs the sweep at most once per process,
/// and prints its lines.
/// Why:
/// A run makes several scopes and pays for one listing,
/// and a control drives this very function so the once-ness is held by a control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepOnce(settings: SweepSettings): void
/// ```
pub(crate) fn sweep_once(settings: &SweepSettings) {
    // What: `SWEPT.swap(true, SeqCst)` sets the flag and answers the value it replaced, so `true` means another
    // thread of this process swept already.
    // Why: the listing is the price of this step, and one per process is what the decision's cost is.
    if SWEPT.swap(true, Ordering::SeqCst) {
        return;
    }
    for line in sweep(settings).lines {
        eprintln!("{line}");
    }
}

/// Whether this process has already swept.
static SWEPT: AtomicBool = AtomicBool::new(false);

/// What:
/// `fn settings_for(route: &Route) -> Option<SweepSettings>` is what the binary sweeps with:
/// the route the run already found,
/// this machine's uptime,
/// and the two constants above.
/// Why:
/// The route names the very manager and slice the run's own scope will live in,
/// so the sweep looks where the run is about to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsFor(route: Route): SweepSettings | undefined
/// ```
#[cfg(not(test))]
fn settings_for(route: &Route) -> Option<SweepSettings> {
    return Some(SweepSettings {
        systemctl: route.systemctl.clone(),
        slice_dir: route.slice_dir.clone(),
        uptime: uptime_now(),
        grace: SWEEP_GRACE,
        bound: SWEEP_BOUND,
    });
}

// What the sweep's settings a test arms are.
// Why:
// A control may not sweep this account's manager while the rest of the suite is using it:
// the units a test plants and another test plants are all `cargo-shadow-*.scope`,
// so the test build sweeps only where a test says so, with a manager and a slice it made itself
// (`SWEEP_OVERRIDE`).
#[cfg(test)]
thread_local! {
    /// What:
    /// `SWEEP_OVERRIDE` is this thread's armed settings,
    /// or `None`.
    /// Why:
    /// a thread-local keeps one test's stand-ins out of a test running beside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let sweepOverride: SweepSettings | undefined = undefined
    /// ```
    static SWEEP_OVERRIDE: std::cell::RefCell<Option<SweepSettings>> = const {
        std::cell::RefCell::new(None)
    };
}

/// What:
/// `fn settings_for(route: &Route) -> Option<SweepSettings>` in a test build is the settings this thread armed,
/// and the route is not read.
/// Why:
/// The suite runs beside this account's own runs,
/// so a sweep it did not ask for would stop other runs' scopes and other tests' plants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsFor(route: Route): SweepSettings | undefined
/// ```
#[cfg(test)]
fn settings_for(_route: &Route) -> Option<SweepSettings> {
    return SWEEP_OVERRIDE.with(|slot| {
        return slot.borrow().clone();
    });
}

/// What:
/// `pub(crate) fn arm_sweep_for_test(settings: Option<SweepSettings>)` arms this thread's sweep with `settings`
/// and forgets that this process swept,
/// and `None` disarms it.
/// Why:
/// A control drives the whole step,
/// once-ness included,
/// and a test binary that ran another control first must be able to arm it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armSweepForTest(settings?: SweepSettings): void
/// ```
#[cfg(test)]
pub(crate) fn arm_sweep_for_test(settings: Option<SweepSettings>) {
    SWEPT.store(false, Ordering::SeqCst);
    SWEEP_OVERRIDE.with(|slot| {
        *slot.borrow_mut() = settings;
    });
}

/// The controls of this module.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
/// The fixture writers are `pub(crate)` so the controls of what a sweep prints drive the same stand-ins.
#[cfg(test)]
#[path = "control_group_sweep_tests.rs"]
pub(crate) mod tests;

/// The controls that read what a sweep prints,
/// one test of this binary started again with its standard error captured.
/// `#[path]` keeps its file beside this one for the same reason.
#[cfg(test)]
#[path = "control_group_sweep_reports_tests.rs"]
mod control_group_sweep_reports_tests;

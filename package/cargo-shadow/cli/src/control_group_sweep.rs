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
//! The pattern is the manager's own filter on the unit's name,
//! so what the question answers is every loaded unit of that shape in this account,
//! whatever made it:
//! a run of this program,
//! a person's own `systemd-run --unit=cargo-shadow-...`,
//! a probe of this repository's rounds,
//! and this crate's own suite,
//! which plants real empty units of that shape under this account's manager.
//! A unit whose own directory is not in the slice this run is about to write in is listed and left:
//! the kernel's two files are read beside that slice and nowhere else,
//! so a scope another slice holds is not judged here at all.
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
//!
//! The clock every age of the sweep is read on is the kernel's `CLOCK_MONOTONIC`,
//! and its reading is the system call `monotonic_now` makes.
//! Why that clock and not `/proc/uptime`:
//! the manager's `ActiveEnterTimestampMonotonic` is `CLOCK_MONOTONIC` in microseconds
//! (`man 5 org.freedesktop.systemd1`,
//! the paragraph naming the eight `...TimestampMonotonic` properties),
//! and `man 2 clock_gettime` says that clock "does not count time that the system is suspended",
//! where `man 5 proc_uptime` says `/proc/uptime`'s first number is "the uptime of the system (including time spent in
//! suspend)".
//! A subtraction across the two spends the grace of every active,
//! empty scope after a suspend of D seconds,
//! because each such unit then reads D seconds older than it is.
//! A stamp of `0` is not a moment on that clock:
//! it is what the manager answers where it has no stamp,
//! so a unit carrying one has no age this sweep can place and is left
//! (`doc/troubleshooting/systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md`).

/// What:
/// `use crate::constants::WARNING_LEAD;` imports the text every warning this crate prints begins with.
/// Why:
/// The three lines this step words as warnings begin with the one lead,
/// so the words are read here and not typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WARNING_LEAD } from 'crate/constants';
/// ```
use crate::constants::WARNING_LEAD;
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
/// `use std::io;` imports the standard library's input/output module so this file can name it unqualified.
/// Why:
/// The kernel's two reads answer an `io::Result`,
/// and the last look a sweep makes is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an I/O failure is an ordinary thrown Error in TS
/// ```
use std::io;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The last look a sweep makes is handed a borrowed path and the slice's own path is owned.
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
/// `use std::time::Duration;` imports a span of time (its sibling `Instant` is a reading of the monotonic clock).
/// Why:
/// The grace,
/// the bound,
/// the whole sweep's budget and the reading of the clock are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;
/// What:
/// `use std::time::Instant;` imports one reading of the monotonic clock,
/// and the difference between two of them.
/// Why:
/// The whole sweep's budget is spent by wall time,
/// so it is counted from a reading taken when the step begins,
/// not from a number of units judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now()
/// ```
use std::time::Instant;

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
/// with a median of 20.56 ms
/// (the 300 readings' median,
/// `statistics.median` of `fromSpawnToPopulatedMicros`,
/// where the table gives 4,328 to 163,177 microseconds).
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

/// The whole time a sweep may take,
/// the one question to the manager and every stop it asks included.
/// Why it is a bound of its own:
/// one bound per question stops a manager that does not answer,
/// and nothing bounded how many questions the number of leftover units could make it ask:
/// a manager that answers the listing and then stalls on every stop held a run for a stop's bound once per unit.
/// The measurement beside it:
/// the one question to this host's manager measured 4.4 ms to 18.8 ms with a median of 5.7 ms over forty calls on
/// 2026-11-30 at load average 21 on 6 CPUs,
/// and removing an empty group's unit took 0.7 ms to 307 ms on the same host on 2026-11-30,
/// so ten seconds is 32 times the slowest removal measured and 1,700 times the median question.
/// What it leaves a call:
/// the smallest bound in this tool is a Git call's 60 s (`GIT_CALL_SECONDS`),
/// and the sweep runs inside it,
/// so ten seconds leaves that call fifty.
/// What it gives up:
/// a sweep that is still meeting unanswered stops when the ten seconds are gone stops asking and says so,
/// and the units it left are cleared by a later run,
/// by their own deadline or by a manager reload.
pub(crate) const SWEEP_TOTAL_BOUND: Duration = Duration::from_secs(10);

/// The units a sweep looks at:
/// this package's own scope prefix and the `.scope` suffix,
/// read by the manager itself,
/// so a unit of another name is never listed to the sweep.
pub(crate) const SCOPE_GLOB: &str = "cargo-shadow-*.scope";

/// Why a sweep judged a scope abandoned when its group once held a process:
/// the sentence a person reads beside the unit's name.
/// What it does not say:
/// whose run left the unit.
/// The kernel's two files show that the group held a process and holds none now,
/// and they cannot show who started the unit,
/// nor whether the run that started it ended a minute ago or an hour ago,
/// so the line says the fact the sweep read and nothing more.
const HELD_A_PROCESS: &str = "its control group held a process and holds none now";

/// The last look the binary's own settings carry:
/// the kernel's read of a group's `populated` line.
const THE_KERNEL_S_READ: LastLook = &populated_at;

/// What:
/// `pub(crate) type LastLook = &'static dyn Fn(&Path) -> io::Result<bool>` is the shape of the read a sweep makes just
/// before it stops a unit:
/// it answers whether the group holds a member.
/// Why:
/// The binary passes the kernel's own read and a control passes one that answers what the control armed,
/// so the read is a value of the settings rather than a call written into the step;
/// it is a borrowed trait object and not a function pointer because it is stored in settings that are cloned,
/// and a boxed closure would make the settings own and free it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LastLook = (directory: string) => boolean
/// ```
pub(crate) type LastLook = &'static dyn Fn(&Path) -> io::Result<bool>;

/// What one sweep is given.
/// It does not derive `Debug`:
/// the last look it carries is a trait object,
/// which no `Debug` implementation is written for,
/// and a sweep is described by the lines it answers rather than by its settings.
#[derive(Clone)]
pub(crate) struct SweepSettings {
    /// The program that asks this account's manager.
    pub(crate) systemctl: String,
    /// The directory of the slice the scopes are made in.
    pub(crate) slice_dir: PathBuf,
    /// How long this machine's `CLOCK_MONOTONIC` clock has run,
    /// which is the clock the manager's `ActiveEnterTimestampMonotonic` is on.
    /// It is handed in rather than read here,
    /// so a control can put a unit any age it likes without waiting for that age,
    /// and so a control can inject the difference a suspend makes between this clock and the boot-time one.
    pub(crate) monotonic: Duration,
    /// What:
    ///     The read made just before a unit is stopped,
    ///     taken as `LastLook`.
    ///     Its siblings are a boxed closure,
    ///     which the settings would then have to own and free,
    ///     and a generic parameter,
    ///     which would make every caller of the step write the type out.
    /// Why:
    ///     The kernel's own read (`populated_at`) is what the binary passes,
    ///     and a control's kernel files are text a test writes,
    ///     so a control replaces this one read to show it carrying the decision alone.
    pub(crate) last_look: LastLook,
    /// How old an empty scope whose group never held a process must be before it is stopped.
    pub(crate) grace: Duration,
    /// How long the one question to the manager may take.
    pub(crate) bound: Duration,
    /// How long the whole sweep may take,
    /// the question and every stop it asks included.
    pub(crate) total: Duration,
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
/// The last look at a group is the kernel's own read (`populated_at`),
/// and a control hands in another one through `sweep_with` to hold that one read on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweep(settings: SweepSettings): SweepReport
/// ```
pub(crate) fn sweep(settings: &SweepSettings) -> SweepReport {
    // What:     `sweep_with(settings)` runs the step with the last look the settings name.
    // Why:      The binary has one last look and a control another, and the settings carry which.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sweepWith(settings);
    // ```
    return sweep_with(settings);
}

/// What:
/// `pub(crate) fn sweep_with(settings: &SweepSettings) -> SweepReport` is the step,
/// making its last look through `settings.last_look`.
/// Why:
/// A control's kernel files are text a test writes,
/// and they cannot change between two reads of one sweep,
/// so the only way to show that read carrying the decision alone is for the settings to name another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sweepWith(settings: SweepSettings): SweepReport
/// ```
pub(crate) fn sweep_with(settings: &SweepSettings) -> SweepReport {
    // What: `began` is the moment this sweep's whole budget is counted from.
    // Why: the budget covers the one question and every stop, so it is one clock for the whole step.
    let began: Instant = Instant::now();
    // What: `units_the_manager_loads(settings, settings.bound.min(settings.total))` asks the manager which units of this
    // kind exist, within the smaller of that question's own bound and what is left of the whole sweep's.
    // Why: a manager that cannot be asked leaves the line below and nothing else; no unit is guessed at.
    let listed: Vec<Listed> = match units_the_manager_loads(settings, settings.bound.min(settings.total)) {
        Ok(found) => found,
        Err(reason) => {
            return SweepReport {
                lines: vec![format!(
                    "{WARNING_LEAD}the scopes an earlier run may have left were not looked for ({reason})"
                )],
            };
        }
    };
    // What: `lines` collects one sentence per unit this sweep judged abandoned.
    // Why: the caller prints them as they are, so the words a person reads are built where the facts are.
    let mut lines: Vec<String> = Vec::new();
    for (judged, listed_unit) in listed.iter().enumerate() {
        // What: `left` is how much of the whole sweep's budget is still unspent, and zero means the sweep is over.
        // Why: the number of leftovers a manager stalls on must not decide how long a run is held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = Math.max(0, total - (performance.now() - began))
        // ```
        let left: Duration = settings.total.saturating_sub(began.elapsed());
        if left.is_zero() {
            lines.push(format!(
                "{WARNING_LEAD}the sweep stopped looking after its {} s budget, with {} of {} scope(s) not judged, because a stop it asked was not answered in time",
                settings.total.as_secs(),
                listed.len() - judged,
                listed.len()
            ));
            break;
        }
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
        // A control hands in another read through `SweepSettings::last_look`, because a fixture's kernel files cannot
        // change between two reads of one sweep.
        match (settings.last_look)(&directory) {
            Ok(false) => {}
            _anything_else => continue,
        }
        // What: `stop_and_report(settings, &listed_unit.unit, &reason, RETIRE_BOUND.min(left))` asks for the stop under the
        // smaller of that stop's bound and what is left, and answers the line a person reads, or nothing when the manager
        // says the unit was already gone.
        // Why: a line that claimed a stop this sweep did not make would be false, a collected unit needs no line, and a
        // stop must not outlast the whole step's budget.
        if let Some(line) = stop_and_report(settings, &listed_unit.unit, &reason, RETIRE_BOUND.min(left)) {
            lines.push(line);
        }
    }
    return SweepReport {
        lines,
    };
}

/// What:
/// `fn units_the_manager_loads(settings: &SweepSettings, bound: Duration) -> Result<Vec<Listed>, String>` asks the
/// manager for every `cargo-shadow-*.scope` unit it loads,
/// with the state and the age each one has,
/// and gives the question `bound` to answer in.
/// Why:
/// One question per sweep is the whole price a run pays for it,
/// the manager's own pattern matching is what keeps a unit of another name out of the answer,
/// and the bound handed in is the smaller of the question's own and what is left of the whole sweep's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitsTheManagerLoads(settings: SweepSettings, boundMs: number): Listed[]  // throws the reason
/// ```
fn units_the_manager_loads(
    settings: &SweepSettings,
    bound: Duration,
) -> Result<Vec<Listed>, String> {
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
    return match run_asking(&settings.systemctl, &arguments, &[], bound) {
        Ok(answered) if answered.status.success() => {
            // What: `String::from_utf8_lossy` reads the manager's answer as text, and `parse_listing` turns it into
            // one record per unit.
            // Why: a unit is judged from what the manager said about it and from nothing else.
            Ok(parse_listing(
                &String::from_utf8_lossy(&answered.out),
                settings.monotonic,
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
/// `fn parse_listing(text: &str, monotonic: Duration) -> Vec<Listed>` turns the manager's answer into one record per
/// unit.
/// Why:
/// The answer is the three properties written one after another for each unit,
/// and this reads them in any order inside one unit's record.
/// The one order it needs is the manager's own:
/// a record is opened by its `Id=` line,
/// so a property printed before the first name belongs to no unit and is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseListing(text: string, monotonicMs: number): Listed[]
/// ```
fn parse_listing(
    text: &str,
    monotonic: Duration,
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
    // Why: it is the unit's age on the clock the manager stamps it on.
    let mut since: Option<u64> = None;
    for line in text.lines() {
        // What: `strip_prefix("Id=")` matches the line that opens a unit's record.
        // Why: every property this sweep asked for starts with its own name.
        if let Some(name) = line.strip_prefix("Id=") {
            if let Some(previous) = unit.take() {
                found.push(listed_from(previous, active, since, monotonic));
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
        found.push(listed_from(last, active, since, monotonic));
    }
    return found;
}

/// What:
/// `fn listed_from(unit, active, since, monotonic) -> Listed` completes one unit's record,
/// with its age on the clock the manager stamped it on.
/// Why:
/// Both exits of the walk above need the same three fields turned into one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedFrom(unit: string, active: boolean, since: number | undefined, monotonicMs: number): Listed
/// ```
fn listed_from(
    unit: String,
    active: bool,
    since: Option<u64>,
    monotonic: Duration,
) -> Listed {
    // What: `began` is the moment the unit became active, as a span since boot, and the `if` hands `None` on for the
    // one value the manager answers where it has no stamp: it writes `0` for a unit that never became active
    // (measured on `systemd 262 (262.2-1-arch)`, `doc/troubleshooting/systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md`).
    // `checked_sub` then answers `None` when that moment is later than this reading of the clock.
    // Why: a unit without an age this machine can place is one no grace can decide about, and a zero read as an age
    // would be the machine's whole uptime, which is past every grace.
    let active_for: Option<Duration> = since
        .filter(|stamp| return *stamp > 0)
        .map(Duration::from_micros)
        .and_then(|began| {
            return monotonic.checked_sub(began);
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
/// `fn stop_and_report(settings, unit, why, bound) -> Option<String>` asks the manager to stop one unit once and answers the
/// line a person reads,
/// or `None` when the unit was already gone.
/// Why:
/// The stop is the same one question the end of a run asks,
/// so its refusals and its "already collected" answer are read the same way here,
/// and the line says a stop only when the manager carried one out.
/// The bound handed in is the smaller of `RETIRE_BOUND` and what is left of the whole sweep's budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopAndReport(settings: SweepSettings, unit: string, why: string, boundMs: number): string | undefined
/// ```
fn stop_and_report(
    settings: &SweepSettings,
    unit: &str,
    why: &str,
    bound: Duration,
) -> Option<String> {
    return match retire_unit(&settings.systemctl, unit, bound) {
        // What: `Ok(StopAnswer::Stopped)` is the manager saying this request ended the unit.
        // Why: that is the one answer a line may claim a stop for.
        Ok(StopAnswer::Stopped) => {
            Some(format!("cargo-shadow: stopped the scope {unit}: {why}"))
        }
        // What: `Ok(StopAnswer::AlreadyNotLoaded)` is a unit the manager had collected before the request.
        // Why: nothing was stopped, and nothing is left to read, so the sweep says nothing.
        Ok(StopAnswer::AlreadyNotLoaded) => None,
        Err(reason) => Some(format!(
            "{WARNING_LEAD}the scope {unit} may still be loaded: {reason}"
        )),
    };
}

/// What:
/// `pub(crate) fn monotonic_now() -> Duration` is how far this machine's `CLOCK_MONOTONIC` clock has run.
/// Why:
/// The manager's `ActiveEnterTimestampMonotonic` is microseconds of that clock,
/// so the age of a unit is this reading minus that stamp,
/// and no clock that counts a suspend and no wall clock that can jump is part of it.
/// A reading that cannot be placed answers zero,
/// which makes no unit ever old enough:
/// the sweep then stops only the groups the kernel proves have run.
/// It is what the binary's own settings carry (`settings_of`),
/// so no file name and no fallback file is part of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function monotonicNow(): number
/// ```
pub(crate) fn monotonic_now() -> Duration {
    // What: `rustix::time::clock_gettime` is the kernel's `clock_gettime`, `ClockId::Monotonic` is `CLOCK_MONOTONIC`,
    //  and `Timespec` is the pair of whole seconds and nanoseconds it answers.
    // Why: the clock the manager stamps a unit on is this one, and the reading never fails for it.
    let read: rustix::time::Timespec =
        rustix::time::clock_gettime(rustix::time::ClockId::Monotonic);
    // What: `u64::try_from(read.tv_sec)` is the whole seconds as an unsigned count and `u32::try_from(read.tv_nsec)`
    //  the nanoseconds, each answering `None` where the value does not fit.
    // Why: a reading before boot is no age, and this step must never fail a run.
    let seconds: u64 = match u64::try_from(read.tv_sec) {
        Ok(found) => found,
        Err(_before_boot) => return Duration::ZERO,
    };
    let nanoseconds: u32 = match u32::try_from(read.tv_nsec) {
        Ok(found) => found,
        Err(_not_a_fraction_of_a_second) => return Duration::ZERO,
    };
    return Duration::new(seconds, nanoseconds);
}

/// What:
/// `fn boottime_from_uptime_text(text: &str) -> Option<Duration>` reads the first field of `/proc/uptime`,
/// which is `CLOCK_BOOTTIME` in seconds with two decimals.
/// Why:
/// It is kept beside the clock the ages are read on because it is the wrong one:
/// the control of this module uses it as the arm that must stop a unit,
/// which proves the injected suspend stands between the two clocks.
/// No production call reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boottimeFromUptimeText(text: string): number | undefined
/// ```
#[cfg(test)]
fn boottime_from_uptime_text(text: &str) -> Option<Duration> {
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
/// this machine's reading of `CLOCK_MONOTONIC`,
/// the read just before a stop,
/// and the two constants above.
/// Why:
/// The route names the very manager and slice the run's own scope will live in,
/// so the sweep looks where the run is about to write,
/// and the uptime and the last look are named in one place for the mended control (L-4 of the alpha.28 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsFor(route: Route): SweepSettings | undefined
/// ```
#[cfg(not(test))]
fn settings_for(route: &Route) -> Option<SweepSettings> {
    // What:     `Some(settings_of(route))` is the route's manager and slice with this machine's own clock reading,
    //           the kernel's own last look and the three shipped constants.
    // Why:      The whole of what the binary sweeps with is written in `settings_of`, where a control reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return settingsOf(route);
    // ```
    return Some(settings_of(route));
}

/// What:
/// `fn settings_of(route: &Route) -> SweepSettings` is what a run sweeps with:
/// the manager and the slice the route already names,
/// this machine's own reading of `CLOCK_MONOTONIC`,
/// the kernel's own last look,
/// and the three shipped constants.
/// Why:
/// The route names the very manager and slice the run's own scope will live in,
/// so the sweep looks where the run is about to write;
/// and this is the one place those five values meet,
/// so a control reads them here instead of inferring them from what a sweep did
/// (L-4 of the alpha.28 read:
/// the production arm had no control at all).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsOf(route: Route): SweepSettings
/// ```
fn settings_of(route: &Route) -> SweepSettings {
    return SweepSettings {
        systemctl: route.systemctl.clone(),
        slice_dir: route.slice_dir.clone(),
        monotonic: monotonic_now(),
        last_look: THE_KERNEL_S_READ,
        grace: SWEEP_GRACE,
        bound: SWEEP_BOUND,
        total: SWEEP_TOTAL_BOUND,
    };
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

//! What:
//! The stop of the scope unit that an earlier run's open journal names,
//! made by the run that recovers that journal,
//! and only when the scope behind it is shown abandoned.
//! Why:
//! A run killed in the window before the manager attached its launcher,
//! and a run whose scope the manager was never told had emptied,
//! each leave a `cargo-shadow-<token>.scope` unit `active (running)` with no member in it
//! and nothing in the package to clear it
//! (`doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md`;
//! the owner's answer of 2026-11-30,
//! "What clears a scope a `cargo-shadow` run leaves").
//! The journal a killed run leaves open names the unit,
//! so no listing and no guess is needed,
//! and the next run in the same workspace is what meets it.
//! The stop is asked only after the recovery's own assessment has cleared every open journal of the workspace,
//! which is the gate before any of them is settled:
//! until then a member of the earlier run may still be writing,
//! and an empty scope may be one the manager has not filled yet.
//! A stop that does not answer holds the recovery for its bound,
//! once for each scope the journal names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // journal-abandoned-scope.ts
//! export function stopAbandonedScopes(journalDirectory: string, messages: string[]): void
//! ```

/// Imports `std::cell::RefCell` for the test-only program override of this file.
#[cfg(test)]
use std::cell::RefCell;
/// Imports `std::fs` to read the journal's own record of the scopes it made.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `std::time::Duration` for the two bounds of the stop.
use std::time::Duration;
/// Imports `std::time::Instant` for the deadline the whole step is counted from.
use std::time::Instant;

/// Imports the one stop request the end of a run already makes,
/// its bound's sibling type and the answers it gives,
/// so a recovery asks the manager in the same words and knows which one it got.
use crate::control_group::retire::{
    StopAnswer,
    retire_unit,
};
/// Imports the launcher verdict,
/// the record of a scope,
/// the kernel's view of a recorded scope,
/// their parser and the recorded members.
use crate::control_group::{
    LauncherState,
    Record,
    ScopeState,
    View,
    launcher_state,
    parse_record,
    recorded_scope_state,
};
/// Imports the name of the journal file that records a run's scopes.
use crate::journal::GROUPS_FILE;

/// How long the manager is given to answer the one stop request this step makes.
/// The span is the owner's:
/// the answer of 2026-11-30
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "What clears a scope a `cargo-shadow` run leaves")
/// says the recovery "runs `systemctl --user --no-ask-password stop <that unit>` once,
/// bounded at 5 s".
/// The measurement beside it is context and not its source:
/// a `systemctl --user stop` of an empty `cargo-shadow-*.scope` answered in 3.8 ms
/// (median of twelve calls on this host on 2026-11-27,
/// systemd 262.2-1-arch),
/// so five seconds only ends a manager that does not answer at all.
/// `AGENTS.md` rule `LQM` asks for the owner's decision or a measurement beside a shipped limit,
/// and rule `OLR` keeps a limit nobody here owns out of the code;
/// this one is the owner's own number.
pub(crate) const ABANDONED_SCOPE_STOP_BOUND: Duration = Duration::from_secs(5);

/// The whole time the stop this step asks may take,
/// once for every scope every open journal of one workspace names.
/// Why it is a bound of its own:
/// the owner's answer bounds one stop at five seconds,
/// and the number of scopes and journals decides how many of those a recovery is held for while it holds the
/// workspace lock.
/// Where the number comes from:
/// it is the owner's own five seconds twice,
/// and the measurement beside the per-scope bound is a 3.8 ms median for one stop on this host on 2026-11-27,
/// so ten seconds is 2,600 times a stop and a step that meets an unanswered one twice ends rather than waits again.
/// What it gives up:
/// a recovery still meeting unanswered stops when the ten seconds are gone stops asking
/// and says how many scopes it did not ask about.
/// It goes on with that journal as it does with any other one it cleared,
/// settling it,
/// making it durable and removing it,
/// so an ordinary journal leaves no record of those units for a later run to read,
/// and what ends them is the sweep,
/// the unit's own deadline or a manager reload.
/// A journal the recovery cannot settle stays open,
/// with a line saying what failed,
/// and the next recovery reads its records and asks about those units again;
/// a journal it settled and could not remove carries the completion marker,
/// so a later run only finishes and removes that one.
pub(crate) const ABANDONED_SCOPE_TOTAL_BOUND: Duration = Duration::from_secs(10);

/// The program that asks this account's manager to stop a unit.
/// Why:
/// It is the name the end of a run passes for the same request (`control_group_retire.rs`),
/// so a person who copies a warning off this step runs the same program.
/// It is compiled out of a test build,
/// whose step asks only the program a control handed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEMCTL = 'systemctl'
/// ```
#[cfg(not(test))]
const SYSTEMCTL: &str = "systemctl";

#[cfg(test)]
thread_local! {
    /// What:
    /// `PROGRAM_FOR_TEST` holds the program a test of the recovery hands in,
    /// in place of `systemctl`.
    /// Why:
    /// A recovery control must be able to show what the step asked the manager,
    /// and must never ask this machine's manager with a journal of its own making.
    static PROGRAM_FOR_TEST: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What:
/// `pub(crate) fn use_program_for_test(program: Option<String>)` makes the recoveries of this thread ask `program`
/// (`None` restores `systemctl`).
/// Why:
/// A recovery control stands a program in for the manager,
/// so the one question this step asks is a line the test reads,
/// and this machine's manager is never asked to stop a stand-in's unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function useProgramForTest(program?: string): void
/// ```
#[cfg(test)]
pub(crate) fn use_program_for_test(program: Option<String>) {
    PROGRAM_FOR_TEST.with(|slot| {
        *slot.borrow_mut() = program;
    });
}

/// The program a test build asks when its own thread handed none in:
/// a name no program has,
/// so no control reaches this machine's manager by saying nothing.
/// Why:
/// A test fixture's empty directory and a recorded launcher can look exactly like a leftover,
/// and the one place that may ask the manager from a test is a control that names `systemctl` itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_MANAGER_WAS_HANDED_IN = 'cargo-shadow-no-manager-was-handed-in'
/// ```
#[cfg(test)]
const NO_MANAGER_WAS_HANDED_IN: &str = "cargo-shadow-no-manager-was-handed-in";

/// What:
/// `fn the_manager_program() -> String` is the program the stop is asked through.
/// Why:
/// Production asks `systemctl`;
/// a test build answers the program its own thread handed in (`use_program_for_test`),
/// and a name no program has when the thread handed none in,
/// so a test asks this machine's manager only where it names the program itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theManagerProgram(): string
/// ```
fn the_manager_program() -> String {
    #[cfg(test)]
    {
        let handed_in: Option<String> = PROGRAM_FOR_TEST.with(|slot| {
            return slot.borrow().clone();
        });
        // What:     `unwrap_or_else(...)` uses the placeholder name when nothing was handed in.
        // Why:      A control that forgot to hand a program in must not stop a unit on this machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handedIn ?? NO_MANAGER_WAS_HANDED_IN
        // ```
        return handed_in.unwrap_or_else(|| {
            return NO_MANAGER_WAS_HANDED_IN.to_string();
        });
    }
    #[cfg(not(test))]
    {
        // What:     `SYSTEMCTL.to_string()` allocates an owned `String` from the borrowed constant.
        // Why:      The stop request takes an owned program name for the life of the question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return SYSTEMCTL
        // ```
        return SYSTEMCTL.to_string();
    }
}

/// A scope the journal lists and shows abandoned:
/// its writer is recorded stopped,
/// and the kernel still shows a directory for it.
struct AbandonedScope {
    /// The directory of the scope in the cgroup file system,
    /// as the journal recorded it.
    path: PathBuf,
    /// The inode number of the cgroup namespace the scope was made in.
    namespace: u64,
    /// How the directory that holds the scope was seen when it was recorded.
    parent_view: View,
}

/// What:
/// `fn records_of(directory: &Path) -> Vec<Record>` reads the records a journal wrote about the scopes it made.
/// Why:
/// The recovery has already judged this file,
/// so a line that cannot be read here is left out rather than reported twice:
/// nothing is stopped on the strength of a record that was not understood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordsOf(journalDirectory: string): Record[]
/// ```
fn records_of(directory: &Path) -> Vec<Record> {
    let path: PathBuf = directory.join(GROUPS_FILE);
    let text: String = match fs::read_to_string(&path) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut records: Vec<Record> = Vec::new();
    for line in text.lines() {
        // What:     `if let Ok(record) = parse_record(line)` keeps only the lines this package's own reader understands.
        // Why:      A line it does not understand is what the recovery's refusal is for,
        //           and a stop must not rest on a guess about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = tryParseRecord(line)
        // if (record === undefined) continue
        // records.push(record)
        // ```
        if let Ok(record) = parse_record(line) {
            records.push(record);
        }
    }
    return records;
}

/// What:
/// `fn scopes_shown_abandoned(records: &[Record]) -> Vec<AbandonedScope>` is every scope the journal lists whose launcher it records as
/// gone.
/// Why:
/// The launcher becomes the program,
/// so a launcher recorded as gone can never enter the scope later,
/// and an empty scope read after that is final
/// (`journal_unready_assessment.rs` asks the same question in the same order).
/// A scope with no launcher line waits for a person's acknowledgement instead,
/// and a launcher that cannot be inspected is not gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopesShownAbandoned(records: Record[]): AbandonedScope[]
/// ```
fn scopes_shown_abandoned(records: &[Record]) -> Vec<AbandonedScope> {
    let mut found: Vec<AbandonedScope> = Vec::new();
    let mut already_named: Vec<PathBuf> = Vec::new();
    for record in records {
        let Record::Scope {
            namespace,
            parent_view,
            path,
        } = record
        else {
            continue;
        };
        // A scope listed twice is one unit, and it is asked about once.
        if already_named.contains(path) {
            continue;
        }
        already_named.push(path.clone());
        if !the_launcher_is_recorded_gone(records, path) {
            continue;
        }
        found.push(AbandonedScope {
            path: path.clone(),
            namespace: *namespace,
            parent_view: *parent_view,
        });
    }
    return found;
}

/// What:
/// `fn the_launcher_is_recorded_gone(records: &[Record], path: &Path) -> bool` says whether the journal notes a launcher for this scope
/// and shows that its process is gone.
/// Why:
/// A gone launcher can never join the scope,
/// which is the one fact that makes an empty scope final;
/// a missing line,
/// a torn one and an unreadable launcher all leave the scope unsettled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLauncherIsRecordedGone(records: Record[], path: string): boolean
/// ```
fn the_launcher_is_recorded_gone(
    records: &[Record],
    path: &Path,
) -> bool {
    // The launcher line of a scope comes after the scope line, so the last one written for this path is the one that counts.
    for record in records.iter().rev() {
        if let Record::Launcher {
            pid,
            start,
            pid_namespace,
            path: noted,
        } = record
            && noted == path
        {
            // What:     `launcher_state(...)` is the one `/proc` question the recovery's assessment asks, and `matches!` tests for its
            //           "gone" answer.
            // Why:      A launcher classified alive blocks, and one that cannot be inspected is not gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return launcherState(pid, start, pidNamespace).kind === 'gone'
            // ```
            return matches!(
                launcher_state(*pid, *start, *pid_namespace),
                LauncherState::Gone
            );
        }
    }
    return false;
}

/// What:
/// `fn unit_name(directory: &Path) -> Option<String>` is the unit a scope's own directory is named after,
/// when that name is one of this package's own scope names.
/// Why:
/// The manager knows a scope's directory by the last part of its path,
/// so the name comes from the journal's record and from nowhere else;
/// and a recorded path whose name is not a `cargo-shadow-*.scope` names a unit this package did not start,
/// which is never stopped,
/// because a tool stops only what it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitName(scopeDirectory: string): string | undefined
/// ```
fn unit_name(directory: &Path) -> Option<String> {
    // What:     `to_str()` answers the last part of the path only when its bytes are text (UTF-8), and the `?` leaves this function
    //           with `None` when the path has no last part or that part is not text. The sibling `to_string_lossy()` would put
    //           replacement characters where the bytes were, and that is a name no unit has.
    // Why:      Neither a path with no last part nor a name that is not text names a unit the manager could load, so no request is
    //           made for one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = directory.fileName()
    // if (name === undefined) return undefined
    // ```
    let name: &str = directory.file_name().and_then(std::ffi::OsStr::to_str)?;
    // What:     `strip_prefix(...)` and `strip_suffix(...)` remove the two affixes of a name this package gives a scope, and
    //           `unwrap_or("")` answers an empty token for a name that lacks either one.
    // Why:      What is left is the token between them, and only a name with one is a scope of this package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = name.startsWith('cargo-shadow-') && name.endsWith('.scope')
    //   ? name.slice('cargo-shadow-'.length, -'.scope'.length)
    //   : ''
    // ```
    let token: &str = name
        .strip_prefix("cargo-shadow-")
        .and_then(|rest| {
            return rest.strip_suffix(".scope");
        })
        .unwrap_or("");
    if token.is_empty() {
        return None;
    }
    // What:     `Some(name.to_string())` wraps an owned copy of the name, which is the borrow's owner from here on.
    // Why:      The caller passes the name to the stop request, which takes an owned value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return name
    // ```
    return Some(name.to_string());
}

/// What:
/// `pub(crate) fn stop_abandoned_scopes(directory: &Path, messages: &mut Vec<String>, deadline: Instant)` asks the manager to stop
/// each scope unit this journal names whose scope is shown abandoned,
/// once for each,
/// inside the deadline the whole recovery is given,
/// and says what happened for each one that was stopped or could not be.
/// Why:
/// The recovery reaches this only for an open journal whose containment assessment cleared it,
/// so every writer of the earlier run is shown stopped before any unit is touched,
/// and only a unit this workspace's own earlier run started and recorded is ever named.
/// The scope's own directory must still be there,
/// and its `populated` line must read 0:
/// a collected scope is the manager's to free,
/// a scope with a member is never stopped over,
/// and a scope whose state cannot be told is left alone without a word,
/// because the journal's own assessment already said what it could not prove.
/// Every call carries `--user` and `--no-ask-password`,
/// and a manager that is not there,
/// refuses,
/// or does not answer inside the bound is one warning and no second request.
/// The deadline is the caller's,
/// so every journal of one recovery spends one budget rather than one each,
/// and a step that is out when the next scope comes says how many it left
/// while the caller settles the journal as it settles any other one it cleared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stopAbandonedScopes(journalDirectory: string, messages: string[], deadline: Instant): void
/// ```
pub(crate) fn stop_abandoned_scopes(
    directory: &Path,
    messages: &mut Vec<String>,
    deadline: Instant,
) {
    let records: Vec<Record> = records_of(directory);
    let program: String = the_manager_program();
    let abandoned: Vec<AbandonedScope> = scopes_shown_abandoned(&records);
    for (asked, scope) in abandoned.iter().enumerate() {
        // What:     `recorded_scope_state(...)` is the kernel's answer about the scope, read in the namespace and the view the journal
        //           recorded.
        // Why:      Only a directory that is there and reads `populated 0` is the leftover state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recordedScopeState(scope.namespace, scope.parentView, scope.path) !== 'empty') continue
        // ```
        if recorded_scope_state(scope.namespace, scope.parent_view, &scope.path)
            != ScopeState::Empty
        {
            continue;
        }
        let unit: String = match unit_name(&scope.path) {
            Some(found) => found,
            None => continue,
        };
        // What:     `left` is how much of the whole step's budget is still unspent, and zero means it is over.
        // Why:      the number of scopes and journals must not decide how long a recovery holds the workspace lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = Math.max(0, deadline - now())
        // ```
        let left: Duration = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            messages.push(format!(
                "the scope stop of this recovery spent its {} s budget, so {} of {} scope unit(s) of earlier runs were not asked about; what ends a unit it did not ask about is the sweep of a later run's scope, the unit's own deadline or a manager reload, and only a journal this recovery cannot settle stays open for a later recovery to ask about them again",
                ABANDONED_SCOPE_TOTAL_BOUND.as_secs(),
                abandoned.len() - asked,
                abandoned.len()
            ));
            return;
        }
        // What:     `retire_unit(...)` runs `systemctl --user --no-ask-password stop <unit>` once under the smaller of
        //           the per-scope bound and what is left, and answers `Ok` for a manager that carried the stop out and for
        //           one that does not load the unit (exit status 5).
        // Why:      The request the end of a run makes is used rather than a second spelling of it:
        //           one place decides the flags, the bound, the "not loaded" status and the reaping of a killed program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answered = retireUnit(program, unit, Math.min(ABANDONED_SCOPE_STOP_BOUND, left))
        // ```
        match retire_unit(&program, &unit, ABANDONED_SCOPE_STOP_BOUND.min(left)) {
            // What:     `Ok(StopAnswer::Stopped)` is the manager having carried the stop out.
            // Why:      That is the one answer worth a line: the unit was there, and this request ended it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'stopped': messages.push(...)
            // ```
            Ok(StopAnswer::Stopped) => messages.push(format!(
                "the scope unit {unit} of an earlier run in this workspace was left loaded with no process in it, so it was stopped"
            )),
            // What:     `Ok(StopAnswer::AlreadyNotLoaded)` is the manager not loading the unit at all, which is a unit it collected
            //           before this request: nothing was stopped, and nothing is said.
            // Why:      A line saying it was stopped would claim a stop this recovery did not make.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'already-not-loaded': break
            // ```
            Ok(StopAnswer::AlreadyNotLoaded) => {}
            // What:     `Err(reason)` is a manager that refused, could not be reached, or did not answer inside the bound.
            // Why:      The unit may still be loaded, and the line says what is shown rather than what was expected: a request that
            //           was killed at the bound may have reached the manager all the same.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'error': messages.push(...reason...)
            // ```
            Err(reason) => messages.push(format!(
                "the scope unit {unit} of an earlier run in this workspace was left loaded with no process in it, and the stop asked of the user manager is not shown to have happened ({reason})"
            )),
        }
    }
}

/// The controls of this module.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "journal_abandoned_scope_tests.rs"]
mod journal_abandoned_scope_tests;

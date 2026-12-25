//! The user manager commands and questions a unit install asks without asking it to reload.
//!
//! A manager reads a unit file when it first loads that unit,
//! and a reload of the whole user manager once took 139770 ms on this workstation,
//! timed out inside the manager,
//! and ended the graphical session with every application in it
//! (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
//! So an install writes the files,
//! enables with `--no-reload` when the manager holds no copy,
//! and otherwise makes the manager let go without a reload.

/// What:
///     `use std::{thread, time::Duration};` imports the pause of the current thread and a span of time.
/// Why:
///     The wait for the manager to let go asks again at a fixed pace under a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setTimeout } from 'node:timers/promises';
/// ```
use std::{
    thread,
    time::Duration,
};

/// What:
///     `use std::process::Output;` imports what a finished program leaves:
///     how it ended and the bytes it wrote.
/// Why:
///     The caller's way of running a program answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
///     `type RunProgram = fn(..) -> Result<Output, String>` names a plain function:
///     it runs `program` with `arguments`,
///     waits at most `limit`,
///     and answers how it ended,
///     or `Err` with a sentence when it could not be run or did not end in time.
///     `&str` is borrowed text and `&[&str]` a borrowed list of it;
///     `String` (its owned sibling) carries the sentence because it outlives the call.
/// Why:
///     This crate starts no program itself,
///     so each caller keeps its own way of bounding a child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunProgram = (program: string, args: string[], limitMs: number) => Output; // throws
/// ```
pub type RunProgram =
    fn(program: &str, arguments: &[&str], limit: Duration) -> Result<Output, String>;

/// How long one manager command may take to answer,
/// so one that never answers does not hold the install forever.
pub const COMMAND_LIMIT: Duration = Duration::from_secs(60);

/// How long a wait for the manager to let go of a unit it holds may take:
/// many times the 68 to 152 ms a manager took to let go in the container measurements
/// (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`),
/// and a copy still held after that is one another loaded unit references.
pub const MANAGER_LET_GO_MILLISECONDS: u64 = 5_000;

/// Milliseconds between two askings of the manager during that wait.
pub const MANAGER_LOOK_AGAIN_MILLISECONDS: u64 = 100;

/// What:
///     `answer_of` runs one program and turns its answer into its standard output or one reason.
///     `?` returns the runner's own sentence at once.
///     `String::from_utf8_lossy(..)` reads bytes as text and `.to_string()` makes an owned copy.
/// Why:
///     `systemctl` and `loginctl` are read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(run: RunProgram, program: string, args: string[]): string // throws
/// ```
pub(crate) fn answer_of(
    run: RunProgram,
    program: &str,
    arguments: &[&str],
) -> Result<String, String> {
    let output: Output = run(program, arguments, COMMAND_LIMIT)?;
    if output.status.success() {
        // What: `Ok(..)` is the success side of `Result`.
        // Why: the text goes back to the caller.
        return Ok(String::from_utf8_lossy(&output.stdout).to_string());
    }
    // What: `Err(..)` is the failure side; `trim` cuts the line end.
    // Why: the program's own words are the reason.
    return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
}

/// What:
///     `systemctl` asks this account's manager:
///     `--user` is that manager and `--no-ask-password` keeps a request from opening a password dialog.
/// Why:
///     Every manager call of an install names the user manager and is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemctl(run: RunProgram, args: string[]): string // throws
/// ```
pub fn systemctl(
    run: RunProgram,
    arguments: &[&str],
) -> Result<String, String> {
    // What: `Vec<&str>` is a growable list of borrowed words (a fixed array could not take the caller's words);
    // `vec![..]` writes its first items and `extend_from_slice` appends the others.
    // Why: the two manager-wide words go in front of the call's own.
    let mut full: Vec<&str> = vec!["--user", "--no-ask-password"];
    full.extend_from_slice(arguments);
    // What: `&full` lends the list.
    // Why: the runner only reads it.
    return answer_of(run, "systemctl", &full);
}

/// What:
///     `absent_unit` says whether `systemctl` refused because it does not know the unit.
/// Why:
///     A refusal from `disable`,
///     `reset-failed` or `stop` that means "no such unit" is already the state the install wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absentUnit = (reason: string): boolean => [...].some((needle) => reason.includes(needle))
/// ```
pub fn absent_unit(reason: &str) -> bool {
    // Each phrase the manager uses when the unit is not there.
    for needle in ["does not exist", "not loaded", "not found", "No such file"] {
        if reason.contains(needle) {
            return true;
        }
    }
    return false;
}

/// What:
///     `held_units` asks `systemctl --user list-units` which of these units the manager holds,
///     one line for each.
///     `Vec<String>` owns its lines,
///     where `&[&str]` would borrow from an answer that ends with this function.
/// Why:
///     `list-units` is the one question about a unit that does not load it,
///     so it tells a unit the manager already holds from one whose file it will read when first needed
///     (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldUnits(run: RunProgram, names: string[]): string[] // throws
/// ```
pub fn held_units(
    run: RunProgram,
    unit_names: &[&str],
) -> Result<Vec<String>, String> {
    let mut words: Vec<&str> = vec![
        "list-units",
        "--all",
        "--no-pager",
        "--no-legend",
        "--plain",
    ];
    words.extend_from_slice(unit_names);
    let answered: String = systemctl(run, &words)?;
    // What: `.lines()` walks the lines, `.map(str::trim)` trims each, `.filter(..)` keeps the ones that are not empty,
    // `.map(str::to_string)` copies each into owned text and `.collect()` gathers them into the list.
    // Why: one entry for each unit the manager listed.
    return Ok(answered
        .lines()
        .map(str::trim)
        .filter(|line| {
            return !line.is_empty();
        })
        .map(str::to_string)
        .collect());
}

/// What:
///     `reset_the_last_run` clears the state of a unit's last run.
///     `Result<(), String>` is "nothing,
///     or a reason":
///     `()` is the empty value.
/// Why:
///     A failed run keeps its unit loaded until that state is cleared,
///     and a loaded unit is a copy the manager will not read again without a reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resetTheLastRun(run: RunProgram, unit: string): void // throws
/// ```
pub fn reset_the_last_run(
    run: RunProgram,
    unit_name: &str,
) -> Result<(), String> {
    // What: `match` takes the answer apart; `Err(reason) if ..` is a failure whose text passes the test.
    // Why: a unit the manager does not hold is already what this wants.
    return match systemctl(run, &["reset-failed", unit_name]) {
        Ok(_) => Ok(()),
        Err(reason) if absent_unit(&reason) => Ok(()),
        Err(reason) => Err(format!(
            "could not clear the last run of {unit_name}, so the manager keeps its unit loaded: {reason}"
        )),
    };
}

/// What:
///     `stop_unit` stops one unit with `systemctl --user stop`.
/// Why:
///     A unit that is active is held by the manager until it is stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopUnit(run: RunProgram, unit: string): void // throws
/// ```
pub fn stop_unit(
    run: RunProgram,
    unit_name: &str,
) -> Result<(), String> {
    return match systemctl(run, &["stop", unit_name]) {
        Ok(_) => Ok(()),
        Err(reason) if absent_unit(&reason) => Ok(()),
        Err(reason) => Err(format!(
            "could not stop {unit_name}, so the manager may keep the copy it holds: {reason}"
        )),
    };
}

/// What:
///     `wait_for_the_manager_to_let_go` asks,
///     bounded,
///     until the manager lists none of these units,
///     and answers what it still lists.
/// Why:
///     A manager that lists none of them reads their files again when it next loads one,
///     so no reload is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForTheManagerToLetGo(run: RunProgram, names: string[]): Promise<string[]>
/// ```
pub fn wait_for_the_manager_to_let_go(
    run: RunProgram,
    unit_names: &[&str],
) -> Result<Vec<String>, String> {
    // What: `Instant` is a reading of a clock that only goes forward.
    // Why: the bound is measured from here.
    let began: std::time::Instant = std::time::Instant::now();
    // What: `loop` repeats until a `return`.
    // Why: the manager is asked again until it lets go or the bound ends.
    loop {
        let held: Vec<String> = held_units(run, unit_names)?;
        if held.is_empty() {
            return Ok(held);
        }
        if began.elapsed() > Duration::from_millis(MANAGER_LET_GO_MILLISECONDS) {
            return Ok(held);
        }
        thread::sleep(Duration::from_millis(MANAGER_LOOK_AGAIN_MILLISECONDS));
    }
}

/// What:
///     `make_the_manager_let_go` clears the last run of `service`,
///     stops `to_stop` and waits until the manager lists none of `unit_names`.
///     The answer is what it still lists.
/// Why:
///     This is the one order of steps both installs take when the manager holds a copy of a unit.
///     A service alone is stopped as its own `to_stop`;
///     with a timer it is the timer,
///     so a run that is going is not cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function makeTheManagerLetGo(run: RunProgram, service: string, toStop: string, names: string[]): Promise<string[]>
/// ```
pub fn make_the_manager_let_go(
    run: RunProgram,
    service: &str,
    to_stop: &str,
    unit_names: &[&str],
) -> Result<Vec<String>, String> {
    reset_the_last_run(run, service)?;
    stop_unit(run, to_stop)?;
    return wait_for_the_manager_to_let_go(run, unit_names);
}

/// The tests of the words the manager's refusals are read by.
#[cfg(test)]
#[path = "manager_commands_tests.rs"]
mod manager_commands_tests;

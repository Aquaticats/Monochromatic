//! What:
//! The user manager commands and questions the service install asks without asking it to reload,
//! and the sentence a person reads when the manager keeps the older copy of the unit.
//! Why:
//! A manager reads a unit file when it first loads that unit,
//! and a reload of the whole user manager once took 139770 ms on this workstation,
//! timed out inside the manager,
//! and ended the graphical session with every application in it
//! (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
//! So an install writes the file,
//! enables and starts the service with `--no-reload` when the manager holds no copy,
//! and otherwise makes the manager let go without a reload;
//! the approach is the one `package/pi-shared/subagent-driver/src/a-manager-command-of-the-pi-plugins-rebuild-unit.ts`
//! already uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lean-manager-commands.ts
//! export const systemctl = (args: string[]): string => ...
//! export const heldUnits = (names: string[]): string[] => ...
//! ```

/// Imports the bounded child runner from this crate.
/// What:
/// `output_within` runs one command with a deadline,
/// `Bound` names that deadline and the words of a timeout,
/// and `RunError` is the failure it returns.
/// Why:
/// The user manager and the login manager can both be slow to answer,
/// and a wait must end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithin, type Bound, type RunError } from 'crate/bounded-run';
/// ```
use crate::bounded_run::{
    Bound,
    RunError,
    output_within,
};
/// Imports the child-process builder and the output type from the standard library.
/// What:
/// `Command` starts `systemctl` and `loginctl`,
/// and `Command::output()` captures what they print.
/// Why:
/// Every manager question is one bounded program start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;
/// Imports `thread` and `Duration` from the standard library.
/// What:
/// `thread::sleep` pauses between two questions,
/// and `Duration` states the bounds in milliseconds and seconds.
/// Why:
/// The wait for the manager to let go of a unit is bounded and polls at a fixed interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout from node:timers/promises
/// ```
use std::{
    thread,
    time::Duration,
};

/// How long one manager command may take to answer.
/// Why:
/// A manager command that never answers must not hold the install forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_MILLISECONDS = 60_000;
/// ```
pub(crate) const COMMAND_LIMIT: Duration = Duration::from_secs(60);

/// How long a wait for the manager to let go of a unit it holds may take.
/// Why:
/// Five seconds is many times the 68 to 152 ms a manager took to let go in the container measurements
/// (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`),
/// and a copy still held after that is one another loaded unit references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_LET_GO_MILLISECONDS = 5_000;
/// ```
pub(crate) const MANAGER_LET_GO_MILLISECONDS: u64 = 5_000;

/// Milliseconds between two askings of the manager during that wait.
/// Why:
/// The wait asks again at this pace until the bound ends or the manager lists no unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_LOOK_AGAIN_MILLISECONDS = 100;
/// ```
pub(crate) const MANAGER_LOOK_AGAIN_MILLISECONDS: u64 = 100;

/// The record of what a reload of this workstation's user manager did on 2026-11-12.
/// Why:
/// Every sentence that offers a person the reload cites the recorded failure beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELOAD_RECORD_PATH = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';
/// ```
pub(crate) const RELOAD_RECORD_PATH: &str =
    "doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md";

/// What the login manager said about whether this account lingers.
/// Why:
/// A lingering account's manager survives logout and reads unit files only at a boot or reload;
/// one that does not linger reads them at the next login after every session ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LingeringAnswer = 'yes' | 'no' | 'unreadable';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LingeringAnswer {
    /// The login manager answered `Linger=yes`.
    Yes,
    /// The login manager answered `Linger=no`.
    No,
    /// The login manager refused the question or answered neither word.
    Unreadable,
}

/// What:
/// `pub(crate) fn systemctl(arguments: &[&str]) -> Result<String, String>` runs `systemctl --user --no-ask-password`
/// with a deadline and returns its standard output.
/// Why:
/// Every manager call of the service install names the user manager,
/// never puts a password prompt on the desktop,
/// and has a bound on how long it may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemctl(args: string[]): string  // throws
/// ```
pub(crate) fn systemctl(arguments: &[&str]) -> Result<String, String> {
    // The full argument list, with the two manager-wide words in front.
    // Why:
    // `--user` asks this account's manager and `--no-ask-password` keeps a request from opening a password dialog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full = ['--user', '--no-ask-password', ...args];
    // ```
    let mut full: Vec<&str> = vec!["--user", "--no-ask-password"];
    // Appends the call's own words to that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // full.push(...args);
    // ```
    full.extend_from_slice(arguments);
    // The bound whose timeout message names the command a person can rerun.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = { limit: COMMAND_LIMIT, what: `systemctl ${full.join(' ')}`, rerun: 'cargo-shadow lean service-install' };
    // ```
    let bound: Bound = Bound {
        limit: COMMAND_LIMIT,
        what: format!("systemctl {}", full.join(" ")),
        rerun: String::from("cargo-shadow lean service-install"),
    };
    // Runs the command under that bound and turns its answer into text or one reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return outputWithin(new Command('systemctl').args(full), bound).stdout; } catch (e) { return errorText(e); }
    // ```
    return match output_within(Command::new("systemctl").args(&full), None, &bound) {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        Ok(output) => Err(String::from_utf8_lossy(&output.stderr).trim().to_string()),
        Err(RunError::TimedOut {
            what,
            limit,
            ..
        }) => Err(format!(
            "{what} did not answer within {} s",
            limit.as_secs()
        )),
        Err(other) => Err(other.to_string()),
    };
}

/// What:
/// `fn loginctl(arguments: &[&str]) -> Result<String, String>` runs `loginctl` with a deadline and returns its standard output.
/// Why:
/// The question whether the account lingers is one read-only question of the login manager,
/// and it must end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loginctl(args: string[]): string  // throws
/// ```
fn loginctl(arguments: &[&str]) -> Result<String, String> {
    // The bound whose timeout message names the login-manager question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = { limit: COMMAND_LIMIT, what: `loginctl ${args.join(' ')}`, rerun: 'cargo-shadow lean service-install' };
    // ```
    let bound: Bound = Bound {
        limit: COMMAND_LIMIT,
        what: format!("loginctl {}", arguments.join(" ")),
        rerun: String::from("cargo-shadow lean service-install"),
    };
    // Runs `loginctl` under that bound and turns its answer into text or one reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return outputWithin(new Command('loginctl').args(args), bound).stdout; } catch (e) { return errorText(e); }
    // ```
    return match output_within(Command::new("loginctl").args(arguments), None, &bound) {
        Ok(output) if output.status.success() => {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        }
        Ok(output) => Err(String::from_utf8_lossy(&output.stderr).trim().to_string()),
        Err(RunError::TimedOut {
            what,
            limit,
            ..
        }) => Err(format!(
            "{what} did not answer within {} s",
            limit.as_secs()
        )),
        Err(other) => Err(other.to_string()),
    };
}

/// What:
/// `pub(crate) fn absent_unit(reason: &str) -> bool` says whether `systemctl` refused because it does not know the unit.
/// Why:
/// The once-a-day timer was never enabled on most machines,
/// so `systemctl --user disable --no-reload --now` answers that it does not exist,
/// which is exactly the state this install wants;
/// the same refusal from `reset-failed` or `stop` means there is no state to clear and no unit to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absentUnit = (reason: string): boolean => ['does not exist', 'not loaded', 'not found', 'No such file'].some((needle) => reason.includes(needle))
/// ```
pub(crate) fn absent_unit(reason: &str) -> bool {
    // Each phrase the manager uses when the unit is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const needles = ['does not exist', 'not loaded', 'not found', 'No such file'];
    // ```
    for needle in ["does not exist", "not loaded", "not found", "No such file"] {
        // Returns true on the first phrase the reason holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reason.includes(needle)) return true;
        // ```
        if reason.contains(needle) {
            return true;
        }
    }
    // No phrase matched, so the refusal is about something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
/// `pub(crate) fn held_units(unit_names: &[&str]) -> Result<Vec<String>, String>`
/// asks `systemctl --user list-units` which of these units the manager holds as it read them.
/// Why:
/// `list-units` is the one question about a unit that does not load it,
/// so it tells a unit the manager already holds from one whose file it will read when first needed
/// (`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldUnits(names: string[]): string[]  // throws
/// ```
pub(crate) fn held_units(unit_names: &[&str]) -> Result<Vec<String>, String> {
    // The call's words, starting with the question that loads nothing and ending with the unit names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['list-units', '--all', '--no-pager', '--no-legend', '--plain', ...names];
    // ```
    let mut words: Vec<&str> = vec![
        "list-units",
        "--all",
        "--no-pager",
        "--no-legend",
        "--plain",
    ];
    // Appends the unit names this install asks about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...names);
    // ```
    words.extend_from_slice(unit_names);
    // What the manager answered, or the reason the question failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = systemctl(words);
    // ```
    let answered: String = systemctl(&words)?;
    // One line per unit the manager listed, trimmed and with empty lines left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answered.split('\n').map((line) => line.trim()).filter((line) => line.length > 0);
    // ```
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
/// `pub(crate) fn reset_the_last_run(unit_name: &str) -> Result<(), String>`
/// clears the state of the service's last run.
/// Why:
/// A failed run keeps its unit loaded until that state is cleared,
/// and a loaded unit is a copy the manager will not read again without a reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resetTheLastRun(unitName: string): void  // throws
/// ```
pub(crate) fn reset_the_last_run(unit_name: &str) -> Result<(), String> {
    // What the manager answered, where a unit it does not hold is already the state this wants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { systemctl(['reset-failed', unitName]); } catch (reason) { if (!absentUnit(reason)) throw new Error(...); }
    // ```
    return match systemctl(&["reset-failed", unit_name]) {
        Ok(_) => Ok(()),
        Err(reason) if absent_unit(&reason) => Ok(()),
        Err(reason) => Err(format!(
            "could not clear the last run of {unit_name}, so the manager keeps its unit loaded: {reason}"
        )),
    };
}

/// What:
/// `pub(crate) fn stop_unit(unit_name: &str) -> Result<(), String>` stops one unit with `systemctl --user stop`.
/// Why:
/// A unit that is active or failed is held by the manager until it is stopped or cleared,
/// and the wait that follows is what lets the manager unload its copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopUnit(unitName: string): void  // throws
/// ```
pub(crate) fn stop_unit(unit_name: &str) -> Result<(), String> {
    // What the manager answered, where a unit it does not hold is already stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { systemctl(['stop', unitName]); } catch (reason) { if (!absentUnit(reason)) throw new Error(...); }
    // ```
    return match systemctl(&["stop", unit_name]) {
        Ok(_) => Ok(()),
        Err(reason) if absent_unit(&reason) => Ok(()),
        Err(reason) => Err(format!(
            "could not stop {unit_name}, so the manager may keep the copy it holds: {reason}"
        )),
    };
}

/// What:
/// `pub(crate) fn wait_for_the_manager_to_let_go(unit_names: &[&str]) -> Result<Vec<String>, String>`
/// waits,
/// bounded,
/// until the manager lists none of these units.
/// Why:
/// A manager that lists none of them reads their files again when it next loads either unit,
/// so a reload is not needed to make it read the file this install just wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForTheManagerToLetGo(names: string[]): Promise<string[]> {
///   const began = performance.now();
///   while (true) {
///     const held = heldUnits(names);
///     if (held.length === 0 || performance.now() - began > 5000) return held;
///     await wait(100);
///   }
/// }
/// ```
pub(crate) fn wait_for_the_manager_to_let_go(unit_names: &[&str]) -> Result<Vec<String>, String> {
    // When the wait began, which is what its bound is measured from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began: std::time::Instant = std::time::Instant::now();
    // Asks, waits and asks again until the manager lists no unit or the bound is past.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // The lines the manager lists now, or the reason the question failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = heldUnits(names);
        // ```
        let held: Vec<String> = held_units(unit_names)?;
        // True when the manager holds none of the units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (held.length === 0) return held;
        // ```
        if held.is_empty() {
            return Ok(held);
        }
        // True when the bound has passed since the first question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (began.elapsed() > Duration::from_millis(MANAGER_LET_GO_MILLISECONDS)) return held;
        // ```
        if began.elapsed() > Duration::from_millis(MANAGER_LET_GO_MILLISECONDS) {
            return Ok(held);
        }
        // Waits the poll interval before asking again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await wait(MANAGER_LOOK_AGAIN_MILLISECONDS);
        // ```
        thread::sleep(Duration::from_millis(MANAGER_LOOK_AGAIN_MILLISECONDS));
    }
}

/// What:
/// `fn account_of_the_manager() -> String` names the account whose `loginctl` question is asked.
/// Why:
/// Every `systemctl --user` call of the install asks this account's manager,
/// and `loginctl show-user` takes that account's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountOfTheManager = (): string => process.env.USER ?? String(process.geteuid());
/// ```
fn account_of_the_manager() -> String {
    // The account name the environment carries, when it names one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromEnvironment = process.env.USER;
    // ```
    if let Ok(user) = std::env::var("USER") {
        // A non-empty name is the account `loginctl` takes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (user.length > 0) return user;
        // ```
        if !user.is_empty() {
            return user;
        }
    }
    // The numeric effective user id as a last answer when the environment names no account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(process.geteuid());
    // ```
    return rustix::process::geteuid().as_raw().to_string();
}

/// What:
/// `pub(crate) fn the_lingering_answer_of() -> LingeringAnswer` asks the login manager whether the account lingers.
/// Why:
/// The answer decides whether the manager's next read of its unit files is the next boot or also the next login
/// after every session ended,
/// and a sentence that says when a written file counts must not guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLingeringAnswerOf(): LingeringAnswer {
///   const answer = loginctl(['show-user', account, '--no-ask-password', '--property=Linger']);
///   return answer === 'Linger=yes' ? 'yes' : answer === 'Linger=no' ? 'no' : 'unreadable';
/// }
/// ```
pub(crate) fn the_lingering_answer_of() -> LingeringAnswer {
    // The account whose manager the install asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const account = accountOfTheManager();
    // ```
    let account: String = account_of_the_manager();
    // What the login manager answered, where a refusal is read as unreadable rather than guessed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = loginctl(['show-user', account, '--no-ask-password', '--property=Linger']);
    // ```
    let answered: Result<String, String> = loginctl(&[
        "show-user",
        &account,
        "--no-ask-password",
        "--property=Linger",
    ]);
    // The one line the login manager printed, or nothing when it refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!answered.ok) return 'unreadable';
    // const one = answered.value.trim();
    // ```
    let Ok(stdout) = answered else {
        return LingeringAnswer::Unreadable;
    };
    // The one property line the question asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = stdout.trim();
    // ```
    let one: &str = stdout.trim();
    // The manager's `yes` word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (one === 'Linger=yes') return 'yes';
    // ```
    if one == "Linger=yes" {
        return LingeringAnswer::Yes;
    }
    // The manager's `no` word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (one === 'Linger=no') return 'no';
    // ```
    if one == "Linger=no" {
        return LingeringAnswer::No;
    }
    // Any other answer says nothing about this account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'unreadable';
    // ```
    return LingeringAnswer::Unreadable;
}

/// What:
/// `pub(crate) fn when_the_manager_next_reads_its_unit_files(lingering: LingeringAnswer) -> &'static str`
/// gives the words that say when a written unit file counts,
/// for one answer of the lingering question.
/// Why:
/// A lingering account's manager survives logout,
/// so only a boot reads the files again;
/// an account that does not linger reads them at the next login after every session ended as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whenTheManagerNextReadsItsUnitFiles(lingering: LingeringAnswer): string
/// ```
pub(crate) fn when_the_manager_next_reads_its_unit_files(
    lingering: LingeringAnswer
) -> &'static str {
    // A lingering account reads unit files at the next boot only, apart from a reload.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lingering === 'yes') return 'the next boot';
    // ```
    if lingering == LingeringAnswer::Yes {
        return "the next boot";
    }
    // An account that does not linger also reads them at the next login after every session ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lingering === 'no') return 'the next login after every session of this account has ended, or the next boot';
    // ```
    if lingering == LingeringAnswer::No {
        return "the next login after every session of this account has ended, or the next boot";
    }
    // An unreadable answer names both cases and says the machine did not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the next boot, or the next login after every session ...';
    // ```
    return "the next boot, or the next login after every session of this account has ended if this account does not linger (this machine would not say whether it does)";
}

/// What:
/// `pub(crate) fn the_service_runs_with_the_older_words(held_lines: &[String], lingering: LingeringAnswer) -> String`
/// is the one sentence a person reads when the manager kept the older copy of the service.
/// Why:
/// The service was started again on the words the manager holds so the machine is no worse than the install found it,
/// and the sentence says which words those are,
/// when the written file counts,
/// and that a reload is the person's own step
/// with the recorded failure beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theServiceRunsWithTheOlderWords(heldLines: string[], lingering: LingeringAnswer): string
/// ```
pub(crate) fn the_service_runs_with_the_older_words(
    held_lines: &[String],
    lingering: LingeringAnswer,
) -> String {
    // The sentence: what runs, what words, when the file is read, and the person's reload.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the service runs again, with the OLDER words ...`;
    // ```
    return format!(
        "the service runs again, with the OLDER words the manager holds as it read them ({}), so the cleanup keeps running under those words and the file this install wrote is read when the manager next reads its unit files, which is {}, or after a reload a person runs with `systemctl --user daemon-reload`. On this workstation a reload of that manager once took 139770 ms, the manager's own reload operation timed out, and the graphical session ended with every application in it ({}), so the reload is a step you take, never one this command runs.",
        held_lines.join(" | "),
        when_the_manager_next_reads_its_unit_files(lingering),
        RELOAD_RECORD_PATH,
    );
}

/// The tests of the reload-free manager commands and the sentence they report.
#[cfg(test)]
#[path = "lean_manager_commands_tests.rs"]
mod lean_manager_commands_tests;

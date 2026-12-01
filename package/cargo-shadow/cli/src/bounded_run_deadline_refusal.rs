//! What:
//! The words a manager refuses this run's scope deadline with,
//! the reading of that refusal out of the output of the launcher,
//! and the memory of it for the rest of the process.
//! Why:
//! Every scope this tool makes carries `RuntimeMaxSec=`,
//! and a manager whose scopes take no such setting refuses that scope instead of ignoring the property,
//! so every command a run started there would fail.
//! No run asks the manager which version it is first:
//! the refusal itself says which capability is missing,
//! and the run then goes on in a process group of its own and prints one line naming it,
//! which is what every other missing capability is given.
//! Where the words are from:
//! line 2092 of `src/core/dbus-unit.c` at v243 is the manager's answer to a property that no setter of that unit type knows,
//! and that answer is "Cannot set property %s,
//! or unknown property.";
//! and a `systemd-run` of that same vintage refuses the assignment in this process instead,
//! with `Unknown assignment: %s` (`src/shared/bus-unit-util.c`,
//! line 1853),
//! because a scope of v243 knows no `RuntimeMaxSec=` at all (`src/shared/bus-unit-util.c`,
//! lines 1797 to 1810) while a service does (`src/core/dbus-service.c`,
//! lines 104 and 308).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bounded-run-deadline-refusal.ts: refusedByTheManager, refusedByTheLauncher, theDeadlinesRefusal,
//! // rememberTheRefusal, theRefusal, forgetTheRefusal
//! ```

/// What:
/// `use std::process::ExitStatus;` imports the record of how a child ended:
/// a code,
/// or a signal.
/// Why:
/// The refusal is only read out of a launcher that failed,
/// so its end is the first thing read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // exitCode: number | null in node:child_process
/// ```
use std::process::ExitStatus;

/// What:
/// `pub(crate) const REFUSED_BY_THE_MANAGER: &str` is the manager's own sentence for a property it cannot set,
/// with the property this run's deadline goes under filled in.
/// Why:
/// This is what `StartTransientUnit` answers when the deadline reaches a manager whose scopes know no `RuntimeMaxSec=`,
/// so it is the one phrase that tells this refusal apart from every other failed start.
/// Where it is from:
/// the sentence is `src/core/dbus-unit.c` at v243,
/// line 2092 (`"Cannot set property %s, or unknown property."`),
/// with the property spelled the way the launcher sends it:
/// `systemd-run` renames the `Sec` of `RuntimeMaxSec=` to `USec` before the call (`src/shared/bus-unit-util.c` at v243,
/// line 224),
/// so the manager reads `RuntimeMaxUSec`.
/// `busctl call --user ... StartTransientUnit ... "BogusProp" s "1"` against this host's own systemd 262 answered it:
/// `Cannot set property BogusProp, or unknown property.`,
/// which is the same sentence from a real manager of today (captured 2026-12-01).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusedByTheManager = 'Cannot set property RuntimeMaxUSec, or unknown property.'
/// ```
pub(crate) const REFUSED_BY_THE_MANAGER: &str =
    "Cannot set property RuntimeMaxUSec, or unknown property.";

/// What:
/// `pub(crate) fn the_words_of_a_launcher_that_knows_no_assignment() -> String` is the opening of the launcher's own
/// refusal of the assignment,
/// up to the value it was given.
/// Why:
/// `systemctl` and `systemd-run` are shipped with the manager they talk to,
/// so a host whose manager is older than this setting has a launcher of that same vintage,
/// which refuses the assignment here and never asks the manager at all,
/// as line 1853 of `src/shared/bus-unit-util.c` at v243 has it;
/// that refusal is reached from line 1392 of `src/run/run.c` at v243,
/// before the call at line 1407.
/// The property in those words is the one the launcher carries,
/// taken from `crate::control_group::THE_DEADLINE_PROPERTY`,
/// so a renamed setting cannot leave this phrase naming a property no run sets.
/// The value after the `=` is the deadline the run derived from its own bound,
/// so it is not part of the phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfALauncherThatKnowsNoAssignment(): string {
///   return `Unknown assignment: ${THE_DEADLINE_PROPERTY}=`
/// }
/// ```
pub(crate) fn the_words_of_a_launcher_that_knows_no_assignment() -> String {
    // What:     `format!` builds the sentence around the property name, and the whole is the tail expression.
    // Why:      The name is read from the one place the launcher's own argument is built, so the two cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Unknown assignment: ${theDeadlineProperty}=`
    // ```
    return format!("Unknown assignment: {}=", crate::control_group::THE_DEADLINE_PROPERTY);
}

/// What:
/// `pub(crate) fn the_deadlines_refusal(status, stderr) -> Option<String>` reads a launcher's end and its standard error,
/// and answers the reason the weaker path is taken when the deadline itself was refused,
/// or `None` for any other end.
/// Why:
/// A refusal of the deadline is the one failure of a start that means this host can give no scope at all,
/// so it is turned into the missing capability every other such host is given,
/// and its words are carried into the one line the run prints.
/// What it does not decide:
/// whether the program ran,
/// because a launcher that answered either phrase never became the program,
/// and both refusals come before the child that would run it (`src/run/run.c` at v243,
/// lines 1392 and 1407 to 1409).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadlinesRefusal(status: ExitStatus, stderr: Uint8Array): string | undefined
/// ```
pub(crate) fn the_deadlines_refusal(
    status: &ExitStatus,
    stderr: &[u8],
) -> Option<String> {
    // What:     `if status.success()` drops every start that ended well: a run whose launcher worked has nothing to read
    //           here.
    // Why:      Only a failed launcher can have been refused, and a completed run's own output is never evidence about
    //           the manager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.success) return undefined
    // ```
    if status.success() {
        return None;
    }
    // What:     `answered` is the launcher's standard error as text. `String::from_utf8_lossy` is `std::str::from_utf8`
    //           with every byte that is not UTF-8 replaced, and `Cow` is the borrowed-or-owned pair it answers: the
    //           launcher's own bytes when they are UTF-8, a repaired copy when they are not.
    // Why:      A manager's sentence is ASCII, and a launcher that wrote a name the locale cannot spell must not hide it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = new TextDecoder().decode(stderr)
    // ```
    let answered: std::borrow::Cow<'_, str> = String::from_utf8_lossy(stderr);
    // What:     `phrases` holds the two sentences, the launcher's built from the property this tool sets and the manager's
    //           spelled out, and `phrase` is whichever of them is in that text.
    // Why:      One phrase is the manager's and one the launcher's, and both are the same missing setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const phrases = [refusedByTheManager, theWordsOfALauncherThatKnowsNoAssignment()]
    // const phrase = phrases.find((one) => answered.includes(one))
    // ```
    let phrases: [String; 2] = [
        REFUSED_BY_THE_MANAGER.to_string(),
        the_words_of_a_launcher_that_knows_no_assignment(),
    ];
    let phrase: Option<&str> = phrases.iter().find_map(|one| {
        return answered.contains(one.as_str()).then_some(one.as_str());
    });
    // What:     `phrase?` unwraps the found phrase and returns `None` from this function where there is none: Rust's `?`
    //           on an `Option` is the early return a TS reader writes as two statements.
    // Why:      Every other refusal keeps the meaning it had, so nothing but these two phrases is read here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = phrase
    // if (one === undefined) return undefined
    // ```
    let one: &str = phrase?;
    // What:     `said` is the whole line of the launcher's answer that holds the phrase, trimmed.
    // Why:      The line carries what the sentence alone does not: the launcher's own opening for a manager's answer,
    //           or the deadline value it refused. A person reading the notice sees the words as they were written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = answered.split('\n').map((line) => line.trim()).find((line) => line.includes(one)) ?? one
    // ```
    let said: &str = answered
        .lines()
        .map(str::trim)
        .find(|line| {
            return line.contains(one);
        })
        .unwrap_or(one);
    // What:     `Some(format!(...))` is the reason, built as one sentence naming the setting, the manager's own words and
    //           the release the setting comes from; `.to_string()` on `said` and `.to_owned()` on the literal are dropped
    //           because `format!` already builds an owned `String`.
    // Why:      This text is the missing capability the weaker path's one line prints, so it has to say which capability
    //           is missing and what the host said about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `a scope takes RuntimeMaxSec= only from systemd 244, and this host refused it: ${said}`
    // ```
    return Some(format!(
        "a scope takes RuntimeMaxSec= only from systemd 244 (systemd.scope(5)), and this host refused it, answering {said:?}"
    ));
}

/// What:
/// `static THE_DEADLINE_WAS_REFUSED: OnceLock<String>` is the reason the deadline was refused,
/// kept for the life of the process.
/// Why:
/// The route is discovered once per process,
/// so one run that met the refusal must not make the runs after it start a launcher that will refuse again:
/// the refusal is the process's answer about its manager,
/// exactly as a missing `systemd-run` is.
/// `OnceLock` is `Mutex<Option<String>>` without the waiting:
/// the first writer wins and every reader is lock-free,
/// which an internal lock of this tool must be (contract V6).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let theDeadlineWasRefused: string | undefined = undefined   // once per process
/// ```
#[cfg(not(test))]
static THE_DEADLINE_WAS_REFUSED: std::sync::OnceLock<String> = std::sync::OnceLock::new();

// What: `thread_local!` declares a value each thread has one of its own: the reason this thread's runs met the refusal,
// or `None` for a process that has met none.
// Why: a control arms the refusal and another control runs beside it, so the memory has to be the control's own in a test
// build; the production build keeps it for the process.
//
// In TS you'd write (pseudocode):
// ```ts
// let theDeadlineWasRefusedForThisTest: string | undefined = undefined   // per control
// ```
#[cfg(test)]
thread_local! {
    static THE_DEADLINE_WAS_REFUSED: std::cell::RefCell<Option<String>> = const {
        std::cell::RefCell::new(None)
    };
}

/// What:
/// `pub(crate) fn remember_the_deadline_refusal(reason: &str)` keeps `reason` as this process's answer why no scope can be had.
/// Why:
/// The run that met the refusal takes the weaker path at once,
/// and the runs after it in the same process take it without a second refused start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberTheRefusal(reason: string): void
/// ```
pub(crate) fn remember_the_deadline_refusal(reason: &str) {
    // What: a test build writes this thread's slot, and the production build sets the process's once.
    // Why: both builds answer `the_deadline_refusal` the same way afterwards, and only the scope of the memory differs.
    #[cfg(test)]
    THE_DEADLINE_WAS_REFUSED.with(|slot| {
        *slot.borrow_mut() = Some(reason.to_string());
    });
    #[cfg(not(test))]
    {
        // What:     `set` on a `OnceLock` keeps the first value and answers `Err` for a later one, which is dropped
        //           here.
        // Why:      Two threads may meet the same refusal at once, and either's reason is the same missing capability.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (theDeadlineWasRefused === undefined) theDeadlineWasRefused = reason
        // ```
        let _ = THE_DEADLINE_WAS_REFUSED.set(reason.to_string());
    }
}

/// What:
/// `pub(crate) fn the_deadline_refusal() -> Option<String>` answers the reason this process met for the deadline,
/// if it met one.
/// Why:
/// `contain` asks it before it discovers anything,
/// so a process that met the refusal keeps the weaker path it already took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRefusal(): string | undefined
/// ```
pub(crate) fn the_deadline_refusal() -> Option<String> {
    #[cfg(test)]
    {
        return THE_DEADLINE_WAS_REFUSED.with(|slot| {
            return slot.borrow().clone();
        });
    }
    #[cfg(not(test))]
    {
        return THE_DEADLINE_WAS_REFUSED.get().cloned();
    }
}

/// What:
/// `pub(crate) fn forget_the_deadline_refusal()` clears this thread's memory of a refusal.
/// Why:
/// A control that armed the refusal must not leave it armed for the controls that run beside it in the same test binary,
/// and the production build has no such switch because nothing there may forget a manager's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetTheRefusal(): void   // tests only
/// ```
#[cfg(test)]
pub(crate) fn forget_the_deadline_refusal() {
    THE_DEADLINE_WAS_REFUSED.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

/// The controls of the reading and of the memory.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "bounded_run_deadline_refusal_tests.rs"]
mod deadline_refusal_tests;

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
/// `pub(crate) fn the_words_of_a_launcher_that_knows_no_assignment(the_property_the_launcher_carried: &str) -> String`
/// is the launcher's own refusal of the assignment it was given.
/// Why:
/// `systemctl` and `systemd-run` are shipped with the manager they talk to,
/// so a host whose manager is older than this setting has a launcher of that same vintage,
/// which refuses the assignment here and never asks the manager at all,
/// as line 1853 of `src/shared/bus-unit-util.c` at v243 has it;
/// that refusal is reached from line 1392 of `src/run/run.c` at v243,
/// before the call at line 1407.
/// The words carry the whole assignment,
/// the property taken from `crate::control_group::THE_DEADLINE_PROPERTY`
/// and the deadline the run derived from its own bound,
/// so a renamed setting and a different span each give different words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfALauncherThatKnowsNoAssignment(thePropertyTheLauncherCarried: string): string {
///   return `Unknown assignment: ${thePropertyTheLauncherCarried.replace(/^--property=/, '')}`
/// }
/// ```
pub(crate) fn the_words_of_a_launcher_that_knows_no_assignment(the_property_the_launcher_carried: &str) -> String {
    // What:     `assignment` is the launcher's argument without its `--property=` flag, which is what the refusal names.
    // Why:      The sentence is built around the assignment and not around the property alone,
    //           so the value this run derived is part of the words a refusal must carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assignment = thePropertyTheLauncherCarried.replace(/^--property=/, '')
    // ```
    let assignment: &str = the_property_the_launcher_carried
        .strip_prefix("--property=")
        .unwrap_or(the_property_the_launcher_carried);
    // What:     `format!` builds the sentence around that assignment, and the whole is the tail expression.
    // Why:      The name is read from the one place the launcher's own argument is built, so the two cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Unknown assignment: ${assignment}`
    // ```
    return format!("Unknown assignment: {assignment}");
}

/// What:
/// `pub(crate) fn the_deadlines_refusal(status, stderr, the_property_the_launcher_carried) -> Option<String>` reads a
/// launcher's end and its standard error,
/// and answers the reason the weaker path is taken when the deadline itself was refused,
/// or `None` for any other end.
/// Why:
/// A refusal of the deadline is the one failure of a start that means this host can give no scope at all,
/// so it is turned into the missing capability every other such host is given,
/// and its words are carried into the one line the run prints.
/// How exact the reading is:
/// one line of the launcher's standard error must be the sentence itself,
/// whole,
/// either the manager's as a launcher of today prints it,
/// which is the launcher's opening and then the manager's sentence,
/// or the launcher's own over this run's assignment,
/// which carries the property and the deadline this call derived.
/// A sentence inside a longer line,
/// and the launcher's sentence over another assignment,
/// are not read:
/// the deadline in the words is this run's own,
/// so a program's output has to reproduce a number that only this call computed to be taken for it.
/// What it does not decide,
/// and may not:
/// whether the program ran.
/// A launcher that answered either sentence never became the program,
/// and both refusals come before the child that would run it (`src/run/run.c` at v243,
/// lines 1392 and 1407 to 1409;
/// at v262 the same place is line 2590,
/// where the call's failure returns before the `execvpe` at line 2731),
/// but the text is a statement about the launcher's output and not about the process:
/// a program of the run's own that printed exactly these words as its whole standard error and exited non-zero is read
/// the same way.
/// So this reading answers words,
/// and whether the command ran is asked of the start's own mark (`crate::scope_start_mark`),
/// which a command cannot write (`bounded_run_fallback`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadlinesRefusal(status: ExitStatus, stderr: Uint8Array, thePropertyTheLauncherCarried: string): string | undefined
/// ```
pub(crate) fn the_deadlines_refusal(
    status: &ExitStatus,
    stderr: &[u8],
    the_property_the_launcher_carried: &str,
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
    // What:     `sentences` holds the two lines a refusal is, whole: the manager's as the launcher prints it, and the
    //           launcher's own over the assignment this call gave it.
    // Why:      A line that is one of these is a refusal; a line that only holds one is a program's output, which this
    //           reading must leave alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentences = [
    //   `Failed to start transient scope unit: ${refusedByTheManager}`,
    //   theWordsOfALauncherThatKnowsNoAssignment(thePropertyTheLauncherCarried),
    // ]
    // ```
    let sentences: [String; 2] = [
        format!("Failed to start transient scope unit: {REFUSED_BY_THE_MANAGER}"),
        the_words_of_a_launcher_that_knows_no_assignment(the_property_the_launcher_carried),
    ];
    // What:     `said?` is the first line of the launcher's output that is exactly one of those sentences, trimmed, and
    //           `None` from this function where no line is.
    // Why:      Trimming takes the line feed a launcher writes, and the whole-line comparison is what keeps a program's
    //           longer line out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = answered.split('\n').map((line) => line.trim()).find((line) => sentences.includes(line))
    // if (said === undefined) return undefined
    // ```
    let said: &str = answered
        .lines()
        .map(str::trim)
        .find(|line| {
            return sentences.iter().any(|one| {
                return one == line;
            });
        })?;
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

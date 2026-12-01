//! What:
//! The manager's version a route is gated on:
//! the question that reads it,
//! the reading of one answer,
//! and the words a manager too old for this run's deadline is refused with.
//! Why:
//! Split out of `control_group_route_discovery.rs`,
//! which holds the discovery itself,
//! to keep that file under the code-line limit.
//! What the version decides:
//! a manager older than the first version whose scopes take `RuntimeMaxSec=` refuses that property rather than ignoring it
//! (`src/core/dbus-unit.c` at v243,
//! "Cannot set property %s,
//! or unknown property.
//! "),
//! and `StartTransientUnit` returns that refusal before any job is queued
//! (`src/core/dbus-manager.c` at v243).
//! So a scope carrying the deadline is never made there,
//! and a run on such a host fails every command it starts instead of taking the weaker path with one line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // control-group-route-manager-version.ts: theManagersVersion(settings), versionFromListing(text), refusalOfAManagerTooOld(version)
//! ```

/// What:
/// `use crate::control_group_route_discovery::RouteSettings;` imports the settings one discovery is made with.
/// Why:
/// The question is asked through the program and the environment those settings name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RouteSettings } from './control-group-route-discovery.ts';
/// ```
use crate::control_group_route_discovery::RouteSettings;
/// What:
/// `use crate::control_group_route_child_runs::run_plain;` imports the short program runner the discovery asks its manager with.
/// Why:
/// The version question is one program start under one deadline,
/// which is what that runner is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPlain } from './control-group-route-child-runs.ts';
/// ```
use crate::control_group_route_child_runs::run_plain;

/// The first systemd version whose scope units take `RuntimeMaxSec=`.
/// Where the number is from:
/// `systemd.scope(5)` says of that setting "Added in version 244",
/// and it is the property this run's scope deadline is
/// (`control_group.rs`,
/// `runtime_max_property`).
/// Why a route is refused rather than given the property:
/// a manager that does not know it answers with its own refusal,
/// and the scope is never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE = 244
/// ```
pub(crate) const FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE: u64 = 244;

/// What:
/// `pub(crate) fn the_manager_s_version(settings: &RouteSettings) -> Result<u64, String>` asks the user manager its own
/// version,
/// and answers the leading number of it or the words it answered instead.
/// Why:
/// The version decides whether a scope can be given this run's deadline at all,
/// and it is the manager's own statement rather than the version of the `systemctl` on `PATH`,
/// so the question is `systemctl --user --no-ask-password show --property=Version`,
/// which asks the manager and not the client.
/// It is asked once per discovery,
/// and a discovery runs once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theManagersVersion(settings: RouteSettings): number  // throws the manager's own words
/// ```
pub(crate) fn the_manager_s_version(settings: &RouteSettings) -> Result<u64, String> {
    // What: in a test build, an answer this thread armed stands in for the manager's own.
    // Why: no host of this suite runs a manager old enough to be refused, so a control of the refusal arms one here,
    // and the seam is the one `the_manager_program` uses in `journal_abandoned_scope.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (testBuild && armed !== undefined) return armed
    // ```
    #[cfg(test)]
    if let Some(armed) = VERSION_FOR_TEST.with(|slot| {
        return *slot.borrow();
    }) {
        return Ok(armed);
    }
    // What: the arguments of the question,
    // each flag the one this package's `systemctl` calls carry.
    // Why: `show` with no unit asks the manager itself,
    // and `Version` is a property of the manager alone.
    let question: [&str; 4] = [
        "--user",
        "--no-ask-password",
        "show",
        "--property=Version",
    ];
    let answered: String = run_plain(
        &settings.systemctl,
        &question,
        &settings.environment,
        settings.discovery_bound,
    )
    .map_err(|reason| {
        return format!("the user manager cannot be asked which version it is ({reason})");
    })?;
    return match version_from_listing(&answered) {
        Some(found) => Ok(found),
        None => Err(format!(
            "the user manager answered {:?} when it was asked its version, and no version number can be read from that",
            answered.trim()
        )),
    };
}

// What: `thread_local!` declares a value each thread has one of its own:
// here,
// the manager's version a control of this thread has armed,
// or `None` for the manager's own answer.
// Why: a control of the refusal must drive the whole discovery and not a copy of the comparison,
// and the thread-local keeps one control's answer out of a control running beside it.
//
// In TS you'd write (pseudocode):
// ```ts
// let versionForTest: number | undefined = undefined   // per thread, in the harness that needs it
// ```
#[cfg(test)]
thread_local! {
    static VERSION_FOR_TEST: std::cell::RefCell<Option<u64>> = const {
        std::cell::RefCell::new(None)
    };
}

/// What:
/// `pub(crate) fn use_manager_version_for_test(version: Option<u64>)` arms this thread's version question with `version`,
/// and `None` restores the manager's own answer.
/// Why:
/// A control arming it and a control after it must not read the armed answer,
/// and the flag is this thread's alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function useManagerVersionForTest(version?: number): void
/// ```
#[cfg(test)]
pub(crate) fn use_manager_version_for_test(version: Option<u64>) {
    VERSION_FOR_TEST.with(|slot| {
        *slot.borrow_mut() = version;
    });
}

/// What:
/// `pub(crate) fn version_from_listing(text: &str) -> Option<u64>` reads the number `systemctl show
/// --property=Version` reports,
/// which is the leading whole number of the manager's version string.
/// Why:
/// The manager writes `Version=262.2-1-arch` and `Version=243`,
/// and only the whole number before the first dot decides whether a scope takes the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionFromListing(text: string): number | undefined
/// ```
pub(crate) fn version_from_listing(text: &str) -> Option<u64> {
    for line in text.lines() {
        // What: `strip_prefix("Version=")` matches the one line the manager's answer carries,
        // and `continue` skips any other.
        // Why: the answer to this question is that one line,
        // and its own name is how it is found.
        let Some(written) = line.strip_prefix("Version=") else {
            continue;
        };
        // What: `take_while(char::is_ascii_digit)` keeps the leading whole number of `262.2-1-arch`,
        // and `collect` builds it as text.
        // Why: the rest of the string is that build's own spelling and says nothing about the property.
        let digits: String = written
            .trim()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        // What: `parse::<u64>()` reads those digits as a number,
        // and `.ok()` drops an answer that holds none.
        // Why: a version this reader cannot place is no version,
        // and the caller states that rather than guessing.
        return digits.parse::<u64>().ok();
    }
    return None;
}

/// What:
/// `pub(crate) fn refusal_of_a_manager_too_old(version: u64) -> Option<String>` is the words a route is refused with on a
/// manager whose scopes do not take this run's deadline,
/// or `None` when they do.
/// Why:
/// The comparison and the words belong with the version they are about,
/// and the discovery stays a step that reads a host rather than a sentence about versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalOfAManagerTooOld(version: number): string | undefined
/// ```
pub(crate) fn refusal_of_a_manager_too_old(version: u64) -> Option<String> {
    if version >= FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE {
        return None;
    }
    return Some(format!(
        "the user manager is systemd {version}, and a scope takes RuntimeMaxSec= only from systemd {FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE} (systemd.scope(5)), so a scope carrying this run's deadline would be refused and every command of the run would fail"
    ));
}

/// The controls of the manager's version a route is gated on.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "control_group_route_manager_version_tests.rs"]
mod manager_version_tests;

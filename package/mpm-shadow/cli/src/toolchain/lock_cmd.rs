//! What:
//! The `install --lockfile-only` command (offline:
//! rewrite the lock's declaration fields from the plan,
//! keeping every resolved
//!           version and artifact) and `install --lockfile-only --frozen-lockfile` (the toolchain drift gate:
//! write nothing,
//! fail on any difference).
//! Why:
//! People edit the plan;
//! `install --lockfile-only` brings the committed lock up to date without the network,
//! and CI runs
//!           `install --lockfile-only --frozen-lockfile` beside `file-enforcer check` so a plan edit without a lock refresh,
//! or a hand edit of a
//!           resolved version,
//! fails the build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lock-cmd.ts
//! export type LockMode = 'check' | 'write';
//! export function runLock(scope: Scope, mode: LockMode): string  // throws ToolchainError
//! ```

/// Imports what this module uses from `super::agree`.
use super::agree::{
    compare,
    project,
    refusal,
};
/// Counts the tools in the verified or rewritten lock.
use super::counted_nouns::counted_tools;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::load`.
use super::load::{
    Loaded,
    load,
    the_missing_lock_refusal,
};
/// Imports what this module uses from `super::lock`.
use super::lock::{
    Lock,
    parse_lock,
    render_lock,
};
/// Imports `publish_lock` from `super::publish`.
use super::publish::publish_lock;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;
/// Imports the command a printed remedy names,
/// which the machine-wide lock's record carries.
use super::the_command_a_remedy_prints::the_command;
/// Imports the sentence about a machine-wide lock this run left current and could not record.
use super::worktrees::record_the_machine_wide_lock_a_writing_run_left;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What `install --lockfile-only` does with the files:
/// only `Check`,
/// or rewrite (`Write`).
/// Why:
/// A lock is derived,
/// so there is no mode that accepts a lock someone else wrote:
/// `update` rebuilds it from the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockMode = 'check' | 'write';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LockMode {
    /// `install --lockfile-only --frozen-lockfile`:
    /// write nothing,
    /// fail on any difference.
    Check,
    /// `install --lockfile-only`:
    /// project the plan onto the lock and write it.
    Write,
}

/// What:
/// Runs `install --lockfile-only` in one of its modes in one scope and returns the line to print on success.
/// Why:
/// All modes load the same files and use the same validator;
/// only the last step differs (write or not).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runLock(scope: Scope, mode: LockMode): string
/// ```
pub fn run_lock(
    scope: &Scope,
    mode: LockMode,
) -> Result<String, ToolchainError> {
    let loaded: Loaded = load(scope)?;
    let Some(parsed) = &loaded.lock else {
        return Err(the_missing_lock_refusal(scope.kind, &scope.lock_file));
    };
    let verdict = compare(&loaded.plan, parsed);
    if mode == LockMode::Check {
        if !verdict.is_empty() {
            return Err(refusal(scope.kind, &verdict));
        }
        return Ok(format!(
            "toolchain lock is current: {}, digest verified ({})",
            counted_tools(parsed.lock.tools.len()),
            shown_in_a_sentence(&scope.lock_file)
        ));
    }
    if verdict.digest_problem.is_some() || verdict.needs_update() {
        return Err(refusal(scope.kind, &verdict));
    }
    let projected: Lock = project(scope.kind, &loaded.plan, &parsed.lock)?;
    let text: String = render_lock(&projected);
    if loaded.lock_text.as_deref() == Some(text.as_str()) {
        // What: the record of a machine-wide lock this run found already current, and the failure it would be not to
        //  have it.
        // Why: the lock is current after this step whether this run rewrote it or not, and a record that only a write
        //  refreshes would leave the account uncovered when the write was cut short before its record line, or when
        //  the record could not be written and the person ran the command again as its sentence said to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trouble = theErrorForAMachineWideLockItWroteAndCouldNotRecord('the command found the lock current', scope);
        // if (trouble) return Err(trouble);
        // ```
        record_the_machine_wide_lock_a_writing_run_left(
            scope,
            &the_command(scope.kind, "install", ""),
        )?;
        return Ok(format!(
            "toolchain lock already current: {}",
            shown_in_a_sentence(&scope.lock_file)
        ));
    }
    // The text must itself be a lock mpm-shadow accepts: decode what is about to be published.
    parse_lock(scope.kind, &text, "the new toolchain.lock.json")?;
    publish_lock(
        scope,
        &loaded.revisions,
        &text,
        &the_command(scope.kind, "install", ""),
    )?;
    return Ok(format!(
        "toolchain lock rewritten from the plan, {}, resolution kept ({})",
        counted_tools(projected.tools.len()),
        shown_in_a_sentence(&scope.lock_file)
    ));
}

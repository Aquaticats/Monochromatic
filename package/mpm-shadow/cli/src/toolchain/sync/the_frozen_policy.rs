//! What:
//! Whether `install` may resolve plan entries the lock lacks,
//! and the refusal a frozen run prints when the plan is ahead of the lock.
//! Why:
//! It mirrors `pnpm install`:
//! resolve and write the lockfile entries a changed manifest needs when not frozen,
//! refuse when frozen (the default in CI),
//! and the refusal names the switch or the environment that froze it.
//! A caller imports from `sync` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FrozenReason = 'flag' | 'ci';
//! export type LockPolicy = { kind: 'resolve' } | { kind: 'frozen'; reason: FrozenReason };
//! function frozenRefusal(scope: 'repo' | 'global', verdict: Disagreement, reason: FrozenReason): ToolchainError;
//! ```

/// Imports the disagreement a frozen run refuses on,
/// and the refusal it joins.
use super::super::agree::{
    Disagreement,
    refusal,
};
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `ScopeKind` from `super::super::scope`,
/// the scope whose plan a frozen run left ahead of its lock.
use super::super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;
/// What:
/// The reason a frozen `install` did not resolve a plan that is ahead of the lock.
/// Why:
/// The refusal tells the person which switch or environment stopped `install` from locking the entries itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrozenReason {
    /// `--frozen-lockfile` was given.
    Flag,
    /// A CI environment was detected (the `ci-info` rules pnpm uses).
    Ci,
}

/// What:
/// Whether `install` may resolve plan entries the lock lacks.
/// Why:
/// It mirrors `pnpm install`:
/// resolve and write the lockfile entries a changed manifest needs when not frozen,
/// refuse when frozen (the default in CI).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockPolicy = { kind: 'resolve' } | { kind: 'frozen'; reason: 'flag' | 'ci' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LockPolicy {
    /// Resolve new and re-edited entries alone,
    /// write only their rows,
    /// then install.
    Resolve,
    /// Refuse a plan that is ahead of the lock and name `mpm-shadow update <ids>`;
    /// the reason says which switch or environment froze it.
    Frozen(
        /// Why the lock is frozen.
        FrozenReason,
    ),
}

/// The refusal for a frozen `install` whose plan is ahead of the lock:
/// the usual disagreement message plus why `install` did not resolve,
/// with the remedy in the scope of the run that refused,
/// one part per line.
/// Why:
/// The commands are verbs of this tool run where the plan is,
/// so a machine-wide run's sentence carries `-g` and a checkout's names no scope word,
/// and the sentence about the frozen lock is a part beside the disagreement it answers.
///
pub(super) fn frozen_refusal(
    scope: ScopeKind,
    verdict: &Disagreement,
    reason: FrozenReason,
) -> ToolchainError {
    let base: ToolchainError = refusal(scope, verdict);
    let why: &str = match reason {
        FrozenReason::Flag => "`--frozen-lockfile` was given",
        FrozenReason::Ci => {
            "a CI environment was detected (the CI variable or another marker, by the rules of pnpm and ci-info), \
             where the lock is frozen; `CI=false` or `--no-frozen-lockfile` turns that off"
        }
    };
    // What:     the disagreement's own parts, which the frozen sentence is added to.
    // Why:      the frozen refusal says everything the plain one does, and then why install did not resolve it itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [...base.lines];
    // ```
    let mut parts: Vec<String> = base.lines;
    // What:     the part that says which switch or environment froze the lock, and the two commands that unfreeze it.
    // Why:      a person who met this refusal without it cannot tell a forgotten flag from a frozen CI run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(`mpm-shadow install did not resolve them itself because ${why}; ...`);
    // ```
    parts.push(format!(
        "mpm-shadow install did not resolve them itself because {why}; run `{}` (or `{}`), commit the lock, then install again",
        the_command(scope, "update", "<ids>"),
        the_command(scope, "install", "--no-frozen-lockfile")
    ));
    return ToolchainError::drift_lines(parts);
}

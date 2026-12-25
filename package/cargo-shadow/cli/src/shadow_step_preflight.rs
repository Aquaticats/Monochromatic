//! What:
//! What the install step tells the shim about the typed command,
//! and the decision from what the step did.
//! Why:
//! They are split out of `shadow_step.rs` so that file keeps its code within the crate's line limit,
//! and they are re-exported there so every caller keeps its path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-step-preflight.ts
//! // export type Preflight = { kind: 'failed' | 'refused'; message: string };
//! // export function preflightOf(outcome: StepOutcome, offline: boolean): Preflight | undefined
//! ```

/// What:
/// `use crate::install_step::StepOutcome;` imports what the install step did.
/// Why:
/// `preflight_of` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StepOutcome } from './install-step';
/// ```
use crate::install_step::StepOutcome;

/// What:
/// `pub enum Preflight { Failed(String), Refused(String) }` is what the install step tells the shim when the user's command
/// should not simply run.
/// Why:
/// `Failed` is an operational problem (no network,
/// a cargo error,
/// a stale lockfile under a frozen check):
/// the shim warns and runs the command with `--locked`,
/// as recorded in `doc/planning/cargo-shadow-update.md`,
/// except the two commands that run as typed
/// (`verb.rs`,
/// `runs_without_added_lock`).
/// `Refused` is a policy refusal with no older release that passes (local,
/// and by the delegated pick of 2026-11-03 frozen too):
/// the command stops,
/// because a refused release must never run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preflight = { kind: 'failed'; message: string } | { kind: 'refused'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Preflight {
    /// An operational problem or a stale lockfile under a frozen check:
    /// warn,
    /// then run with `--locked`.
    Failed(
        /// The message to show as the warning,
        /// as owned text.
        String,
    ),
    /// A policy refusal:
    /// stop.
    Refused(
        /// The findings to show,
        /// as owned text.
        String,
    ),
    /// The step wrote a lockfile under the policy:
    /// run the command with `--locked` added (unless the user already gave `--locked` or `--frozen`),
    /// so cargo cannot resolve a version the policy has not judged.
    Locked,
}

/// What:
/// `pub fn preflight_of(outcome: StepOutcome) -> Option<Preflight>` turns what the install step did into what the shim must do:
/// `None` runs the user's command as typed,
/// `Some(Preflight::Failed)` warns and runs it with `--locked`,
/// `Some(Preflight::Refused)` stops.
/// Why:
/// The decision whether a refusal stops the command is the one place the owner's rule of 2026-11-03 lives,
/// and a function of the outcome alone can be tested without a registry.
/// An update is said here,
/// because the sentence is all the shim does with it:
/// the command still runs as typed,
/// and nothing about it changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function preflightOf(outcome: StepOutcome, offline: boolean): Preflight | undefined
/// ```
pub fn preflight_of(
    outcome: StepOutcome,
    offline: bool,
) -> Option<Preflight> {
    match outcome {
        // `Some`: the present or the absent value of an `Option`.
        StepOutcome::Failed(message) => return Some(Preflight::Failed(message)),
        // `Some`: the present or the absent value of an `Option`.
        StepOutcome::Refused(message) => return Some(Preflight::Refused(message)),
        StepOutcome::Updated {
            crate_dir,
            added,
        } => {
            // The update of a `cargo fetch`, and of CI, may use the network, so the line says "offline" only where it was.
            let how: &str = if offline { " offline" } else { "" };
            // Macro `eprintln!`: builds or prints text (or a list) from a template.
            eprintln!(
                "cargo-shadow: {crate_dir}/Cargo.lock did not satisfy its manifests and was updated{how} ({} newly locked registry versions passed the policy)",
                added.len()
            );
            return Some(Preflight::Locked);
        }
        // `None`: the present or the absent value of an `Option`.
        // Closure `| StepOutcome::FastPath |`: an anonymous function, like a TS arrow function.
        StepOutcome::Skipped(_) | StepOutcome::FastPath | StepOutcome::Passed => return None,
    }
}

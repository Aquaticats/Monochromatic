//! What:
//!     The plain values removing wfwc works with:
//!     what exists on the PC before removal,
//!     where the decisions go,
//!     and the outcome the raised part reports.
//! Why:
//!     Commands,
//!     the raised copy and the fake environment exchange one set of plain values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type UninstallInventory = { decisions: number; ending: number; outbound_blocked: boolean; has_anything: boolean };
//! export type UninstallOutcome = { kind: 'done'; summary: UninstallSummary } | { kind: 'permission_denied' } | { kind: 'failed'; message: string };
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` carry the outcome over the private pipe as data.
/// Why:
///     The raised copy reports the removal summary as structured JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `clap::ValueEnum` lets the command line accept `--decisions keep` and `--decisions delete`.
/// Why:
///     A script must say where decisions go as one option with two real words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `commander` option choices.
/// ```
use clap::ValueEnum;
/// What:
///     `wfwc_rule_core::screen::UninstallSummary` is the screen's own summary value.
/// Why:
///     The outcome carries the same value the done screen takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallSummary } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::UninstallSummary;

/// What:
///     `DecisionsChoice` is where the person's decisions go when wfwc is removed:
///     kept in Windows Firewall or deleted too.
///     Its sibling is a bare bool,
///     which would not say what `true` means at a command line.
/// Why:
///     The question,
///     the confirmation and the raised action all name the same two choices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecisionsChoice = 'keep' | 'delete';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum DecisionsChoice {
    /// Leave lasting decisions in Windows Firewall.
    Keep,
    /// Delete every decision wfwc made too.
    Delete,
}

/// What:
///     `UninstallInventory` is what a command observes before it asks about removal.
/// Why:
///     The question shows how many decisions exist,
///     whether ending answers go anyway,
///     whether deleting cuts programs off,
///     and whether there is anything to remove at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UninstallInventory = { decisions: number; ending: number; outbound_blocked: boolean; has_anything: boolean };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UninstallInventory {
    /// How many stored answers exist.
    pub decisions: usize,
    /// How many of those end by themselves.
    pub ending: usize,
    /// Whether Windows blocks outgoing traffic when no rule allows it.
    pub outbound_blocked: bool,
    /// Whether any part of wfwc is on this PC.
    pub has_anything: bool,
}

/// What:
///     `UninstallOutcome` is what removing reported after the raised part ran.
/// Why:
///     The console shows one screen for done,
///     permission refused,
///     or a failure it can retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UninstallOutcome =
///   | { kind: 'done'; summary: UninstallSummary }
///   | { kind: 'permission_denied' }
///   | { kind: 'failed'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UninstallOutcome {
    /// Removal finished and reported what stayed and went.
    Done(
        /// What the last screen states.
        UninstallSummary,
    ),
    /// Windows' permission window was answered No.
    PermissionDenied,
    /// Removal stopped before finishing.
    Failed(
        /// What failed and what the person can do next.
        String,
    ),
}

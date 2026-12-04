//! What:
//! What an `update` run did:
//! one outcome per plan tool,
//! and the report that says whether a lock was written,
//! which tools were held and which tools an auto-sync installed.
//! Why:
//! `update` and `outdated` print one line per tool from this report,
//! and both decide their exit status from what it holds,
//! so the types,
//! the questions asked of them and the status they answer live together.
//! A caller imports from `update` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type OutcomeKind = 'unchanged' | 'updated' | 'added' | 'pinned' | 'kept' | 'failed' | 'held';
//! export type Outcome = { id: string; kind: OutcomeKind };
//! export type UpdateReport = { outcomes: Outcome[]; wrote: boolean; synced: string[] };
//! export type WhatAFailedLookupMeans = 'fails' | 'holds';
//! ```
/// What happened to one tool.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutcomeKind {
    /// The lookup found the locked version and artifacts again.
    Unchanged,
    /// The version or artifacts moved.
    Updated {
        /// The locked version before.
        old_version: String,
        /// The version found.
        new_version: String,
    },
    /// The tool was not in the lock;
    /// this is its first resolution.
    Added {
        /// The version found.
        version: String,
    },
    /// The tool is pinned and the lock already holds that pin.
    Pinned,
    /// A named `update` did not select this tool:
    /// no lookup was made and its row keeps its version and artifacts.
    Kept,
    /// The lookup failed;
    /// nothing is written.
    Failed {
        /// Why,
        /// naming the URL or the field.
        reason: String,
    },
    /// The lookup failed and the tool is held:
    /// the lock keeps the row it already holds for it (and keeps none for a tool it has no row for),
    /// every other tool moves,
    /// and the lock is written.
    Held {
        /// Why the lookup failed,
        /// naming the URL or the field.
        reason: String,
    },
}

/// One line of the report:
/// a tool and what happened.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outcome {
    /// Tool id.
    pub id: String,
    /// What happened.
    pub kind: OutcomeKind,
}

/// What `update` did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UpdateReport {
    /// One outcome per plan tool,
    /// in plan order.
    pub outcomes: Vec<Outcome>,
    /// Whether `toolchain.lock.json` was written.
    pub wrote: bool,
    /// What:
    /// Whether `toolchain.plan.jsonc` was written.
    /// Why:
    /// `update <tool id>@<version>` moves one entry's request as well as the lock's row for it,
    /// so the report a person reads has to say that two files moved and not one.
    pub rewrote_plan: bool,
    /// Tool ids the auto-sync installed before a retry.
    pub synced: Vec<String>,
}

/// What:
/// What a lookup that failed means to the run that made it.
/// Why:
/// A plain `update` resolves the whole plan,
/// so a tool it cannot look up is held:
/// the lock already holds that tool's row and every other tool can still move.
/// A named `update` and `install` ask for particular rows,
/// so there a failed lookup is a failure that writes nothing;
/// `outdated` writes nothing either and keeps its own contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAFailedLookupMeans = 'fails' | 'holds';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhatAFailedLookupMeans {
    /// The run failed:
    /// the tool gets no resolution,
    /// nothing is written,
    /// and the command ends 1.
    Fails,
    /// The tool is held:
    /// it keeps the row the lock holds (and a tool the lock has no row for keeps none),
    /// every other tool moves,
    /// and the lock is written.
    Holds,
}

/// The methods of `UpdateReport`.
impl UpdateReport {
    /// Whether any lookup failed.
    pub fn has_failures(&self) -> bool {
        for outcome in &self.outcomes {
            if matches!(outcome.kind, OutcomeKind::Failed { .. }) {
                return true;
            }
        }
        return false;
    }

    /// Whether any tool was held.
    pub fn has_holds(&self) -> bool {
        for outcome in &self.outcomes {
            if matches!(outcome.kind, OutcomeKind::Held { .. }) {
                return true;
            }
        }
        return false;
    }

    /// What:
    /// The status the command that ran this report ends with.
    /// Why:
    /// `update` and `outdated` decide their status from what the run did,
    /// so the rule lives beside the type it reads rather than in the verb that prints it,
    /// and a control can hold it without a network,
    /// a registry or a process.
    /// 1 is the failure (a lookup failed,
    /// or `outdated` found a movement),
    /// and `THE_UPDATE_HELD_TOOLS_EXIT_CODE` is the run that held tools,
    /// which a caller must be able to tell from both 0 and 1;
    /// the lock is written only when a row moved,
    /// so a held tool is reported on a night where nothing moved too;
    /// `outdated` writes nothing,
    /// so a report it reads never answers the held status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theStatusOfTheWork(check: boolean): number {
    ///   if (this.hasFailures() || (check && this.hasMovement())) return 1;
    ///   if (!check && this.hasHolds()) return THE_UPDATE_HELD_TOOLS_EXIT_CODE;
    ///   return 0;
    /// }
    /// ```
    pub fn the_status_of_the_work(
        &self,
        check: bool,
    ) -> i32 {
        if self.has_failures() || (check && self.has_movement()) {
            return 1;
        }
        // What: the one status no other meaning of this program takes, for the run that held a tool.
        // Why: a caller that lands a lock has to tell "nothing was held" (0) from "these tools were
        //  held" (3) and from "nothing was written" (1); `outdated` never holds, so it never answers this.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!check && this.hasHolds()) return THE_UPDATE_HELD_TOOLS_EXIT_CODE;
        // ```
        if !check && self.has_holds() {
            return crate::constants::THE_UPDATE_HELD_TOOLS_EXIT_CODE;
        }
        return 0;
    }

    /// Whether any tool moved or was added (the condition `outdated` exits 1 for).
    pub fn has_movement(&self) -> bool {
        for outcome in &self.outcomes {
            if matches!(
                outcome.kind,
                OutcomeKind::Updated { .. } | OutcomeKind::Added { .. }
            ) {
                return true;
            }
        }
        return false;
    }
}

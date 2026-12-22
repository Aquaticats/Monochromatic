//! Mutations as data.
//!
//! Nothing in wfwc calls `add_rule` or `remove_by_name` directly.
//! Every change is
//! first built into a [`Plan`],
//! which can then be printed (`--dry-run`),
//! counted (for the confirmation threshold),
//! checked against the guard rails,
//! and only then applied.
//!
//! That indirection is what makes `--dry-run` trustworthy:
//! it is not a separate
//! code path that might drift from the real one,
//! it is the *same* plan with the
//! apply step skipped.

use crate::backend::{
    FirewallBackend,
    NewRule,
};
use crate::error::Result;

/// One mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Add {
        rule: Box<NewRule>,
        /// Why this is being created,
        /// in user-facing words.
        /// Shown by `--dry-run`.
        why: String,
    },
    Remove {
        /// The display name to remove.
        /// Removes *every* rule with this name —
        /// see `FirewallBackend::remove_by_name` for why that is the contract.
        name: String,
        why: String,
    },
}

impl Step {
    pub fn describe(&self) -> String {
        match self {
            Self::Add {
                rule,
                why,
            } => {
                let target = rule
                    .program
                    .as_deref()
                    .or(rule.service.as_deref())
                    .unwrap_or("(any program)");
                return format!(
                    "+ {} {}  {} {}\n    {}",
                    rule.direction.token(),
                    rule.action.token(),
                    rule.name,
                    target,
                    why
                );
            }
            Self::Remove {
                name,
                why,
            } => return format!("- {name}\n    {why}"),
        }
    }
}

/// An ordered set of mutations.
///
/// Removals run before additions when applied.
/// That ordering is deliberate:
/// a rule being *replaced* (same program,
/// changed action) must have its old rule
/// gone before the new one lands,
/// or there is a window in which both exist and
/// Windows' fixed precedence — block beats allow — silently applies the wrong
/// one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub steps: Vec<Step>,
}

impl Plan {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn add(
        &mut self,
        rule: NewRule,
        why: impl Into<String>,
    ) {
        self.steps.push(Step::Add {
            rule: Box::new(rule),
            why: why.into(),
        });
    }

    /// Queue a removal,
    /// ignoring a name already queued.
    ///
    /// Deduplication is not cosmetic.
    /// Two passes can legitimately reach the same
    /// rule — a deleted watch's rules are found both by the desired-state diff
    /// (nothing claims the program any more) and by the deleted-watch sweep — and
    /// without this the plan would report twice the number of removals it will
    /// actually perform.
    /// Since `remove_by_name` deletes *every* rule with the
    /// name,
    /// the second step would also be a guaranteed no-op.
    pub fn remove(
        &mut self,
        name: impl Into<String>,
        why: impl Into<String>,
    ) {
        let owned = name.into();
        if self
            .steps
            .iter()
            .any(|s| matches!(s, Step::Remove { name: n, .. } if *n == owned))
        {
            return;
        }
        self.steps.push(Step::Remove {
            name: owned,
            why: why.into(),
        });
    }

    pub fn is_empty(&self) -> bool {
        return self.steps.is_empty();
    }

    pub fn len(&self) -> usize {
        return self.steps.len();
    }

    pub fn adds(&self) -> usize {
        return self
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Add { .. }))
            .count();
    }

    pub fn removes(&self) -> usize {
        return self
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Remove { .. }))
            .count();
    }

    /// Human-readable rendering,
    /// used by `--dry-run` and by the confirmation
    /// prompt.
    pub fn describe(&self) -> String {
        if self.is_empty() {
            return "nothing to do".to_string();
        }
        let mut out = String::new();
        for step in self.ordered() {
            out.push_str(&step.describe());
            out.push('\n');
        }
        out.push_str(&format!(
            "\n{} change(s): {} to add, {} to remove",
            self.len(),
            self.adds(),
            self.removes()
        ));
        return out;
    }

    /// The steps in execution order:
    /// removals first,
    /// then additions.
    fn ordered(&self) -> impl Iterator<Item = &Step> {
        return self
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Remove { .. }))
            .chain(self.steps.iter().filter(|s| matches!(s, Step::Add { .. })));
    }
}

/// What actually happened.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Applied {
    pub added: usize,
    /// Rules actually deleted,
    /// which can exceed the number of Remove steps if
    /// duplicates existed.
    pub removed: usize,
}

/// Execute a plan.
///
/// Stops at the first failure and returns the error,
/// reporting nothing about
/// what had already succeeded.
/// That is a deliberate limitation of this milestone:
/// the firewall has no transaction support,
/// so a partial application is always
/// possible,
/// and the honest remedy is that every plan is idempotent — re-running
/// the same command after a failure converges.
/// The guard rails exist to keep
/// plans small enough that a partial application is easy to reason about.
pub fn apply(
    firewall: &dyn FirewallBackend,
    plan: &Plan,
) -> Result<Applied> {
    // Serialise against every other wfwc process. Without this the service's
    // sweep and a CLI command can each compute a plan from the same starting
    // state and both create a rule for the same executable — producing two rules
    // with different ids, neither reachable by removing the other.
    //
    // Held for the whole application, not per step: a half-applied plan is
    // recoverable (every plan is idempotent) but an interleaved one is not.
    let _lock = crate::lock::ReconcileLock::acquire(crate::lock::DEFAULT_TIMEOUT_MS)?;

    let mut applied = Applied::default();

    for step in plan.ordered() {
        match step {
            Step::Remove {
                name,
                ..
            } => {
                applied.removed += firewall.remove_by_name(name)?;
            }
            Step::Add {
                rule,
                ..
            } => {
                firewall.add_rule(rule)?;
                applied.added += 1;
            }
        }
    }

    return Ok(applied);
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

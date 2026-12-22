//! Mutations as data.
//!
//! Nothing in wfwc calls `add_rule` or `remove_by_name` directly.
//! Every change is first built into a [`Plan`],
//! which can then be printed (`--dry-run`),
//! counted (for the confirmation threshold),
//! checked against the guard rails,
//! and only then applied.
//!
//! That indirection is what makes `--dry-run` trustworthy:
//! it is not a separate code path that might drift from the real one,
//! it is the *same* plan with the apply step skipped.

/// What:
///     `use crate::backend::{ FirewallBackend, NewRule, };` imports `FirewallBackend`,
///     `NewRule` from the sibling module `crate::backend` inside this crate.
/// Why:
///     This file needs `FirewallBackend`,
///     `NewRule` for its job:
///     Mutations as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallBackend, NewRule } from './backend';
/// ```
use crate::backend::{
    FirewallBackend,
    NewRule,
};
/// What:
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     Mutations as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;

/// One mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// What:
    ///     `Add` is the `Step` variant for add.
    /// Why:
    ///     It names one allowed case of `Step`,
    ///     so code that matches on `Step` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Add" }
    /// ```
    Add {
        /// What:
        ///     `rule: Box<NewRule>` holds rule as a `Box<NewRule>` value.
        /// Why:
        ///     It records rule for `Step`;
        ///     `Box<NewRule>` is used because it carries the `Box` data this code needs.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// Box
        /// ```
        rule: Box<NewRule>,
        /// Why this is being created,
        /// in user-facing words.
        /// Shown by `--dry-run`.
        why: String,
    },
    /// What:
    ///     `Remove` is the `Step` variant for remove.
    /// Why:
    ///     It names one allowed case of `Step`,
    ///     so code that matches on `Step` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Remove" }
    /// ```
    Remove {
        /// The display name to remove.
        /// Removes *every* rule with this name — see `FirewallBackend::remove_by_name` for why that is the contract.
        name: String,
        /// What:
        ///     `why: String` holds why as an owned,
        ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
        /// Why:
        ///     It records why for `Step`;
        ///     `String` is used because the text must outlive the call that produced it,
        ///     so it owns its bytes rather than borrowing them.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// string
        /// ```
        why: String,
    },
}

/// What:
///     `impl Step` adds the inherent methods and constants of `Step`.
/// Why:
///     It gives `Step` the operations it needs for its job in this file:
///     Mutations as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Step`
/// ```
impl Step {
    /// What:
    ///     `pub fn describe(&self) -> String` computes `describe` as part of this file.
    /// Why:
    ///     This file needs `describe` to describe as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function describe(this): string;
    /// ```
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
/// changed action) must have its old rule gone before the new one lands,
/// or there is a window in which both exist and
/// Windows' fixed precedence — block beats allow — silently applies the wrong one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// What:
    ///     `steps: Vec<Step>` holds steps as a growable owned list `Vec<Step>` of a `Step` value (its siblings are a borrowed `&[T]` slice and a fixed-size `[T; N]` array).
    /// Why:
    ///     It records steps for `Plan`;
    ///     `Vec<Step>` is used because the list grows while the program runs and this value owns its elements;
    ///     it carries the `Step` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Step[]
    /// ```
    pub steps: Vec<Step>,
}

/// What:
///     `impl Plan` adds the inherent methods and constants of `Plan`.
/// Why:
///     It gives `Plan` the operations it needs for its job in this file:
///     Mutations as data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `Plan`
/// ```
impl Plan {
    /// What:
    ///     `pub fn new() -> Self` computes `new` as part of this file.
    /// Why:
    ///     This file needs `new` to new as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(): Self;
    /// ```
    pub fn new() -> Self {
        return Self::default();
    }

    /// What:
    ///     `pub fn add( &mut self, rule: NewRule, why: impl Into<String>, )` computes `add` as part of this file.
    /// Why:
    ///     This file needs `add` to add as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function add(this, rule: NewRule, why: impl Into<String>,): void;
    /// ```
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
    /// without this the plan would report twice the number of removals it will actually perform.
    /// Since `remove_by_name` deletes *every* rule with the name,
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

    /// What:
    ///     `pub fn is_empty(&self) -> bool` computes `is empty` as part of this file.
    /// Why:
    ///     This file needs `is_empty` to is empty as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function is_empty(this): boolean;
    /// ```
    pub fn is_empty(&self) -> bool {
        return self.steps.is_empty();
    }

    /// What:
    ///     `pub fn len(&self) -> usize` computes `len` as part of this file.
    /// Why:
    ///     This file needs `len` to len as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function len(this): number;
    /// ```
    pub fn len(&self) -> usize {
        return self.steps.len();
    }

    /// What:
    ///     `pub fn adds(&self) -> usize` computes `adds` as part of this file.
    /// Why:
    ///     This file needs `adds` to adds as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function adds(this): number;
    /// ```
    pub fn adds(&self) -> usize {
        return self
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Add { .. }))
            .count();
    }

    /// What:
    ///     `pub fn removes(&self) -> usize` computes `removes` as part of this file.
    /// Why:
    ///     This file needs `removes` to removes as part of its job:
    ///     Mutations as data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function removes(this): number;
    /// ```
    pub fn removes(&self) -> usize {
        return self
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Remove { .. }))
            .count();
    }

    /// Human-readable rendering,
    /// used by `--dry-run` and by the confirmation prompt.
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
    /// What:
    ///     `added: usize` holds added as an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
    ///     `u64`,
    ///     `i32` and `i64`).
    /// Why:
    ///     It records added for `Applied`;
    ///     `usize` is used because it counts or indexes memory and matches the standard library's size type without casts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number
    /// ```
    pub added: usize,
    /// Rules actually deleted,
    /// which can exceed the number of Remove steps if duplicates existed.
    pub removed: usize,
}

/// Comparing two plans.
impl Plan {
    /// The steps of this plan that `pending` does not already contain.
    ///
    /// Comparing the plan after a folder change with the plan before it leaves what that change causes,
    /// so unrelated updates waiting in other folders are not applied along with it.
    /// Additions match on program,
    /// direction,
    /// action and networks,
    /// since each plan makes new ids.
    pub fn beyond(
        &self,
        pending: &Plan,
    ) -> Plan {
        let same = |a: &Step, b: &Step| {
            return match (a, b) {
                (
                    Step::Add {
                        rule: x,
                        ..
                    },
                    Step::Add {
                        rule: y,
                        ..
                    },
                ) => {
                    x.program == y.program
                        && x.direction == y.direction
                        && x.action == y.action
                        && x.profiles == y.profiles
                }
                (
                    Step::Remove {
                        name: x,
                        ..
                    },
                    Step::Remove {
                        name: y,
                        ..
                    },
                ) => x == y,
                _ => false,
            };
        };
        return Plan {
            steps: self
                .steps
                .iter()
                .filter(|step| return !pending.steps.iter().any(|other| return same(step, other)))
                .cloned()
                .collect(),
        };
    }
}

/// Execute a plan.
///
/// Stops at the first failure and returns the error,
/// reporting nothing about what had already succeeded.
/// That is a deliberate limitation:
/// the firewall has no transaction support,
/// so a partial application is always possible,
/// and the honest remedy is that every plan is idempotent — re-running the same command after a failure converges.
/// The guard rails exist to keep plans small enough that a partial application is easy to reason about.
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

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `plan.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

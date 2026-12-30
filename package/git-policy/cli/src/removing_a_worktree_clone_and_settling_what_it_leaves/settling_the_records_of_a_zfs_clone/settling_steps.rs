//! What:
//!  The two orders the settling command removes records in,
//!  as data a control reads without watching three folders.
//! Why:
//!  The order is one sentence a sibling design quotes
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command" and "What a record whose clone is gone means"):
//!  a lost lock written again,
//!  then the registration,
//!  then the plan,
//!  then the two inventories,
//!  then the binding and the attempt note beside it,
//!  then the claim.
//!  Where this run ends the origin snapshot,
//!  that comes after the registration and before every record,
//!  so a refused destroy leaves the records;
//!  with the registration already gone no lock is written and no recipe runs,
//!  and only a `.git` left at the slot goes.
//!  The plan goes before the inventories so the binding stays the witness a replayed run reads,
//!  and the claim goes last because it is what keeps a second command out.
//!  With a checkout begun only the records go:
//!  the registration and the slot stay for `git worktree remove`,
//!  and no lock is written there,
//!  because an ordinary worktree is never locked and a lock would make that removal refuse
//!  (U19 of the seventh add-side read).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const steps = theSteps({ checkoutBegun: false, planStands: true });
//! ```

/// What:
///  One kind of removal the settling command makes.
/// Why:
///  A control asserts the two orders,
///  and the runner executes the steps it was given,
///  so neither can drift from the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = 'the-origin-snapshot' | 'the-slot-pointer' | 'the-lost-lock' | 'the-registration-recipe' | 'the-plan' | 'the-origin-inventory' | 'the-clone-inventory' | 'the-binding' | 'the-claim';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettlingStep {
    /// The add's origin snapshot,
    /// ended by the commit service's own destroy,
    /// before any record that remembers it goes.
    TheOriginSnapshot,
    /// The slot's `.git` alone,
    /// where the registration it names is already gone.
    TheSlotPointer,
    /// The registration's lock written again when it is gone or cut short.
    TheLostLock,
    /// The recipe's eight removals on the recorded registration.
    TheRegistrationRecipe,
    /// The destruction plan a cancelled removal kept,
    /// after its lost names are printed.
    ThePlan,
    /// `<slot>.origin-inventory`.
    TheOriginInventory,
    /// `<slot>.clone-inventory`.
    TheCloneInventory,
    /// `<slot>.binding`,
    /// the last witness,
    /// and the attempt note beside it.
    TheBinding,
    /// The slot's claim,
    /// released after every record went.
    TheClaim,
}

impl SettlingStep {
    /// The words a line names this step with.
    pub fn words(self) -> &'static str {
        return match self {
            SettlingStep::TheOriginSnapshot => "the origin snapshot the add made",
            SettlingStep::TheSlotPointer => {
                "the slot's `.git`, which names a registration that is gone"
            }
            SettlingStep::TheLostLock => {
                "the registration's lost lock, written again with this add's sentence"
            }
            SettlingStep::TheRegistrationRecipe => {
                "the registration's own files, by the recipe's eight steps, and its directory"
            }
            SettlingStep::ThePlan => {
                "the destruction plan, after the names it recorded as destroyed are printed"
            }
            SettlingStep::TheOriginInventory => "the origin-side inventory",
            SettlingStep::TheCloneInventory => "the clone-side inventory",
            SettlingStep::TheBinding => "the binding record",
            SettlingStep::TheClaim => "the slot's claim, released",
        };
    }
}

/// The order a slot with no checkout begun takes,
/// which is the design's own list.
pub const WHEN_NO_CHECKOUT_HAS_BEGUN: &[SettlingStep] = &[
    SettlingStep::TheLostLock,
    SettlingStep::TheRegistrationRecipe,
    SettlingStep::ThePlan,
    SettlingStep::TheOriginInventory,
    SettlingStep::TheCloneInventory,
    SettlingStep::TheBinding,
    SettlingStep::TheClaim,
];

/// The order a slot with a checkout begun takes:
/// the records alone,
/// with the registration and the slot left for `git worktree remove`.
pub const WHEN_A_CHECKOUT_HAS_BEGUN: &[SettlingStep] = &[
    SettlingStep::ThePlan,
    SettlingStep::TheOriginInventory,
    SettlingStep::TheCloneInventory,
    SettlingStep::TheBinding,
    SettlingStep::TheClaim,
];

/// What:
///  The steps this run makes,
///  by the checkout's answer and whether a plan stands.
/// Why:
///  A plan that no cancelled removal left has nothing to remove,
///  so the step is left out rather than made a no-op,
///  and the order of what remains is the const's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = theSteps({ checkoutBegun, planStands });
/// ```
pub fn the_steps(
    TheOrderFacts {
        checkout_begun,
        plan_stands,
        registration_gone,
        pointer_stands,
        origin_snapshot_goes,
    }: TheOrderFacts
) -> Vec<SettlingStep> {
    let whole: &[SettlingStep] = match checkout_begun {
        true => WHEN_A_CHECKOUT_HAS_BEGUN,
        false => WHEN_NO_CHECKOUT_HAS_BEGUN,
    };
    let mut steps: Vec<SettlingStep> = Vec::new();
    // With the registration gone there is no lock to write and no recipe to run: only the slot's
    // `.git` may still name it.
    if registration_gone && pointer_stands && !checkout_begun {
        steps.push(SettlingStep::TheSlotPointer);
    }
    // With no registration there is no recipe to follow, so the snapshot goes before the records.
    if origin_snapshot_goes && registration_gone {
        steps.push(SettlingStep::TheOriginSnapshot);
    }
    for step in whole.iter().copied() {
        let of_the_registration: bool =
            step == SettlingStep::TheLostLock || step == SettlingStep::TheRegistrationRecipe;
        if registration_gone && of_the_registration {
            continue;
        }
        if plan_stands || step != SettlingStep::ThePlan {
            steps.push(step);
        }
        // The snapshot's turn is after the registration, so the worktree is gone by then, and before
        // every record that remembers it, so a refused destroy or a kill leaves the records.
        if origin_snapshot_goes && step == SettlingStep::TheRegistrationRecipe {
            steps.push(SettlingStep::TheOriginSnapshot);
        }
    }
    return steps;
}

/// What:
///  The answers the order is chosen by.
/// Why:
///  Both come from reads this command made,
///  and the runner takes the same pair,
///  so the steps a control asserts are the steps a run makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OrderFacts = {
///   checkoutBegun: boolean;
///   planStands: boolean;
///   registrationGone: boolean;
///   pointerStands: boolean;
///   originSnapshotGoes: boolean;
/// };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TheOrderFacts {
    /// Whether the slot holds an entry besides `.git` with nothing mounted there.
    pub checkout_begun: bool,
    /// Whether a destruction plan naming this clone stands.
    pub plan_stands: bool,
    /// Whether the registration the record names is already gone.
    pub(crate) registration_gone: bool,
    /// Whether the slot's `.git` still names that registration.
    pub(crate) pointer_stands: bool,
    /// Whether this run ends the add's origin snapshot.
    pub(crate) origin_snapshot_goes: bool,
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_steps_tests.rs"]
mod tests;

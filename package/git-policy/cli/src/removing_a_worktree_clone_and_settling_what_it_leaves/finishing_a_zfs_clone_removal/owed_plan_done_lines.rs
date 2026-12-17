//! What:
//!  The line for an owed clone whose destruction the pool refused.
//! Why:
//!  A refused owed destruction leaves the plan standing,
//!  and the person reads which plan stands and what answered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = thePoolCouldNotProvePlan(planPath, said);
//! ```
use std::path::Path;

/// The line for an owed clone the destroyer refused.
pub(super) fn the_pool_could_not_prove_plan(
    plan: &Path,
    said: &str,
) -> String {
    return format!(
        "The owed destruction of the plan {} did not run: {said}, so the plan stands and a later command or the commit service tries again.",
        plan.display()
    );
}

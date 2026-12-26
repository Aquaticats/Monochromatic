//! What:
//!  The doctor's hint about the `diff` permission a ZFS add asks for when it
//!  follows an earlier kept leave-out list.
//! Why:
//!  Without `diff` the add still walks every folder,
//!  so the missing permission is a hint with the command that grants it,
//!  never an error or a finding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkDiffPermission(delegation); // pass | hint(...)
//! ```

use super::check_outcome::{
    CheckOutcome,
    hint,
    pass,
};
use super::delegation_checks_grant_commands::allow_command;
use super::delegation_checks_permissions::{
    GrantPlace,
    RequiredGrant,
};
use super::delegation_reply::{
    DelegationFacts,
    Inheritance,
    grants_the_account,
};

/// Whether the account may ask `ZFS_IOC_DIFF` on its checkout dataset,
/// or the hint naming the command that grants it.
pub fn check_diff_permission(facts: &DelegationFacts) -> CheckOutcome {
    for grant in &facts.grants {
        if grant.permission == "diff"
            && grants_the_account(grant, facts)
            && grant.carried_by == facts.checkout_dataset
            && grant.inheritance == Inheritance::Local
        {
            return pass(format!(
                "the account may ask the pool for the difference between two snapshots on {}",
                facts.checkout_dataset
            ));
        }
    }
    let command: String = allow_command(
        &RequiredGrant {
            place: GrantPlace::Checkout,
            permission: "diff",
        },
        facts,
    );
    return hint(format!(
        "the account cannot ask the pool for the difference between two snapshots, so each ZFS add walks all folders; grant it with `{command}`"
    ));
}

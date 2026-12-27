//! What:
//!  The doctor's hint about the `diff` permission a ZFS add asks for when it follows an earlier kept leave-out list.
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
    Grant,
    Inheritance,
    grants_the_account,
};

/// Whether `ancestor` is a dataset above `dataset`.
fn is_ancestor_of(
    ancestor: &str,
    dataset: &str,
) -> bool {
    let Some(rest) = dataset.strip_prefix(ancestor) else {
        return false;
    };
    return rest.starts_with('/') && rest.len() > 1;
}

/// Whether a grant reaches snapshots of `checkout_dataset`.
/// Why:
///  OpenZFS treats a snapshot as a descendant only and ignores local grants for it,
///  so a descendant grant on the dataset or on any ancestor is what `ZFS_IOC_DIFF` needs;
///  a grant with neither `-l` nor `-d` writes both entries,
/// and its descendant entry reaches here too.
fn reaches_the_checkout_snapshots(
    grant: &Grant,
    checkout_dataset: &str,
) -> bool {
    let reaches_inheritance: bool = matches!(
        grant.inheritance,
        Inheritance::Descendants | Inheritance::NotApplicable
    );
    if !reaches_inheritance {
        return false;
    }
    return grant.carried_by == checkout_dataset
        || is_ancestor_of(grant.carried_by.as_str(), checkout_dataset);
}

/// Whether the account may ask `ZFS_IOC_DIFF` on its checkout dataset's snapshots,
/// or the hint naming the command that grants it.
pub fn check_diff_permission(facts: &DelegationFacts) -> CheckOutcome {
    for grant in &facts.grants {
        if grant.permission == "diff"
            && grants_the_account(grant, facts)
            && reaches_the_checkout_snapshots(grant, facts.checkout_dataset.as_str())
        {
            return pass(format!(
                "the account may ask the pool for the difference between two snapshots of {}",
                facts.checkout_dataset
            ));
        }
    }
    let command: String = allow_command(
        &RequiredGrant {
            place: GrantPlace::CheckoutDescendants,
            permission: "diff",
        },
        facts,
    );
    return hint(format!(
        "the account cannot ask the pool for the difference between two snapshots, so each ZFS add walks all folders; grant it with `{command}`"
    ));
}

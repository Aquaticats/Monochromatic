//! What:
//!  The decision an administrator's `adopt-worktree-parent` mode makes:
//!  whether a `.claude/worktrees` folder that was recreated or restored may replace the recorded one,
//!  and why not when it may not.
//! Why:
//!  Only an administrator may adopt a legitimate replacement,
//!  with managed operations quiesced,
//!  starting from the pinned checkout's no-crossing walk;
//!  the replacement must be identified by device and inode independently,
//!  its owner,
//!  mode and ACLs must match policy,
//!  every affected binding must be reconciled against live and staged mounts,
//!  and a fresh canonical lookup must match the held folder
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Descriptor mount and unmount").
//!  Until then managed mutations on the mismatched parent are refused,
//!  and never refreshed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const decision = decideAdoption({ walk, identified, policy, bindings, slots, fresh });
//! if (decision.ok) recordParentIdentity(store, decision.identity);
//! ```

use super::clone_folder_identity::{
    CloneFolderField,
    CloneFolderIdentity,
    field_names,
};
use super::clone_slot_walk_refusals::WalkRefusal;
use super::parent_adoption_facts::{
    BindingState,
    ParentPolicy,
    SlotState,
};

/// What:
///  Every fact the adoption decision reads.
/// Why:
///   The decision holds no device and starts no mount:
///  the administrator's walk,
///  the identified device and inode,
///  the policy,
///  the bindings,
///  the slots and the fresh lookup are supplied,
///  so the decision itself is a table a control can drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Facts = { walk; identified: [device, inode]; policy; bindings; slots; store; fresh };
/// ```
#[derive(Clone, Debug)]
pub struct AdoptionFacts {
    /// The no-crossing walk's answer for the `.claude/worktrees` folder,
    /// or its refusal.
    pub walk: Result<CloneFolderIdentity, WalkRefusal>,
    /// The device the administrator identified independently.
    pub identified_device: u64,
    /// The inode the administrator identified independently.
    pub identified_inode: u64,
    /// The owner,
    /// mode and ACLs the replacement must hold.
    pub policy: ParentPolicy,
    /// Every binding the adoption reconciles.
    pub bindings: Vec<BindingState>,
    /// Every surviving slot's reconciliation.
    pub slots: Vec<SlotState>,
    /// The slot names the store folder's first listing produced,
    /// and every state in `slots` must cover.
    /// The mode produces this list itself:
    /// its own call lists the folder,
    /// so a caller hands in no account of the folder's names,
    /// and the mode compares the folder's second listing against these names before it publishes.
    /// The type is a plain list rather than a type only the store builds,
    /// so what holds the promise is the mode's one call and not the field's type.
    pub store: Vec<String>,
    /// A fresh canonical lookup of the parent folder,
    /// or its refusal.
    pub fresh: Result<CloneFolderIdentity, WalkRefusal>,
}

/// What:
///  Why the adoption was refused.
/// Why:
///   Each cause is one of the refusals the acceptance names:
///  a link,
///  a boundary,
///  an ACL mismatch,
///  an unresolved live or staged binding,
///  and the identity or policy the administrator did not identify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusal = { kind: 'walk' | 'identity' | 'policy' | 'binding' | 'slot' | 'fresh' | 'fresh-differs'; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AdoptionRefusal {
    /// The walk refused the folder.
    Walk {
        /// What it refused.
        refusal: WalkRefusal,
    },
    /// The held folder is not the one the administrator identified.
    Identity {
        /// The field that differs.
        field: CloneFolderField,
        /// The value the administrator identified.
        identified: String,
        /// The value the held folder holds.
        held: String,
    },
    /// The held folder does not hold the policy's shape.
    Policy {
        /// The fields in which it differs.
        fields: Vec<CloneFolderField>,
    },
    /// One binding could not be resolved.
    BindingUnresolved {
        /// What the binding is.
        what: String,
        /// What could not be read,
        /// and what recovery it needs.
        reason: String,
    },
    /// One surviving slot differs from its record.
    SlotDiffers {
        /// The slot's name.
        slot: String,
        /// The field that differs.
        field: CloneFolderField,
    },
    /// A slot the store records has no state in the caller's list.
    SlotNotListed {
        /// The slot's name.
        slot: String,
    },
    /// The fresh canonical lookup refused.
    FreshLookup {
        /// What it refused.
        refusal: WalkRefusal,
    },
    /// The fresh canonical lookup reached another folder.
    FreshLookupDiffers {
        /// The fields in which the folders differ.
        fields: Vec<CloneFolderField>,
    },
}

impl AdoptionRefusal {
    /// The refusal in words,
    /// naming the failing component or field and every way forward.
    pub fn message(&self) -> String {
        return match self {
            AdoptionRefusal::Walk {
                refusal,
            } => format!(
                "the adoption's walk refused the parent folder: {}. Ways forward: fix the component it names and run the adoption again; nothing was recorded.",
                refusal.message()
            ),
            AdoptionRefusal::Identity {
                field,
                identified,
                held,
            } => format!(
                "the held `.claude/worktrees` folder is not the one the administrator identified: the {} is {identified}, and the held folder holds {held}. Nothing was recorded. Ways forward: identify the intended replacement again from the restored checkout or the controlled recreation, and run the adoption with its own device and inode.",
                field.name()
            ),
            AdoptionRefusal::Policy {
                fields,
            } => format!(
                "the held `.claude/worktrees` folder does not hold the shape the recorded folder set: the {} differs from the policy. Nothing was recorded, because a replacement must not come back wider than the folder it replaces. Ways forward: give the folder the recorded owner, mode and ACLs and run the adoption again.",
                field_names(fields)
            ),
            AdoptionRefusal::BindingUnresolved {
                what,
                reason,
            } => format!(
                "the adoption cannot reconcile {what}: {reason}. Nothing was recorded, because a replacement is recorded only once every affected binding is known to be live or staged. Ways forward: settle or remove that binding as recovery requires, then run the adoption again."
            ),
            AdoptionRefusal::SlotDiffers {
                slot,
                field,
            } => format!(
                "the surviving clone slot `{slot}` differs from its record in the {field}, and an adoption never overwrites a surviving slot identity. Nothing was recorded. Ways forward: restore the folder whose identity is recorded, or settle that binding with the removal workflow, then run the adoption again.",
                field = field.name()
            ),
            AdoptionRefusal::SlotNotListed {
                slot,
            } => format!(
                "the store records a clone slot `{slot}` and the adoption was given no state for it, so nothing proves that slot survives the replacement. Nothing was recorded. Ways forward: enumerate every slot the store records (its `slot_names`) against its live folder and run the adoption again."
            ),
            AdoptionRefusal::FreshLookup {
                refusal,
            } => format!(
                "the fresh canonical lookup after the walk refused: {}. Nothing was recorded. Ways forward: fix what it names and run the adoption again.",
                refusal.message()
            ),
            AdoptionRefusal::FreshLookupDiffers {
                fields,
            } => format!(
                "the fresh canonical lookup reached another folder than the held one: the {} differs. Nothing was recorded. Ways forward: stop the account from changing the folder, run the adoption again, and let it record only what both looks agree on.",
                field_names(fields)
            ),
        };
    }
}

/// What:
///  What the adoption decided.
/// Why:
///   Only a recorded decision lets the caller write the new parent identity,
///  and the identity carried is the held folder's own,
///  not a value from a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Adoption = { identity };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adoption {
    /// The identity to record for `.claude/worktrees`.
    pub identity: CloneFolderIdentity,
}

/// What:
///  Decide whether the held parent folder may replace the recorded one.
/// Why:
///   The design fixes the order:
///  the walk,
///  the administrator's device and inode,
///  the owner,
///  mode and ACL policy,
///  the bindings,
///  the surviving slots,
///  and the fresh canonical lookup.
///  Every step refuses rather than adopting an unresolved replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decision = decideAdoption(facts); // throws the refusal
/// ```
///
/// # Errors
/// The walk's refusal,
/// an identity the administrator did not identify,
/// a policy field that differs,
/// an unresolved binding,
/// a recorded slot with no state,
/// a slot that differs,
/// the fresh lookup's refusal,
/// or a fresh lookup that reached another folder.
pub fn decide_adoption(facts: &AdoptionFacts) -> Result<Adoption, AdoptionRefusal> {
    let held: &CloneFolderIdentity = match &facts.walk {
        Ok(identity) => identity,
        Err(refusal) => {
            return Err(AdoptionRefusal::Walk {
                refusal: refusal.clone(),
            });
        }
    };
    if held.device != facts.identified_device {
        return Err(AdoptionRefusal::Identity {
            field: CloneFolderField::Device,
            identified: facts.identified_device.to_string(),
            held: held.device.to_string(),
        });
    }
    if held.inode != facts.identified_inode {
        return Err(AdoptionRefusal::Identity {
            field: CloneFolderField::Inode,
            identified: facts.identified_inode.to_string(),
            held: held.inode.to_string(),
        });
    }
    let policy_fields: Vec<CloneFolderField> = facts.policy.differences(held);
    if !policy_fields.is_empty() {
        return Err(AdoptionRefusal::Policy {
            fields: policy_fields,
        });
    }
    for binding in &facts.bindings {
        if let BindingState::Unresolved {
            what,
            reason,
        } = binding
        {
            return Err(AdoptionRefusal::BindingUnresolved {
                what: what.clone(),
                reason: reason.clone(),
            });
        }
    }
    for recorded in &facts.store {
        let mut listed: bool = false;
        for state in &facts.slots {
            let named: &str = match state {
                SlotState::Agrees {
                    slot,
                }
                | SlotState::Differs {
                    slot,
                    ..
                } => slot,
            };
            if named == recorded.as_str() {
                listed = true;
                break;
            }
        }
        if !listed {
            return Err(AdoptionRefusal::SlotNotListed {
                slot: recorded.clone(),
            });
        }
    }
    for slot in &facts.slots {
        if let SlotState::Differs {
            slot: differs,
            field,
        } = slot
        {
            return Err(AdoptionRefusal::SlotDiffers {
                slot: differs.clone(),
                field: *field,
            });
        }
    }
    let fresh: &CloneFolderIdentity = match &facts.fresh {
        Ok(identity) => identity,
        Err(refusal) => {
            return Err(AdoptionRefusal::FreshLookup {
                refusal: refusal.clone(),
            });
        }
    };
    let fresh_fields: Vec<CloneFolderField> = held.differences(fresh);
    if !fresh_fields.is_empty() {
        return Err(AdoptionRefusal::FreshLookupDiffers {
            fields: fresh_fields,
        });
    }
    return Ok(Adoption {
        identity: held.clone(),
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "parent_adoption_decision_tests.rs"]
mod tests;

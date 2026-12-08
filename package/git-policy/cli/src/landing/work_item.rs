//! What:
//!  The durable work-item record:
//! a small file in the Git directory that says "this landed object needs this
//!  asynchronous work",
//! written by the wrapper and drained by a separate resident consumer.
//! Why:
//!  A wrapper process exits when its command ends,
//! and it may start no program,
//! so work that must not delay a landing
//!  (the standards review,
//! later auto-push and maintenance) is left as a record instead.
//! The record is generic:
//! a kind,
//!  the landed object and an id derived from both,
//! so a retry cannot duplicate it.
//! The design,
//! its failure cases and
//!  the consumer contract are in `doc/planning/cli-git-standards-review-port.md`.
//! Nothing calls this yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await enqueue(workDir, { kind: 'review', oid, ... }); const item = await claimNext(workDir); await finish(workDir, item);
//! ```

/// The answer one look at the queue gives,
/// which only this crate's drains and controls read.
pub(crate) use crate::landing::work_item_claim_taking::{
    ClaimsOfALook,
    claim_all_of,
};
/// Controls reach the claim step with a stamp they can refuse.
#[cfg(test)]
pub(crate) use crate::landing::work_item_claim_taking::{
    claim_next_stamped,
    stamp_modification_time,
};
/// The one producer of a record that names the command its programs come from.
pub(crate) use crate::landing::work_item_enqueue::enqueue_waiting_for_its_programs;
pub(crate) use crate::landing::work_item_names_a_writer_writes::the_names_a_writer_writes;
pub(crate) use crate::landing::work_item_state_directories_and_claim_names::{
    entries_oldest_first,
    new_generation,
    parse_claim_name,
};

/// Controls reach the settlement step with a stamp they can refuse.
#[cfg(test)]
pub(crate) use crate::landing::work_item_settling::renew_claim_stamped;

#[cfg(test)]
pub(crate) use crate::landing::work_item_ids_and_names::MAX_OBJECT_NAME_LENGTH;
/// The shape of an id,
/// and the length an object name may have,
/// beside the digest they work with.
pub(crate) use crate::landing::work_item_ids_and_names::is_valid_id;

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "work_item_tests.rs"]
mod tests;

//! What:
//!  Whether a standing plan's clone still has the intent a removal may go on from.
//! Why:
//!  A resumed removal adopts a plan whose clone the pool still answers for,
//!  and the clone's own desired-state property is the only record of what asked
//!  for it:
//!  a plan with no live intent while the head still stands is refused,
//!  because nothing then proves the unmount it claims.
//!  It lives in a file of its own because the resume's own order was at the crate's line limit with it,
//!  and the resume re-exports it under its own name,
//!  which is the name the published surface keeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseTheLiveIntent(probe, clone);   // throws RemovalStop
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    IntentReading,
    read_intent,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;

/// What:
///  Whether the clone's own desired-state property still asks for something a removal may go on from.
/// Why:
///  A plan with no live intent while the head still stands is refused,
///  because nothing then proves the unmount it claims;
///  a live `mount` intent is the reattach of a removal that cancelled itself,
///  so a plan beside it is adopted.
///  A value this route cannot read authorizes nothing.
///
/// # Throws
/// No intent,
/// an intent that cannot be read,
/// or a pool that does not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseTheLiveIntent(probe, clone);
/// ```
pub fn refuse_the_live_intent(
    probe: &dyn DatasetReader,
    clone: &str,
) -> Result<(), RemovalStop> {
    let identity = match probe.identity(clone) {
        Ok(identity) => identity,
        Err(failure) => {
            return Err(RemovalStop::DoesNotAnswer {
                object: String::from(clone),
                reason: failure.message(),
            });
        }
    };
    return match read_intent(Some(&identity.properties), clone) {
        IntentReading::Request(_intent) => Ok(()),
        IntentReading::Absent => Err(RemovalStop::NoLiveIntent {
            clone: String::from(clone),
        }),
        IntentReading::Inherited {
            from,
        } => Err(RemovalStop::NoLiveIntent {
            clone: format!("{clone} (inherited from {from})"),
        }),
        IntentReading::Refused(refusal) => Err(RemovalStop::NoLiveIntent {
            clone: format!("{clone} ({})", refusal.message()),
        }),
    };
}

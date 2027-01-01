//! What:
//!  The three facts a removal's plan takes from the process rather than from a record:
//!  the run's own nonce,
//!  the process that writes the plan,
//!  and the moment the removal started.
//! Why:
//!  A control that planted these would be reading its own constants back,
//!  and the field's meaning is the process that wrote it,
//!  so the seam is one trait with one live answer,
//!  and no reader decides anything by the values it gives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface RemovalClock { run(); owner(); started(); }
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::owner_text;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;

/// What:
///  The three facts a plan's header takes from the process rather than from a record:
///  the run's nonce,
///  the writing process and the moment.
/// Why:
///  A control that planted these would be reading its own constants back,
///  and the field's meaning is the process that wrote it,
///  so the seam is this trait with one live answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemovalClock { run(); owner(); started(); }
/// ```
pub trait RemovalClock {
    /// The removal run's own 32-digit nonce.
    ///
    /// # Throws
    ///
    /// The random source failed.
    fn run(&self) -> Result<RequestNonce, RemovalStop>;

    /// The process that writes the plan,
    /// spelled `<pid>:linux:<start time>`.
    ///
    /// # Throws
    ///
    /// The process's own birth identity cannot be read.
    fn owner(&self) -> Result<String, RemovalStop>;

    /// The moment the removal started.
    fn started(&self) -> String;
}

/// What:
///  The release answer:
///  the operating system's clock,
///  this process and its birth identity.
/// Why:
///  The fields are facts a person reads,
///  and no reader decides anything by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = TheLiveClock;
/// ```
pub struct TheLiveClock;

impl RemovalClock for TheLiveClock {
    fn run(&self) -> Result<RequestNonce, RemovalStop> {
        return match RequestNonce::fresh() {
            Ok(nonce) => Ok(nonce),
            Err(refusal) => Err(RemovalStop::NoRunNonce {
                reason: refusal.message(),
            }),
        };
    }

    fn owner(&self) -> Result<String, RemovalStop> {
        let identity: String = match monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity() {
            Ok(identity) => identity,
            Err(error) => {
                return Err(RemovalStop::NoOwnerIdentity {
                    reason: format!("{error:?}"),
                });
            }
        };
        return Ok(owner_text(std::process::id(), identity.as_str()));
    }

    fn started(&self) -> String {
        return now_with_offset();
    }
}

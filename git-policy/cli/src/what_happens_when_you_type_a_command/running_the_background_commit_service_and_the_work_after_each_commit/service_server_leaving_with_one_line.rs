//! What:
//!  The one line that says why the serving loop ends,
//!  without waiting for the syncs of the landings it already answered.
//! Why:
//!   Every way out of the serving loop says its line here,
//!  and none of them waits for the disk after its answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function leave(reason: ExitReason, servingSince: Instant) { log(exitLine(reason, servingSince.elapsed())); }
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::{
    ExitReason,
    exit_line,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::time::Instant;

/// What:
///  Ends the serving loop with the one line that says why the service goes,
///  and without waiting for the syncs of the landings it already answered.
/// Why:
///   A batch of those syncs takes the disk's time,
///  which on a volume other sessions write to is not this landing's work at all;
///  the client that asked this service to retire waits `START_WAIT` for it to go
///  (`service_client_listen_and_ask_to_retire.rs`,
///  `ask_to_retire`),
///  and a service that has answered nothing else must not spend that wait on another session's disk.
/// What is still queued reaches the disk with the operating system's write-back,
///  which a power cut loses as it loses any write the page cache held
///  (`waiting_your_turn_to_change_git_files/deciding_whether_a_commit_waits_for_the_disk/service_durable.rs`,
///  the owner's "Force at leaving,
///  else background").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leave(reason: ExitReason, servingSince: Instant) { log(exitLine(reason, servingSince.elapsed())); }
/// ```
pub(crate) fn leave(
    reason: ExitReason,
    serving_since: Instant,
) {
    log(exit_line(reason, serving_since.elapsed()).as_str());
}

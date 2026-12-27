//! What:
//!  What one written request's wait remembers between two messages of the service,
//!  and what the wait came to.
//! Why:
//!  Every field outlives a single message,
//!  and the ending decides whether the wait or the loop that sent counts its time,
//!  so both stand beside the wait that reads them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The wait's state and the union its loop returns.
//! ```

/// The timing record this command fills as it waits.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_timing_submit::SubmitTrace;
/// The failure a person reads for a code the service answers with.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// The settings of one client run.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
/// What a commit request came to.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
/// The request line and the messages of the service protocol.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest;
/// Where the words a waiting person reads are written.
use std::io::Write;
/// The instant both waits of one request are measured from.
use std::time::Instant;

/// What:
///  What one written request's wait remembers between two messages of the service.
/// Why:
///   Every field outlives a single message:
///  the place and the write a person was told once,
///  the blocker the error is worded with,
///  the scratch directory's renewal,
///  and the instants the silence bound and the ceiling are measured from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheWaitForTheAnswer { config; request; notices; trace; parked; toldPlace; insideTold; lastBlocker; lastRenewed; insideWrite; holder; waitingSince; answerDeadline; writtenAt; }
/// ```
pub(crate) struct TheWaitForTheAnswer<'a> {
    /// The bounds and the words one client run was configured with.
    pub(crate) config: &'a ClientConfig,
    /// The request whose answer is waited for.
    pub(crate) request: &'a CommitRequest,
    /// Where the words the person reads are written.
    pub(crate) notices: &'a mut dyn Write,
    /// The timing record this command fills as it waits.
    pub(crate) trace: &'a mut SubmitTrace,
    /// When the request line first reached the service,
    /// and nothing when none did yet.
    pub(crate) parked: Option<Instant>,
    /// The place the person was told last,
    /// which outlives the connection that named it.
    pub(crate) told_place: &'a mut Option<Option<usize>>,
    /// The words about the write this request is inside that the person was told last.
    pub(crate) inside_told: &'a mut Option<String>,
    /// The words the service last said about what the landing waits for,
    /// which the failure the command ends with names.
    pub(crate) last_blocker: &'a mut Option<String>,
    /// The renewal of the command's scratch directory,
    /// which the wait keeps due.
    pub(crate) last_renewed: &'a mut Option<Instant>,
    /// Whether the service said this request is inside its branch write that is not ending.
    pub(crate) inside_write: &'a mut bool,
    /// Who the service last named as holding what the commit waits for.
    pub(crate) holder: &'a mut Option<String>,
    /// When the wait began,
    /// which the ceiling is measured from.
    pub(crate) waiting_since: Instant,
    /// When the extra wait for a write the request is inside ends.
    pub(crate) answer_deadline: Instant,
    /// When the request line was written,
    /// which this wait is measured from.
    pub(crate) written_at: Instant,
}

/// What:
///  What the wait came to.
/// Why:
///   An answered request and an ended command leave this wait differently:
///  the wait that ended the command has already counted its own time in the trace,
///  and the one a message answered is counted by the loop that sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndOfTheWait = { kind: 'decidedByTheWait'; done: Submitted | ClientFailure } | { kind: 'answered'; done: Submitted | ClientFailure } | { kind: 'wentSilent' } | { kind: 'closed' };
/// ```
pub(crate) enum TheEndOfTheWait {
    /// A stop or the ceiling withdrew the request or ended it,
    /// and this wait is already counted.
    DecidedByTheWait(Result<Submitted, ClientFailure>),
    /// A message answered the request,
    /// and this wait is counted by the loop that sent it.
    Answered(Result<Submitted, ClientFailure>),
    /// The service said nothing for the whole silence bound,
    /// and nothing showed that it still works.
    WentSilent,
    /// The service closed the connection before answering.
    Closed,
}

//! What:
//!  One submission of a prepared commit whose waiting notices are written away from this command's thread.
//! Why:
//!  The thread that submits is the only one that reads the service's answer,
//! withdraws a request that reached its ceiling and keeps the commit's scratch directory fresh,
//! so a terminal whose reader stopped draining must never hold it:
//! the lines go to
//!  `waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/notice_stream_that_does_not_hold_its_writer.rs`,
//! which drops a line the writer still holds and gives the last one `WARNING_WRITE_CEILING` to reach the reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await submitSayingWhereItStands(config, request, trace) // notices on a thread of their own
//! ```

use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_timing_submit::SubmitTrace;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::notice_stream_that_does_not_hold_its_writer::NoticeStreamThatDoesNotHoldItsWriter;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::SCRATCH_REFRESH_EVERY;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
/// The bound this program gives one warning line to reach a reader,
///  which the stream of a command's notices waits for its last line.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WARNING_WRITE_CEILING;
// What: The one submission this file makes, taken whole from the module that names it.
// Why:  The ban on a submission that writes its own notices reads a path's last segment, so the name of the
//       call is never the last segment of an import here.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_send_and_wait::*;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    ClientConfig,
    FreshScratch,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest;
use std::path::Path;

/// What:
///  Submits `request` as `submit_traced` does,
/// keeping `scratch` fresh while it waits and having its notices written by a thread of their own.
/// Why:
///   The two bounds a long wait needs are chosen in one place,
/// so every command that submits a prepared commit has
///  both and none writes a waiting line in the thread that waits for the answer:
/// the scratch directory outlives a wait that outlasts its age,
/// and a terminal that stopped draining never holds the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = new NoticeStreamThatDoesNotHoldItsWriter(stderr); try { return submitTraced({...config, keepFresh: scratch}, request, notices, trace) } finally { notices.finish() }
/// ```
pub(crate) fn submit_saying_where_it_stands(
    config: &ClientConfig,
    scratch: &Path,
    request: &CommitRequest,
    trace: &mut SubmitTrace,
) -> Result<Submitted, ClientFailure> {
    let waiting_config: ClientConfig = ClientConfig {
        started_by_this_command: false,
        keep_fresh: Some(FreshScratch {
            path: scratch.to_path_buf(),
            every: SCRATCH_REFRESH_EVERY,
        }),
        ..config.clone()
    };
    // What: The waiting lines go to this process's standard error descriptor itself.
    // Why:  A reader that stopped draining holds the writer thread inside its write, and the shared
    //       handle's lock is one for the whole process: a line waiting there would make every later
    //       write of this command wait behind it with no end (`standard_error_descriptor.rs`).
    // The bound the stream gives its last line is this program's own ceiling for one warning line,
    //  which the library hands no further.
    let mut notices: NoticeStreamThatDoesNotHoldItsWriter =
        NoticeStreamThatDoesNotHoldItsWriter::start(
            Box::new(crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_descriptor::StandardErrorDescriptor),
            WARNING_WRITE_CEILING,
        );
    let answered: Result<Submitted, ClientFailure> =
        submit_traced(&waiting_config, request, &mut notices, trace);
    notices.finish();
    return answered;
}

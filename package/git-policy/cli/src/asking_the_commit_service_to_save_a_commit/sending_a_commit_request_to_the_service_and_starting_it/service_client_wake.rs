//! What:
//!  The client's one-way message that work items were written for a repository,
//!  and its wait for the service to take it,
//!  and the one-way message that names the push records that can no longer run.
//! Why:
//!   The wrapper never starts the service or runs the work itself,
//!  so this message is all the service needs to look at the repository's queue;
//! it travels beside the commit request in `service_client.rs`,
//!  which re-exports it so a caller names one module.
//!   A push record is a file and outlives the command that wrote it,
//!  so the programs of that command travel with this message and live only in the service's memory
//!  (`push_record_waiting_for_its_programs`).
//!   The message that gives those programs up asks nothing of a service that is not already running:
//!  it is told to the one process that can hold the values,
//!  and a command that settles a record must not start a service to tell it nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await wake(config, gitDir, reviewKey, pushPrograms); await forgetPrograms(config, gitDir, recordIds);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::{
    Heard,
    Reached,
    bytes_not_taken,
    listen,
    reach,
    read_message,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire_write_within::{
    Wrote,
    write_within,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_reach_service::reach_current;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    PROTOCOL_VERSION,
    ServiceMessage,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_review_credential_that_hides_its_value::service_review_key::ReviewKey;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ReachTrace;
use std::io::{
    BufReader,
    Write,
};
use std::os::unix::net::UnixStream;
use std::time::{
    Duration,
    Instant,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "serviceClientWake";

/// The manager's own word for a unit that is running now.
const RUNNING: &str = "active";

/// What:
///  Tells the service that work items were written for a repository,
/// starting it through the operating system when it is not running,
/// and answers whether the service read the one line that says so.
/// Why:
///   The wrapper never starts the service or runs the work itself;
/// the message is the only thing the service needs to look at the repository's work directory.
/// The answer is what a command may hand work over on,
///  and it is never the write alone:
/// a wake line of a few hundred bytes fits one connection's buffers,
/// so the write goes in whole even where the service reads nothing.
/// The close is the one thing a service does after it has read a work line,
/// which is the usual
///  confirmation that it will act,
/// and the wait for that close ends at the silence bound whatever the service sends:
///  a service that keeps answering resets the silence of every single read,
/// so a loop that only reads waits for it without end,
/// and the command that woke it waits behind it (owner,
/// 2026-11-03:
/// "nothing should ever wait forever or indefinitely").
/// What is lost by reaching the bound is the confirmation,
///  and no command may say the service holds the record on that:
/// the record
///  it names is already durable,
///  and what waits is when the service looks at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wake(config, gitDir, reviewKey, pushPrograms)
/// ```
pub fn wake(
    config: &ClientConfig,
    git_dir: &std::path::Path,
    review_key: Option<&ReviewKey>,
    push_programs: &[(
        String,
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms,
    )],
    notices: &mut dyn Write,
) -> Result<(), ClientFailure> {
    return wake_and_answer(config, git_dir, review_key, push_programs, notices)
        .map(|_woken| ());
}

/// What:
///  `wake` with what became of the line it sent,
///  for the callers of this crate that act on that answer.
/// Why:
///   A wake line fits the connection's buffers even when the service reads nothing,
///  so a caller that hands work over has to read whether the service took the line,
///  while the library target publishes only the wake itself.
///
pub(crate) fn wake_and_answer(
    config: &ClientConfig,
    git_dir: &std::path::Path,
    review_key: Option<&ReviewKey>,
    push_programs: &[(
        String,
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms,
    )],
    notices: &mut dyn Write,
) -> Result<Woken, ClientFailure> {
    return send_one(
        config,
        &ClientMessage::Work {
            git_dir: git_dir.to_path_buf(),
            review_key: review_key.cloned(),
            push_programs: push_programs.to_vec(),
        },
        notices,
    );
}

/// What:
///  Tells the service that the push records `records` can no longer run,
///  so it gives up the programs and transport settings it holds against them,
///  and returns once the service has taken the message or the silence bound has passed.
/// Why:
///   A record the committing wrapper settles or removes after its post-commit gate is not the service's to notice:
/// nothing is queued for it and no round looks at it,
///  while the values it was given live in the service's memory alone,
/// and one of them can hold a password
///  (`push_record_waiting_for_its_programs`).
/// The message is best effort,
/// as the wake is:
/// a service of an earlier release holds no values and refuses a message it does not know,
/// and one this command cannot reach holds none of them either.
/// It is told only to a service that is already running:
/// a connection to the socket of a socket-activated unit is what asks the manager to start the service,
/// and the values it would give up live in that service's memory and nowhere else,
/// so a start this message caused would run a commit service to be told nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (managerState(unit) === 'active') await tellRunningService({ type: 'forget-programs', gitDir, recordIds });
/// ```
pub fn forget_programs(
    config: &ClientConfig,
    git_dir: &std::path::Path,
    records: &[String],
) -> Result<(), ClientFailure> {
    // Nothing to forget costs no question and no connection, and most commands that look at a repository settle no record at all.
    if records.is_empty() || !a_service_is_running(config) {
        return Ok(());
    }
    return send_to_a_running_service(
        config,
        &ClientMessage::ForgetPrograms {
            git_dir: git_dir.to_path_buf(),
            records: records.to_vec(),
        },
    );
}

/// What:
///  Whether this worktree's service is running now,
///  asked of the manager and never of the service.
/// Why:
///   The manager's `ActiveState` is the one answer about a service that starts nothing;
///  a connection is what asks a socket-activated unit to start,
///  so the question has to be answered before one is made.
/// Where no manager can be asked,
/// nothing on that platform starts a service for a connection,
///  so the connection is made and finds out.
/// A start between this answer and the connection is possible and is left as it is:
///  it is a service that stopped in that moment,
///  whose values went with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serviceIsRunning = (config) => !config.managerWatch || config.managerWatch.state(config.managerWatch.bus, config.managerWatch.unit) === 'active';
/// ```
pub(crate) fn a_service_is_running(config: &ClientConfig) -> bool {
    let Some(watch) = config.start_watch.as_ref() else {
        return true;
    };
    return (watch.state)(watch.bus.as_path(), watch.unit.as_str()).state() == Some(RUNNING);
}

/// What:
///  Writes one client message into a service that is already running,
///  and returns once it has taken the line,
///  when it greets nothing,
///  or at the silence bound.
/// Why:
///   Nothing here waits for a start:
/// the message carries no work a person waits for,
///  and a service that is not there holds none of the values it would give up.
/// A greeting that names no protocol this release writes ends it,
///  because an earlier service would refuse the line and only say so in its own log.
/// The greeting is waited for no longer than the silence bound:
///  the manager answered that this service is running,
///  and it greets a connection before anything else,
///  so one that sends nothing for that whole bound will not take the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stream = connect(address); if (greeting(stream, silence)?.version !== PROTOCOL_VERSION) return; writeWithin(stream, line); await closed(stream);
/// ```
fn send_to_a_running_service(
    config: &ClientConfig,
    message: &ClientMessage,
) -> Result<(), ClientFailure> {
    let mut line: String = encode_client(message);
    line.push('\n');
    let mut reader: BufReader<UnixStream> = match reach(&config.address) {
        Reached::Ours(stream) => {
            let _timeout = stream.set_read_timeout(Some(config.heartbeat_silence));
            BufReader::new(stream)
        }
        // Nothing listens at the address, or a process of another account took the connection: neither is this worktree's service.
        Reached::Nothing | Reached::OtherAccount => return Ok(()),
    };
    match listen(&mut reader) {
        Heard::Message(ServiceMessage::Welcome {
            version,
            ..
        }) if version == PROTOCOL_VERSION => {}
        Heard::Message(_) | Heard::Closed | Heard::Broken | Heard::Silent => return Ok(()),
    }
    // The one line the message carries is written under the bounds of any other, so a service that stopped reading costs the
    //  confirmation and never the command.
    let written: Wrote = write_within(
        reader.get_ref(),
        line.as_bytes(),
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REQUEST_WRITE_SILENCE,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REQUEST_WRITE_CEILING,
    );
    if written == Wrote::Ended {
        // What: This line reached no service, and it is one the command wrote itself: no commit was built for it.
        // Why:  A refusal that names no commit keeps the one text every refusal of this kind had (`service_messages.rs`).
        return Err(ClientFailure::Unavailable {
            built: None,
            cause: None,
        });
    }
    wait_for_the_close(config, &mut reader);
    return Ok(());
}

/// What:
///  Writes one client message and waits for the service to take it,
///  no longer than the silence bound,
///  starting the service when it is not running.
/// Why:
///   The wake is the message that may start a service,
/// and the close of the connection is the usual confirmation
///  that the service read the line (`wake`).
/// The message that gives a record's programs up asks a service that already runs (`forget_programs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = encodeClient(message) + '\n'; const reader = await reachCurrent(config); writeWithin(reader, line); await closed(reader);
/// ```
fn send_one(
    config: &ClientConfig,
    message: &ClientMessage,
    notices: &mut dyn Write,
) -> Result<Woken, ClientFailure> {
    let mut line: String = encode_client(message);
    line.push('\n');
    let mut announced: bool = false;
    let mut reader: BufReader<UnixStream> = reach_current(
        config,
        notices,
        &mut announced,
        &mut ReachTrace::default(),
        false,
    )?;
    // The one line the message carries is written under the bounds of any other, so a service that stopped reading costs the
    //  confirmation and never the command.
    let written: Wrote = write_within(
        reader.get_ref(),
        line.as_bytes(),
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REQUEST_WRITE_SILENCE,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REQUEST_WRITE_CEILING,
    );
    match written {
        Wrote::All => {}
        Wrote::Ended => {
            // What: This line reached no service, and it is one the command wrote itself: no commit was built for it.
            // Why:  A refusal that names no commit keeps the one text every refusal of this kind had (`service_messages.rs`).
            return Err(ClientFailure::Unavailable {
                built: None,
                cause: None,
            });
        }
        // No byte of the line went in, so the service has not read the line and nothing of this wake reached it.
        Wrote::NothingTaken => return Ok(Woken::NothingTaken),
        // Part of the line went in, and the service takes a line only when the whole of it and its newline arrived, so
        //  this wake reached it as nothing.
        Wrote::TooSlow => return Ok(Woken::PartTaken),
    }
    // The service closes the connection after it has read the line, and that close is the confirmation.
    let closed_by: Instant = Instant::now() + config.heartbeat_silence;
    loop {
        let left: Duration = closed_by.saturating_duration_since(Instant::now());
        if left.is_zero() {
            // What: The close did not come, so whether the service read the line is asked of the connection itself.
            // Why:  A service that read a work line takes its bytes out of the connection and closes it; one that stopped
            //       reading leaves them queued, and the two look the same from this end until the kernel is asked
            //       (`bytes_not_taken`).
            let queued: Option<libc::c_int> = bytes_not_taken(reader.get_ref());
            debug(TAG, format!("the service did not close the connection within {:?} of the line being written; the connection holds {queued:?} bytes of it", config.heartbeat_silence).as_str());
            return Ok(if queued == Some(0) {
                Woken::Taken
            } else {
                Woken::Buffered
            });
        }
        // No read waits past the bound, whatever the service sends.
        let _timeout = reader.get_ref().set_read_timeout(Some(left));
        // A work line is answered only by a refusal, so a line the service sends is one it will not act on.
        // A read that times out and a connection the service closed are two different answers, so this is the read that
        //  tells them apart (`listen`).
        match listen(&mut reader) {
            Heard::Closed => return Ok(Woken::Taken),
            Heard::Silent => {}
            Heard::Broken => return Ok(Woken::Broken),
            Heard::Message(ServiceMessage::Failed {
                code,
                ..
            }) => {
                return Ok(Woken::Refused {
                    code,
                });
            }
            Heard::Message(_) => {}
        }
    }
}

/// What:
///  Waits,
///  no longer than the silence bound,
///  for the service to close the connection it was written on,
///  which is its confirmation that it read the line.
/// Why:
///   A service that keeps answering resets the silence of every single read,
///  so a loop that only reads waits without end and the command waits behind it;
/// the close is what this waits for and nothing else,
/// and what is lost by reaching the bound is only the confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closedBy = now() + silence; while (now() < closedBy && read(stream) !== undefined) {}
/// ```
fn wait_for_the_close(
    config: &ClientConfig,
    reader: &mut BufReader<UnixStream>,
) {
    let closed_by: Instant = Instant::now() + config.heartbeat_silence;
    loop {
        let left: Duration = closed_by.saturating_duration_since(Instant::now());
        if left.is_zero() {
            debug(TAG, format!("the service did not close the connection within {:?} of the line being written", config.heartbeat_silence).as_str());
            break;
        }
        // No read waits past the bound, whatever the service sends.
        let _timeout = reader.get_ref().set_read_timeout(Some(left));
        if read_message(reader).is_none() {
            break;
        }
    }
}

/// The controls of what each message waits for and whom it asks stay out of the release executable.
#[cfg(test)]
#[path = "service_client_wake_tests.rs"]
mod tests;

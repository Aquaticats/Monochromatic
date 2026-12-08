//! The typed messages, their wire form and the checks on names.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_messages_of_a_failure.rs`:
//!   the word each failure of a commit goes by in the timing record,
//!   declared beside the renderings because they are at their line bound.
//! - `service_messages_of_a_platform.rs`:
//!   the sentence a platform without a user service manager leaves the person,
//!   used by every failure that needed one.
//! - `service_messages_of_a_start_that_cannot_come.rs`:
//!   the words for a start that cannot come at all,
//!   because the address cannot exist or the manager made the service listen elsewhere.
//! - `service_messages_of_a_start_the_manager_did_not_finish.rs`:
//!   the words of a start the service manager did not finish,
//!   and of a work that was not handed over,
//!   which two files held until this release merged them
//!   because a start the wrapper asks a manager for still has to name what happened.
//! - `service_messages_of_a_wait_for_the_service.rs`:
//!   what a commit says while it waits for the service,
//!   and that the commit is built again.
//! - `service_messages_of_a_work_that_was_not_handed_over.rs`:
//!   the words for work a hand-off could not hand to the commit service,
//!   in the words of what stopped it.
//! - `service_messages_of_an_interrupted_commit.rs`:
//!   the words for a commit the person interrupted,
//!   which the service either gave up or left unsettled.
//! - `service_messages_the_failures_a_person_can_meet.rs`:
//!   every failure the client can meet,
//!   and the facts its text names.
//! - `service_messages_what_a_failure_gives_a_person.rs`:
//!   the commands and words a failure hands a person to act on.
//! - `service_protocol.rs`:
//!   messages between the wrapper and the resident commit service.
//! - `service_protocol_decode_lines_to_messages.rs`:
//!   reads one line of the protocol as a client message or a service message,
//!   checking every field.
//! - `service_protocol_decode_service_answers.rs`:
//!   reads one line of the protocol as a service message,
//!   checking every number,
//!   name and figure of a landing.
//! - `service_protocol_decode_the_words_of_a_refused_line.rs`:
//!   the sentence a protocol line that cannot be read is refused with.
//! - `service_protocol_encode_client_messages.rs`:
//!   a retire at a named version,
//!   and every message a client writes.
//! - `service_protocol_encode_messages_to_lines.rs`:
//!   writes protocol messages as one JSON object per line.
//! - `service_protocol_encode_service_messages.rs`:
//!   every message a service writes.
//! - `service_protocol_encode_the_commit_line.rs`:
//!   the line for one commit request,
//!   and whether it fits.
//! - `service_protocol_encode_the_fields_of_a_message.rs`:
//!   one field,
//!   one changed path,
//!   one sync,
//!   and the one object every message is written as.
//! - `service_protocol_forgetting_programs.rs`:
//!   reads protocol lines as messages,
//!   checking every field.
//!   The reader of the message that names the push records which can no longer run.
//! - `service_protocol_messages_and_name_checks.rs`:
//!   the protocol messages as typed values,
//!   and the checks on the names they carry.
//! - `service_messages_of_a_service_that_stopped.rs`:
//!   the words for a commit whose service said nothing,
//!   stopped reading its request,
//!   or stopped answering it.
//! - `service_protocol_programs_of_a_request.rs`:
//!   the programs and transport settings one request or wake carries,
//!   read from the socket.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // messages_between_the_wrapper_and_the_commit_service/index.ts: one `export * from './file'` per module below.
//! ```
/// Every failure the client can meet,
/// and the facts its text names.
pub mod service_messages_the_failures_a_person_can_meet;

/// The commands and words a failure hands a person to act on.
pub mod service_messages_what_a_failure_gives_a_person;

/// The words of a start the service manager did not finish.
pub mod service_messages_of_a_start_the_manager_did_not_finish;

/// The word each failure of a commit goes by in the timing record,
/// declared beside the renderings because they are at their line bound.
pub mod service_messages_of_a_failure;

/// The words for a start that cannot come at all,
/// because the address cannot exist or the manager made the service listen elsewhere.
pub mod service_messages_of_a_start_that_cannot_come;

/// The words for work a hand-off could not hand to the commit service,
/// in the words of what stopped it.
pub mod service_messages_of_a_work_that_was_not_handed_over;

/// The sentence a platform without a user service manager leaves the person,
/// used by every failure that needed one.
pub mod service_messages_of_a_platform;

/// The words for a commit the person interrupted,
/// which the service either gave up or left unsettled.
pub mod service_messages_of_an_interrupted_commit;

/// What a commit says while it waits for the service,
/// and that the commit is built again.
pub mod service_messages_of_a_wait_for_the_service;

/// The words for a commit whose service said nothing,
/// stopped reading its request,
/// or stopped answering it.
pub mod service_messages_of_a_service_that_stopped;

/// Messages between the wrapper and the resident commit service.
pub mod service_protocol;

/// The protocol messages as typed values,
/// and the checks on the names they carry.
pub mod service_protocol_messages_and_name_checks;

/// The fields one protocol message is written from.
pub mod service_protocol_encode_the_fields_of_a_message;

/// The line for one commit request,
/// and whether it fits.
pub mod service_protocol_encode_the_commit_line;

/// A retire at a named version,
/// and every message a client writes.
pub mod service_protocol_encode_client_messages;

/// Every message a service writes.
pub mod service_protocol_encode_service_messages;

/// Writes protocol messages as one JSON object per line.
pub mod service_protocol_encode_messages_to_lines;

/// Reads protocol lines as messages,
/// checking every field.
/// The reader of the message that names the push records which can no longer run.
pub mod service_protocol_forgetting_programs;

/// The sentence a protocol line that cannot be read is refused with.
pub mod service_protocol_decode_the_words_of_a_refused_line;

/// Reads one line of the protocol as a service message,
/// checking every number,
/// name and figure of a landing.
pub mod service_protocol_decode_service_answers;

pub mod service_protocol_decode_lines_to_messages;

/// The programs and transport settings one request or wake carries,
/// read from the socket.
pub mod service_protocol_programs_of_a_request;

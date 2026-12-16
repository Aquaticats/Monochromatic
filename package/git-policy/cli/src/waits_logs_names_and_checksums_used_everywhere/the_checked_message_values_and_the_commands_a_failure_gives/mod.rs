//! Holds the values both ends of the commit protocol check,
//! the checks on every object name,
//! plain path,
//! identity and scratch directory,
//! the programs and transport settings a push's children find through a request,
//! and the commands,
//! terms and wording a failure hands a person.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_messages_what_a_failure_gives_a_person.rs`:
//!   the commands and words a failure hands a person to act on.
//! - `service_protocol_programs_of_a_request.rs`:
//!   the programs and transport settings one request or wake carries,
//!   read from the socket,
//!   and the value those checks build:
//!   the variables a push's children find their programs through,
//!   the marks a refusal reads and the list a child's environment takes.
//! - `service_protocol_messages_and_name_checks.rs`:
//!   the protocol messages as typed values,
//!   and the checks on the names they carry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_checked_message_values_and_the_commands_a_failure_gives/index.ts: one `export * from './file'` per module below.
//! ```
/// The commands and words a failure hands a person to act on.
pub mod service_messages_what_a_failure_gives_a_person;

/// The protocol messages as typed values,
/// and the checks on the names they carry.
pub mod service_protocol_messages_and_name_checks;

/// The programs and transport settings one request or wake carries,
/// read from the socket,
/// and the value those checks build:
/// the variables a push's children find their programs through,
/// the marks a refusal reads and the list a child's environment takes.
pub mod service_protocol_programs_of_a_request;

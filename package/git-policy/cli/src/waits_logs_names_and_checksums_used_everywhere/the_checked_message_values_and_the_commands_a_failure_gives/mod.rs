//! Holds the values both ends of the commit protocol check, the checks on every object name, plain path, identity and scratch directory, the programs and transport settings a push's children find through a request, and the commands, terms and wording a failure hands a person.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_messages_what_a_failure_gives_a_person.rs`:
//!   the commands and words a failure hands a person to act on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_checked_message_values_and_the_commands_a_failure_gives/index.ts: one `export * from './file'` per module below.
//! ```
/// The commands and words a failure hands a person to act on.
pub mod service_messages_what_a_failure_gives_a_person;

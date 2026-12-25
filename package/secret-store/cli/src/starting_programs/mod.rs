//! What:
//! Starts programs with stand-ins or with real values.
//! Why:
//! A program that does not work together with the service still has to be usable,
//! and one with a real value has to be held to its sites.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `settings_for_programs.rs`
//! - `finding_a_program.rs`
//! - `names_in_packets.rs`
//! - `a_network_of_its_own.rs`
//! - `leading_connections.rs`
//! - `running_to_the_end.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './settings_for_programs';
//! export * from './finding_a_program';
//! export * from './names_in_packets';
//! export * from './a_network_of_its_own';
//! export * from './leading_connections';
//! export * from './running_to_the_end';
//! ```

/// The variables that lead programs to the service and make them trust it.
pub mod settings_for_programs;

/// Finds the file of a program that was typed by its name.
pub mod finding_a_program;

/// Answers questions for the address of a name.
pub mod names_in_packets;

/// Gives a program a network in which only `secret` can be reached.
pub mod a_network_of_its_own;

/// Takes the connections from that network and leads them on.
pub mod leading_connections;

/// Waits for a program and ends the way it did.
pub mod running_to_the_end;

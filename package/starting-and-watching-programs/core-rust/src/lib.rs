//! What:
//!  The crate root of the program watch library:
//!  it declares the three folders every file of this crate stands in.
//! Why:
//!  A crate needs one root,
//!  and the placement data gives this library three target folders,
//!  one for each thing a caller asks:
//!  start a program and keep its output,
//!  watch it until it shows no sign of work,
//!  and read which programs run and since when.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! export * from './starting_programs_catching_signals_and_keeping_their_output/index';
//! export * from './watching_a_started_program_until_it_stops_making_progress/index';
//! export * from './which_programs_are_running_and_since_when/index';
//! ```

/// Starts children,
/// relays signals and keeps their output in files.
pub mod starting_programs_catching_signals_and_keeping_their_output;

/// Watches a child and ends it when it shows no sign of work.
pub mod watching_a_started_program_until_it_stops_making_progress;

/// Process facts:
/// birth identity,
/// start time,
/// tree,
/// users of a file,
/// and network connections.
pub mod which_programs_are_running_and_since_when;

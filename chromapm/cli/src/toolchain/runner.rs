//! What:
//! The seam through which every command starts another program (`cargo`,
//! `rustup`,
//! `uv`,
//! `pnpm`,
//! `bin`,
//! `tar`,
//! `unzip`,
//! `gh`):
//! a `Runner` trait,
//! the real implementation on `std::process::Command`,
//! and the environment those programs are given.
//! Why:
//! Tests pass a recording fake,
//! so a provider's tests assert the exact arguments it builds,
//! without installing anything and without touching the real host.
//! The work is one file per part,
//! named for what it holds:
//! the figures every bound on a wait keeps,
//! each with the measurement it rests on (`the_bounds_on_a_wait`),
//! the request and the shapes an answer comes back in (`the_request_and_what_a_program_answers`),
//! the trait itself (`the_seam_that_starts_a_program`),
//! what happens when a deadline passes (`ending_a_program_at_its_deadline`),
//! the wait for an answer with its one line and its two readers (`waiting_for_a_program`),
//! the real runner (`the_runner_that_starts_a_real_program`),
//! and the environment a program is given (`the_environment_a_program_gets`).
//! A caller imports from this file and never from a part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runner.ts
//! export * from './runner/the_bounds_on_a_wait.ts';
//! export * from './runner/the_request_and_what_a_program_answers.ts';
//! export * from './runner/the_seam_that_starts_a_program.ts';
//! export * from './runner/ending_a_program_at_its_deadline.ts';
//! export * from './runner/waiting_for_a_program.ts';
//! export * from './runner/the_runner_that_starts_a_real_program.ts';
//! export * from './runner/the_environment_a_program_gets.ts';
//! ```

/// What this command does when a request's deadline passes:
/// the stop,
/// the bounded wait for the system to report the program gone,
/// and the state that says whether the stop was answered.
mod ending_a_program_at_its_deadline;
/// The figures every bound on a wait keeps,
/// each with the measurement its doc block cites.
mod the_bounds_on_a_wait;
/// The environment a program this tool starts is given,
/// and the one `pnpm` runs with.
mod the_environment_a_program_gets;
/// The request,
/// the outcome,
/// the state a program ends in,
/// and the answer the wait builds before the outcome is decoded from it.
mod the_request_and_what_a_program_answers;
/// `ProcessRunner`:
/// the `Runner` that starts a real program through `std::process::Command`.
mod the_runner_that_starts_a_real_program;
/// The `Runner` trait:
/// the one method that starts a program and reports what it did.
mod the_seam_that_starts_a_program;
/// The wait for a program's answer:
/// both pipes read while it runs,
/// the one line a wait past its bound prints,
/// and the deadline that ends a question nobody answered.
mod waiting_for_a_program;

/// Re-exports the four figures a wait keeps,
/// so a caller names them where it names the runner.
pub use self::the_bounds_on_a_wait::{
    A_WAIT_LONGER_THAN_ORDINARY,
    THE_BOUND_ON_ENDING_A_PROGRAM,
    THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
    THE_SLOWEST_HONEST_ANSWER_MEASURED,
};
/// Re-exports the two environments a program is given.
pub use self::the_environment_a_program_gets::{
    pnpm_env,
    toolchain_path_env,
    toolchain_path_env_leading,
};
/// Re-exports the request,
/// the outcome and the state a program ends in.
pub use self::the_request_and_what_a_program_answers::{
    RunOutcome,
    RunRequest,
    TheEndOfAProgram,
};
/// Re-exports the real runner.
pub use self::the_runner_that_starts_a_real_program::ProcessRunner;
/// Re-exports the seam.
pub use self::the_seam_that_starts_a_program::Runner;

/// The unit tests of the bounded wait after a stop.
#[cfg(test)]
mod ending_a_program_at_its_deadline_tests;
/// The unit tests of the figures every bound on a wait keeps.
#[cfg(test)]
mod the_bounds_on_a_wait_tests;
/// The unit tests of the environment a program is given.
#[cfg(test)]
mod the_environment_a_program_gets_tests;
/// The unit tests of the request,
/// the outcome and the state a program ends in.
#[cfg(test)]
mod the_request_and_what_a_program_answers_tests;
/// The unit tests of the real runner,
/// on harmless programs a control starts.
#[cfg(test)]
mod the_runner_that_starts_a_real_program_tests;
/// The unit tests of the seam,
/// through the recording fake.
#[cfg(test)]
mod the_seam_that_starts_a_program_tests;
/// The stand-ins the controls of a wait share:
/// the shell they start,
/// the sink they record the wait's line in,
/// the clock they move instead of waiting,
/// and the two fixture programs a control starts in a process of its own.
#[cfg(test)]
mod the_stand_ins_the_controls_of_a_wait_share_tests;
/// The unit tests of the wait for a program's answer,
/// its one line and its deadline.
#[cfg(test)]
mod waiting_for_a_program_tests;

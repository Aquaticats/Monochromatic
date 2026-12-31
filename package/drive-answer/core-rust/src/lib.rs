//! Whether a drive answers,
//! and what a failed question about a file or a folder says:
//! that nothing is there,
//! that the system does not let this program read it,
//! or nothing at all.
//!
//! Only an answer may make a program forget what it knew:
//! a drive that was pulled out,
//! a cloud mount that lost its connection or a phone that stopped talking has answered nothing.
//! A question here may be held by such a drive for as long as the drive holds it,
//! so ask on a thread that may wait.
//!
//! The files of this crate,
//! neither using the other:
//! `what_a_failure_says.rs` (the questions and what their failures say),
//! `places_that_gave_no_answer.rs` (which listed paths to keep),
//! and this file (the names handed on).

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the questions and their answers.
/// What:
///     `mod what_a_failure_says;` declares a child module that lives in `what_a_failure_says.rs`,
///     and `pub use` hands names of it on to users of this crate.
/// Why:
///     A caller asks about a path and learns which of the three a failure is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Failure, whatAFailureSays } from "./what_a_failure_says";
/// ```
mod what_a_failure_says;
/// What the module hands on.
pub use what_a_failure_says::{
    Failure,
    failure_means_nothing_there,
    is_folder,
    opened_folder_answers,
    system_denies_listing,
    system_denies_reading,
    what_a_failure_says,
};

/// Import the silent places.
/// What:
///     `mod places_that_gave_no_answer;` declares a child module that lives in `places_that_gave_no_answer.rs`.
/// Why:
///     A caller that walked a folder keeps what it could not ask about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SilentPlaces, keepWhatGaveNoAnswer } from "./places_that_gave_no_answer";
/// ```
mod places_that_gave_no_answer;
/// What the module hands on.
pub use places_that_gave_no_answer::{
    SilentPlaces,
    keep_what_gave_no_answer,
    lies_at_or_below,
};

/// Where the tests make their folders:
/// in the build folder,
/// never the system's temporary folder.
#[cfg(test)]
mod test_scratch;

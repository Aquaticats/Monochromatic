//! What:
//! The control the speed tests of the bash hook compare a check with:
//! starting the smallest program there is.
//! Why:
//! The hook promises that an unchanged prompt starts no program,
//! so what a check may cost is measured in program starts.
//! An empty loop is no control for that:
//! beside it stands only the one start of bash,
//! and how many checks that start is worth differs from computer to computer.

/// Import the search for a program on PATH.
use super::program_on_path;

/// The most a check may take of what starting the smallest program takes.
/// Why:
/// From 1 on a check would cost a program start,
/// which is what the hook is there to avoid.
/// The bound lies between the two sides measured on 2026-12-28.
/// A check took 0.230 to 0.242 of a program start on the owner's computer under load,
/// and at GitHub 0.297 to 0.336 on one machine and 0.397 to 0.493 on another
/// (push-checks runs 52317320869 and 52317325866).
/// A hook changed to start one program in each check took 1.217 and 1.270.
pub const MOST_OF_A_PROGRAM_START: f64 = 0.8;

/// What:
/// The bash words that start the smallest program,
/// by its path because bash has a builtin of the same name.
/// Why:
/// A builtin would start nothing,
/// and the control would be the empty loop again.
pub fn words_that_start_the_smallest_program() -> String {
    return program_on_path("true").display().to_string();
}

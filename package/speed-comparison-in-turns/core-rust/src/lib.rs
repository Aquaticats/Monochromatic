//! What:
//! Lets programs take turns,
//! and judges how many times a subject took what a control took,
//! or says that the run says nothing.
//! Why:
//! A time alone says nothing on a computer that other work shares,
//! so a test that holds a program to a bound compares it with a control in the same run.
//! The control also runs against itself:
//! when two runs of one program differ too much,
//! no verdict about another program from that run is worth anything.
//!
//! The files of this folder,
//! each using only those before it:
//!
//! - `taking_turns.rs`
//! - `judging_the_turns.rs`
//! - `comparing_two_programs.rs`

/// The order in which arms take their turns,
/// and the times the turns gave.
pub mod taking_turns;

/// The verdict on the turns:
/// within the bound,
/// over it,
/// or nothing to say.
pub mod judging_the_turns;

/// The whole comparison of two programs,
/// the control running twice.
pub mod comparing_two_programs;

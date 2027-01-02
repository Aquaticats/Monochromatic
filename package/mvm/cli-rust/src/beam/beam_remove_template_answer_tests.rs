//! Controls for the sentence a removal leaves when Beam never answers,
//! without waiting out its five-minute deadline.

/// Import the sentence under test.
use super::removal_failure;
/// Import what a started program answered.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Answer of a removal its deadline ended,
/// after the given words on standard error.
fn ended_by_the_deadline(stderr: &str) -> ProgramAnswer {
    return ProgramAnswer {
        status: None,
        stdout: String::new(),
        stderr: stderr.to_owned(),
        timed_out: true,
    };
}

/// A removal the deadline ended is refused in today's words,
/// with what Beam had said so far when it said something.
#[test]
fn a_removal_its_deadline_ended_is_refused_in_todays_words() {
    assert_eq!(
        removal_failure("wt-keep", &ended_by_the_deadline("")),
        "the beam command for removing template wt-keep did not finish before its deadline"
    );
    assert_eq!(
        removal_failure("wt-keep", &ended_by_the_deadline("still removing\n")),
        "the beam command for removing template wt-keep did not finish before its deadline; it said: still removing"
    );
}

//! What:
//!     Shows the sentence a template listing that never answers prints.
//! Why:
//!     The deadline is shown once in `running_a_program_with_a_deadline_tests.rs`;
//!     the sentence after it is this plain reader's answer.

/// Import the reader under test.
/// What:
///     `template_records` turns Beam's answer into records or today's failure sentence.
///     Its sibling is the machine listing reader beside it in the parent module.
/// Why:
///     The timed-out answer must produce today's sentence without waiting out a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamTemplateRecords } from './stored-image-store.ts';
/// ```
use super::template_records;

/// Import one Beam call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's status,
/// streams and deadline flag.
///     Its sibling is the sentence this test compares.
/// Why:
///     The test builds a timed-out answer directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// What:
///     An answer ended at its deadline prints today's timeout sentence.
/// Why:
///     The sentence matches `parseBeamJson` for `vm template list` without running Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseBeamJson({ answer: { status: undefined, stdout: '', stderr: '', timedOut: true }, what: 'vm template list' })).toThrow('the beam command for vm template list did not finish before its deadline');
/// ```
#[test]
fn a_template_listing_that_timed_out_prints_todays_sentence() {
    // What: one answer the deadline ended with nothing written.
    // Why:  the sentence is the same plain function today's `parseBeamJson` uses.
    let answer: ProgramAnswer = ProgramAnswer {
        status: None,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: true,
    };
    // What: the reader's answer for that timed-out call.
    // Why:  the test checks today's exact timeout sentence.
    let read = template_records(&answer);
    assert_eq!(
        read.err(),
        Some(String::from(
            "the beam command for vm template list did not finish before its deadline"
        ))
    );
}

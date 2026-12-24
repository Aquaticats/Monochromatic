//! What:
//!     The controls of `answering_within_a_deadline.rs`.
//! Why:
//!     A question that never ends and a program that never ends must not hold the caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('answersWithin', () => { ... });
//! ```

/// The code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersWithin, outputWithin } from './answering_within_a_deadline.ts';
/// ```
use super::answers_within;
/// What:
///     `Duration` is a length of time.
/// Why:
///     Each call takes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Milliseconds.
/// ```
use std::time::Duration;

/// Answers with its subject,
/// except for `2`,
/// which it never answers.
fn the_second_is_silent(subject: u8) -> u8 {
    if subject == 2 {
        // `park` puts the thread to sleep until someone wakes it, which nobody does.
        loop {
            std::thread::park();
        }
    }
    return subject;
}

#[test]
fn a_question_that_never_ends_leaves_the_others_their_answers() {
    assert_eq!(
        answers_within(
            vec![1_u8, 2, 3],
            the_second_is_silent,
            Duration::from_millis(300)
        ),
        [Some(1), None, Some(3)]
    );
}

/// The programs here are those of a Unix system.
#[cfg(unix)]
#[test]
fn a_program_that_never_ends_is_stopped_and_one_that_ends_is_read() {
    let started = std::time::Instant::now();
    let error = super::output_within(
        std::process::Command::new("sleep").arg("600"),
        Duration::from_millis(200),
    )
    // `expect_err` takes the error or fails the test.
    .expect_err("sleep outlasts the deadline");
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    assert!(started.elapsed() < Duration::from_secs(20));
    let printed = super::output_within(
        std::process::Command::new("printf").arg("a b\\n"),
        Duration::from_secs(20),
    )
    .expect("printf runs");
    assert_eq!(printed.stdout, b"a b\n");
    assert!(printed.status.success());
}

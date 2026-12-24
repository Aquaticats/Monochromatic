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
/// import { answersWithin, outputWithin, type Question } from './answering_within_a_deadline.ts';
/// ```
use super::{
    Question,
    answers_within,
};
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

#[test]
fn a_question_that_never_ends_leaves_the_others_their_answers() {
    // `as Question<u8>` says which shape the list holds.
    let questions: Vec<Question<u8>> = vec![
        Box::new(|| return 1_u8) as Question<u8>,
        Box::new(|| {
            // `park` puts the thread to sleep until someone wakes it, which nobody does.
            loop {
                std::thread::park();
            }
        }),
        Box::new(|| return 3_u8),
    ];
    assert_eq!(
        answers_within(questions, Duration::from_millis(300)),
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

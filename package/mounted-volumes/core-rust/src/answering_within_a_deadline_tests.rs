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

/// The one hang limit of this package.
#[path = "time_limits_for_tests.rs"]
mod time_limits_for_tests;
use self::time_limits_for_tests::A_HANG;

/// How long the questions that must be given up are told to wait.
/// Why:
/// this is the limit the package offers its callers,
/// handed in by the test.
const A_DEADLINE: Duration = Duration::from_millis(300);

/// A subject whose question never answers.
struct Silent {
    /// Counted up once the question is running.
    entered: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

/// Answers nothing and never returns.
fn the_question_that_never_ends(subject: Silent) -> u8 {
    subject
        .entered
        .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    loop {
        std::thread::park();
    }
}

/// A numbered question;
/// number `2` waits until the others answered and then
/// leaves its thread without sending an answer.
struct Numbered {
    /// Which answer this question would give.
    number: u8,
    /// How many of the other questions answered,
    /// and the bell they ring.
    answered: std::sync::Arc<(std::sync::Mutex<usize>, std::sync::Condvar)>,
}

/// Answers its number,
/// except `2`,
/// which waits for the others and then
/// ends its thread without an answer.
fn numbered_question(subject: Numbered) -> u8 {
    let (answered, wake) = &*subject.answered;
    if subject.number != 2 {
        *answered.lock().expect("answered") += 1;
        wake.notify_all();
        return subject.number;
    }
    let deadline = std::time::Instant::now() + A_HANG;
    let mut count = answered.lock().expect("answered");
    while *count < 2 {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        assert!(
            !left.is_zero(),
            "the question for 2 waited for the others to answer"
        );
        count = wake.wait_timeout(count, left).expect("answered").0;
    }
    // A question that gives no answer leaves its thread by unwinding, so its
    // channel end is dropped without a value, as a question that never
    // answers does not send a value either.
    panic!("the question for 2 gives no answer");
}

#[test]
fn a_question_that_never_ends_leaves_the_others_their_answers() {
    let answered = std::sync::Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new()));
    let subjects: Vec<Numbered> = vec![1_u8, 2, 3]
        .into_iter()
        .map(|number| {
            return Numbered {
                number,
                answered: std::sync::Arc::clone(&answered),
            };
        })
        .collect();
    assert_eq!(
        answers_within(subjects, numbered_question, A_HANG),
        [Some(1), None, Some(3)]
    );
}

#[test]
fn a_question_that_never_ends_is_given_up_at_the_deadline() {
    let entered = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let subject = Silent {
        entered: std::sync::Arc::clone(&entered),
    };
    let (answers_out, answers) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ignored = answers_out.send(answers_within(
            vec![subject],
            the_question_that_never_ends,
            A_DEADLINE,
        ));
    });
    assert_eq!(
        answers
            .recv_timeout(A_HANG)
            .expect("the deadline ends the wait for the silent question"),
        [None]
    );
    // The silent question reaches the stand-in and stays parked there; it never returns.
    let end = std::time::Instant::now() + A_HANG;
    while entered.load(std::sync::atomic::Ordering::Acquire) == 0 {
        assert!(
            std::time::Instant::now() < end,
            "the silent question never started"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(entered.load(std::sync::atomic::Ordering::Acquire), 1);
}

/// The programs here are those of a Unix system.
#[cfg(unix)]
#[test]
fn a_program_that_never_ends_is_stopped_and_one_that_ends_is_read() {
    let (error_out, error_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let error = super::output_within(
            std::process::Command::new("sleep").arg("600"),
            A_DEADLINE,
        )
        // `expect_err` takes the error or fails the test.
        .expect_err("sleep outlasts the deadline");
        let _ignored = error_out.send(error);
    });
    let error = error_rx
        .recv_timeout(A_HANG)
        .expect("the deadline ends the wait for the program that never ends");
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    assert!(error.to_string().contains("300ms"), "{error}");
    let printed = super::output_within(
        std::process::Command::new("printf").arg("a b\\n"),
        A_HANG,
    )
    .expect("printf runs");
    assert_eq!(printed.stdout, b"a b\n");
    assert!(printed.status.success());
}

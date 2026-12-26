//! What:
//!     The controls of `asking_a_slow_device.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Question', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './asking_a_slow_device.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::AKernel;
/// A span of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// Long enough for any computer,
/// however busy it is.
const PATIENCE: Duration = Duration::from_secs(60);

/// The files of a device in the stand-in.
fn device(
    kernel: &AKernel,
    names: &[&str],
) -> Question {
    let mut files: Vec<PathBuf> = Vec::new();
    for name in names {
        files.push(kernel.folders.sys.join(name));
    }
    return Question::about(files);
}

#[test]
fn a_device_answers_with_the_numbers_of_its_files_in_their_order() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/first", "1");
    kernel.write("sys/third", "3");
    let mut question: Question = device(&kernel, &["first", "second", "third"]);
    question.ask();
    assert_eq!(
        question.answer_by(Instant::now() + PATIENCE),
        Some(vec![Some(1.0), None, Some(3.0)])
    );
}

#[test]
fn nobody_answers_a_question_that_was_not_asked() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/first", "1");
    let mut question: Question = device(&kernel, &["first"]);
    assert_eq!(question.take_late(), None);
    assert_eq!(question.answer_by(Instant::now() + PATIENCE), None);
}

/// A device that never answers must not cost another thread each second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an open question is not asked again', () => ...);
/// ```
#[test]
fn an_open_question_is_not_asked_again() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/slow", "");
    kernel.keep_waiting("sys/slow");
    let mut question: Question = device(&kernel, &["slow"]);
    question.ask();
    assert_eq!(question.answer_by(Instant::now()), None);
    question.ask();
    kernel.answer("sys/slow", "7");
    assert_eq!(
        question.answer_by(Instant::now() + PATIENCE),
        Some(vec![Some(7.0)])
    );
    // A second thread would be waiting at the pipe now, or arrive there in a moment.
    std::thread::sleep(Duration::from_millis(200));
    assert!(!kernel.has_a_waiting_reader("sys/slow"));
}

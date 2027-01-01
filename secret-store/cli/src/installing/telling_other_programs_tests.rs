//! What:
//! Starting other programs.
//! Why:
//! A failed step must not look like a good one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('telling other programs', () => {});
//! ```

/// What:
/// The function under test.
/// Why:
/// Every test starts a program with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tell } from './telling_other_programs.ts';
/// ```
use super::tell;

/// What a program printed comes back,
/// and a failure brings its words along.
#[test]
fn the_words_of_a_program_come_back() {
    assert_eq!(
        tell("sh", &["-c", "echo out; echo err >&2"]).expect("works"),
        "out\n"
    );
    let problem = tell("sh", &["-c", "echo reason >&2; exit 3"]).expect_err("fails");
    assert!(problem.contains("reason"), "{problem}");
    tell("there-is-no-such-program", &[]).expect_err("is not there");
}

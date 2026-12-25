//! What:
//! What the messages look like on the way.
//! Why:
//! A real value must not end up in a log.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('questions and answers', () => {});
//! ```

/// What:
/// The types under test.
/// Why:
/// Each test writes one down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question, Variable } from './questions_and_answers.ts';
/// ```
use super::{
    Answer,
    Question,
    Variable,
};

/// Printing an answer for a log leaves out the values.
#[test]
fn a_log_never_shows_a_value() {
    let answer = Answer::RealValuesWithoutLimits {
        variables: vec![Variable {
            name: String::from("PGPASSWORD"),
            value: String::from("real"),
        }],
    };
    let printed: String = format!("{answer:?}");
    assert!(printed.contains("PGPASSWORD"));
    assert!(!printed.contains("real\""), "{printed}");
    assert!(!printed.contains("\"real"), "{printed}");
}

/// A question with something unknown in it is refused,
/// so a newer command is not misunderstood by an older service.
#[test]
fn an_unknown_part_is_refused() {
    for text in [
        r#"{"ask":"everything"}"#,
        r#"{"ask":"status","more":1}"#,
        r#"{"ask":"for-a-program"}"#,
    ] {
        serde_json::from_str::<Question>(text).expect_err("is not known");
    }
}

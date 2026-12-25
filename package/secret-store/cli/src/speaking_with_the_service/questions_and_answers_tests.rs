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
    AppRequest,
    Hidden,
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

/// An app password on its way is hidden from logs,
/// and comes out as it went in.
#[test]
fn an_app_password_is_hidden() {
    let question = Question::ForAnApp(AppRequest {
        secret: String::from("A"),
        app_password: String::from("database"),
        password: Hidden(String::from("app-123")),
        program: String::from("/usr/bin/tool"),
        label: None,
    });
    assert!(!format!("{question:?}").contains("app-123"));
    let line: String = serde_json::to_string(&question).expect("can be written");
    assert_eq!(
        serde_json::from_str::<Question>(&line).expect("can be read"),
        question
    );
}

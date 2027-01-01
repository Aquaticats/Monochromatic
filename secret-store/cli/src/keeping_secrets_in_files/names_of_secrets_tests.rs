//! What:
//! Which texts can be the name of a secret.
//! Why:
//! A wrong one could lead out of the folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('names of secrets', () => {});
//! ```

/// What:
/// The type under test.
/// Why:
/// Every test makes a name or fails to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from './names_of_secrets.ts';
/// ```
use super::SecretName;

/// Names that a shell accepts for a variable are accepted here,
/// and stay as they were written.
#[test]
fn names_of_variables_are_accepted() {
    for text in ["GH_TOKEN", "_", "a", "key2", "Mixed_Case_9"] {
        let name = SecretName::from_text(text).expect("this is a name");
        assert_eq!(name.as_text(), text);
        assert_eq!(name.to_string(), text);
    }
}

/// Nothing that means something in a path,
/// in a shell or in a variable gets through.
#[test]
fn everything_else_is_refused() {
    for text in [
        "",
        "9LIVES",
        "..",
        "../rules",
        "a/b",
        "a.age",
        ".hidden",
        "with space",
        "with\nline",
        "a=b",
        "$(id)",
        "clé",
        "nul\0",
    ] {
        let problem = SecretName::from_text(text).expect_err("this is no name");
        assert_eq!(problem.written, text);
    }
}

/// A line break in a refused name is spelled out,
/// so the message stays one line.
#[test]
fn the_message_stays_on_one_line() {
    let problem = SecretName::from_text("a\nb").expect_err("this is no name");
    let message: String = problem.to_string();
    assert_eq!(message.lines().count(), 1);
    assert!(message.contains("a\\nb"), "{message}");
}

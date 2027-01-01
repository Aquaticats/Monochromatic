//! What:
//! Replacing in the text of a request.
//! Why:
//! Programs often sign in that way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('in texts', () => {});
//! ```

/// What:
/// The types and functions under test.
/// Why:
/// Every test calls them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kindOf, replaceInText, TextKind } from './in_texts.ts';
/// ```
use super::{
    TextKind,
    kind_of,
    replace_in_text,
};

/// What:
/// A small store with rules and secrets.
/// Why:
/// Each test puts values from it into a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoreForTests } from './a_store_for_tests.ts';
/// ```
use crate::putting_secrets_into_requests::a_store_for_tests::StoreForTests;

/// One secret that is sent in the field `password`.
const RULES: &str = r#""A": { "goesTo": ["a[.]example"], "sentInText": ["password"] }"#;

/// What:
/// What becomes of a text.
/// `SECRET` in it is written as a stand-in first.
/// Why:
/// The tests can then show plain texts.
fn sent(
    text: &str,
    kind: TextKind,
) -> Option<String> {
    let store = StoreForTests::with(RULES, &[("A", b"a\"b&c\n")]);
    let with_stand_ins: String = text.replace("SECRET", &store.stand_in("A"));
    let replaced = replace_in_text(
        with_stand_ins.as_bytes(),
        kind,
        &mut store.swap_for("a.example"),
    )
    .expect("goes through");
    return replaced.map(|bytes| return String::from_utf8(bytes.to_vec()).expect("is text"));
}

/// The kind is read from the header,
/// with its settings and with names that sites made up.
#[test]
fn the_kind_is_read_from_the_header() {
    for name in [
        "application/json",
        "Application/JSON; charset=utf-8",
        "application/vnd.github+json",
        "text/json",
    ] {
        assert_eq!(kind_of(name), Some(TextKind::Json), "{name}");
    }
    assert_eq!(
        kind_of("application/x-www-form-urlencoded; charset=UTF-8"),
        Some(TextKind::Form)
    );
    for name in [
        "",
        "text/plain",
        "multipart/form-data; boundary=x",
        "application/jsonl",
        "application/grpc",
    ] {
        assert_eq!(kind_of(name), None, "{name}");
    }
}

/// Signs that would end a JSON text are written so that they do not.
#[test]
fn a_json_field_is_replaced() {
    assert_eq!(
        sent(r#"{"user":"you","password":"SECRET"}"#, TextKind::Json).as_deref(),
        Some(r#"{"user":"you","password":"a\"b&c\n"}"#)
    );
}

/// The nearest field around a text decides,
/// also deep inside and in a list.
#[test]
fn the_nearest_field_decides() {
    assert_eq!(
        sent(r#"{"login":[{"password":["x","SECRET"]}]}"#, TextKind::Json).as_deref(),
        Some(r#"{"login":[{"password":["x","a\"b&c\n"]}]}"#)
    );
    assert_eq!(
        sent(r#"{"password":{"note":"SECRET"}}"#, TextKind::Json),
        None
    );
}

/// The order of fields and the spelling of numbers stay.
#[test]
fn the_rest_of_the_json_stays() {
    assert_eq!(
        sent(
            r#"{"z":1.10,"a":123456789012345678901234567890,"password":"SECRET","é":null}"#,
            TextKind::Json
        )
        .as_deref(),
        Some(r#"{"z":1.10,"a":123456789012345678901234567890,"password":"a\"b&c\n","é":null}"#)
    );
}

/// In a form the value is encoded.
#[test]
fn a_form_field_is_replaced() {
    assert_eq!(
        sent("user=you&password=SECRET", TextKind::Form).as_deref(),
        Some("user=you&password=a%22b%26c%0A")
    );
}

/// In other fields,
/// without a field and in text that is not what it says it is,
/// nothing changes.
#[test]
fn elsewhere_nothing_changes() {
    for text in [
        r#"{"user":"SECRET"}"#,
        r#"{"SECRET":"password"}"#,
        r#""SECRET""#,
        r#"{"password":"SECRET""#,
        "",
        "[1]",
    ] {
        assert_eq!(sent(text, TextKind::Json), None, "{text}");
    }
    assert_eq!(sent("user=SECRET&password", TextKind::Form), None);
}

/// Bytes that are no text are passed on.
#[test]
fn bytes_that_are_no_text_stay() {
    let store = StoreForTests::with(RULES, &[]);
    for kind in [TextKind::Json, TextKind::Form] {
        let replaced = replace_in_text(&[0xff, 0xfe], kind, &mut store.swap_for("a.example"))
            .expect("goes through");
        assert!(replaced.is_none());
    }
}

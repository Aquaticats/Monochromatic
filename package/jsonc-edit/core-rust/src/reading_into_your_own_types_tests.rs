//! What:
//! Tests for reading JSONC into types.
//! Why:
//! The types here are those of a small configuration file,
//! which is what the feature is for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('parseJsoncAs', () => { /* ... */ });
//! ```

use serde::Deserialize;

use crate::parse::MAX_CONTAINERS;
use crate::{
    JsoncPairs,
    JsoncReadError,
    JsoncShapeError,
    JsoncTextOr,
    JsoncValue,
    jsonc_value_as,
    parse_jsonc,
    parse_jsonc_as,
};

/// A configuration with one field of each kind.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Settings {
    name: String,
    #[serde(default)]
    hold: bool,
    count: Option<u8>,
    #[serde(default)]
    steps: Vec<Step>,
}

/// A choice between a bare name and kinds with content.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Step {
    Wait,
    Run(String),
    Move(i32, i32),
    Copy { from: String, to: String },
}

/// The words of the error for a text that should not fit.
fn problem<T: serde::de::DeserializeOwned + std::fmt::Debug>(source: &str) -> String {
    return parse_jsonc_as::<T>(source)
        .expect_err("the text must not fit")
        .to_string();
}

/// Comments and a comma at the end are what sets JSONC apart from JSON.
#[test]
fn a_file_with_comments_fills_in_a_type() {
    let settings: Settings = parse_jsonc_as(
        r#"{
          // What to call it.
          "name": "sm\u00f6rg\u00e5s", /* said twice */
          "steps": ["wait", { "run": "ls" }, { "move": [-1, 2] }, { "copy": { "from": "a", "to": "b" } }],
          "count": null,
        }"#,
    )
    .expect("valid settings");
    assert_eq!(
        settings,
        Settings {
            name: String::from("sm\u{f6}rg\u{e5}s"),
            hold: false,
            count: None,
            steps: vec![
                Step::Wait,
                Step::Run(String::from("ls")),
                Step::Move(-1, 2),
                Step::Copy {
                    from: String::from("a"),
                    to: String::from("b"),
                },
            ],
        }
    );
}

/// The way is what a person searches for.
#[test]
fn a_wrong_value_is_named_by_the_keys_around_it() {
    for (source, way) in [
        (r#"{ "name": "a", "hold": "yes" }"#, "hold: "),
        (r#"{ "name": "a", "steps": ["wait", 5] }"#, "steps[1]: "),
        (
            r#"{ "name": "a", "steps": [{ "copy": { "from": 1, "to": "b" } }] }"#,
            "steps[0].copy.from: ",
        ),
        (
            r#"{ "name": "a", "steps": [{ "move": [1, "x"] }] }"#,
            "steps[0].move[1]: ",
        ),
        (
            r#"{ "name": "a", "steps": [{ "wait": 1 }] }"#,
            "steps[0].wait: ",
        ),
    ] {
        let text: String = problem::<Settings>(source);
        assert!(text.starts_with(way), "{source}: {text}");
    }
    assert!(problem::<Settings>("{}").contains("missing field `name`"));
    assert!(problem::<Settings>(r#"{ "nam": "a" }"#).contains("unknown field `nam`"));
    assert!(problem::<Settings>(r#"{ "name": "a", "name": "b" }"#).contains("duplicate field"));
}

/// Broken syntax has no keys to name.
#[test]
fn broken_syntax_is_named_by_its_line() {
    let error: JsoncReadError =
        parse_jsonc_as::<Settings>("{\n  \"name\": \"a\"\n  \"hold\": true\n}")
            .expect_err("no comma");
    let JsoncReadError::Syntax {
        position,
        ..
    } = &error
    else {
        panic!("{error}");
    };
    assert_eq!(position.line, 3);
    assert!(error.to_string().starts_with("line 3, column "), "{error}");
}

/// The crate compares numbers by their value,
/// so a whole number may be spelled in any way.
#[test]
fn numbers_fit_by_their_value_and_not_by_their_spelling() {
    let whole: Vec<u64> = parse_jsonc_as("[1, 1.0, 10e-1, 1e0, 0, -0, 1e3, 18446744073709551615]")
        .expect("whole numbers");
    assert_eq!(whole, [1, 1, 1, 1, 0, 0, 1000, u64::MAX]);
    let below_zero: Vec<i64> =
        parse_jsonc_as("[-9223372036854775808, -1.50e1]").expect("whole numbers");
    assert_eq!(below_zero, [i64::MIN, -15]);
    let floats: Vec<f64> = parse_jsonc_as("[0.5, 18446744073709551616, 1e300, 1]").expect("floats");
    assert_eq!(floats, [0.5, 18_446_744_073_709_551_616.0, 1e300, 1.0]);
    assert!(problem::<Vec<u64>>("[0.5]").starts_with("[0]: "));
    assert!(problem::<Vec<u64>>("[1e999999999]").contains("too large"));
    assert!(problem::<Vec<u8>>("[256]").starts_with("[0]: "));
}

/// Losing an entry without a word would hide a mistake.
#[test]
fn a_list_that_is_too_long_or_too_short_does_not_fit() {
    assert!(problem::<Vec<(u8, u8)>>("[[1, 2, 3]]").starts_with("[0]: invalid length 3"));
    assert!(problem::<Vec<(u8, u8)>>("[[1]]").starts_with("[0]: invalid length 1"));
}

/// Rust texts cannot hold half of a pair,
/// and JSON can.
#[test]
fn half_of_a_surrogate_pair_is_an_error_and_not_a_wrong_text() {
    assert!(problem::<Vec<String>>(r#"["\ud800"]"#).contains("surrogate"));
    assert!(problem::<JsoncPairs<bool>>(r#"{ "\ud800": true }"#).contains("surrogate"));
}

/// A key that nobody asks for may hold anything.
#[test]
fn a_value_that_nobody_asks_for_is_not_looked_at() {
    #[derive(Debug, Deserialize)]
    struct OnlyName {
        name: String,
    }
    let read: OnlyName =
        parse_jsonc_as(r#"{ "other": ["\ud800", 1e999999999], "name": "a" }"#).expect("a name");
    assert_eq!(read.name, "a");
}

/// The caller decides what two equal keys mean.
#[test]
fn pairs_keep_the_order_and_both_of_two_equal_keys() {
    let read: JsoncPairs<u8> = parse_jsonc_as(r#"{ "b": 1, "a": 2, "b": 3 }"#).expect("an object");
    let expected: Vec<(String, u8)> = vec![
        (String::from("b"), 1),
        (String::from("a"), 2),
        (String::from("b"), 3),
    ];
    assert_eq!(read.pairs, expected);
    assert!(problem::<JsoncPairs<u8>>("[]").contains("expected an object"));
    assert!(problem::<JsoncPairs<u8>>(r#"{ "a": "x" }"#).starts_with("a: "));
    assert!(JsoncPairs::<u8>::default().pairs.is_empty());
}

/// One wrong part must not take the others down with it.
#[test]
fn kept_parts_are_read_one_by_one_and_lose_nothing() {
    let source = r#"[
      // The first one.
      { "name": "good", "count": 1.0 },
      "only text",
      { "name": 5 },
    ]"#;
    let parts: Vec<JsoncValue> = parse_jsonc_as(source).expect("a list");
    let whole: JsoncValue = parse_jsonc(source).expect("a list");
    assert_eq!(Some(parts.as_slice()), whole.elements());
    let good: Settings = jsonc_value_as(&parts[0]).expect("the first part is good");
    assert_eq!(good.count, Some(1));
    let text: String = jsonc_value_as(&parts[1]).expect("the second part is a text");
    assert_eq!(text, "only text");
    let wrong: JsoncShapeError =
        jsonc_value_as::<Settings>(&parts[2]).expect_err("a number is no name");
    assert!(wrong.to_string().starts_with("name: "), "{wrong}");
}

/// A type that contains itself is read with one call inside the other,
/// and the deepest document that the parser takes must not use up the stack.
#[test]
fn the_deepest_document_can_be_read_into_a_type_that_contains_itself() {
    #[derive(Debug, Deserialize)]
    struct Nested(Vec<Nested>);
    let source: String = format!(
        "{}{}",
        "[".repeat(MAX_CONTAINERS),
        "]".repeat(MAX_CONTAINERS)
    );
    let mut level: Nested = parse_jsonc_as(&source).expect("nested lists");
    let mut levels: usize = 1;
    while let Some(inner) = level.0.pop() {
        level = inner;
        levels += 1;
    }
    assert_eq!(levels, MAX_CONTAINERS);
}

/// The short form is for people,
/// and a mistake in the long form has to be named all the same.
#[test]
fn a_text_or_an_object_keeps_the_error_of_the_object() {
    type Wanted = Vec<JsoncTextOr<Step>>;
    let read: Wanted =
        parse_jsonc_as(r#"["plain", { "run": "ls" }]"#).expect("a text and an object");
    assert_eq!(
        read,
        [
            JsoncTextOr::Text(String::from("plain")),
            JsoncTextOr::Object(Step::Run(String::from("ls"))),
        ]
    );
    assert!(problem::<Wanted>(r#"[{ "run": 5 }]"#).starts_with("[0].run: "));
    assert!(problem::<Wanted>(r#"[{ "fly": 5 }]"#).contains("unknown variant `fly`"));
    assert!(problem::<Wanted>(r#"[{ "run": "ls", "wait": null }]"#).contains("exactly one key"));
    assert!(problem::<Wanted>("[5]").contains("expected a text or an object"));
}

/// The value is handed over in a place that other formats do not fill,
/// so they must be told apart from this one.
#[test]
fn a_kept_value_cannot_come_from_somewhere_else() {
    use serde::de::IntoDeserializer;
    use serde::de::value::{
        Error,
        UnitDeserializer,
    };
    let from_elsewhere: UnitDeserializer<Error> = ().into_deserializer();
    assert!(JsoncValue::deserialize(from_elsewhere).is_err());
}

/// Keeping a part must work for the deepest document as well.
#[test]
fn the_deepest_document_can_be_kept() {
    let source: String = format!(
        "{}{}",
        "[".repeat(MAX_CONTAINERS),
        "]".repeat(MAX_CONTAINERS)
    );
    let kept: JsoncValue = parse_jsonc_as(&source).expect("nested lists");
    assert_eq!(kept, parse_jsonc(&source).expect("nested lists"));
}

/// The order of the fields means nothing to whoever writes the file.
#[test]
fn a_list_does_not_fill_in_a_type_with_named_fields() {
    assert!(problem::<Settings>(r#"["a", true]"#).starts_with("invalid type: sequence"));
}

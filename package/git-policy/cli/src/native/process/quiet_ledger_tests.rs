//! Controls for the quiet-gap ledger:
//! the longest gap of a step is kept,
//! a step ended for being quiet is kept apart,
//!  draining forgets,
//! and the JSON is one object.

use super::*;

/// The ledger is process-wide,
/// so the controls take turns.
static TURN: Mutex<()> = Mutex::new(());

/// The longest gap of a step is kept,
/// whatever order the gaps arrive in.
#[test]
fn the_longest_gap_of_a_step_is_kept() {
    let _turn = TURN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    drain();
    note("git add", Duration::from_millis(30), false);
    note("git add", Duration::from_millis(90), false);
    note("git add", Duration::from_millis(60), false);
    assert_eq!(
        drain(),
        vec![(String::from("git add"), Duration::from_millis(90))]
    );
}

/// A step that was ended for being quiet is kept apart from the same step ending by itself.
#[test]
fn an_ended_step_is_kept_apart_from_a_healthy_one() {
    let _turn = TURN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    drain();
    note("git add", Duration::from_millis(10), false);
    note("git add", Duration::from_millis(500), true);
    let figures = drain();
    assert_eq!(figures.len(), 2, "{figures:?}");
    assert_eq!(
        longest_healthy(figures.as_slice()),
        "10.000",
        "only the healthy step counts"
    );
}

/// Draining forgets:
/// the next command starts from nothing.
#[test]
fn draining_forgets() {
    let _turn = TURN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    drain();
    note("pnpm", Duration::from_millis(5), false);
    assert_eq!(drain().len(), 1);
    assert!(drain().is_empty());
}

/// The JSON is one object from the escaped step name to milliseconds,
/// and an empty list is an empty object.
#[test]
fn the_json_is_one_object() {
    let figures = vec![
        (String::from("git \"x\""), Duration::from_micros(1500)),
        (String::from("pnpm"), Duration::from_millis(2)),
    ];
    assert_eq!(
        object_json(figures.as_slice()),
        "{\"git \\\"x\\\"\":1.500,\"pnpm\":2.000}"
    );
    assert_eq!(object_json(&[]), "{}");
    assert_eq!(longest_healthy(&[]), "0.000");
}

/// A step name is quoted by `serde_json` itself,
///  which is the serializer the record's reader parses with,
///  and every name comes back as it went in.
///
/// What:
///  The names below are the ones that need escaping:
///  a quote,
///  a backslash,
///  a control character,
///  and the two characters JavaScript's trim and Rust's trim disagree about.
/// Why:
///  Before this round the quoting came from `json_record::quote`,
///  which was `serde_json::to_string` under another name,
///  so the bytes are the same and this control passes the same input on both sides.
///  A name that ends in one of the two whitespace characters comes back with it,
///  because a record quotes a name and never trims one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = objectJson([['git \u0001"\\', 1000], ['pnpm \uFEFF', 2000]]);
/// expect(Object.keys(JSON.parse(written))).toEqual(['git \u0001"\\', 'pnpm \uFEFF']);
/// ```
#[test]
fn a_step_name_is_quoted_as_json_quotes_it_and_never_trimmed() {
    // The names a step can be given that need escaping, and the two characters the trim sets disagree about.
    let names: &[&str] = &[
        "git \u{1}\"\\",
        "pnpm\u{feff}",
        "cargo\u{85}",
        "tee \"quoted\"",
    ];
    let mut figures: Vec<(String, Duration)> = Vec::<(String, Duration)>::new();
    for name in names {
        figures.push((String::from(*name), Duration::from_millis(1)));
    }
    // What the record text is, read back by `serde_json` itself, the crate this record is written for.
    let written: String = object_json(figures.as_slice());
    let parsed = serde_json::from_str::<serde_json::Value>(written.as_str())
        .expect("the record text is one JSON document")
        .as_object()
        .cloned()
        .expect("the record text is one JSON object");
    assert_eq!(
        parsed.len(),
        names.len(),
        "a name whose quote or backslash were not escaped would change the object's own text: {written}"
    );
    for name in names {
        assert!(
            parsed.contains_key(*name),
            "the name {name:?} came back changed, and the record text is {written}"
        );
    }
}

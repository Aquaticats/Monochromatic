//! What:
//!     The controls of `reading_jsonc_values.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Lines', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './reading_jsonc_values.ts';
/// ```
use super::*;
/// Reads a text with the place of everything in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsoncWithSpans } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::{
    JsoncSpanned,
    parse_jsonc_with_spans,
};

/// A text that is no mistake for the library.
fn read(text: &str) -> JsoncSpanned {
    return parse_jsonc_with_spans(text).expect("this is JSON with remarks");
}

#[test]
fn every_name_and_value_has_its_line() {
    let text: JsoncSpanned = read("{\n\"a\": [\n1,\n2],\n\"b\":\ntrue }");
    let mut lines: Lines = Lines::of(&text.spans);
    let mut values: Vec<usize> = Vec::new();
    // The object, the list, two numbers and `true`.
    for _value in 0..5 {
        values.push(lines.of_the_next_value());
    }
    assert_eq!(values, [1, 2, 3, 4, 6]);
    assert_eq!((lines.of_the_next_key(), lines.of_the_next_key()), (2, 5));
}

#[test]
fn a_value_of_another_kind_is_a_mistake() {
    let text: JsoncSpanned = read("[[1.5], [\"a\", \"a\"], [\"\\ud800\"]]");
    let all: &[JsoncValue] = text.value.elements().expect("a list");
    let one: &JsoncValue = &all[0];
    let new = || -> Lines { return Lines::of(&text.spans) };
    assert_eq!(
        whole_number(one, &mut new()),
        Err("Line 1: This has to be a whole number.".to_string())
    );
    let part: &JsoncValue = &one.elements().expect("a list")[0];
    assert_eq!(
        whole_number(part, &mut new()),
        Err("Line 1: This has to be a whole number.".to_string())
    );
    assert_eq!(
        yes_or_no(one, &mut new()),
        Err("Line 1: This has to be true or false.".to_string())
    );
    assert_eq!(
        text_of(one, &mut new()),
        Err("Line 1: This has to be a text in \"\".".to_string())
    );
    assert_eq!(
        entries_of(one, &mut new()),
        Err("Line 1: This has to be in { }.".to_string())
    );
    assert_eq!(
        names_in(part, &mut new()),
        Err("Line 1: This has to be a list in [ ].".to_string())
    );
    assert_eq!(
        names_in(&all[1], &mut new()),
        Err("Line 1: \"a\" is in this list twice.".to_string())
    );
    assert_eq!(
        names_in(&all[2], &mut new()),
        Err("Line 1: This text has a letter that is not whole.".to_string())
    );
}

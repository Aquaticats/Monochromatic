//! What:
//!  The HTML start tags and attribute byte ranges the LFS rule rewrites.
//! Why:
//!  A `>` inside a quoted value,
//!  a tag written in a comment,
//!  a tag written inside a script
//!  and a second attribute of the same name are each a case where a scan without states
//!  replaces bytes that belong to something else.
//!  Every fixture below is the exact text a Markdown writer types,
//!  and every expected range is derived from where the fixture writes that text.

/// Import the tokenizer and the types it answers with.
use super::{
    HtmlAttributeValue,
    HtmlStartTag,
    start_tags,
};

/// Read one fragment whose bytes begin at the document's start.
fn tags(fragment: &str) -> Vec<HtmlStartTag> {
    return start_tags(fragment, 0);
}

/// The byte range `text` occupies in `fragment`,
///  taken from the fixture itself rather than typed as a number.
fn span_of(
    fragment: &str,
    text: &str,
) -> (usize, usize) {
    // What: the offset where the fixture first writes `text`, or a failure naming it.
    // Why: an expected range that is not in the fixture is a mistake of the fixture.
    let start: usize = fragment
        .find(text)
        .unwrap_or_else(|| panic!("fixture does not write {text}"));
    return (start, start + text.len());
}

/// The byte range of one attribute's value,
///  which the caller compares with `span_of`.
fn value_span(
    tag: &HtmlStartTag,
    name: &str,
) -> (usize, usize) {
    // What: the value written under `name`, or a failure naming the tag.
    // Why: a missing attribute is a defect of the tokenizer, not an outcome of the fixture.
    let value: &HtmlAttributeValue = tag
        .value(name)
        .unwrap_or_else(|| panic!("{} holds no value for {name}", tag.name));
    return value.span;
}

/// Every written form of a destination is read with the bytes it occupies.
#[test]
fn attribute_values_keep_their_own_bytes() {
    let double: &str = "<img src=\"a.png\" width=\"400\">";
    let read: Vec<HtmlStartTag> = tags(double);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].name, "img");
    assert_eq!(read[0].start, 0);
    assert_eq!(read[0].end, double.len());
    assert_eq!(value_span(&read[0], "src"), span_of(double, "a.png"));
    assert_eq!(value_span(&read[0], "width"), span_of(double, "400"));
    assert_eq!(read[0].value("src").expect("src").text, "a.png");

    let single: &str = "<img src='a.png'>";
    let single_tag: Vec<HtmlStartTag> = tags(single);
    assert_eq!(value_span(&single_tag[0], "src"), span_of(single, "a.png"));

    let bare: &str = "<img src=a.png>";
    let bare_tag: Vec<HtmlStartTag> = tags(bare);
    assert_eq!(value_span(&bare_tag[0], "src"), span_of(bare, "a.png"));
}

/// A `>` inside a quoted value does not end the tag,
///  so an attribute written after it keeps its own bytes.
#[test]
fn a_quoted_greater_than_sign_does_not_end_the_tag() {
    let fragment: &str = "<img alt=\"a > b\" src=\"shot.png\">";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].end, fragment.len());
    assert_eq!(value_span(&read[0], "src"), span_of(fragment, "shot.png"));
}

/// A `<` inside a quoted value is text,
///  and the tag after it is read once.
#[test]
fn a_quoted_less_than_sign_is_part_of_the_value() {
    let fragment: &str = "<img alt=\"x <img src='trap.png'>\" src=\"shot.png\">";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].name, "img");
    assert_eq!(value_span(&read[0], "src"), span_of(fragment, "shot.png"));
}

/// A comment,
///  a doctype and a processing instruction write no element.
#[test]
fn markup_that_writes_no_element_is_stepped_over() {
    let fragment: &str = "<!-- <img src=\"trap.png\"> -->\n<!DOCTYPE html>\n<?xml version=\"1.0\"?>\n<img src=\"shot.png\">";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].name, "img");
    assert_eq!(
        &fragment[read[0].start..read[0].end],
        "<img src=\"shot.png\">"
    );
}

/// An end tag names no attribute,
///  and `<` followed by no letter starts no tag.
#[test]
fn end_tags_and_text_are_not_start_tags() {
    let fragment: &str = "a < b, </div>, <img src=\"shot.png\">, </img>";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].name, "img");
    assert_eq!(value_span(&read[0], "src"), span_of(fragment, "shot.png"));
}

/// A tag written inside a raw text element is code and not an element.
#[test]
fn raw_text_elements_hold_no_tags() {
    let fragment: &str =
        "<script>const s = \"<img src='trap.png'>\";</script><img src=\"shot.png\">";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read.len(), 2);
    assert_eq!(read[0].name, "script");
    assert_eq!(read[1].name, "img");
    assert_eq!(
        &fragment[read[1].start..read[1].end],
        "<img src=\"shot.png\">"
    );

    let uppercase: &str = "<SCRIPT>\"<img src='trap.png'>\"</SCRIPT><img src=\"shot.png\">";
    let uppercase_tags: Vec<HtmlStartTag> = tags(uppercase);
    assert_eq!(uppercase_tags.len(), 2);
    assert_eq!(
        &uppercase[uppercase_tags[1].start..uppercase_tags[1].end],
        "<img src=\"shot.png\">"
    );
}

/// Element and attribute names are compared without case,
///  and the first of two attributes with one name is the one a browser keeps.
#[test]
fn names_are_case_insensitive_and_the_first_duplicate_wins() {
    let fragment: &str = "<IMG SRC=\"a.png\" src=\"b.png\">";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read[0].name, "img");
    assert_eq!(read[0].attributes.len(), 1);
    assert_eq!(read[0].value("src").expect("src").text, "a.png");
}

/// An attribute written without `=` has no value,
///  and an unclosed tag ends at the fragment's end.
#[test]
fn valueless_and_unclosed_tags_answer_without_looping() {
    let valueless: &str = "<img src width=1>";
    let read: Vec<HtmlStartTag> = tags(valueless);
    assert!(read[0].value("src").is_none());
    assert_eq!(value_span(&read[0], "width"), span_of(valueless, "1"));

    let unclosed: &str = "<img src=\"a.png\"";
    let unclosed_tag: Vec<HtmlStartTag> = tags(unclosed);
    assert_eq!(unclosed_tag[0].end, unclosed.len());
    assert_eq!(
        value_span(&unclosed_tag[0], "src"),
        span_of(unclosed, "a.png")
    );
}

/// A self-closing tag ends at its `>`,
///  and the walk resumes past it.
#[test]
fn a_self_closing_tag_ends_at_its_own_close() {
    let fragment: &str = "<source srcset=\"a.png\" /><img src=\"b.png\">";
    let read: Vec<HtmlStartTag> = tags(fragment);
    assert_eq!(read.len(), 2);
    assert_eq!(
        &fragment[read[0].start..read[0].end],
        "<source srcset=\"a.png\" />"
    );
    assert_eq!(&fragment[read[1].start..read[1].end], "<img src=\"b.png\">");
}

/// A fragment read from inside a document answers absolute byte ranges.
#[test]
fn a_base_offset_moves_every_range() {
    let fragment: &str = "<img src=\"a.png\">";
    // What: a base offset standing for the bytes a document writes before this fragment.
    // Why: the rule edits the document, so a range inside a fragment alone would replace the wrong bytes.
    let base: usize = 100;
    let read: Vec<HtmlStartTag> = start_tags(fragment, base);
    assert_eq!(read[0].start, base);
    assert_eq!(read[0].end, base + fragment.len());
    assert_eq!(
        value_span(&read[0], "src").0,
        base + span_of(fragment, "a.png").0
    );
}

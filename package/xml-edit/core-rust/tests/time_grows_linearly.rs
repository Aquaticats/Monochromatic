//! What:
//!  Parsing and editing XML are timed at two sizes of input,
//!  and each test fails when the time grows much faster than the input.
//! Why:
//!  Each shape here is one that would expose a part of the parser doing work for every pair of items.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     This crate goes to crates.io and cannot list that unpublished package as a development dependency;
///     the package's `README.md` says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import a parsed document.
/// What:
///     `XmlDocument` is the record `parse_xml` returns,
///     with the methods that ask and edit.
/// Why:
///     The editing test keeps one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlDocument } from '../src/index.ts';
/// ```
use monochromatic_xml_edit::XmlDocument;
/// Import the description of a new element.
/// What:
///     `XmlElementSpec` names an element to be written:
///     its name,
///     attributes and children.
/// Why:
///     The editing test appends one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XmlElementSpec } from '../src/index.ts';
/// ```
use monochromatic_xml_edit::XmlElementSpec;
/// Import the parser.
/// What:
///     `parse_xml` reads a whole document and answers where every element and attribute stands.
/// Why:
///     Every use of this library starts with it,
///     and every edit runs it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseXml } from '../src/index.ts';
/// ```
use monochromatic_xml_edit::parse_xml;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;

/// What:
///     One element with `attributes` attributes,
///     all differently named.
/// Why:
///     The parser refuses a name used twice in one tag.
///     Looking each name up in a list of the names before it would grow with the square of their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyAttributes(attributes: number): string
/// ```
fn many_attributes(attributes: usize) -> String {
    // What:     `String::from("...")` makes an owned, growable text (its sibling `&str` only borrows one).
    // Why:      The attributes are added to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '<root';
    // ```
    let mut text: String = String::from("<root");
    for index in 0..attributes {
        // What:     `.push_str(&x)` appends; `&` lends the formatted piece.
        // Why:      One more attribute.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text += ` attribute-${index}="value"`;
        // ```
        text.push_str(&format!(" attribute-{index}=\"value\""));
    }
    text.push_str("/>");
    // The whole document.
    return text;
}

/// What:
///     One root holding `entries` entries,
///     each a child element,
///     a comment,
///     a CDATA section
///     and a run of text with entity references.
/// Why:
///     The root's text is gathered from all of those runs and its list of children grows with each entry.
///     Building either anew for each entry,
///     or going over the earlier entries again,
///     would grow with the square of their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manyEntries(entries: number): string
/// ```
fn many_entries(entries: usize) -> String {
    let mut text: String = String::from("<?xml version=\"1.0\"?>\n<root>\n");
    for index in 0..entries {
        // `{index}` in the format text is replaced by the number.
        text.push_str(&format!(
            "  <entry name=\"entry-{index}\">a &amp; b &lt; c</entry>\n  <!-- entry {index} -->\n  text &quot;{index}&quot; <![CDATA[data <{index}>]]>\n"
        ));
    }
    text.push_str("</root>\n");
    return text;
}

/// What:
///     `depth` elements,
///     each inside the one before it.
/// Why:
///     The parser keeps the open elements on a list of its own.
///     Walking from each element back up to the root,
///     or searching that list,
///     would grow with the square of the depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deeplyNested(depth: number): string
/// ```
fn deeply_nested(depth: usize) -> String {
    // What:     `"<e>".repeat(n)` is the text written `n` times; `+ &x` appends a borrowed text to an owned one.
    // Why:      All the start tags, then all the end tags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '<e>'.repeat(depth) + '</e>'.repeat(depth);
    // ```
    return "<e>".repeat(depth) + &"</e>".repeat(depth);
}

/// What:
///     `#[test]` marks a test.
///     `time_growth::assert_time_grows_linearly` reaches the function inside the included module;
///     `|text: &mut String| { ... }` is the work timed,
///     on the input built by `many_attributes`.
/// Why:
///     Parses a start tag with many attributes at two sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses many attributes in time that grows with their number', () => { ... });
/// ```
#[test]
fn an_element_with_many_attributes_parses_in_linear_time() {
    time_growth::assert_time_grows_linearly(
        "one element with many attributes",
        2_000,
        many_attributes,
        |text: &mut String| {
            // What:     `.expect("...")` takes the value out of a result and stops the test on an error.
            // Why:      A document refused early would be timed for almost no work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // parseXml(text);
            // ```
            black_box(parse_xml(text).expect("the document parses"));
        },
    );
}

/// What:
///     Parses a document of many entries at two sizes.
/// Why:
///     This is the shape of an ordinary configuration file,
///     grown long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses many entries in time that grows with their number', () => { ... });
/// ```
#[test]
fn many_entries_of_every_kind_of_content_parse_in_linear_time() {
    time_growth::assert_time_grows_linearly(
        "one root with many elements, comments, CDATA sections and references",
        2_000,
        many_entries,
        |text: &mut String| {
            black_box(parse_xml(text).expect("the document parses"));
        },
    );
}

/// What:
///     Parses deeply nested elements at two sizes.
/// Why:
///     Depth is the input here,
///     and nothing bounds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses deep nesting in time that grows with its depth', () => { ... });
/// ```
#[test]
fn deeply_nested_elements_parse_in_linear_time() {
    time_growth::assert_time_grows_linearly(
        "elements nested inside each other",
        2_000,
        deeply_nested,
        |text: &mut String| {
            black_box(parse_xml(text).expect("the document parses"));
        },
    );
}

/// What:
///     Changes a document of many elements written on a single line:
///     finds the last one by an attribute,
///     removes it,
///     and appends a new one.
/// Why:
///     An edit looks for the start of its line and the indentation in use.
///     On one long line those look back over the whole document,
///     which is fine once and would grow with its square once for each element.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('edits a large one-line document in time that grows with its length', () => { ... });
/// ```
#[test]
fn editing_a_large_document_on_one_line_is_linear() {
    time_growth::assert_time_grows_linearly(
        "many elements on one line, the last one removed and one appended",
        2_000,
        |elements: usize| {
            let mut text: String = String::from("<root>");
            for index in 0..elements {
                text.push_str(&format!("<entry name=\"entry-{index}\"/>"));
            }
            text.push_str("</root>");
            // What:     `(a, b)` is a pair, like a TS tuple.
            // Why:      The edit needs the parsed document and the name of its last entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [parseXml(text), `entry-${elements - 1}`];
            // ```
            return (
                parse_xml(&text).expect("the document parses"),
                format!("entry-{}", elements - 1),
            );
        },
        |input: &mut (XmlDocument, String)| {
            // What:     `input.0` and `input.1` are the pair's halves.
            //           `.find_child(parent, element, attribute, value)` answers the first such child,
            //           or nothing, which `.expect` turns into a failure.
            // Why:      The last child makes the search go over all of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const last = document.findChild(document.root(), 'entry', 'name', name)!;
            // ```
            let last = input
                .0
                .find_child(input.0.root(), "entry", "name", &input.1)
                .expect("the last entry is found");
            // `remove_element` answers a new document; the given one is left as it is.
            let removed: XmlDocument = input.0.remove_element(last).expect("it can be removed");
            // What:     `XmlElementSpec::named("entry")` describes a new element and
            //           `.with_attribute(..)` adds one attribute to the description.
            // Why:      Appending it renders and parses the document again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removed.appendChild(removed.root(), XmlElementSpec.named('entry').withAttribute('name', 'new'));
            // ```
            let appended: XmlDocument = removed
                .append_child(
                    removed.root(),
                    &XmlElementSpec::named("entry").with_attribute("name", "new"),
                )
                .expect("an element can be appended");
            black_box(appended);
        },
    );
}

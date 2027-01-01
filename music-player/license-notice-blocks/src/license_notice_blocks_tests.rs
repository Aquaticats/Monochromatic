//! Tests of how the notice text is cut into the blocks of the Licenses page.

/// Import everything from the parent module.
/// What:
/// `use super::*;` brings `split_license_notices`,
/// the block types and the line limit into the test scope.
/// Why:
/// the ported cases from Android's `LicenseNoticeBlocksTest` call the splitter directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LICENSE_BLOCK_MAX_LINES, LicenseBlock, LicenseBlockKind, splitLicenseNotices } from "./license_notice_blocks";
/// ```
use super::*;

/// Rule of equal signs,
/// as wide as the notice file draws it.
const EQUALS_RULE: &str = "========================================";

/// Rule of hyphens,
/// as wide as the notice file draws it.
const HYPHEN_RULE: &str = "----------------------------------------";

/// Line of prose long enough to count as hard-wrapped.
const WRAPPED_LINE: &str =
    "The quick invented fox jumps over the lazy invented dog and keeps running far";

/// An empty text has no block.
#[test]
fn empty_text_has_no_block() {
    assert_eq!(split_license_notices(""), Vec::new());
    assert_eq!(split_license_notices("\n\n"), Vec::new());
}

/// A title between two equal-sign rules is a section heading,
/// in file order with the text after it.
#[test]
fn a_title_between_two_rules_is_a_section() {
    let notices: String = format!(
        "{EQUALS_RULE}\nAndroid libraries (2 artifacts)\n{EQUALS_RULE}\n\nfoo:bar:1.0\nfoo:baz:2.0\n"
    );
    assert_eq!(
        split_license_notices(&notices),
        vec![
            LicenseBlock {
                kind: LicenseBlockKind::Section,
                text: "Android libraries (2 artifacts)".to_string(),
            },
            LicenseBlock {
                kind: LicenseBlockKind::Lines,
                text: "foo:bar:1.0\nfoo:baz:2.0".to_string(),
            },
        ]
    );
}

/// A title above a hyphen rule is a subsection heading.
#[test]
fn a_title_above_a_hyphen_rule_is_a_subsection() {
    let notices: String =
        format!("Intro line\nUnder Apache-2.0: 2 artifacts\n{HYPHEN_RULE}\n\nfoo:bar:1.0");
    assert_eq!(
        split_license_notices(&notices),
        vec![
            LicenseBlock {
                kind: LicenseBlockKind::Lines,
                text: "Intro line".to_string(),
            },
            LicenseBlock {
                kind: LicenseBlockKind::Subsection,
                text: "Under Apache-2.0: 2 artifacts".to_string(),
            },
            LicenseBlock {
                kind: LicenseBlockKind::Lines,
                text: "foo:bar:1.0".to_string(),
            },
        ]
    );
}

/// A text without a final newline keeps its last line.
#[test]
fn the_last_line_survives_without_a_trailing_newline() {
    assert_eq!(
        split_license_notices("last line"),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Lines,
            text: "last line".to_string(),
        }]
    );
}

/// Windows line ends split the same way as Unix ones.
#[test]
fn carriage_returns_are_ignored() {
    let notices: String = format!("{EQUALS_RULE}\r\nTitle\r\n{EQUALS_RULE}\r\nbody\r\n");
    assert_eq!(
        split_license_notices(&notices),
        vec![
            LicenseBlock {
                kind: LicenseBlockKind::Section,
                text: "Title".to_string(),
            },
            LicenseBlock {
                kind: LicenseBlockKind::Lines,
                text: "body".to_string(),
            },
        ]
    );
}

/// Wrapped prose is joined into one paragraph without the indentation it was cut with.
#[test]
fn wrapped_prose_is_joined() {
    let notices: String = format!("  {WRAPPED_LINE}\n{WRAPPED_LINE}\nshort end.");
    assert_eq!(
        split_license_notices(&notices),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Prose,
            text: format!("{WRAPPED_LINE} {WRAPPED_LINE} short end."),
        }]
    );
}

/// Short lines,
/// such as a centered title,
/// keep their line breaks and their indentation relative to each other.
#[test]
fn short_lines_keep_their_breaks() {
    assert_eq!(
        split_license_notices("      Apache License\n Version 2.0, January 2004"),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Lines,
            text: "     Apache License\nVersion 2.0, January 2004".to_string(),
        }]
    );
}

/// The indentation that all lines share is dropped,
/// so a centered title starts at the left edge.
#[test]
fn the_shared_indentation_is_dropped() {
    assert_eq!(
        split_license_notices("                   TITLE\n                     Sub title"),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Lines,
            text: "TITLE\n  Sub title".to_string(),
        }]
    );
}

/// A paragraph written as one long line,
/// as the introduction of the notices is,
/// is prose like the wrapped paragraphs after it.
#[test]
fn a_paragraph_on_one_long_line_is_prose() {
    let paragraph: &str = "This file lists the licenses of an invented player and of every third-party component built into the app.";
    assert_eq!(
        split_license_notices(paragraph),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Prose,
            text: paragraph.to_string(),
        }]
    );
}

/// A single line that a text column holds keeps the look of a list entry.
#[test]
fn a_single_short_line_is_no_prose() {
    let entry: &str = "Copyright (C) the invented authors.";
    assert_eq!(
        split_license_notices(entry),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Lines,
            text: entry.to_string(),
        }]
    );
}

/// A very long line,
/// such as the 952 character line of the real file,
/// stays whole in one block.
#[test]
fn a_very_long_line_stays_whole() {
    let long_line: String = "x".repeat(952);
    assert_eq!(
        split_license_notices(&long_line),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Lines,
            text: long_line,
        }]
    );
}

/// Two rules in a row make no heading and no block.
#[test]
fn consecutive_rules_make_no_heading() {
    let notices: String = format!("{EQUALS_RULE}\n{EQUALS_RULE}\n{HYPHEN_RULE}\nafter");
    assert_eq!(
        split_license_notices(&notices),
        vec![LicenseBlock {
            kind: LicenseBlockKind::Lines,
            text: "after".to_string(),
        }]
    );
}

/// A rule of another width inside a license text is plain text,
/// not a heading.
#[test]
fn a_shorter_rule_is_not_a_heading() {
    let short_rule: String = "=".repeat(73);
    let notices: String = format!("{short_rule}\nNot a heading\n{short_rule}");
    assert!(
        split_license_notices(&notices)
            .iter()
            .all(|block| return block.kind != LicenseBlockKind::Section)
    );
}

/// A paragraph of many lines without a blank line is cut into blocks of at most the line limit.
#[test]
fn a_long_paragraph_is_cut_into_bounded_blocks() {
    let notices: String = (1..=100)
        .map(|number| return format!("line {number}"))
        .collect::<Vec<String>>()
        .join("\n");
    let blocks: Vec<LicenseBlock> = split_license_notices(&notices);
    assert_eq!(blocks.len(), 3);
    assert!(
        blocks
            .iter()
            .all(|block| return block.text.lines().count() <= LICENSE_BLOCK_MAX_LINES)
    );
    assert_eq!(
        notices,
        blocks
            .iter()
            .map(|block| return block.text.as_str())
            .collect::<Vec<&str>>()
            .join("\n")
    );
}

/// A large text splits into many bounded blocks,
/// none larger than the line limit allows.
#[test]
fn a_large_text_splits_into_many_small_blocks() {
    let paragraph: String = (1..=30)
        .map(|_| return WRAPPED_LINE)
        .collect::<Vec<&str>>()
        .join("\n");
    let notices: String = format!(
        "{EQUALS_RULE}\nBig\n{EQUALS_RULE}\n{}",
        (1..=2000)
            .map(|_| return paragraph.as_str())
            .collect::<Vec<&str>>()
            .join("\n\n")
    );
    let blocks: Vec<LicenseBlock> = split_license_notices(&notices);
    assert_eq!(blocks.len(), 2001);
    assert!(blocks.iter().all(|block| {
        return block.text.chars().count()
            <= LICENSE_BLOCK_MAX_LINES * (WRAPPED_LINE.chars().count() + 1);
    }));
}

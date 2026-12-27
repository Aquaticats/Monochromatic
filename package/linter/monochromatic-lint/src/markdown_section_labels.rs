//! What:
//!  The two ways a section can vanish from the outline,
//!  a bold label and a list of topics with their own paragraphs.
//! Why:
//!  Check parsed prose so literal stars in examples and code cannot trigger a rewrite.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Collect misplaced titles in document order, then plan compatible repairs.
//! ```

/// What:
///  Common Markdown finding construction and source access.
/// Why:
///  Every diagnostic retains the original source position even when it has no safe edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { finding } from './markdown-finding';
/// ```
/// Borrow one parsed document and propagate any damaged index as a processing failure.
use crate::{
    diagnostic::{
        Diagnostic,
        Severity,
    },
    markdown_finding::finding,
    markdown_source::{
        MarkdownError,
        MarkdownSource,
    },
};
/// Import native Markdown node kinds and data readers.
/// What:
///  The same Satteri tree distinguishes a checkbox from an ordinary item,
///  and a real heading from a line starting with an escaped hash.
/// Why:
///  Looking for list markers in raw source would misread nested containers and code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node.type, node.depth, node.checked
/// ```
use satteri_ast::mdast::{
    MdastNodeType as Kind,
    decode_heading_data,
    decode_list_item_data,
};
/// What:
///  Sets of paragraph ids and a map from each title to its first finding.
/// Why:
///  Direct lookup keeps siblings independent of list length and nesting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new Set<number>(), new Map<number, number>()
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// Both shapes share one rule because one title can match both.
pub(super) const RULE: &str = "markdown/no-emphasis-as-heading";
/// CommonMark section 4.2 limits the opening ATX sequence to six hashes.
pub(super) const LAST_LEVEL: u8 = 6;
/// Satteri's ListItemData reserves this value for items without a checkbox.
const ORDINARY_ITEM: u8 = 2;
/// Sentence endings also used to distinguish a warning from a repairable title.
pub(super) const SENTENCE_END: &[char] = &['.', '!', '?', '。', '！', '？', '…'];
/// Colons can be inside or outside the bold delimiters.
pub(super) const COLON: &[char] = &[':', '：'];
/// The italic exception remains the original MD036 punctuation set.
const ITALIC_END: &[char] = &[
    '.', ',', ';', ':', '!', '?', '。', '，', '；', '：', '！', '？',
];

/// Read the checkbox flag that the GFM parser stored on this item.
pub(super) fn ordinary(
    doc: &MarkdownSource,
    item: u32,
) -> bool {
    return decode_list_item_data(doc.data(item)).checked == ORDINARY_ITEM;
}

/// What:
///  Return the prose after a separating dash,
///  or no match for a compound such as `**pre**-release`.
/// Why:
///  Both the detector and the repair must leave word punctuation intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterDash(text: string): string | undefined;
/// ```
pub(super) fn after_dash(text: &str) -> Option<&str> {
    // A typographic dash can touch the adjacent words.
    if let Some(rest) = text.trim_start().strip_prefix(['\u{2013}', '\u{2014}']) {
        return Some(rest);
    }
    // The ASCII separator needs whitespace on both sides.
    let trimmed = text.trim_start();
    if trimmed.len() < text.len() {
        // Try the longer spelling first so the second hyphen never enters the prose.
        for marker in ["--", "-"] {
            if let Some(rest) = trimmed.strip_prefix(marker)
                && rest.starts_with(char::is_whitespace)
            {
                return Some(rest);
            }
        }
    }
    return None;
}

/// What:
///  Mark only the qualifying opening paragraphs in this particular list.
/// Why:
///  A list with one expanded point is still an ordinary list.
///  Nested lists each collect their own siblings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTopics(doc: MarkdownSource, list: number, topics: Set<number>): void;
/// ```
fn note_topics(
    doc: &MarkdownSource,
    list: u32,
    topics: &mut HashSet<u32>,
) -> Result<(), MarkdownError> {
    // Store ids until a second sibling confirms the pattern.
    let mut titles = Vec::new();
    for &item in doc.children(list) {
        // Only consecutive paragraphs provide a separate topic and explanation.
        let &[title, body, ..] = doc.children(item) else {
            continue;
        };
        if !ordinary(doc, item)
            || doc.kind(title) != Kind::Paragraph
            || doc.kind(body) != Kind::Paragraph
        {
            continue;
        }
        if doc.slice(title).trim().contains(['\r', '\n']) {
            continue;
        }
        // Decoded text includes inline code and link labels but excludes Markdown delimiters.
        let text = doc.text_content(title)?;
        let last = text.trim_end_matches([' ', '\t', '"', '\'', '”', '’', ')', ']', '»']);
        if !last.is_empty() && !last.ends_with(SENTENCE_END) {
            titles.push(title);
        }
    }
    // A pair establishes that these titles are siblings.
    if let [_, _, ..] = titles.as_slice() {
        topics.extend(titles);
    }
    return Ok(());
}

/// A line of several bold spans counts once even if the spaces between them are plain.
fn bold_to_line_end(
    doc: &MarkdownSource,
    remaining: &[u32],
) -> bool {
    // Only a bold span opening a line starts this lookahead, so its runs never overlap.
    for &id in remaining {
        match doc.kind(id) {
            Kind::Strong => {}
            Kind::Break => return true,
            Kind::Text => {
                let next = doc.slice(id).trim_start_matches([' ', '\t']);
                if !next.is_empty() {
                    return next.starts_with(['\r', '\n']);
                }
            }
            _ => return false,
        }
    }
    return true;
}

/// What:
///  Check the direct inline children of a paragraph once.
/// Why:
///  A line by itself in a soft-wrapped paragraph is still an all-bold source line.
///  A colon or dash in the middle of a sentence does not introduce a label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkParagraph(doc: MarkdownSource, id: number, severity: Severity, out: Diagnostic[]): void;
/// ```
fn bold_lines(
    doc: &MarkdownSource,
    id: u32,
    severity: Severity,
    out: &mut Vec<Diagnostic>,
) -> Result<(), MarkdownError> {
    // Borrow each child's source only up to its immediate neighbor.
    let children = doc.children(id);
    let mut begins_line = true;
    for (index, &child) in children.iter().enumerate() {
        let kind = doc.kind(child);
        // Nested strong emphasis written as triple stars has an italic outer node.
        let strong = kind == Kind::Strong
            || (kind == Kind::Emphasis
                && matches!(doc.children(child), [inner] if doc.kind(*inner) == Kind::Strong));
        if begins_line && strong {
            let (_, end) = doc.offsets(child);
            let tail = &doc.source[end..doc.offsets(id).1];
            let next = tail.trim_start_matches([' ', '\t']);
            let line_alone = bold_to_line_end(doc, &children[index + 1..]);
            let first = children.first() == Some(&child);
            let label = first
                && (next.starts_with(COLON)
                    || after_dash(tail).is_some()
                    || doc.text_content(child)?.ends_with(COLON));
            if line_alone || label {
                // These cases may be real sentences or warnings. They need a manual alternative too.
                out.push(finding(doc, child, RULE, severity,
                    String::from("A whole line or opening label is bold. Give a topic its own heading and prose. For a sentence or step, keep bold emphasis inside the sentence."),
                    None));
            }
        }
        // Soft breaks can be merged into the preceding text by the parser.
        begins_line = kind == Kind::Break
            || (kind == Kind::Text
                && doc
                    .slice(child)
                    .trim_end_matches([' ', '\t', '>'])
                    .ends_with(['\n', '\r']));
    }
    return Ok(());
}

/// What:
///  Report missing headings and preserve the original italic paragraph check.
/// Why:
///  The current heading changes only at authored headings.
///  A proposed title therefore never becomes the parent of its siblings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collect(doc: MarkdownSource, severity: Severity, out: Diagnostic[]): Map<number, number>;
/// ```
pub(super) fn collect(
    doc: &MarkdownSource,
    severity: Severity,
    out: &mut Vec<Diagnostic>,
) -> Result<HashMap<u32, usize>, MarkdownError> {
    // One output vector, indexed by paragraph only for the optional content fixer.
    let mut positions = HashMap::new();
    let mut topics = HashSet::new();
    let mut depth = 0;
    for &id in doc.visible_nodes() {
        match doc.kind(id) {
            Kind::Heading => depth = decode_heading_data(doc.data(id)).depth,
            Kind::List if depth < LAST_LEVEL => note_topics(doc, id, &mut topics)?,
            Kind::Paragraph if depth < LAST_LEVEL => {
                let start = out.len();
                bold_lines(doc, id, severity, out)?;
                if start == out.len() && topics.contains(&id) {
                    out.push(finding(doc, id, RULE, severity,
                        String::from("These list items each introduce a topic and a paragraph. Give each topic a heading with prose. Keep genuine steps as sentences."),
                        None));
                }
                if start != out.len() {
                    positions.insert(id, start);
                    continue;
                }
                // Italic sentences and italic list items retain the original exceptions.
                if let &[child] = doc.children(id)
                    && doc.kind(child) == Kind::Emphasis
                    && !doc.has_ancestor(id, Kind::ListItem)?
                    && !doc.text_content(child)?.ends_with(ITALIC_END)
                {
                    out.push(finding(
                        doc,
                        id,
                        RULE,
                        severity,
                        String::from("Emphasis used as a heading. Use a real heading instead."),
                        None,
                    ));
                }
            }
            _ => {}
        }
    }
    return Ok(positions);
}

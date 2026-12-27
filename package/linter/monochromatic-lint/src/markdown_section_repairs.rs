//! What:
//!  Promote clear labels together under their original parent.
//! Why:
//!  Undoing only half a list or changing the parent of a later block would change its meaning.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A group owns its full edit. Skip it if any title or boundary is uncertain.
//! ```

/// What:
///  Shared label separators and parsed checkbox state.
/// Why:
///  A fix must recognize the same label as the diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { afterDash, ordinary } from './markdown-section-labels';
/// ```
use super::section_labels::{
    COLON,
    LAST_LEVEL,
    SENTENCE_END,
    after_dash,
    ordinary,
};
/// What:
///  The existing content edit,
///  block-start guard and physical line ending reader.
/// Why:
///  Preserve authored line endings and never lift a marker into a new block by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startsBlockConstruct } from './markdown-block-start';
/// import { newline } from './processors-lines';
/// ```
use crate::{
    diagnostic::Diagnostic,
    edits::{
        Edit,
        Fix,
        FixClass,
    },
    markdown_block_start::starts_block_construct,
    markdown_source::{
        MarkdownError,
        MarkdownSource,
    },
    processors_lines::newline,
};
/// Import Satteri's block data.
/// What:
///  The parsed tree knows which lists carry sequence numbers and how deep the parent heading is.
/// Why:
///  A numbered procedure keeps its order and a heading never jumps a level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node.type, node.ordered, node.depth
/// ```
use satteri_ast::mdast::{
    MdastNodeType as Kind,
    decode_heading_data,
    decode_list_data,
};
/// What:
///  Lookup by paragraph id and count by normalized heading name.
/// Why:
///  Later titles can collide with earlier ones even across separate edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new Map<number, number>(), new Map<string, number>()
/// ```
use std::collections::HashMap;

/// What:
///  A plain heading with its original wording and an optional following sentence.
/// Why:
///  The body stays separate until the whole group can be safely promoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Topic = { title: string, body: string, bold: boolean };
/// ```
struct Topic {
    /// Label without its separator.
    title: String,
    /// Authored text to retain under the heading.
    body: String,
    /// Mixed bullet styles are left for a person.
    bold: bool,
}

/// A body must remain a single line of prose when its container disappears.
fn safe_body(body: &str) -> bool {
    return !body.is_empty()
        && !body.contains(['\r', '\n'])
        && !starts_block_construct(body, 0)
        && body.ends_with(SENTENCE_END);
}

/// What:
///  Read a reported paragraph as a plain title and optional body.
/// Why:
///  Rewriting formatted titles,
///  commands and complete warnings needs a person's judgment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function topic(doc: MarkdownSource, paragraph: number): Topic | undefined;
/// ```
fn topic(
    doc: &MarkdownSource,
    paragraph: u32,
) -> Option<Topic> {
    // The first inline element must own the whole title.
    let &first = doc.children(paragraph).first()?;
    let bold = doc.kind(first) == Kind::Strong;
    let raw = doc.slice(paragraph).trim_end();
    let mut title = raw;
    let mut body = "";
    if bold {
        // Skip nested emphasis, links, escapes and other markup inside the label.
        let &[text] = doc.children(first) else {
            return None;
        };
        if doc.kind(text) != Kind::Text {
            return None;
        }
        let label = doc.slice(text);
        title = label.trim_end_matches(COLON);
        let tail = raw.strip_prefix(doc.slice(first))?;
        let rest = tail.trim_start_matches([' ', '\t']);
        if let Some(after) = rest.strip_prefix(COLON).or(after_dash(tail)) {
            body = after.trim();
        } else if rest.is_empty() || rest.starts_with(['\r', '\n']) || label.ends_with(COLON) {
            body = rest.trim();
        } else {
            return None;
        }
    } else if doc.kind(first) != Kind::Text || doc.children(paragraph).len() != 1 {
        return None;
    }
    // Restrict the heading spelling so Markdown punctuation cannot create a different inline tree.
    if title.is_empty()
        || title.trim() != title
        || !title.starts_with(char::is_alphabetic)
        || !title.chars().all(title_character)
        || (!body.is_empty() && !safe_body(body))
    {
        return None;
    }
    return Some(Topic {
        title: title.to_owned(),
        body: body.to_owned(),
        bold,
    });
}

/// Only plain words,
/// spaces and internal hyphens can become a heading automatically.
fn title_character(c: char) -> bool {
    return c.is_alphanumeric() || c == ' ' || c == '-';
}

/// What:
///  Read every bullet before offering a single replacement for the list.
/// Why:
///  One missed item would make the remaining bullets children of the last promoted heading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bullets(doc: MarkdownSource, list: number, reports: Map<number, number>): Topic[] | undefined;
/// ```
fn bullets(
    doc: &MarkdownSource,
    list: u32,
    reports: &HashMap<u32, usize>,
) -> Option<Vec<Topic>> {
    if decode_list_data(doc.data(list)).ordered {
        return None;
    }
    let mut group: Vec<Topic> = Vec::new();
    for &item in doc.children(list) {
        let blocks = doc.children(item);
        let &first = blocks.first()?;
        if !ordinary(doc, item) || !reports.contains_key(&first) {
            return None;
        }
        let mut entry = topic(doc, first)?;
        if let [_, body] = blocks {
            if !entry.body.is_empty()
                || doc.kind(*body) != Kind::Paragraph
                || reports.contains_key(body)
            {
                return None;
            }
            entry.body = doc.slice(*body).trim().to_owned();
        } else if blocks.len() != 1 {
            return None;
        }
        if !safe_body(&entry.body) {
            return None;
        }
        // Preserve the entire list if its items have different structures.
        if let Some(other) = group.first()
            && other.bold != entry.bold
        {
            return None;
        }
        group.push(entry);
    }
    return Some(group);
}

/// A conventional lowercase fragment key catches headings that differ in case or spacing.
fn key(title: &str) -> String {
    return title
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
}

/// One contiguous set of siblings,
/// attached to its first report as a content fix.
struct Group {
    /// Index of the report that owns this edit.
    report: usize,
    /// Original bytes and replacement prose.
    edit: Edit,
    /// Proposed names to check against both earlier and later headings.
    names: Vec<String>,
}

/// What:
///  Find a run of clear labels at the end of a section.
/// Why:
///  An ordinary concluding paragraph must not become part of the last new section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plan(doc: MarkdownSource, blocks: number[], depth: number, reports: Map<number, number>): Group | undefined;
/// ```
fn plan(
    doc: &MarkdownSource,
    blocks: &[u32],
    depth: u8,
    reports: &HashMap<u32, usize>,
) -> Option<Group> {
    let &last = blocks.last()?;
    let mut first = last;
    let mut topics = Vec::new();
    let report;
    if doc.kind(last) == Kind::List {
        topics = bullets(doc, last, reports)?;
        let &item = doc.children(last).first()?;
        report = *reports.get(doc.children(item).first()?)?;
    } else {
        // Walk backwards so an unmatched body stops the run instead of being captured by it.
        let mut remaining = blocks;
        while let Some((&block, rest)) = remaining.split_last() {
            if doc.kind(block) != Kind::Paragraph {
                break;
            }
            let mut title = block;
            remaining = rest;
            if !reports.contains_key(&block) {
                let Some((&previous, before)) = rest.split_last() else {
                    break;
                };
                if !reports.contains_key(&previous) {
                    break;
                }
                title = previous;
                remaining = before;
            }
            let Some(mut entry) = topic(doc, title) else {
                break;
            };
            if block != title {
                let body = doc.slice(block).trim();
                if !entry.body.is_empty() || !safe_body(body) {
                    break;
                }
                entry.body = body.to_owned();
            }
            first = title;
            topics.push(entry);
        }
        topics.reverse();
        report = *reports.get(&first)?;
    }
    if topics.is_empty() {
        return None;
    }
    // Only root blocks starting at the left margin are moved.
    let start = doc.offsets(first).0;
    if start > 0 && !doc.source[..start].ends_with(['\r', '\n']) {
        return None;
    }
    let end = doc.offsets(last).0 + doc.slice(last).trim_end().len();
    let eol = newline(&doc.source, start);
    if start > 0
        && !doc.source[..start]
            .strip_suffix(eol)?
            .ends_with(['\n', '\r'])
    {
        return None;
    }
    let prefix = "#".repeat(usize::from(depth));
    let gap = eol.repeat(2);
    let mut replacement = String::new();
    let mut names = Vec::new();
    for entry in topics {
        if !replacement.is_empty() {
            replacement.push_str(&gap);
        }
        names.push(key(&entry.title));
        replacement.push_str(&prefix);
        replacement.push(' ');
        replacement.push_str(&entry.title);
        if !entry.body.is_empty() {
            replacement.push_str(&gap);
            replacement.push_str(&entry.body);
        }
    }
    return Some(Group {
        report,
        edit: Edit {
            start,
            end,
            replacement,
        },
        names,
    });
}

/// What:
///  Partition root blocks by the authored headings and reject conflicting edits as a unit.
/// Why:
///  A generated sibling must not become the parent of an existing deeper heading.
///  A section without a parent has no known heading depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attachRepairs(doc: MarkdownSource, reports: Map<number, number>, findings: Diagnostic[]): void;
/// ```
pub(super) fn attach_repairs(
    doc: &MarkdownSource,
    reports: &HashMap<u32, usize>,
    findings: &mut [Diagnostic],
) -> Result<(), MarkdownError> {
    let mut names = HashMap::new();
    let mut groups = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let Some(&root) = doc.visible_nodes().first() else {
        return Ok(());
    };
    let blocks = doc.children(root);
    for (index, &id) in blocks.iter().enumerate() {
        if doc.kind(id) != Kind::Heading {
            continue;
        }
        let level = decode_heading_data(doc.data(id)).depth;
        *names.entry(key(&doc.text_content(id)?)).or_insert(0) += 1;
        if depth > 0
            && depth < LAST_LEVEL
            && level <= depth + 1
            && let Some(group) = plan(doc, &blocks[start..index], depth + 1, reports)
        {
            groups.push(group);
        }
        start = index + 1;
        depth = level;
    }
    if depth > 0
        && depth < LAST_LEVEL
        && let Some(group) = plan(doc, &blocks[start..], depth + 1, reports)
    {
        groups.push(group);
    }
    for group in &groups {
        for name in &group.names {
            *names.entry(name.clone()).or_insert(0) += 1;
        }
    }
    // A duplicate anywhere in the document leaves this group intact.
    'groups: for group in groups {
        for name in &group.names {
            if names[name] != 1 {
                continue 'groups;
            }
        }
        findings[group.report].fix = Some(Fix {
            class: FixClass::Content,
            edits: vec![group.edit],
        });
    }
    return Ok(());
}

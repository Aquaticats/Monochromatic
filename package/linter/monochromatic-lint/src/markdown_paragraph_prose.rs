//! What:
//!  One paragraph's inline nodes,
//!  folded once into the byte ranges its words stand in.
//! Why:
//!  The break-point answer asks which text node holds one byte,
//!  and whether the rest of a line holds a character a reader reads as words.
//!  Asking the tree for either question walks the paragraph's whole subtree,
//!  once for every pair of lines,
//!  so a paragraph holding an inline node in every line costs the square of its length,
//!  which one fold avoids
//!  (`AGENTS.md` rule RG2 asks for one linear pass over unbounded input).
//!  One fold answers both questions,
//!  and each answer finds the run it starts at by binary search,
//!  so no answer depends on the answer before it
//!  and the paragraph is read once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ProseRun = { node: number; start: number; end: number; text: boolean; prose: boolean };
//! class ParagraphProse { runs: ProseRun[] }
//! ```

/// Import the parse the fold reads and the failure a cycle in it reports.
use crate::markdown_source::{
    MarkdownError,
    MarkdownSource,
};
/// Import the node kinds the fold classifies.
use satteri_ast::mdast::MdastNodeType;
/// Import the sorted set of element names a paragraph closes.
use std::collections::BTreeSet;

/// What:
///  The elements the HTML standard calls void,
///  which have a start tag and no end tag at all.
/// Why:
///  A void element closes nothing,
///  so a start tag of one leaves the words after it outside every element;
///  the list is the standard's own,
///  copied from <https://html.spec.whatwg.org/multipage/syntax.html#void-elements> on 2026-11-29,
///  and not remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VOID_ELEMENTS = ['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input',
///   'link', 'meta', 'source', 'track', 'wbr'];
/// ```
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

/// What:
///  The element name a tag spells after its `<` or its `</`.
/// Why:
///  `Option<T>` and `<3` are text a reader reads,
///  so a name that does not begin with a letter names no element,
///  and the name is compared in lower case because HTML tag names are case-insensitive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementName(rest: string): string | undefined;
/// ```
fn element_name(rest: &str) -> Option<String> {
    // A tag name begins with a letter, so `<3` and `<=` are text a reader reads.
    let bytes: &[u8] = rest.as_bytes();
    let starts_with_letter: bool = match bytes.first() {
        Some(byte) => byte.is_ascii_alphabetic(),
        None => false,
    };
    if !starts_with_letter {
        return None;
    }
    // A name runs to the first byte that is no letter, digit or hyphen, which whitespace, `/` and `>` are.
    let end: usize = rest.find(is_tag_name_end).unwrap_or(rest.len());
    // `find` answered a character boundary of this same string, so the slice is exact.
    let written: &str = &rest[..end];
    if written.is_empty() {
        return None;
    }
    // `to_ascii_lowercase` copies rather than borrowing, because the caller keeps the name past this slice.
    return Some(written.to_ascii_lowercase());
}

/// What:
///  The element name a start tag opens,
///  or nothing where the span is no start tag.
/// Why:
///  A start tag has the shape `<name`,
///  a comment,
///  a declaration and a processing instruction do not,
///  and a self-closing tag closes itself where it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTagName(tag: string): string | undefined;
/// ```
fn start_tag_name(tag: &str) -> Option<String> {
    // `?` hands a span that does not start a tag to the caller at once.
    let after: &str = tag.strip_prefix('<')?;
    // `trim_end().ends_with` reads the tag's own closing bytes past any trailing space the parser kept.
    if after.trim_end().ends_with("/>") {
        return None;
    }
    return element_name(after);
}

/// What:
///  The element name an end tag closes,
///  or nothing where the span is no end tag.
/// Why:
///  An end tag is the only thing that leaves an element the fold entered,
///  and it names the element it leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTagName(tag: string): string | undefined;
/// ```
fn end_tag_name(tag: &str) -> Option<String> {
    // `?` hands a span that does not start an end tag to the caller at once.
    let after: &str = tag.strip_prefix("</")?;
    return element_name(after);
}

/// What:
///  Whether one text node holds a letter,
///  which is what makes it words a reader reads rather than a mark on the line.
/// Why:
///  A footnote marker such as `<sup>1</sup>` holds a digit and no letter,
///  and a reader reads it as a mark on the sentence and not as a word of it,
///  where `<b>Ctrl C copies it</b>` holds letters and a reader reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsALetter(text: string): boolean;
/// ```
fn holds_a_letter(text: &str) -> bool {
    for character in text.chars() {
        if character.is_alphabetic() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether one text node stands inside a link,
///  whose own text a reader reads when it holds a word and reads as a mark when it does not.
/// Why:
///  `[the docs.](/x/y)` carries the words a reader reads,
///  where the `1` of `[1](https://x/y)` marks the line and no reader reads it as a word;
///  a parent-index cycle is a defect this crate reports elsewhere,
///  so this answer stays "no link" rather than failing the fold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insideALink(context: MarkdownSource, id: number): boolean;
/// ```
fn inside_a_link(
    context: &MarkdownSource,
    id: u32,
) -> bool {
    // A parent-index cycle is a defect this crate reports elsewhere, so this answer stays "no link".
    let Ok(chain) = context.ancestors(id) else {
        return false;
    };
    for ancestor in &chain {
        let kind: MdastNodeType = context.kind(*ancestor);
        if kind == MdastNodeType::Link || kind == MdastNodeType::LinkReference {
            return true;
        }
    }
    return false;
}

/// What:
///  One inline node of a paragraph,
///  as the byte range it writes and what a reader reads there.
/// Why:
///  A break point can stand only in a text node's bytes,
///  and only a run outside an inline element's tags holds words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProseRun = { node: number; start: number; end: number; text: boolean; prose: boolean };
/// ```
struct ProseRun {
    /// The node's own identity,
    ///  which the break-point answer needs for its own text and ancestors.
    node: u32,
    /// First byte of the node's source.
    start: usize,
    /// First byte past the node's source.
    end: usize,
    /// Whether a break point can stand in these bytes,
    ///  which only a text node allows.
    text: bool,
    /// Whether these bytes are words a reader reads,
    ///  which a marker an inline element carries is not.
    prose: bool,
}

/// What:
///  A paragraph's prose runs,
///  in source order.
/// Why:
///  Every question the break-point rule asks is answered from these runs,
///  and each answer locates its first run with a binary search over them,
///  so a question asked twice,
///  or asked about an earlier byte than the question before it,
///  reads the same answer as the first time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ParagraphProse { runs: ProseRun[] }
/// ```
pub(crate) struct ParagraphProse {
    /// Every text and inline-code node of the paragraph,
    ///  in source order.
    runs: Vec<ProseRun>,
}

/// What:
///  Fold one paragraph and answer the questions the break-point rule asks of it.
/// Why:
///  One fold serves every pair of the paragraph's lines,
///  and the answers read the tree the parse gave.
impl ParagraphProse {
    /// What:
    ///  Fold one paragraph's inline nodes into its prose runs.
    /// Why:
    ///  One walk of the paragraph's own subtree answers every pair of its lines,
    ///  where a walk for each pair cost the square of its length.
    ///  `Err` reports a child-index cycle,
    ///  which is a defect in this crate and not a property of the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function build(context: MarkdownSource, paragraph: number): ParagraphProse;
    /// ```
    pub(crate) fn new(
        context: &MarkdownSource,
        paragraph: u32,
    ) -> Result<ParagraphProse, MarkdownError> {
        let ids: Vec<u32> = context.subtree(paragraph)?;
        // The element names this paragraph closes, so a start tag no end tag answers opens nothing.
        let mut closed: BTreeSet<String> = BTreeSet::<String>::new();
        for id in &ids {
            if context.kind(*id) != MdastNodeType::Html {
                continue;
            }
            let tag: &str = context.slice(*id);
            if let Some(name) = end_tag_name(tag) {
                closed.insert(name);
            }
        }
        // Owned list of the runs, one per text or inline-code node, in source order.
        let mut runs: Vec<ProseRun> = Vec::<ProseRun>::new();
        // The element names this walk entered and has not left, innermost last.
        let mut open: Vec<String> = Vec::<String>::new();
        for id in &ids {
            #[cfg(test)]
            crate::counted_work::note_folded_node();
            let (start, end): (usize, usize) = context.offsets(*id);
            match context.kind(*id) {
                MdastNodeType::Html => {
                    let tag: &str = context.slice(*id);
                    if let Some(name) = start_tag_name(tag) {
                        // A void element and a tag this paragraph never closes leave the words after them outside.
                        if !VOID_ELEMENTS.contains(&name.as_str()) && closed.contains(&name) {
                            open.push(name);
                        }
                        continue;
                    }
                    // The innermost element of that name is the one this end tag leaves, with any it holds.
                    if let Some(closing) = end_tag_name(tag) {
                        // The innermost element of that name is the one this end tag leaves, with any it holds.
                        let mut at: Option<usize> = None;
                        for index in (0..open.len()).rev() {
                            if open[index] == closing {
                                at = Some(index);
                                break;
                            }
                        }
                        if let Some(index) = at {
                            open.truncate(index);
                        }
                    }
                }
                MdastNodeType::Text => {
                    // A mark stands in an element's tags or in a link,
                    //  and a reader reads it as a mark unless it holds a letter.
                    let marked: bool = !open.is_empty() || inside_a_link(context, *id);
                    let prose: bool = !marked || holds_a_letter(context.slice(*id));
                    runs.push(ProseRun {
                        node: *id,
                        start,
                        end,
                        text: true,
                        prose,
                    });
                }
                // A code span's words are prose a break point never stands in:
                //  the rule reads break points from text nodes alone.
                MdastNodeType::InlineCode => runs.push(ProseRun {
                    node: *id,
                    start,
                    end,
                    text: false,
                    prose: true,
                }),
                _ => {}
            }
        }
        return Ok(ParagraphProse {
            runs,
        });
    }

    /// What:
    ///  The first run whose bytes end after `offset`.
    /// Why:
    ///  Runs stand in source order and never overlap,
    ///  so a binary search finds the run covering an offset without reading the runs before it,
    ///  which is what lets a question about an earlier byte than the last one answer correctly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function firstEndingAfter(offset: number): number;
    /// ```
    fn first_ending_after(
        &self,
        offset: usize,
    ) -> usize {
        let mut low: usize = 0;
        let mut high: usize = self.runs.len();
        while low < high {
            let middle: usize = low + (high - low) / 2;
            #[cfg(test)]
            crate::counted_work::note_searched_run();
            let Some(run) = self.runs.get(middle) else {
                return low;
            };
            if run.end > offset {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        return low;
    }

    /// What:
    ///  The text node whose bytes hold `at`,
    ///  when one of the runs covers it.
    /// Why:
    ///  Only a text node's bytes can hold a break point,
    ///  so a position inside an inline code span or between two nodes holds none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function textAt(at: number): number | undefined;
    /// ```
    pub(crate) fn text_at(
        &self,
        at: usize,
    ) -> Option<u32> {
        let run: &ProseRun = self.runs.get(self.first_ending_after(at))?;
        // A run that starts after the offset leaves it in the spacing between two nodes.
        if !run.text || run.start > at {
            return None;
        }
        return Some(run.node);
    }

    /// What:
    ///  Whether any word stands in the bytes between `from` and `to`.
    /// Why:
    ///  A line whose break point is followed only by markup,
    ///  such as a footnote reference or a marker an inline element carries,
    ///  still ends at that break point,
    ///  because no reader reads a word after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function carriesProse(from: number, to: number): boolean;
    /// ```
    pub(crate) fn carries_prose(
        &self,
        context: &MarkdownSource,
        from: usize,
        to: usize,
    ) -> bool {
        let mut index: usize = self.first_ending_after(from);
        while let Some(run) = self.runs.get(index) {
            #[cfg(test)]
            crate::counted_work::note_asked_run();
            if run.start >= to {
                return false;
            }
            if run.prose {
                // Only the bytes the question names decide,
                //  so a run that began before `from` answers for its tail alone.
                let low: usize = from.max(run.start);
                let high: usize = to.min(run.end);
                let text: &str = context.slice(run.node);
                if !text[low - run.start..high - run.start]
                    .trim_matches([' ', '\t'])
                    .is_empty()
                {
                    return true;
                }
            }
            index += 1;
        }
        return false;
    }

    /// What:
    ///  The last byte in `from..to` that holds a break-point character of a text node,
    ///  or nothing where the prose of that stretch holds none.
    /// Why:
    ///  A sentence ends in the prose a reader reads,
    ///  so a `.` inside a footnote label or a tag's attribute is no sentence end
    ///  and must not mask the one before it;
    ///  a break point inside a code span is no break point of this rule at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function lastBreakPoint(from: number, to: number, breaks: (c: string) => boolean): number | undefined;
    /// ```
    pub(crate) fn last_break_point(
        &self,
        context: &MarkdownSource,
        from: usize,
        to: usize,
        breaks: fn(char) -> bool,
    ) -> Option<usize> {
        // `Option<usize>` is `Some(byte)` for the last break point seen so far, like `number | undefined`.
        let mut found: Option<usize> = None;
        let mut index: usize = self.first_ending_after(from);
        while let Some(run) = self.runs.get(index) {
            if run.start >= to {
                return found;
            }
            if run.text {
                let low: usize = from.max(run.start) - run.start;
                let high: usize = to.min(run.end) - run.start;
                let text: &str = context.slice(run.node);
                for (offset, character) in text[low..high].char_indices() {
                    if breaks(character) {
                        found = Some(run.start + low + offset);
                    }
                }
            }
            index += 1;
        }
        return found;
    }
}

/// What:
///  Whether this character ends an element name in a start or end tag.
/// Why:
///  A tag name runs to the first character that is no letter,
///  digit or hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTagNameEnd(character: string): boolean { return !(/[a-z0-9-]/i.test(character)); }
/// ```
fn is_tag_name_end(character: char) -> bool {
    return !(character.is_ascii_alphanumeric() || character == '-');
}

/// The fold's own controls are test-only.
#[cfg(test)]
#[path = "markdown_paragraph_prose_tests.rs"]
mod tests;

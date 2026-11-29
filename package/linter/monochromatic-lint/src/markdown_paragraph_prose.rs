//! What:
//!  One paragraph's inline nodes,
//!  folded once into the byte ranges its words stand in.
//! Why:
//!  The break-point answer asks which text node holds one byte,
//!  and whether the rest of a line holds a character a reader reads as words;
//!  asking the tree for either for every pair of lines,
//!  walks the paragraph's whole subtree for every pair,
//!  so a paragraph's cost grows with the square of its length
//!  (`AGENTS.md` rule RG2 asks for one linear pass over unbounded input).
//!  One fold answers both questions,
//!  and a cursor that only moves forward keeps the work per line to the nodes that line touches,
//!  so the paragraph is read once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ProseRun = { node: number; start: number; end: number; text: boolean; prose: boolean };
//! class ParagraphProse { runs: ProseRun[]; cursor: number }
//! ```

/// Import the parse the fold reads and the failure a cycle in it reports.
use crate::markdown_source::{
    MarkdownError,
    MarkdownSource,
};
/// Import the node kinds the fold classifies.
use satteri_ast::mdast::MdastNodeType;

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
    ///  which the content of an inline element's tags is not.
    prose: bool,
}

/// What:
///  A paragraph's prose runs,
///  in source order,
///  with the position of the first run a question can still reach.
/// Why:
///  The questions ascend:
///  each pair of lines starts after the pair before it,
///  so one cursor answers them all and no node is read twice,
///  which is what keeps a paragraph's cost linear in its own bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ParagraphProse { runs: ProseRun[]; cursor: number }
/// ```
pub(crate) struct ParagraphProse {
    /// Every text and inline-code node of the paragraph,
    ///  in source order.
    runs: Vec<ProseRun>,
    /// The first run whose bytes end after the last offset a question asked about.
    cursor: usize,
}

/// What:
///  Whether one inline tag opens an element,
///  which is a start tag,
///  so its words are prose only to the element that reads them.
/// Why:
///  The fold keeps no element stack of its own:
///  an inline element opens with a start tag and closes with an end tag,
///  and every other inline tag (a comment,
///  a declaration,
///  a processing instruction) opens nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensElement(tag: string): boolean;
/// ```
fn opens_element(tag: &str) -> bool {
    let bytes: &[u8] = tag.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'<' || bytes[1] == b'/' {
        return false;
    }
    // A self-closing tag opens nothing, so the next text stands outside it.
    if tag.trim_end().ends_with("/>") {
        return false;
    }
    return bytes[1].is_ascii_alphabetic();
}

/// What:
///  Whether one inline tag closes an element.
/// Why:
///  An end tag is the only thing that leaves an element the fold entered,
///  and a closing tag with no start tag leaves nothing to leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closesElement(tag: string): boolean;
/// ```
fn closes_element(tag: &str) -> bool {
    return tag.starts_with("</");
}

/// What:
///  Fold one paragraph and answer the two questions the break-point rule asks of it.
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
        let mut runs: Vec<ProseRun> = Vec::<ProseRun>::new();
        // Zero is outside every element; a start tag enters one and an end tag leaves one.
        let mut depth: usize = 0;
        for id in context.subtree(paragraph)? {
            #[cfg(test)]
            crate::counted_work::note_folded_node();
            let (start, end): (usize, usize) = context.offsets(id);
            let prose: bool = depth == 0;
            match context.kind(id) {
                MdastNodeType::Html => {
                    let tag: &str = context.slice(id);
                    if opens_element(tag) {
                        depth += 1;
                    } else if closes_element(tag) {
                        // A closing tag with no start tag leaves nothing, and an empty depth is the root's own level.
                        depth = depth.saturating_sub(1);
                    }
                }
                MdastNodeType::Text => runs.push(ProseRun {
                    node: id,
                    start,
                    end,
                    text: true,
                    prose,
                }),
                // A code span's words are prose a break point never stands in:
                //  the rule reads break points from text nodes alone.
                MdastNodeType::InlineCode => runs.push(ProseRun {
                    node: id,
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
            cursor: 0,
        });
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
        &mut self,
        at: usize,
    ) -> Option<u32> {
        self.advance_to(at);
        let run: &ProseRun = self.runs.get(self.cursor)?;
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
    ///  such as a footnote reference or an inline tag and the words inside it,
    ///  still ends at that break point,
    ///  because no reader reads a word after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function carriesProse(from: number, to: number): boolean;
    /// ```
    pub(crate) fn carries_prose(
        &mut self,
        context: &MarkdownSource,
        from: usize,
        to: usize,
    ) -> bool {
        self.advance_to(from);
        let mut index: usize = self.cursor;
        while let Some(run) = self.runs.get(index) {
            #[cfg(test)]
            crate::counted_work::note_asked_run();
            if run.start >= to {
                return false;
            }
            if run.prose {
                // Only the bytes the question names decide, so a run that began before `from` answers for its tail alone.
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
    ///  Move the cursor past every run that ends at or before `offset`.
    /// Why:
    ///  Every question asks about a later byte than the one before it,
    ///  so a run this walk passes can answer no later question,
    ///  and the paragraph is read once instead of once for each pair of lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function advanceTo(offset: number): void;
    /// ```
    fn advance_to(
        &mut self,
        offset: usize,
    ) {
        while let Some(run) = self.runs.get(self.cursor) {
            if run.end > offset {
                return;
            }
            self.cursor += 1;
        }
    }
}

/// The fold's own controls are test-only.
#[cfg(test)]
#[path = "markdown_paragraph_prose_tests.rs"]
mod tests;

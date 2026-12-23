//! What:
//!  Decide whether every authored line of a paragraph is certainly prose before any line break is set.
//! Why:
//!  The Markdown parser reads syntax of other programs,
//!  such as containers,
//!  admonitions,
//!  formulas,
//!  templates and other tools' front matter,
//!  as paragraph text.
//!  A break inside those bytes changes what that program reads,
//!  so only a line that starts with a word or parsed Markdown inline syntax is prose for certain,
//!  and one uncertain line makes its whole paragraph uncertain,
//!  because its other lines can be the body of that syntax.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Read a paragraph's lines and answer whether all of them start as prose.
//! ```

/// Import the paragraph line-ending reader so CR, LF and CRLF stay one ending.
use crate::markdown_prose_context::line_ending;
/// Import the parsed document that owns the subtree and exact source bytes.
use crate::markdown_source::MarkdownSource;
/// Import the node kinds that name prose inline syntax or other syntax.
use satteri_ast::mdast::MdastNodeType;

/// What:
///  Whether a Markdown inline node kind starts prose a reader reads.
/// Why:
///  A line can open with markup a parser recognized,
///  such as emphasis,
///  a code span or an HTML tag,
///  and that line is still prose for certain;
///  math and MDX node kinds use another syntax and stay uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedInlineKind(kind: MdastNodeType): boolean;
/// ```
fn allowed_inline_kind(kind: MdastNodeType) -> bool {
    return matches!(
        kind,
        MdastNodeType::Strong
            | MdastNodeType::Emphasis
            | MdastNodeType::Delete
            | MdastNodeType::InlineCode
            | MdastNodeType::Link
            | MdastNodeType::LinkReference
            | MdastNodeType::Image
            | MdastNodeType::ImageReference
            | MdastNodeType::Html
            | MdastNodeType::FootnoteReference
    );
}

/// What:
///  Whether an HTML node that opens a line is ordinary inline HTML rather than other program syntax.
/// Why:
///  A tag such as `<b>` is Markdown inline HTML,
///  while a brace expression or a processing instruction belongs to another program;
///  allowing only a normal tag or an HTML comment keeps those lines uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function htmlStartsProse(slice: string): boolean;
/// ```
fn html_starts_prose(slice: &str) -> bool {
    // A brace in a tag is a JSX expression and belongs to MDX, not ordinary HTML.
    if slice.contains(['{', '}']) {
        return false;
    }
    // `?` and `%` start processing instructions and templates, which other programs read.
    let Some(rest) = slice.strip_prefix('<') else {
        return false;
    };
    if rest.starts_with("!--") {
        return true;
    }
    // A normal start or end tag begins with an HTML element name after an optional slash.
    let name: &str = rest.strip_prefix('/').unwrap_or(rest);
    let Some(first) = name.chars().next() else {
        return false;
    };
    return first.is_ascii_alphabetic();
}

/// What:
///  Whether a line's first visible character is ordinary prose punctuation or a word character.
/// Why:
///  A letter,
///  a digit,
///  non-ASCII text such as an emoji or a curly quote,
///  or sentence punctuation such as an opening parenthesis marks a line as prose;
///  ASCII symbols that open another program's syntax,
///  such as `:` in a container marker or `{` in a template,
///  stay uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proseFirstCharacter(character: string): boolean;
/// ```
fn prose_first_character(character: char) -> bool {
    // A non-ASCII character such as an emoji or a curly quote is prose text, not an ASCII marker.
    if !character.is_ascii() {
        return !character.is_whitespace() && !character.is_control();
    }
    return character.is_alphanumeric()
        || matches!(
            character,
            '(' | ')' | '[' | ']' | '"' | '\''
        );
}

/// What:
///  A paragraph whose every written line starts as certain prose,
///  with the byte offsets of its parsed inline syntax openers.
/// Why:
///  The same parsed tree answers whether an existing line and the tail a planned break would
///  leave on a new line begin with prose,
///  so the rule checks both ends of every break against one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CertainParagraph = { inlineStarts: number[] };
/// ```
pub(crate) struct CertainParagraph {
    /// Byte offsets where a parsed inline node opens,
    ///  in source order because the subtree walk is preorder.
    inline_starts: Vec<usize>,
}

/// What:
///  Read one paragraph's lines and retain its inline syntax starts when every line is certainly prose.
/// Why:
///  Returning nothing tells the caller to leave the whole paragraph alone,
///  because a line that is not certainly prose can open syntax whose body is the other lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function certainParagraph(context: MarkdownSource, paragraph: number): CertainParagraph | undefined;
/// ```
pub(crate) fn certain_paragraph(
    context: &MarkdownSource,
    paragraph: u32,
) -> Option<CertainParagraph> {
    // A child-index cycle is a document defect reported elsewhere; no break is safe without the tree.
    let Ok(ids) = context.subtree(paragraph) else {
        return None;
    };
    let mut inline_starts: Vec<usize> = Vec::new();
    for id in ids {
        let kind: MdastNodeType = context.kind(id);
        if !allowed_inline_kind(kind) {
            continue;
        }
        if kind == MdastNodeType::Html && !html_starts_prose(context.slice(id)) {
            continue;
        }
        // Byte offsets are the original UTF-8 positions every line comparison uses.
        inline_starts.push(context.offsets(id).0);
    }
    let (start, end): (usize, usize) = context.offsets(paragraph);
    let source: &str = context.source.as_str();
    // Walk the authored bytes from the paragraph's first line to its last byte.
    let mut line_start: usize = start;
    while line_start < end {
        // A CRLF pair or a bare CR is one line ending, and a paragraph tail has none.
        let (line_end, ending_length): (usize, usize) =
            match line_ending(source, line_start, end) {
                Some((ending, length)) => (ending, length),
                None => (end, 0),
            };
        let line: &str = &source[line_start..line_end];
        // Horizontal spacing is layout; strip it before looking for the line's first content byte.
        let after_spaces: &str = line.trim_start_matches([' ', '\t']);
        let mut offset: usize = line.len() - after_spaces.len();
        let mut content: &str = after_spaces;
        // A paragraph inside a quotation repeats its `>` marker on raw continuation lines.
        loop {
            let Some(after_marker) = content.strip_prefix('>') else {
                break;
            };
            let after_marker_spaces: &str = after_marker.trim_start_matches([' ', '\t']);
            offset += 1 + (after_marker.len() - after_marker_spaces.len());
            content = after_marker_spaces;
        }
        let Some(first) = content.chars().next() else {
            return None;
        };
        // A line opened by parsed inline markup is prose even when its first byte is punctuation.
        let absolute: usize = line_start + offset;
        let parsed_inline: bool = inline_starts.binary_search(&absolute).is_ok();
        if !prose_first_character(first) && !parsed_inline {
            return None;
        }
        if ending_length == 0 {
            break;
        }
        line_start = line_end + ending_length;
    }
    return Some(CertainParagraph {
        inline_starts,
    });
}

/// What:
///  Whether the text after one planned break begins a line that is certainly prose.
/// Why:
///  A break after punctuation can move a container marker or template tag that sat mid-sentence
///  to column zero;
///  the new line must start with a word,
///  sentence punctuation or an inline node the parser placed there.
impl CertainParagraph {
    /// What:
    ///  Check the byte after a break's separator against this paragraph's inline starts.
    /// Why:
    ///  The parser's inline starts answer the tail question without re-reading the whole paragraph.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function tailStartsProse(context: MarkdownSource, at: number, separator: number, paragraphEnd: number): boolean;
    /// ```
    pub(crate) fn tail_starts_prose(
        &self,
        context: &MarkdownSource,
        at: usize,
        separator: usize,
        paragraph_end: usize,
    ) -> bool {
        let source: &str = context.source.as_str();
        let mut offset: usize = at + separator;
        // Containers and projected comments consume only their original separator,
        //  so any remaining horizontal spacing is skipped before reading the line's first byte.
        while offset < paragraph_end
            && matches!(source.as_bytes().get(offset), Some(b' ' | b'\t'))
        {
            offset += 1;
        }
        if offset >= paragraph_end {
            return false;
        }
        let Some(first) = source[offset..paragraph_end].chars().next() else {
            return false;
        };
        if prose_first_character(first) || first == '#' {
            return true;
        }
        return self.inline_starts.binary_search(&offset).is_ok();
    }
}

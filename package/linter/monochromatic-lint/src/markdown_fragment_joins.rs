//! What:
//!  The guards that decide whether two lines of a paragraph can be joined,
//!  and the join range one pair of lines takes.
//! Why:
//!  The class of a break at no boundary carries a join as its `--fix-content` repair,
//!  and this module answers that question with every guard the rule already owns:
//!  no join after a fragment ending at a break point,
//!  no join across a hard break,
//!  no join before a block marker,
//!  and no joined line past the host line's bound.
//!  Plain `--fix` of the semantic break rule no longer joins any line,
//!  because the project decided the format task joins no line
//!  (decision 7 of `doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Answer the join range two adjacent lines may take, or nothing when a guard declines.
//! ```

/// Import the block-start guard,
///  so a join never moves a line whose text opens a block into the middle of prose.
use crate::markdown_block_start::starts_block_construct;
/// Import the rule's own break-point ending test,
///  so a fragment the rule wants to end a line stays where it is.
use crate::markdown_break_points::ends_at_break_point;
/// Import the paragraph's folded inline nodes,
///  which answer the break-point question once per paragraph.
use crate::markdown_paragraph_prose::ParagraphProse;
/// Import the column the host shows before a line's words,
///  which a joined line is measured with.
use crate::markdown_prose_context::line_column;
/// Import the paragraph line-ending lookup every fragment starts from.
use crate::markdown_prose_context::line_ending;
/// Import the parsed document that answers where the rule's own break lands.
use crate::markdown_source::MarkdownSource;

/// What:
///  The most characters a joined line may hold,
///  counted as the host file writes that line:
///  the widest prefix the host writes before the lines of this source,
///  the indent the fix writes,
///  and the joined text itself.
/// Why:
///  `AGENTS.md` rule MD1 asks for lines under this length;
///  the rule itself holds no limit,
///  so this bounds what one join may add and nothing else,
///  and it has to be the length a reader of the host file counts,
///  marker and host indent included,
///  or the rule would write the line it means to keep short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JOINED_LINE_LIMIT = 120;
/// ```
/// The host-width control of the built invocation reads it,
/// so it is `pub(crate)`.
pub(crate) const JOINED_LINE_LIMIT: usize = 120;

/// The trailing spaces at which Markdown reads a hard break,
///  which a join would delete.
const HARD_BREAK_SPACES: usize = 2;

/// What:
///  The byte range one join replaces with a single space.
/// Why:
///  The range holds the fragment's trailing spacing,
///  its line ending and the next line's indentation,
///  and nothing a reader sees as a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FragmentJoin = { start: number; end: number };
/// ```
pub(crate) struct FragmentJoin {
    /// First byte of the line ending and indentation the join removes.
    pub start: usize,
    /// First byte of the following line's text.
    pub end: usize,
}

/// What:
///  Whether the line at `from` ends with a break Markdown reads as anything but a space.
/// Why:
///  A hard break and a blank line are the author's own line structure;
///  a join would delete what they said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsOwnBreak(source: string, from: number, ending: number): boolean;
/// ```
fn holds_own_break(
    source: &str,
    from: usize,
    ending: usize,
) -> bool {
    let written: &str = &source[from..ending];
    let trimmed: &str = written.trim_end_matches([' ', '\t']);
    if trimmed.is_empty() {
        return true;
    }
    // Two trailing spaces and a trailing backslash are both hard breaks, and the spacing before either.
    return written.len() - trimmed.len() >= HARD_BREAK_SPACES || trimmed.ends_with('\\');
}

/// What:
///  A join the shipped guards allow,
///  with the width of the line it writes and the text it takes from the following line.
/// Why:
///  The class of a break at no boundary applies the join and counts the width several joins in one
///  pass together,
///  so both measurements travel beside the range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuardedJoin = { join: FragmentJoin; width: number; following: number };
/// ```
pub(crate) struct GuardedJoin {
    /// The byte range a join of these two lines replaces with one space.
    pub join: FragmentJoin,
    /// The joined line's width as the host file writes it,
    ///  which a caller that joins several lines in one pass counts on from.
    pub width: usize,
    /// The width the following line's own text adds,
    ///  without the space the join writes before it.
    pub following: usize,
}

/// What:
///  One fragment's join under every guard the two lines themselves answer for.
/// Why:
///  The class of a break at no boundary asks whether a join can repair two lines:
///  no join after a fragment ending at a break point,
///  no join across a hard break,
///  no join before a block marker,
///  and no joined line past the host line's bound.
///  Every declining reason is a token the rule owns:
///  a fragment the rule would break again,
///  a line ending the author marked,
///  a following line that opens a block,
///  and a joined line the host file would show over the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinOfferedByGuards(context, prose, paragraph, paragraphEnd, fragment): GuardedJoin | undefined;
/// ```
pub(crate) fn join_offered_by_guards(
    context: &MarkdownSource,
    prose: &ParagraphProse,
    paragraph: u32,
    paragraph_end: usize,
    fragment: usize,
) -> Option<GuardedJoin> {
    let source: &str = context.source.as_str();
    if fragment >= paragraph_end {
        return None;
    }
    let (ending, ending_length): (usize, usize) = line_ending(source, fragment, paragraph_end)?;
    if holds_own_break(source, fragment, ending) {
        return None;
    }
    // The fragment's last visible byte is where the join starts removing bytes.
    let written: &str = source[fragment..ending].trim_end_matches([' ', '\t']);
    let start: usize = fragment + written.len();
    // The same fragment without its own leading spacing, which is the text the rule reads.
    let text: &str = written.trim_start_matches([' ', '\t']);
    // The text's own byte range, which the rule's answer is measured against.
    let text_from: usize = fragment + (written.len() - text.len());
    let text_to: usize = fragment + written.len();
    // A fragment the rule's own break lands at is where that break wants the line to end,
    //  so joining it would have the rule break the line again on the next pass;
    //  the parsed tree, not a run of delimiters that look like closers, answers whether it does.
    //  A lexical answer here was measured wrong on this tree: 290 of the lines whose last character is
    //  a break point sit inside a code span, where no text node holds that character and the rule
    //  breaks nothing, so the tree is asked even where the character looks decisive.
    if ends_at_break_point(context, prose, text_from, text_to) {
        return None;
    }
    let next: usize = ending + ending_length;
    if next >= paragraph_end {
        return None;
    }
    let rest: &str = &source[next..paragraph_end];
    let indentation: usize = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    let text_start: usize = next + indentation;
    if text_start >= paragraph_end {
        return None;
    }
    // A following line that opens a quote, a list item, a fence or any other block
    // carries a marker a whitespace-only fix may not delete.
    if starts_block_construct(source, text_start) {
        return None;
    }
    let following_end: usize = match line_ending(source, text_start, paragraph_end) {
        Some((index, _)) => index.min(paragraph_end),
        None => paragraph_end,
    };
    let following: &str = source[text_start..following_end].trim_end_matches([' ', '\t']);
    // The joined line keeps the line the fragment stands on, so it begins where that line's words begin:
    //  the host prefix is a doc comment's marker and the line's own indent is its own.
    let following_width: usize = following.chars().count();
    let width: usize = context.host_prefix_chars
        + line_column(context, paragraph, text_from)
        + text.chars().count()
        + 1
        + following_width;
    if width >= JOINED_LINE_LIMIT {
        return None;
    }
    return Some(GuardedJoin {
        join: FragmentJoin {
            start,
            end: text_start,
        },
        width,
        following: following_width,
    });
}

/// Fragment-join controls are test-only.
#[cfg(test)]
#[path = "markdown_fragment_joins_tests.rs"]
mod tests;

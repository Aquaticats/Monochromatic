//! What:
//!  The fragment joins that put a word the old hard wrap cut back with the clause it belongs to.
//! Why:
//!  A break inserted after a break-point character leaves the rest of the line the author wrote
//!  as a line of its own,
//!  so the word that ended that line can stand alone at no boundary;
//!  a join changes only one line ending and the spaces around it,
//!  and never a word or the order of words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // For each fragment this pass's breaks cut, answer the line to join it with, or nothing.
//! ```

/// Import the block-start guard,
///  so a join never moves a line whose text opens a block into the middle of prose.
use crate::markdown_block_start::starts_block_construct;
/// Import the rule's own break-point ending test,
///  so a fragment the rule wants to end a line stays where it is,
///  with the character sets that settle it without the tree.
use crate::markdown_break_points::{
    closing,
    ends_at_break_point,
    is_break_point,
};
/// Import the paragraph line-ending lookup every fragment starts from.
use crate::markdown_prose_context::line_ending;
/// Import the parsed document that answers where the rule's own break lands.
use crate::markdown_source::MarkdownSource;
/// Import the ordered set that keeps one join per line ending.
use std::collections::BTreeSet;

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
/// The host-width control of the built invocation reads it, so it is `pub(crate)`.
pub(crate) const JOINED_LINE_LIMIT: usize = 120;

/// The most words a fragment may hold and still be one the old hard wrap cut.
const FRAGMENT_WORDS: usize = 2;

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
///  Answer each fragment with the join that puts it back with the line that continues its clause.
/// Why:
///  A fragment alone on its line is the shape the old hard wrap left behind;
///  the answer holds `None` wherever the rule's own line break has to stay,
///  so a caller applies exactly one answer per break.
///  Two breaks on one line leave two fragments that end at the same line ending,
///  and one line ending can take one join,
///  so the later of those answers holds `None`:
///  the grouped editor refuses a whole fix that starts where an accepted one starts,
///  and a second join would wait for the next pass instead of settling with this one.
///  Answers arrive in the fragments' own order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fragmentJoins(context: MarkdownSource, paragraph: number, paragraphEnd: number, fragments: number[], indentWidth: number): (FragmentJoin | undefined)[] {
///   const answers = [];
///   const given = new Set();
///   for (const fragment of fragments) {
///     const join = fragmentJoin(context, paragraph, paragraphEnd, fragment, indentWidth);
///     if (join === undefined || given.has(`${join.start}:${join.end}`)) { answers.push(undefined); continue; }
///     given.add(`${join.start}:${join.end}`);
///     answers.push(join);
///   }
///   return answers;
/// }
/// ```
pub(crate) fn fragment_joins(
    context: &MarkdownSource,
    paragraph: u32,
    paragraph_end: usize,
    fragments: &[usize],
    indent_width: usize,
) -> Vec<Option<FragmentJoin>> {
    let mut answers: Vec<Option<FragmentJoin>> = Vec::<Option<FragmentJoin>>::new();
    // One half-open byte range per answer given, so two fragments cannot claim the same line ending.
    let mut given: BTreeSet<(usize, usize)> = BTreeSet::<(usize, usize)>::new();
    for fragment in fragments {
        let answer: Option<FragmentJoin> =
            fragment_join(context, paragraph, paragraph_end, *fragment, indent_width);
        // A declined answer, or a range another fragment already claimed, gives this break no join.
        let Some(join) = answer else {
            answers.push(None);
            continue;
        };
        if !given.insert((join.start, join.end)) {
            answers.push(None);
            continue;
        }
        answers.push(Some(join));
    }
    return answers;
}

/// What:
///  The characters whose emphasis or strike-through delimiter can end a break position,
///  which the tree alone says closes something.
/// Why:
///  A line ending in one of the three may have the rule's own break land past it,
///  so only the parsed tree answers those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPHASIS_DELIMITERS = ['*', '_', '~'];
/// ```
const EMPHASIS_DELIMITERS: [char; 3] = ['*', '_', '~'];

/// What:
///  Whether the rule's own break lands at the end of this stretch,
///  answered from the last character where that character settles it,
///  and by the parsed tree otherwise.
/// Why:
///  Asking the tree walks every text node of the paragraph and its ancestors,
///  which is most of what a run over the tree spends on this rule,
///  while a line whose last character is a break point ends at one
///  and a line whose last character closes nothing there cannot.
///  So the tree is asked only where a closer or an emphasis delimiter ends the line,
///  and the answer is the same one the tree gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function breakLandsAtTheEnd(context, paragraph, start, end): boolean;
/// ```
fn break_lands_at_the_end(
    context: &MarkdownSource,
    paragraph: u32,
    start: usize,
    end: usize,
) -> bool {
    let text: &str = &context.source[start..end];
    let Some(last): Option<char> = text.chars().next_back() else {
        return false;
    };
    // A line that ends at a break point is where the rule wants it to end.
    if is_break_point(last) {
        return true;
    }
    // The rule's break position moves only past closers and the delimiter of an emphasis it closes,
    //  so the last character settles the question for every other line.
    if !closing(last) && !EMPHASIS_DELIMITERS.contains(&last) {
        return false;
    }
    return ends_at_break_point(context, paragraph, start, end);
}

/// What:
///  A join the shipped guards allow,
///  with the number of words the fragment holds.
/// Why:
///  Every declining reason but the word count is about the text itself,
///  and those are the guards a later fix and the class of a break at no boundary share;
///  the word count is the one guard that says "a fragment an old hard wrap cut",
///  so it travels beside the range for the caller that applies it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuardedJoin = { join: FragmentJoin; words: number };
/// ```
pub(crate) struct GuardedJoin {
    /// The byte range a join of these two lines replaces with one space.
    pub join: FragmentJoin,
    /// How many words the fragment holds,
    ///  which the shipped join bounds and the class does not.
    pub words: usize,
}

/// What:
///  One fragment's join under every guard the two lines themselves answer for,
///  with the fragment's word count left to the caller.
/// Why:
///  The rule that joins a fragment an old wrap cut,
///  and the class of a break at no boundary,
///  differ in one guard and in nothing else.
///  That guard is the whole of what the two share:
///  the shipped join accepts a fragment of one or two words,
///  and the class asks the same guards with that limit lifted
///  (`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
///  "What the removal count is").
///  Every other declining reason is a token the rule owns:
///  a fragment the rule would break again,
///  a line ending the author marked,
///  a following line that opens a block,
///  and a joined line the host file would show over the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinOfferedByGuards(context, paragraph, paragraphEnd, fragment, indentWidth): GuardedJoin | undefined;
/// ```
pub(crate) fn join_offered_by_guards(
    context: &MarkdownSource,
    paragraph: u32,
    paragraph_end: usize,
    fragment: usize,
    indent_width: usize,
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
    //  the parsed tree, not a run of delimiters that look like closers, answers whether it does,
    //  and the last character settles most lines before the tree is asked.
    if break_lands_at_the_end(context, paragraph, text_from, text_to) {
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
    // The host counts the widest characters it writes before the lines of this source, so a Rust doc comment's marker and indent are part of the width.
    let width: usize = context.host_prefix_chars
        + indent_width
        + text.chars().count()
        + 1
        + following.chars().count();
    if width >= JOINED_LINE_LIMIT {
        return None;
    }
    return Some(GuardedJoin {
        join: FragmentJoin {
            start,
            end: text_start,
        },
        words: text.split_whitespace().count(),
    });
}

/// What:
///  One fragment's join,
///  or nothing where its line has to stay as it is.
/// Why:
///  The shipped rule joins only a fragment an old hard wrap cut,
///  so this applies the word limit to the guards and hands on the range;
///  every other declining reason is the guards' own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fragmentJoin(context, paragraph, paragraphEnd, fragment, indentWidth): FragmentJoin | undefined;
/// ```
fn fragment_join(
    context: &MarkdownSource,
    paragraph: u32,
    paragraph_end: usize,
    fragment: usize,
    indent_width: usize,
) -> Option<FragmentJoin> {
    let guarded: GuardedJoin =
        join_offered_by_guards(context, paragraph, paragraph_end, fragment, indent_width)?;
    if guarded.words > FRAGMENT_WORDS {
        return None;
    }
    return Some(guarded.join);
}

/// Fragment-join controls are test-only.
#[cfg(test)]
#[path = "markdown_fragment_joins_tests.rs"]
mod tests;

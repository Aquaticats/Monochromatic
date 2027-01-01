//! What:
//!  Byte offsets of missing prose line breaks,
//!  with token,
//!  name and abbreviation exclusions.
//! Why:
//!  Declining ambiguous breaks preserves content;
//!  inserted breaks must never split names or numbers,
//!  and must never leave a closing quote on a line of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Scan prose once, checking only bounded abbreviation suffixes and the following whitespace run.
//! ```

/// Import the paragraph's folded inline nodes,
///  so one walk of a paragraph answers every pair of its lines.
use crate::markdown_paragraph_prose::ParagraphProse;
/// Import the parsed document,
///  because the position a break lands at is the tree's answer and not a run of characters.
use crate::markdown_prose_context::delimiter_tail;
/// Import the native source interface that owns the parse and its byte offsets.
use crate::markdown_source::MarkdownSource;

/// Accepted abbreviation catalog from the incumbent,
///  not a language-dependent sentence heuristic.
const ABBREVIATIONS: &[&str] = &[
    "e.g.", "i.e.", "etc.", "vs.", "cf.", "al.", "dr.", "mr.", "mrs.", "ms.", "st.", "no.", "fig.",
    "eq.", "approx.", "a.m.", "p.m.", "u.s.", "u.k.", "ph.d.",
];

/// The labels a name this project's prose writes ends with:
///  domain suffixes,
///  file-name extensions and the few site suffixes a reader reads as one word.
///  A line break never separates one of them from the full stop before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_LABELS: readonly string[] = ['ca', 'cat', 'com', ...];
/// ```
/// Nothing in a line's shape tells `MagicBread.ca` from `first. next`,
///  so the list is the rule's own and a name outside it can still be broken:
///  the price of a name the catalog misses is a line left unbroken,
///  never a name the fixer splits.
const NAME_LABELS: &[&str] = &[
    "ai", "app", "be", "blog", "ca", "cat", "co", "com", "css", "de", "dev", "fr", "gpg", "html",
    "info", "io", "js", "json", "lock", "md", "mdx", "me", "mjs", "net", "nix", "org", "pdf", "rs",
    "sh", "tech", "toml", "ts", "tv", "uk", "xyz", "yaml", "yml",
];

/// What:
///  Whether the first word after a full stop continues the name that full stop stands inside,
///  or a closing quote ends the word the full stop ended.
/// Why:
///  A full stop inside a domain,
///  a file name or a version is no sentence end,
///  and a closing quote belongs to the word before the full stop,
///  so a break at either writes a space no author wrote:
///  `MagicBread.ca` reads as `MagicBread. ca` and `share."` as `share. "`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuesTheName(tail: string, trailing: string): boolean {
///   const rest = tail + trailing;
///   const trimmed = rest.replace(/^[ \t]+/, '');
///   if (trimmed === '') return false;
///   if (closing(trimmed[0])) return true;
///   const label = trimmed.match(/^[a-z0-9]+/) ?? [''];
///   return NAME_LABELS.includes(label[0]);
/// }
/// ```
fn continues_the_name(
    tail: &str,
    trailing: &str,
) -> bool {
    // The text after the break point runs past this text node, so the paragraph's own source continues it.
    let mut characters = tail.chars().chain(trailing.chars());
    // The spacing is the separator the break would replace, and the reader reads nothing of it.
    let Some(first): Option<char> = characters.find(is_not_space_or_tab) else {
        return false;
    };
    // A closing quote or bracket belongs to the word the full stop ended.
    if closing(first) {
        return true;
    }
    if !first.is_ascii_lowercase() {
        return false;
    }
    // The longest label the catalog holds bounds the look-ahead,
    //  so a long word costs no more than the answer it cannot be.
    let mut longest_seen: Option<usize> = None;
    for label in NAME_LABELS {
        let length: usize = label.len();
        longest_seen = match longest_seen {
            Some(current) if current >= length => Some(current),
            _ => Some(length),
        };
    }
    let Some(longest): Option<usize> = longest_seen else {
        return false;
    };
    // The label is the lower-case run this first character opens, as a domain's last label is.
    let mut label: String = String::from(first);
    for character in characters.take(longest) {
        if !(character.is_ascii_lowercase() || character.is_ascii_digit()) {
            break;
        }
        label.push(character);
    }
    return NAME_LABELS.contains(&label.as_str());
}

/// Recognize an abbreviation ending at this period without lowercasing and shifting source offsets.
fn abbreviation_at(
    source: &str,
    end: usize,
) -> bool {
    for abbreviation in ABBREVIATIONS {
        // Checked subtraction and slicing reject short or non-character-aligned candidates without guessing offsets.
        let Some(start): Option<usize> = end.checked_sub(abbreviation.len()) else {
            continue;
        };
        let Some(candidate): Option<&str> = source.get(start..end) else {
            continue;
        };
        if !candidate.eq_ignore_ascii_case(abbreviation) {
            continue;
        }
        // The incumbent tests the final lowercased character before the match for an ASCII letter.
        if let Some(previous) = source[..start].chars().next_back()
            && let Some(lower) = previous.to_lowercase().last()
            && lower.is_ascii_lowercase()
        {
            continue;
        }
        return true;
    }
    return false;
}

/// What:
///  Whether a character closes a bracket or a quote,
///  which moves a break past a completed quotation.
/// Why:
///  One set decides both where the rule breaks
///  and whether a break is of the reported kind a closing bracket or a quote makes,
///  so the class reads this set instead of a copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closing(character: string): boolean;
/// ```
pub(crate) fn closing(character: char) -> bool {
    return ['"', '\'', ')', ']', '}', '”', '’', '»', '›'].contains(&character);
}

/// The punctuation characters this rule breaks after,
///  which is the same list a fragment join must leave ending its line.
fn is_break_point(character: char) -> bool {
    return [',', '.', ';', ':', '?', '!'].contains(&character);
}

/// What:
///  The last break-point character the line's prose holds,
///  as its byte offset in the document.
/// Why:
///  The rule breaks after the last break point of a line,
///  so that one character decides whether a fragment the join would move lands where the rule wants a line to end;
///  a break point inside a footnote label,
///  a tag's attribute,
///  a comment or a link's destination is no break point a reader reads,
///  and it must not mask the sentence end that stands before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastProseBreakPoint(context: MarkdownSource, prose: ParagraphProse, start: number, end: number): number | undefined;
/// ```
fn last_prose_break_point(
    context: &MarkdownSource,
    prose: &ParagraphProse,
    start: usize,
    end: usize,
) -> Option<usize> {
    return prose.last_break_point(context, start, end, is_break_point);
}

/// What:
///  The byte position the rule's own break reaches for the break point at `at`,
///  or nothing when no text node of the paragraph holds that character.
/// Why:
///  The rule moves its break past the closing brackets and quotes its own text node ends at,
///  and past an emphasis,
///  a strong emphasis or a strikethrough that ends there;
///  only the parsed tree says which of those characters closes something,
///  so `*held,*` completes a break past its `*` and `held,*` breaks straight after the `,`.
///  The holder is asked of the paragraph's folded runs,
///  which answer it from a cursor that only moves forward,
///  so a paragraph of many lines is read once and not once for every pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function breakPosition(context: MarkdownSource, prose: ParagraphProse, at: number): number | undefined;
/// ```
fn break_position(
    context: &MarkdownSource,
    prose: &ParagraphProse,
    at: usize,
) -> Option<usize> {
    // `?` hands the absence to the caller at once: no text node holds a break point there.
    let node: u32 = prose.text_at(at)?;
    let (node_start, node_end): (usize, usize) = context.offsets(node);
    // The break point is ASCII, so the byte after it starts a character of its own text node.
    let slice: &str = context.slice(node);
    let tail: &str = slice[at + 1 - node_start..].trim_start_matches(closing);
    let after: usize = node_end - tail.len();
    if after != node_end {
        return Some(after);
    }
    // The closers run to the end of this text node, so the break continues past the delimiters that end here.
    let ancestors: Vec<u32> = match context.ancestors(node) {
        Ok(chain) => chain,
        // A parent-index cycle is a defect of this crate, and the rule reports the document's structure itself.
        Err(_) => return None,
    };
    let tail_node: u32 = delimiter_tail(context, node, ancestors.as_slice());
    return Some(context.offsets(tail_node).1);
}

/// What:
///  Whether the rule's own line break lands at the end of a stretch of prose.
/// Why:
///  A fragment that ends where the rule breaks would be broken off again on the next pass,
///  so a join keeps the author's line there;
///  the answer is the tree's,
///  because only the tree says whether a delimiter closes something:
///  `*held,*` ends with a `*` that closes an emphasis,
///  where `held,*` ends with a star that closes nothing.
///  A delimiter chain that reaches past the stretch keeps the line too,
///  because the space a join writes would then stand inside the delimited text,
///  where it is a separator.
///  A sentence's own end is a boundary whatever markup follows it on that line:
///  a footnote reference and an inline tag hold no word,
///  so a line that ends after the period and carries only those still ends at its break point,
///  and a join there would merge two sentences that no rule then reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsAtBreakPoint(context: MarkdownSource, prose: ParagraphProse, start: number, end: number): boolean {
///   const at = lastProseBreakPoint(context, prose, start, end);
///   if (at === undefined) return false;
///   const position = breakPosition(context, prose, at);
///   if (position === undefined) return false;
///   if (position >= end) return true;
///   return !prose.carriesProse(context, position, end);
/// }
/// ```
pub(crate) fn ends_at_break_point(
    context: &MarkdownSource,
    prose: &ParagraphProse,
    start: usize,
    end: usize,
) -> bool {
    // `Option<usize>` carries the offset of the last break point the line's prose holds, like `number | undefined`.
    let Some(at) = last_prose_break_point(context, prose, start, end) else {
        return false;
    };
    let Some(position) = break_position(context, prose, at) else {
        return false;
    };
    if position >= end {
        return true;
    }
    // The rest of the line is markup the reader reads no word from, so the break point is still its end.
    return !prose.carries_prose(context, position, end);
}

/// Only written word boundaries permit breaks;
///  a glued letter/digit/delimiter keeps the token intact.
fn separator(character: Option<char>) -> bool {
    let Some(value) = character else {
        return true;
    };
    // A newline already satisfies the rule, so only horizontal spacing can lead to an inserted break.
    return value == ' ' || value == '\t';
}

/// Find content before any existing line ending across the node tail and its following paragraph source.
fn needs_break(
    slice_tail: &str,
    trailing: &str,
    paragraph_tail: bool,
) -> bool {
    // Borrow both stretches; neither creates a copied whitespace lookahead or a fixed-size cutoff.
    for text in [slice_tail, trailing] {
        for byte in text.bytes() {
            if byte == b' ' || byte == b'\t' {
                continue;
            }
            if byte == b'\n' || byte == b'\r' {
                return false;
            }
            return true;
        }
    }
    // Only paragraph-final punctuation is exempt after both stretches are exhausted.
    return !paragraph_tail;
}

/// What:
///  Locate insertion offsets within one authored text-node slice.
/// Why:
///  Byte addressing survives Unicode before abbreviations and punctuation;
///  checks never rebuild the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function breakOffsets(slice, trailingSource, paragraphTail): number[];
/// ```
pub(crate) fn break_offsets(
    slice: &str,
    trailing: &str,
    paragraph_tail: bool,
) -> Vec<usize> {
    // Own a variable-length result list; usize indexes source bytes rather than UTF-16 columns.
    let mut offsets: Vec<usize> = Vec::<usize>::new();
    for (index, character) in slice.char_indices() {
        if !is_break_point(character) {
            continue;
        }
        // All break points are ASCII, so their next byte is also a character boundary.
        // The standard trim passes every closing delimiter by calling the named test; no offset is stepped by hand.
        let tail: &str = slice[index + 1..].trim_start_matches(closing);
        let after: usize = slice.len() - tail.len();
        // The next written character may lie past this text node, so the paragraph's following source continues the tail.
        let following: Option<char> = tail.chars().chain(trailing.chars()).next();
        if !separator(following) || !needs_break(tail, trailing, paragraph_tail) {
            continue;
        }
        if character == '.' {
            // A preceding dot marks the final dot of an ellipsis; abbreviation patterns have bounded length.
            // A node that begins with its break point has an empty prefix, which simply ends with nothing.
            if slice[..index].ends_with('.') {
                continue;
            }
            if abbreviation_at(slice, index + 1) {
                continue;
            }
            // A name the full stop stands inside, and a closing quote that belongs to the word before it,
            //  keep their full stop on their own line: a break there writes a space no author wrote.
            if continues_the_name(tail, trailing) {
                continue;
            }
        }
        offsets.push(after);
    }
    return offsets;
}

/// What:
///  Whether this character is neither a space nor a tab.
/// Why:
///  A break point seen after one of these two characters is whitespace the reader does not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNotSpaceOrTab(character: string): boolean { return character !== " " && character !== "\t"; }
/// ```
fn is_not_space_or_tab(character: &char) -> bool {
    return *character != ' ' && *character != '\t';
}

/// Lexical controls remain separate from the AST-driven rule.
#[cfg(test)]
#[path = "markdown_break_points_tests.rs"]
mod tests;

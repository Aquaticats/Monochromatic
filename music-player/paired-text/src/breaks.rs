//! Candidate boundaries in the original UTF-8 string.
//! A cut is first a grapheme boundary,
//! then a possible word boundary.
//! Font advances use the host's UTF-16 indices.
//! Never index a Rust string with a host offset.

/// Unicode grapheme and dictionary word segmentation,
/// so cuts follow script and language rules instead of ASCII spaces.
use icu_segmenter::{
    GraphemeClusterSegmenter,
    WordSegmenter,
    options::WordBreakInvariantOptions,
};

/// One safe byte offset and its distance from the start of the shaped run.
#[derive(Clone, Copy, Debug)]
struct Boundary {
    /// Offset from the start of the original UTF-8 text where the cut is safe.
    byte: usize,
    /// Estimated advance up to this cut in physical pixels,
    /// so candidates can be ranked before reshaping.
    width: f32,
    /// Whether this cut sits on a word boundary rather than only between graphemes.
    word: bool,
}

/// Native advance estimates for ranking candidate lines.
/// The winning lines are reshaped in isolation before they are accepted.
pub(super) struct Breaks<'a> {
    /// Original text whose byte offsets are stored in points.
    text: &'a str,
    /// Every safe cut in text order with its estimated advance and word flag.
    points: Vec<Boundary>,
    /// Total estimated advance of the text,
    /// used to balance two lines around the middle.
    total: f32,
}

/// Decide whether a cut between two characters is a word boundary the renderer may wrap at.
/// Keeps contractions,
/// punctuation,
/// volume numbers and acronyms whole so wrapping never changes the spelling.
fn word_break(
    before: char,
    after: char,
    next: Option<char>,
    dictionary: bool,
) -> bool {
    // A separator belongs to the preceding segment. Avoid detaching punctuation,
    // the apostrophe of a contraction or the period of a volume number.
    if after.is_whitespace()
        || "-‐_.,:;!?/’'、。・」』】））》)]}»".contains(after)
        || "（「『【《([{«’'".contains(before)
    {
        return false;
    }
    if before.is_whitespace() || "-‐_/".contains(before) {
        return true;
    }
    // XMLParser splits before P. Keep FM, 2026 and v12 whole.
    let case_change = after.is_uppercase()
        && (before.is_lowercase()
            || (before.is_uppercase() && next.is_some_and(char::is_lowercase)));
    return case_change || (dictionary && before != '.');
}

/// Build the candidate list once,
/// then answer each wrapping and shortening probe without re-segmenting the text.
impl<'a> Breaks<'a> {
    /// The two iterators only advance.
    /// A script transition by itself does not permit a cut inside a combining sequence or an emoji ZWJ sequence.
    pub(super) fn new(
        text: &'a str,
        advances: &[f32],
    ) -> Self {
        let segmenter = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
        let mut words = segmenter.segment_str(text).peekable();
        let graphemes = GraphemeClusterSegmenter::new();
        let mut offset = 0;
        let mut byte = 0;
        let mut width = 0.0;
        let mut points = Vec::new();
        for end in graphemes.segment_str(text).skip(1) {
            let cluster = &text[byte..end];
            let mut chars = cluster.chars();
            let Some(before) = chars.next() else { continue };
            for _ in cluster.encode_utf16() {
                width += advances.get(offset).copied().unwrap_or(0.0).max(0.0);
                offset += 1;
            }
            byte = end;
            let mut remainder = text[end..].chars();
            let Some(after) = remainder.next() else { break };
            while let Some(position) = words.peek() {
                if *position >= end {
                    break;
                }
                words.next();
            }
            let dictionary = words.peek() == Some(&end);
            let word = word_break(before, after, remainder.next(), dictionary);
            points.push(Boundary {
                byte: end,
                width,
                word,
            });
        }
        return Self {
            text,
            points,
            total: width,
        };
    }

    /// Whether wrapping is possible without splitting a word.
    pub(super) fn has_words(&self) -> bool {
        for point in &self.points {
            if point.word {
                return true;
            }
        }
        return false;
    }

    /// Prefer balanced words.
    /// Only a name with no ordinary breaks needs a grapheme break here.
    pub(super) fn split(&self) -> Option<(&'a str, &'a str)> {
        let mut choice = None;
        let mut best = (true, f32::INFINITY);
        for stop in &self.points {
            let rank = (!stop.word, (stop.width - (self.total - stop.width)).abs());
            if rank < best {
                best = rank;
                choice = Some(stop.byte);
            }
        }
        let index = choice?;
        let (first, last) = self.text.split_at(index);
        return Some((first.trim_end(), last.trim_start()));
    }

    /// Remove the word next to a wrap on its wider line.
    /// Both ends must still have a word.
    /// This is one candidate,
    /// independent of name length.
    pub(super) fn compact(
        &self,
        wider_first: bool,
    ) -> Option<(String, usize)> {
        let (head, tail) = self.split()?;
        let (start, end) = if wider_first {
            // The points ascend, so the last match is the one nearest to the wrap.
            let mut previous = None;
            for point in &self.points {
                if point.word && point.byte < head.len() {
                    previous = Some(point.byte);
                }
            }
            (previous?, self.text.len() - tail.len())
        } else {
            // Read backwards, so here too the last match is the one nearest to the wrap.
            let mut following = None;
            for point in self.points.iter().rev() {
                if point.word && point.byte > self.text.len() - tail.len() {
                    following = Some(point.byte);
                }
            }
            (head.len(), following?)
        };
        let prefix = self.text[..start]
            .trim_end()
            .trim_end_matches(['-', '_', '‐']);
        let suffix = self.text[end..].trim_start();
        if prefix.is_empty() || suffix.is_empty() {
            return None;
        }
        let missing = self.text[prefix.len()..self.text.len() - suffix.len()].trim();
        return Some((format!("{prefix}…{suffix}"), graphemes(missing)));
    }

    /// The prefix and suffix remain in reading order,
    /// even when the renderer paints them in another direction.
    /// A very long indivisible word may have to yield at a grapheme.
    /// Never discard an entire end by accident.
    pub(super) fn edge(
        &self,
        prefix: bool,
        budget: f32,
        words: bool,
    ) -> &'a str {
        let mut best = if prefix { 0 } else { self.text.len() };
        for point in &self.points {
            if words && !point.word {
                continue;
            }
            if prefix {
                if point.width > budget {
                    break;
                }
                best = point.byte;
            } else if self.total - point.width <= budget {
                best = point.byte;
                break;
            }
        }
        if prefix {
            return self.text[..best].trim_end();
        }
        return self.text[best..].trim_start();
    }

    /// The next whole word may still fit with the allowed tighter tracking.
    /// Ask for it separately so a failed attempt keeps the shorter whole cut.
    pub(super) fn adjacent_word(
        &self,
        prefix: bool,
        budget: f32,
    ) -> &'a str {
        if prefix {
            for point in &self.points {
                if point.word && point.width > budget {
                    return self.text[..point.byte].trim_end();
                }
            }
        } else {
            for point in self.points.iter().rev() {
                if point.word && self.total - point.width > budget {
                    return self.text[point.byte..].trim_start();
                }
            }
        }
        return "";
    }

    /// Return the original split when the two retained ranges meet or overlap.
    /// A line break in whitespace does not omit a word.
    pub(super) fn reunited(
        &self,
        first: &str,
        last: &str,
    ) -> Option<(&'a str, &'a str)> {
        let end = self.text.len().checked_sub(last.len())?;
        if !self.text.starts_with(first) || !self.text.ends_with(last) {
            return None;
        }
        if first.len() < end && !self.text[first.len()..end].trim().is_empty() {
            return None;
        }
        let split = first.len().min(end);
        return Some((
            self.text[..split].trim_end(),
            self.text[split..].trim_start(),
        ));
    }

    /// Opening punctuation may introduce an ellipsis,
    /// even though it would be a poor last character before an ordinary line break.
    pub(super) fn opener_after(
        &self,
        prefix: &str,
    ) -> Option<char> {
        let ch = self.text.strip_prefix(prefix)?.chars().next()?;
        return "（「『【《([{«".contains(ch).then_some(ch);
    }

    /// Smallest visible fragment at the start,
    /// used when an indivisible word must still leave one cluster.
    pub(super) fn first_grapheme(&self) -> &'a str {
        let end = match self.points.first() {
            Some(point) => point.byte,
            None => self.text.len(),
        };
        return &self.text[..end];
    }

    /// Smallest visible fragment at the end,
    /// used when an indivisible word must still leave one cluster.
    pub(super) fn last_grapheme(&self) -> &'a str {
        let start = match self.points.last() {
            Some(point) => point.byte,
            None => 0,
        };
        return &self.text[start..];
    }
}

/// Count visible units,
/// without favoring longer UTF-8 encodings or splitting emoji.
pub(super) fn graphemes(text: &str) -> usize {
    return GraphemeClusterSegmenter::new()
        .segment_str(text)
        .skip(1)
        .count();
}

//! What:
//!  The image URLs of one HTML `srcset` value,
//!  with the bytes each URL occupies.
//! Why:
//!  `srcset` writes several URLs in one attribute,
//!  each followed by an optional density or width descriptor,
//!  and `markdown/lfs-image-url` rewrites each URL that names an LFS-tracked file
//!  while leaving the other candidates and every descriptor as written.
//!  Splitting on `,` is not that grammar:
//!  a URL may hold a comma,
//!  a descriptor follows its URL after whitespace,
//!  and a candidate may end with the comma that separates it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // srcsetCandidates('a.png 1x, b.png 2x', 0) -> [{ url: 'a.png', span: { start: 0, end: 5 } }, ...]
//! ```

/// Import the whitespace set HTML separates a `srcset` by,
///  which is the same set its tag grammar uses.
use crate::markdown_lfs_html_tags::is_html_whitespace;

/// What:
///  One image candidate's URL as written,
///  with the byte range a fix replaces.
/// Why:
///  The range excludes the descriptor and the separator comma,
///  so a rewrite keeps `1x` and the comma that follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SrcsetCandidate = { url: string; span: { start: number; end: number } };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SrcsetCandidate {
    /// The URL exactly as written,
    ///  decoded by nothing.
    pub(crate) url: String,
    /// Half-open byte range of `url` in the document's own coordinates.
    pub(crate) span: (usize, usize),
}

/// What:
///  Split one `srcset` value into its candidates.
/// Why:
///  Each candidate is one URL and the descriptors after it,
///  and the rule decides per URL whether it names an LFS-tracked file.
///  A run of bytes with no whitespace in it is one URL,
///  with the commas that end a candidate removed from its end,
///  which is what the HTML parse of `srcset` collects before it reads descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function srcsetCandidates(value: string, baseOffset: number): SrcsetCandidate[];
/// ```
pub(crate) fn srcset_candidates(
    value: &str,
    base_offset: usize,
) -> Vec<SrcsetCandidate> {
    let bytes: &[u8] = value.as_bytes();
    let mut candidates: Vec<SrcsetCandidate> = Vec::<SrcsetCandidate>::new();
    let mut at: usize = 0;
    while at < bytes.len() {
        // What: the first byte of a candidate, past the separators before it.
        // Why: whitespace and commas both separate candidates, in any number.
        while at < bytes.len() && (is_html_whitespace(bytes[at]) || bytes[at] == b',') {
            at += 1;
        }
        if at >= bytes.len() {
            break;
        }
        // What: the first byte of this candidate's URL.
        // Why: its descriptor and separator are found relative to this offset.
        let url_start: usize = at;
        while at < bytes.len() && !is_html_whitespace(bytes[at]) {
            at += 1;
        }
        // What: the offset of the last comma inside the run, taken as the candidate's end.
        // Why: `a.png, b.png` writes the separator as the run's last byte,
        //  and replacing that comma would join two candidates into one.
        let mut url_end: usize = at;
        while url_end > url_start && bytes[url_end - 1] == b',' {
            url_end -= 1;
        }
        if url_end > url_start {
            candidates.push(SrcsetCandidate {
                url: String::from(&value[url_start..url_end]),
                span: (base_offset + url_start, base_offset + url_end),
            });
        }
        // What: whether the run itself ended the candidate with a comma.
        // Why: that comma already separated this candidate from the next one,
        //  so no descriptor follows and the next search starts right here.
        let ended_with_comma: bool = url_end < at || at >= bytes.len();
        if !ended_with_comma {
            // What: the offset of the next comma, which ends this candidate's descriptors.
            // Why: a descriptor such as `2x` or `640w` writes no URL, so nothing in it is a destination.
            while at < bytes.len() && bytes[at] != b',' {
                at += 1;
            }
        }
    }
    return candidates;
}

/// What:
///  Separator,
///  descriptor and comma-in-URL controls.
/// Why:
///  A candidate list read wrongly would rewrite one URL over another candidate's bytes.
#[cfg(test)]
#[path = "markdown_lfs_srcset_tests.rs"]
mod tests;

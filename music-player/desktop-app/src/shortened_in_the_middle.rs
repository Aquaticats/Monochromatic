//! Names and system details are cut in the middle before they stand in a message of the window,
//! so the end of the sentence around them is never lost and the message stays small enough to be read whole.
//!
//! What:
//! a text with more clusters than the bound keeps its start and its end with one `…` between them.
//! Why:
//! a file name or a line another program wrote can be any length.
//! The start says which file it is,
//! and the end holds the extension.
//! The full text stays in the log.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const shortenedInTheMiddle = (text: string, most: number): string => ...;
//! ```

/// What:
/// `use search_core::non_spacing_mark::cluster_starts;` brings the list of places a text may be cut.
/// Why:
/// a letter stays with its accent and an emoji stays whole.
use search_core::non_spacing_mark::cluster_starts;

/// What:
/// the most clusters of a file name a message shows.
/// Why:
/// in the smallest window (360 by 360) a message's text is about 200 px wide,
/// which takes about 28 Latin letters on a line,
/// and the card has room for about nine lines above the playback buttons,
/// so a name of 48 takes two lines and leaves the sentence around it whole
/// (measured by `src/ui_message_fit_window_tests.rs`).
pub const SHOWN_NAME_MOST_CLUSTERS: usize = 48;

/// What:
/// the most clusters of a line another program or the system wrote that a message shows.
/// Why:
/// such a line stands between the sentences of the longest message,
/// the folder chooser's failure,
/// which has to fit the same room
/// (measured by `src/ui_message_fit_window_tests.rs`).
pub const SHOWN_DETAIL_MOST_CLUSTERS: usize = 60;

/// What:
/// `shortened_in_the_middle` returns `text` as it is when it has at most `most` clusters,
/// and otherwise its start,
/// `…` and its end,
/// `most` clusters in all.
/// Why:
/// one pass over the text,
/// whatever its length.
#[must_use]
pub fn shortened_in_the_middle(
    text: &str,
    most: usize,
) -> String {
    let starts: Vec<usize> = cluster_starts(text);
    if starts.len() <= most {
        return text.to_owned();
    }
    // The ellipsis takes one of the places.
    let kept: usize = most.saturating_sub(1);
    let head: usize = kept.div_ceil(2);
    let tail: usize = kept - head;
    let head_end: usize = starts[head];
    let tail_start: usize = starts
        .get(starts.len() - tail)
        .copied()
        .unwrap_or(text.len());
    return format!("{}\u{2026}{}", &text[..head_end], &text[tail_start..]);
}

/// Unit tests of `shortened_in_the_middle`,
/// in the sidecar file `shortened_in_the_middle_tests.rs`.
/// Role of the module:
/// cut names and details for the window's messages.
#[cfg(test)]
#[path = "shortened_in_the_middle_tests.rs"]
mod tests;

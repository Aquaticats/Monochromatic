//! What:
//!     Choosing which stored answers `wfwc rules` shows and in what order:
//!     the person's own answers first,
//!     then at most a few compact answers nobody gave.
//! Why:
//!     The person must reach their own decisions without reading past hundreds of answers from closed pop-ups,
//!     and both the screen and the typed number use this one order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MAX_UNANSWERED_SHOWN = 5;
//! export function shownRulePositions(nobodyAnswered: boolean[]): number[];
//! export function hiddenUnansweredCount(nobodyAnswered: boolean[]): number;
//! ```

/// What:
///     `MAX_UNANSWERED_SHOWN` is how many answers nobody gave are listed below the person's own.
///     `usize` matches list indices and counts;
///     its siblings `u32` and `u16` would need casts at slice positions.
/// Why:
///     The accepted 1024 by 768 screenshot shows fifteen entries of four or five lines each scrolling the question away.
///     Two own answers with the heading,
///     group sentence,
///     rest notice,
///     hints and question leave room for five compact rows on one screen without scrolling the question away,
///     while the rest notice names every further one can still be found by words from its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_UNANSWERED_SHOWN = 5;
/// ```
pub const MAX_UNANSWERED_SHOWN: usize = 5;

/// What:
///     `shown_rule_positions` returns the zero-based positions of the answers to show in display order:
///     every own answer in its stored order first,
///     then the newest `MAX_UNANSWERED_SHOWN` unanswered answers with the newest on top.
///     `Vec<usize>` is a growable list whose sibling `&[usize]` borrows another owner's positions.
/// Why:
///     The screen lays out these rows and the command maps a typed number back through the same list,
///     so a number always means the line the person saw.
///     Whoever just missed a question looks for it here,
///     so the newest ones must not be the ones left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownRulePositions(nobodyAnswered: boolean[]): number[] {
///   const own = nobodyAnswered.flatMap((quiet, i) => quiet ? [] : [i]);
///   const quiet = nobodyAnswered.flatMap((quiet, i) => quiet ? [i] : []).reverse().slice(0, MAX_UNANSWERED_SHOWN);
///   return [...own, ...quiet];
/// }
/// ```
pub fn shown_rule_positions(nobody_answered: &[bool]) -> Vec<usize> {
    // `Vec::new()` starts the own positions empty; `usize` matches the slice indices below.
    let mut own_positions: Vec<usize> = Vec::new();
    // A second list keeps the unanswered positions until the cap trims them.
    let mut unanswered_positions: Vec<usize> = Vec::new();
    // `enumerate` yields each position with its flag; the flag is borrowed from the slice.
    for (position, is_unanswered) in nobody_answered.iter().enumerate() {
        // `*is_unanswered` copies the flag out of the borrow for this choice.
        if *is_unanswered {
            unanswered_positions.push(position);
            continue;
        }
        own_positions.push(position);
    }
    // New answers are stored at the end, so turning the list around puts the newest first.
    unanswered_positions.reverse();
    // `.truncate` drops positions past the named cap in place.
    unanswered_positions.truncate(MAX_UNANSWERED_SHOWN);
    // Move the kept unanswered positions after the own positions for one display order.
    for position in unanswered_positions {
        own_positions.push(position);
    }
    // Give the caller the display order the screen and typed number share.
    return own_positions;
}

/// What:
///     `hidden_unanswered_count` counts the unanswered answers that the cap keeps off the screen.
///     `usize` matches list counts;
///     its siblings `u32` and `u16` would need casts beside `len()`.
/// Why:
///     The screen must say how many more exist so the cap never hides that there are more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenUnansweredCount(nobodyAnswered: boolean[]): number {
///   return Math.max(0, nobodyAnswered.filter(Boolean).length - MAX_UNANSWERED_SHOWN);
/// }
/// ```
pub fn hidden_unanswered_count(nobody_answered: &[bool]) -> usize {
    // `usize` counts the unanswered flags; it starts at zero.
    let mut total: usize = 0;
    // Each borrowed flag is counted only when true.
    for is_unanswered in nobody_answered {
        if *is_unanswered {
            total += 1;
        }
    }
    // `.saturating_sub` keeps zero when every unanswered answer fits on screen.
    return total.saturating_sub(MAX_UNANSWERED_SHOWN);
}

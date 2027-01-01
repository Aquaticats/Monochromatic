//! Cutting wrapped Search lines to a byte range and appending the cut ellipsis (D207).
//!
//! What:
//! `slice_segments` keeps the parts of some styled pieces that fall inside one byte range,
//! `with_ellipsis` appends the ellipsis to a line that was cut,
//! and `WrappedName` is the laid-out result the Search page draws.
//! Why:
//! Search draws each line as pieces so a match can have its fill,
//! and a line break or a cut can end in the middle of those pieces.

/// One piece of a result line,
/// plain or emphasized.
use crate::ui_search_model::Segment;

/// The ellipsis a cut second line ends in.
use super::measured_name_clusters::ELLIPSIS;

/// One name laid out for the Search page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WrappedName {
    /// Pieces of the first line.
    pub(crate) first: Vec<Segment>,
    /// Pieces of the second line,
    /// empty when the name fits one line.
    pub(crate) second: Vec<Segment>,
    /// Whether the name needed more than two lines and was cut.
    pub(crate) cut: bool,
}

/// Cuts `pieces` down to the byte range `start..end`.
pub(super) fn slice_segments(
    pieces: &[Segment],
    start: usize,
    end: usize,
) -> Vec<Segment> {
    let mut sliced: Vec<Segment> = Vec::new();
    let mut offset: usize = 0;
    for piece in pieces {
        let piece_end: usize = offset + piece.text.len();
        if piece_end > start && offset < end {
            let from: usize = start.saturating_sub(offset);
            let to: usize = (end - offset).min(piece.text.len());
            if from < to {
                sliced.push(Segment {
                    text: piece.text[from..to].to_owned(),
                    emphasized: piece.emphasized,
                });
            }
        }
        offset = piece_end;
    }
    return sliced;
}

/// Appends the ellipsis to the last plain piece,
/// or as a plain piece of its own.
pub(super) fn with_ellipsis(mut pieces: Vec<Segment>) -> Vec<Segment> {
    if let Some(last) = pieces.last_mut()
        && !last.emphasized
    {
        last.text.push_str(ELLIPSIS);
        return pieces;
    }
    pieces.push(Segment {
        text: ELLIPSIS.to_owned(),
        emphasized: false,
    });
    return pieces;
}

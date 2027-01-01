//! What:
//! The settings,
//! segment texts and answer a layout takes and gives.
//! Why:
//! Every part of the layout reads the same shapes,
//! so one place says what a configured line,
//! a segment with its text and the answer of a layout are.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type LineOfTheConfiguration = { start: string[]; end: string[] };
//! type SegmentForLayout = { text?: string };
//! type LaidOutLines = { rows: string[]; neededRows: number };
//! const ELLIPSIS = '…';
//! const SEGMENT_GAP = ' ';
//! ```

/// What:
/// `ELLIPSIS` is the one-character mark a cut used to leave behind.
/// `&str` is a borrowed text slice that lives for the whole run;
/// its sibling `String` is a growable owned buffer and would allocate a copy for this fixed text.
/// Why:
/// The layout never cuts or marks a row with it,
/// while tests read this same mark to check no row carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ELLIPSIS: string = '…';
/// ```
pub const ELLIPSIS: &str = "…";

/// What:
/// `SEGMENT_GAP` is the one space placed between two segments on one row.
/// Its sibling `&str` without a fixed value would let a caller change the gap;
/// this fixed borrowed slice keeps the layout's gap in one named place.
/// Why:
/// The start segments,
/// the end segments and the tests all use the same single-column gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEGMENT_GAP: string = ' ';
/// ```
pub const SEGMENT_GAP: &str = " ";

/// What:
/// `LineOfTheConfiguration` is one configured prompt line:
/// the names of the segments that start at the left and those that end at the right.
/// `Vec<String>` is a growable owned list of owned texts;
/// its siblings are the borrowed slice `&[String]` and the fixed array `[String; N]`.
/// Why:
/// A configuration line has a count of segments only its file decides,
/// and the layout reads the names in list order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineOfTheConfiguration = { start: string[]; end: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LineOfTheConfiguration {
    /// What:
    /// The segment names placed from the left edge in order.
    /// Why:
    /// These are the segments a narrow window may flow onto further rows.
    pub start: Vec<String>,
    /// What:
    /// The segment names placed at the right edge in order.
    /// Why:
    /// This group sits on the last row,
    /// or on a row of its own when it does not fit there.
    pub end: Vec<String>,
}

/// What:
/// `SegmentForLayout` is the styled text of one segment.
/// `Option<String>` is either an owned text or nothing (`None`);
/// its sibling `String` alone could not tell "no value yet" from an empty value.
/// Why:
/// A segment without a value takes no room,
/// and a segment wider than the window wraps across rows without being cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SegmentForLayout = { text: string | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentForLayout {
    /// What:
    /// The segment's text already made safe for the terminal,
    /// or `None` when the segment has no value.
    /// Why:
    /// The layout counts the width of this text and never rewrites its characters.
    pub text: Option<String>,
}

/// What:
/// `LaidOutLines` is the rows the layout returns and the count of rows it needed.
/// `Vec<String>` is a growable owned list;
/// the slice `&[String]` is its borrowed sibling and cannot be built up while wrapping.
/// Why:
/// A shell prints or paints these rows,
/// and the state file records their count so the next prompt in this folder knows what was needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaidOutLines = { rows: string[]; neededRows: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaidOutLines {
    /// What:
    /// Every row the layout produced,
    /// with no segment dropped and no text cut.
    /// Why:
    /// The shell prints these rows or the worker paints the rows above the prompt row.
    pub rows: Vec<String>,
    /// What:
    /// How many content rows the layout needed before blank reserved rows were added.
    /// Why:
    /// The state file records this count so the next prompt reserves what the last prompt needed.
    pub needed_rows: usize,
}

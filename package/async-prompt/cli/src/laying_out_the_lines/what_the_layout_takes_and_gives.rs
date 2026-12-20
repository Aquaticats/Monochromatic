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
//! type CutEnd = 'start' | 'end';
//! type LineOfTheConfiguration = { start: string[]; end: string[] };
//! type SegmentForLayout = { text?: string; cut: CutEnd };
//! type LaidOutLines = { rows: string[]; neededRows: number };
//! const ELLIPSIS = '…';
//! const SEGMENT_GAP = ' ';
//! ```

/// What:
/// `ELLIPSIS` is the one-character mark that shows where text was cut away.
/// `&str` is a borrowed text slice that lives for the whole run;
/// its sibling `String` is a growable owned buffer and would allocate a copy for this fixed text.
/// Why:
/// A cut segment and a cut last row both end at this same mark,
/// and the tests read its text from here instead of writing another copy.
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
/// `CutEnd` names which end of a segment wider than the window is removed.
/// It has the two variants `Start` and `End`;
/// a string such as `"start"` would let a mistyped spelling reach the layout.
/// Why:
/// The configuration's `cut` setting chooses which end of a branch name a person needs to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CutEnd = 'start' | 'end';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CutEnd {
    /// What:
    /// `CutEnd::Start` removes the start of the segment and keeps its end,
    /// with `…` placed at the start.
    /// Why:
    /// A branch name differs at its end,
    /// so `"cut": "start"` keeps the part that tells branches apart.
    Start,
    /// What:
    /// `CutEnd::End` removes the end of the segment and keeps its start,
    /// with `…` placed at the end.
    /// Why:
    /// Most texts are read from their start,
    /// so this is the end most segments cut away.
    End,
}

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
/// `SegmentForLayout` is the text of one segment and the end its cut setting removes.
/// `Option<String>` is either an owned text or nothing (`None`);
/// its sibling `String` alone could not tell "no value yet" from an empty value.
/// Why:
/// A segment without a value takes no room,
/// and a segment wider than the window needs its `cut` setting to choose which end stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SegmentForLayout = { text: string | undefined; cut: CutEnd };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentForLayout {
    /// What:
    /// The segment's text already made safe for the terminal,
    /// or `None` when the segment has no value.
    /// Why:
    /// The layout counts the width of this text and never rewrites its characters.
    pub text: Option<String>,
    /// What:
    /// Which end is removed when this segment alone is wider than the window.
    /// Why:
    /// The `cut` setting names the end that goes,
    /// so this value decides where `…` stands in an over-wide segment.
    pub cut: CutEnd,
}

/// What:
/// `LaidOutLines` is the rows the layout returns and the count of rows it would need.
/// `Vec<String>` is a growable owned list;
/// the slice `&[String]` is its borrowed sibling and cannot be built up while wrapping.
/// Why:
/// A shell paints at most the rows it reserved,
/// and the state file records the larger count so the next prompt reserves enough rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaidOutLines = { rows: string[]; neededRows: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaidOutLines {
    /// What:
    /// The rows to show,
    /// at most the configured reserved count when one was given.
    /// Why:
    /// The shell prints these rows or paints this many reserved rows.
    pub rows: Vec<String>,
    /// What:
    /// How many rows the layout would have taken before it was cut to the reserved count.
    /// Why:
    /// The next prompt in this folder reserves this larger count.
    pub needed_rows: usize,
}

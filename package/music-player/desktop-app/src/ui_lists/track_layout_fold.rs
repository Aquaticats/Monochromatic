//! What a fold answer adds to the track list's geometry.
//!
//! What:
//! `FoldLayout` holds the text insets an upright fold adds and the lying fold's band,
//! `fold_layout_for` reads one window's fold answer into those numbers,
//! and `row_text_bounds` gives where a row's text sits in the list's own pixels.
//! Why:
//! the song list measures names with the room the fold leaves,
//! and moves the rows whose text touches a lying fold's band without shaping every name again.

/// Imports the width a row's text box gets inside the pane and its fold clearance.
use super::track_lines::text_width_for_pane;
/// Imports the window whose fold answer and track pane top are read.
use crate::AppWindow;
/// Imports the plain track-list row type whose text position is worked out.
use crate::ui_screen_rows::ListRow;
/// Imports the row line counts,
/// metrics and rounded text height.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
    text_height_px,
};
/// Imports the component handle that reads the window's size and global properties.
use slint::ComponentHandle;

/// Width of the window at and above which the unfolded two-pane layout is used,
/// matching `unfold-width` in `ui/app_window.slint`.
pub(crate) const UNFOLD_WIDTH_PX: f32 = 600.0;

/// What:
/// `FoldLayout` holds what the fold answer adds to the track list geometry.
/// Why:
/// a fold that moves can change the text width and the tabletop band without changing the pane width,
/// so the published state remembers these to recompute geometry without measuring names again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FoldLayout {
    /// Distance row text keeps from the pane's start edge,
    /// in logical pixels.
    pub(crate) start_inset: f32,
    /// Distance row text keeps from the pane's end edge,
    /// in logical pixels.
    pub(crate) end_inset: f32,
    /// The lying fold's band in the track list's own pixels,
    /// or None.
    pub(crate) band: Option<(f32, f32)>,
}

/// Methods of `FoldLayout`.
impl FoldLayout {
    /// What:
    /// `text_width` gives the width a row's text box gets inside the pane width and this fold's insets.
    /// Why:
    /// one width rule serves the drawn rows,
    /// the stored line comparison and the cut flags.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// textWidth(paneWidth: number): number {
    ///   return Math.max(0, paneWidth - Math.max(this.startInset, 16) - Math.max(this.endInset, 16));
    /// }
    /// ```
    pub(crate) fn text_width(
        &self,
        pane_width: f32,
    ) -> f32 {
        return text_width_for_pane(pane_width, self.start_inset, self.end_inset);
    }
}

/// What:
/// `fold_layout_for` reads the window's fold answer into the track list's insets and band.
/// Why:
/// the list measures wrapped lines with the inset the pane draws,
/// and moves rows out of a lying fold's band in the list's own coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldLayoutFor(window: AppWindow): FoldLayout {
///   const width = window.width / window.scaleFactor;
///   const height = window.height / window.scaleFactor;
///   const answer = answerOf(window);
///   const startInset = width >= 600
///     ? creaseHalfClearance(uprightCrease(answer, width, height)) ?? 0
///     : 0;
///   const band = lyingBand(answer, width, height)
///     ?.map(([top, bottom]) => [top - window.trackPaneTop, bottom - window.trackPaneTop]);
///   return { startInset, endInset: 0, band: band ?? null };
/// }
/// ```
pub(crate) fn fold_layout_for(window: &AppWindow) -> FoldLayout {
    let logical_width: f32 = window.window().size().width as f32 / window.window().scale_factor();
    let logical_height: f32 = window.window().size().height as f32 / window.window().scale_factor();
    let answer = crate::ui_fold::answer_of(window);
    let start_inset: f32 = if logical_width >= UNFOLD_WIDTH_PX {
        music_player::fold::upright_crease(&answer, logical_width, logical_height)
            .as_ref()
            .map(music_player::fold::crease_half_clearance)
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let pane_top: f32 = window.get_track_pane_top();
    // What:     `band` is the lying fold's band moved into the track list's own pixels.
    // Why:      the row measurements and drawn rows both use list coordinates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const band = lyingBand(answer, logicalWidth, logicalHeight)
    //   ?.map(([top, bottom]) => [top - paneTop, bottom - paneTop]) ?? null;
    // ```
    let band: Option<(f32, f32)> =
        match music_player::fold::lying_band(&answer, logical_width, logical_height) {
            Some((top, bottom)) => Some((top - pane_top, bottom - pane_top)),
            None => None,
        };
    return FoldLayout {
        start_inset,
        end_inset: 0.0,
        band,
    };
}

/// What:
/// `row_text_bounds` gives one row's text top and bottom in the track list's own pixels.
/// Why:
/// E3 and Android's tabletop rule measure where a row's glyphs lie,
/// not its box,
/// so the first row whose text touches the band is the one that hops with those after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowTextBounds(row: ListRow, lines: RowLines, metrics: TrackTextMetrics,
///                        rowHeight: number, baseTop: number): [number, number] {
///   if (row.kind === 1) {
///     const textTop = baseTop + 16;
///     const name = textHeightPx(Math.max(lines.title, 1), metrics.labelLine);
///     const count = row.supporting === "" ? 0 : textHeightPx(Math.max(lines.supporting, 1), metrics.smallLine);
///     return [textTop, textTop + name + (row.supporting === "" ? 0 : 2 + count)];
///   }
///   const title = textHeightPx(Math.max(lines.title, 1), metrics.titleLine);
///   const supporting = row.supporting === "" ? 0 : textHeightPx(Math.max(lines.supporting, 1), metrics.smallLine);
///   if (row.supporting === "" && lines.title <= 1) {
///     const textTop = baseTop + (rowHeight - title) / 2;
///     return [textTop, textTop + title];
///   }
///   const textTop = baseTop + 12;
///   return [textTop, textTop + title + (row.supporting === "" ? 0 : 2 + supporting)];
/// }
/// ```
pub(crate) fn row_text_bounds(
    row: &ListRow,
    lines: RowLines,
    metrics: &TrackTextMetrics,
    row_height: f32,
    base_top: f32,
) -> (f32, f32) {
    if row.kind == 1 {
        let name_height: f32 = text_height_px(lines.title.max(1), metrics.label_line);
        let count_height: f32 = if row.supporting.is_empty() {
            0.0
        } else {
            text_height_px(lines.supporting.max(1), metrics.small_line)
        };
        let text_top: f32 = base_top + 16.0;
        let text_bottom: f32 = text_top
            + name_height
            + if row.supporting.is_empty() {
                0.0
            } else {
                2.0 + count_height
            };
        return (text_top, text_bottom);
    }
    let title_height: f32 = text_height_px(lines.title.max(1), metrics.title_line);
    let supporting_height: f32 = if row.supporting.is_empty() {
        0.0
    } else {
        text_height_px(lines.supporting.max(1), metrics.small_line)
    };
    if row.supporting.is_empty() && lines.title <= 1 {
        let text_top: f32 = base_top + (row_height - title_height) / 2.0;
        return (text_top, text_top + title_height);
    }
    let text_top: f32 = base_top + 12.0;
    let text_bottom: f32 = text_top
        + title_height
        + if row.supporting.is_empty() {
            0.0
        } else {
            2.0 + supporting_height
        };
    return (text_top, text_bottom);
}

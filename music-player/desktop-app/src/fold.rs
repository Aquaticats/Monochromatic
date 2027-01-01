//! Where a fold crosses a desktop window,
//! as one answer the window can use (D210).
//!
//! What:
//! `FoldAnswer` says either that no fold is known here,
//! or names one fold's rectangle in the window's own logical pixels,
//! whether it stands upright or lies,
//! whether it separates the window into two logical areas,
//! and whether it hides what lies under it or only bends the picture.
//! The words follow Android's `FoldReading` in `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/CreaseReading.kt`
//! where they fit,
//! so a generated screen can ask both apps the same question.
//! Why:
//! no desktop system reports a fold today,
//! so the window is built now to take one answer from a per-system file and to leave every pixel as it is when the answer says no fold is here.

/// What:
/// `CREASE_FLOOR_MM` is the least total gap across a fold in millimeters (E2).
/// Why:
/// Android keeps information at least this far from the fold even when the platform reports a line of no width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREASE_FLOOR_MM = 7.5;
/// ```
pub const CREASE_FLOOR_MM: f32 = 7.5;

/// What:
/// `LOGICAL_PIXELS_PER_INCH` is the desktop logical-pixel density Slint uses for physical units such as `mm`.
/// Why:
/// a desktop window reports its fold in logical pixels and has no per-display physical density,
/// so the physical floor converts at the same 96 logical pixels per inch that Slint's `mm` unit uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOGICAL_PIXELS_PER_INCH = 96;
/// ```
pub const LOGICAL_PIXELS_PER_INCH: f32 = 96.0;

/// What:
/// `MILLIMETERS_PER_INCH` converts the millimeter floor to inches.
/// Why:
/// the floor is physical and the window's units are logical pixels at 96 per inch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLIMETERS_PER_INCH = 25.4;
/// ```
pub const MILLIMETERS_PER_INCH: f32 = 25.4;

/// What:
/// `fingerprint` is one fold rectangle in the window's own logical pixels.
/// Why:
/// a system adapter reports the window-space rectangle of the folding feature,
/// as Android's `FoldingFeature.bounds` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoldBounds = { left: number; top: number; right: number; bottom: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoldBounds {
    /// Distance from the window's left edge to the fold's left edge.
    pub left: f32,
    /// Distance from the window's top edge to the fold's top edge.
    pub top: f32,
    /// Distance from the window's left edge to the fold's right edge.
    pub right: f32,
    /// Distance from the window's top edge to the fold's bottom edge.
    pub bottom: f32,
}

/// Methods of `FoldBounds`.
impl FoldBounds {
    /// What:
    /// `width` gives the rectangle's horizontal extent.
    /// Why:
    /// a vertical fold's crease width is its bounds' horizontal extent,
    /// as on Android.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// width(): number { return this.right - this.left; }
    /// ```
    pub fn width(&self) -> f32 {
        return self.right - self.left;
    }

    /// What:
    /// `height` gives the rectangle's vertical extent.
    /// Why:
    /// a horizontal fold's hinge band height is its bounds' vertical extent,
    /// as on Android.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// height(): number { return this.bottom - this.top; }
    /// ```
    pub fn height(&self) -> f32 {
        return self.bottom - self.top;
    }
}

/// What:
/// `FoldOrientation` says whether the fold stands upright or lies.
/// Why:
/// an upright fold moves the sideways pane split and keeps text clear of its sides,
/// while a lying fold leaves the split alone and may put a hinge band across the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoldOrientation = "upright" | "lying";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldOrientation {
    /// The fold line runs vertically,
    /// as Android's `FoldingFeature.Orientation.VERTICAL`.
    Upright,
    /// The fold line runs horizontally,
    /// as Android's `FoldingFeature.Orientation.HORIZONTAL`.
    Lying,
}

/// What:
/// `FoldOcclusion` says whether a fold hides what lies under it or only bends the picture.
/// Why:
/// Android's `FoldingFeature.OcclusionType` tells a full occluding hinge from a bend of the glass;
/// the answer carries that distinction so a screen can use it when one needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoldOcclusion = "bends" | "hides";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldOcclusion {
    /// The fold bends the picture and hides no pixels (Android's `NONE`).
    Bends,
    /// The fold hides the pixels under it (Android's `FULL`).
    Hides,
}

/// What:
/// `Fold` is one reported fold with the facts the window uses.
/// Why:
/// its fields are the same ones Android's `FoldReading` carries where they fit:
/// the window-space rectangle,
/// the direction,
/// the separating flag and whether the fold hides or only bends its pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fold = { bounds: FoldBounds; orientation: FoldOrientation; separating: boolean; occlusion: FoldOcclusion };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fold {
    /// The fold's rectangle in the window's own logical pixels.
    pub bounds: FoldBounds,
    /// Whether the fold stands upright or lies.
    pub orientation: FoldOrientation,
    /// The platform's separating flag:
    /// whether the fold splits the window into two logical areas.
    pub separating: bool,
    /// Whether the fold hides what lies under it or only bends the picture.
    pub occlusion: FoldOcclusion,
}

/// What:
/// `FoldAnswer` is the answer of one system about the window's fold.
/// Why:
/// "no fold known" takes the fold part away and leaves the rest of the screen whole,
/// as the compose-from-slint plan says a capability a system does not report must degrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoldAnswer = { fold: Fold | null };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FoldAnswer {
    /// The system says it knows of no fold crossing this window.
    #[default]
    NoFoldKnown,
    /// The system reports one fold.
    Fold(
        /// The one fold crossing this window,
        /// with its rectangle,
        /// direction,
        /// separating flag and occlusion.
        Fold,
    ),
}

/// What:
/// `crease_floor_px` gives E2's 7.5 mm floor in the window's logical pixels.
/// Why:
/// the floor and a reported crease width must be compared in one unit before the larger is shared between the two panes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const creaseFloorPx = () => (CREASE_FLOOR_MM / MILLIMETERS_PER_INCH) * LOGICAL_PIXELS_PER_INCH;
/// ```
pub fn crease_floor_px() -> f32 {
    return CREASE_FLOOR_MM / MILLIMETERS_PER_INCH * LOGICAL_PIXELS_PER_INCH;
}

/// What:
/// `crosses_window` says whether `bounds` intersects the window rectangle.
/// Why:
/// a fold the window has been dragged away from is no fold for that window,
/// just as Android's `WindowLayoutInfo` reports only features that cross the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crossesWindow = (bounds, width, height) =>
///   bounds.right > 0 && bounds.left < width && bounds.bottom > 0 && bounds.top < height;
/// ```
fn crosses_window(
    bounds: FoldBounds,
    window_width: f32,
    window_height: f32,
) -> bool {
    return bounds.right > 0.0
        && bounds.left < window_width
        && bounds.bottom > 0.0
        && bounds.top < window_height;
}

/// What:
/// `upright_crease` gives the upright fold crossing the window,
/// or None.
/// Why:
/// only an upright fold moves the sideways split and adds side clearance,
/// as Android's `resolveCrease` treats a vertical fold as the crease.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const uprightCrease = (answer, width, height) => {
///   const fold = answer.fold;
///   return fold && fold.orientation === "upright" && crossesWindow(fold.bounds, width, height) ? fold : null;
/// };
/// ```
pub fn upright_crease(
    answer: &FoldAnswer,
    window_width: f32,
    window_height: f32,
) -> Option<Fold> {
    let FoldAnswer::Fold(fold) = answer else {
        return None;
    };
    if fold.orientation != FoldOrientation::Upright
        || !crosses_window(fold.bounds, window_width, window_height)
    {
        return None;
    }
    return Some(*fold);
}

/// What:
/// `lying_band` gives the horizontal hinge band of a separating lying fold crossing the window,
/// or None.
/// Why:
/// Android turns a horizontal separating fold into tabletop posture's band and ignores a horizontal fold that separates nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lyingBand = (answer, width, height) => {
///   const fold = answer.fold;
///   return fold && fold.orientation === "lying" && fold.separating && crossesWindow(fold.bounds, width, height)
///     ? tabletopBand(fold) : null;
/// };
/// ```
pub fn lying_band(
    answer: &FoldAnswer,
    window_width: f32,
    window_height: f32,
) -> Option<(f32, f32)> {
    let FoldAnswer::Fold(fold) = answer else {
        return None;
    };
    if fold.orientation != FoldOrientation::Lying
        || !fold.separating
        || !crosses_window(fold.bounds, window_width, window_height)
    {
        return None;
    }
    let centre: f32 = (fold.bounds.top + fold.bounds.bottom) / 2.0;
    let half: f32 = crease_floor_px().max(fold.bounds.height()) / 2.0;
    let top: f32 = (centre - half).floor();
    let bottom: f32 = (centre + half).ceil();
    return Some((top, bottom));
}

/// What:
/// `crease_half_clearance` gives the distance each pane keeps from the fold centre (E2).
/// Why:
/// E2 asks for `max(7.5 mm, crease width)` in total across the fold,
/// shared half to each side,
/// which is the same distance Android's `creaseHalfClearanceDp` gives each pane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const creaseHalfClearance = (fold) => Math.max(creaseFloorPx(), fold.bounds.width()) / 2;
/// ```
pub fn crease_half_clearance(fold: &Fold) -> f32 {
    return crease_floor_px().max(fold.bounds.width()) / 2.0;
}

/// What:
/// `pane_split_x` gives the x where the two panes meet.
/// Why:
/// an upright fold inside the window moves the split to the fold's centre,
/// while no upright crossing fold keeps the caller's fallback split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paneSplitX = (answer, width, height, fallback) => {
///   const fold = uprightCrease(answer, width, height);
///   if (!fold) return fallback;
///   const centre = (fold.bounds.left + fold.bounds.right) / 2;
///   return Math.round(Math.max(0, Math.min(width, centre)));
/// };
/// ```
pub fn pane_split_x(
    answer: &FoldAnswer,
    window_width: f32,
    window_height: f32,
    fallback: f32,
) -> f32 {
    let Some(fold) = upright_crease(answer, window_width, window_height) else {
        return fallback;
    };
    let centre: f32 = (fold.bounds.left + fold.bounds.right) / 2.0;
    return centre.clamp(0.0, window_width).round();
}

/// What:
/// `text_touches_band` says whether a text box overlaps the horizontal band.
/// Why:
/// a row hops only when its text would touch the band,
/// as E3 and Android's `textTouchesBand` decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textTouchesBand = (top, bottom, band) => bottom > top && top < band[1] && bottom > band[0];
/// ```
pub fn text_touches_band(
    top: f32,
    bottom: f32,
    band: (f32, f32),
) -> bool {
    return bottom > top && top < band.1 && bottom > band.0;
}

/// What:
/// `tabletop_row_hop` gives the first row whose text touches `band` and the strip height to put below its top.
/// Why:
/// every row after that row moves by the same strip height from its own untransformed top,
/// so a list stays continuous with an empty band and the rule never feeds its own answer back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tabletopRowHop = (texts, band) => {
///   for (let i = 0; i < texts.length; i++) {
///     const [top, bottom] = texts[i];
///     if (textTouchesBand(top, bottom, band)) {
///       const height = band[1] - top;
///       return height > 0 ? { insertBefore: i, height } : null;
///     }
///   }
///   return null;
/// };
/// ```
pub fn tabletop_row_hop(
    text_bounds: &[(f32, f32)],
    band: (f32, f32),
) -> Option<(usize, f32)> {
    for (index, (top, bottom)) in text_bounds.iter().enumerate() {
        if !text_touches_band(*top, *bottom, band) {
            continue;
        }
        let height: f32 = band.1 - *top;
        if height <= 0.0 {
            return None;
        }
        return Some((index, height));
    }
    return None;
}

/// What:
/// `apply_tabletop_hop` gives row tops with the strip inserted before the crossing row.
/// Why:
/// the track list places every built row and answers probes from these tops,
/// so one shift of the tops moves the crossing row and every row after it together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const applyTabletopHop = (tops, insertBefore, height) =>
///   tops.map((top, i) => (i >= insertBefore ? top + height : top));
/// ```
pub fn apply_tabletop_hop(
    tops: &[f32],
    insert_before: usize,
    height: f32,
) -> Vec<f32> {
    // What:     `hopped` starts as a copy of every row top.
    // Why:      the rows before the crossing row keep their top as they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hopped = [...tops];
    // ```
    let mut hopped: Vec<f32> = tops.to_vec();
    // What:     every top from `insert_before` onward moves down by `height`.
    // Why:      the strip is inserted once before the crossing row,
    //           so that row and every later row move together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = insertBefore; index < hopped.length; index++) hopped[index] += height;
    // ```
    for row_top in hopped.iter_mut().skip(insert_before) {
        *row_top += height;
    }
    // What:     `hopped` is the function's tail expression.
    // Why:      hand the shifted tops to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hopped;
    // ```
    return hopped;
}

/// Unit tests of the fold answer and its placement rules,
/// in the sidecar file `fold_tests.rs`.
#[cfg(test)]
#[path = "fold_tests.rs"]
mod tests;

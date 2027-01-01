//! Window binding for the fold answer the system reports:
//! writes the `Fold` global from one `FoldAnswer` and republishes the track layout that depends on it.
//!
//! What:
//! `apply_answer` writes the one fold answer into the window's `Fold` global,
//! and asks the song list to measure again at the new pane width,
//! text clearance and band.
//! Why:
//! the window binds its split and pane insets to the global,
//! while the track list's row tops and wrapped lines are measured in Rust and must follow a moved fold.

/// Imports the fold answer from the shared library module.
use music_player::fold::FoldAnswer;

/// Imports the component handle that reaches the window's global.
use slint::ComponentHandle;

/// Imports the window and its generated fold global.
use crate::{
    AppWindow,
    Fold,
};

/// What:
/// `apply_answer` writes `answer` into the window's `Fold` global.
/// Why:
/// every pane and page reads the one answer from the global,
/// so a fold that arrives or moves reaches all of them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAnswer(app: AppWindow, answer: FoldAnswer): void {
///   const fold = answer.fold;
///   app.fold.known = fold != null;
///   if (fold != null) { app.fold.left = fold.bounds.left; ... }
///   relayoutTrackList(app);
/// }
/// ```
pub(crate) fn apply_answer(
    app: &AppWindow,
    answer: &FoldAnswer,
) {
    let fold = app.global::<Fold>();
    match answer {
        FoldAnswer::NoFoldKnown => {
            fold.set_known(false);
            fold.set_left(0.0);
            fold.set_top(0.0);
            fold.set_right(0.0);
            fold.set_bottom(0.0);
            fold.set_upright(true);
            fold.set_separating(false);
            fold.set_occluding(false);
        }
        FoldAnswer::Fold(known) => {
            let bounds = known.bounds;
            fold.set_left(bounds.left);
            fold.set_top(bounds.top);
            fold.set_right(bounds.right);
            fold.set_bottom(bounds.bottom);
            fold.set_upright(known.orientation == music_player::fold::FoldOrientation::Upright);
            fold.set_separating(known.separating);
            fold.set_occluding(known.occlusion == music_player::fold::FoldOcclusion::Hides);
            fold.set_known(true);
        }
    }
    crate::ui_lists::pane_width_changed(app, crate::ui_lists::active_pane_width(app));
    // An open File details dialog follows the fold's pane width and clearance, so its measured cells stay inside the card.
    crate::ui_file_details::layout_changed(app);
}

/// What:
/// `answer_of` reads the window's `Fold` global back as a `FoldAnswer`.
/// Why:
/// the Rust track geometry and the Slint markup must read the one answer the window holds,
/// including a made-up answer a preview or test wrote into the global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(app: AppWindow): FoldAnswer {
///   const fold = app.fold;
///   return fold.known ? { fold: { bounds: { left: fold.left, ... }, orientation: fold.upright ? "upright" : "lying",
///     separating: fold.separating, occlusion: fold.occluding ? "hides" : "bends" } } : { fold: null };
/// }
/// ```
pub(crate) fn answer_of(app: &AppWindow) -> FoldAnswer {
    let fold = app.global::<Fold>();
    if !fold.get_known() {
        return FoldAnswer::NoFoldKnown;
    }
    return FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: fold.get_left(),
            top: fold.get_top(),
            right: fold.get_right(),
            bottom: fold.get_bottom(),
        },
        orientation: if fold.get_upright() {
            music_player::fold::FoldOrientation::Upright
        } else {
            music_player::fold::FoldOrientation::Lying
        },
        separating: fold.get_separating(),
        occlusion: if fold.get_occluding() {
            music_player::fold::FoldOcclusion::Hides
        } else {
            music_player::fold::FoldOcclusion::Bends
        },
    });
}

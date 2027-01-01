//! Tests of the fold answer and the pure placement rules that read it.

use super::*;

/// A made-up upright fold centred at `centre`,
/// `width` wide,
/// over a 1000 by 900 window.
fn upright(
    centre: f32,
    width: f32,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: centre - width / 2.0,
            top: 0.0,
            right: centre + width / 2.0,
            bottom: 900.0,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
}

/// A made-up lying fold centred at `centre`,
/// `height` tall,
/// over a 1000 by 900 window.
fn lying(
    centre: f32,
    height: f32,
    separating: bool,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 0.0,
            top: centre - height / 2.0,
            right: 1000.0,
            bottom: centre + height / 2.0,
        },
        orientation: FoldOrientation::Lying,
        separating,
        occlusion: FoldOcclusion::Hides,
    });
}

#[test]
fn no_fold_known_leaves_the_split_at_its_fallback_and_adds_no_clearance() {
    assert_eq!(
        pane_split_x(&FoldAnswer::NoFoldKnown, 1000.0, 900.0, 363.6),
        363.6
    );
    assert_eq!(
        upright_crease(&FoldAnswer::NoFoldKnown, 1000.0, 900.0),
        None
    );
    assert_eq!(lying_band(&FoldAnswer::NoFoldKnown, 1000.0, 900.0), None);
}

#[test]
fn an_upright_fold_splits_at_its_centre_and_shares_the_floor_or_its_width() {
    let wide = upright(550.0, 100.0);
    assert_eq!(pane_split_x(&wide, 1000.0, 900.0, 500.0), 550.0);
    assert_eq!(
        crease_half_clearance(&upright_crease(&wide, 1000.0, 900.0).expect("the crease")),
        50.0
    );
    let thin = upright(550.0, 0.0);
    let expected = crease_floor_px() / 2.0;
    assert_eq!(
        crease_half_clearance(&upright_crease(&thin, 1000.0, 900.0).expect("the crease")),
        expected
    );
}

#[test]
fn a_fold_outside_the_window_is_no_fold() {
    let outside = FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 1200.0,
            top: 0.0,
            right: 1250.0,
            bottom: 900.0,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion: FoldOcclusion::Hides,
    });
    assert_eq!(upright_crease(&outside, 1000.0, 900.0), None);
    assert_eq!(pane_split_x(&outside, 1000.0, 900.0, 500.0), 500.0);
}

#[test]
fn a_lying_fold_separates_only_when_it_says_so_and_becomes_a_band() {
    assert_eq!(lying_band(&lying(450.0, 40.0, false), 1000.0, 900.0), None);
    assert_eq!(
        lying_band(&lying(450.0, 40.0, true), 1000.0, 900.0),
        Some((430.0, 470.0))
    );
    assert_eq!(
        lying_band(&lying(450.0, 0.0, true), 1000.0, 900.0),
        Some((435.0, 465.0))
    );
    assert_eq!(
        pane_split_x(&lying(450.0, 40.0, true), 1000.0, 900.0, 500.0),
        500.0
    );
}

#[test]
fn a_text_on_the_band_moves_the_crossing_row_and_every_later_row_by_one_strip() {
    let band = (160.0, 200.0);
    let texts = [(100.0, 130.0), (140.0, 170.0), (180.0, 220.0)];
    let hop = tabletop_row_hop(&texts, band).expect("the second row touches the band");
    assert_eq!(hop.0, 1);
    assert_eq!(hop.1, 60.0);
    let tops = [0.0, 72.0, 144.0, 216.0];
    assert_eq!(
        apply_tabletop_hop(&tops, hop.0, hop.1),
        [0.0, 132.0, 204.0, 276.0]
    );
    assert_eq!(tabletop_row_hop(&[(0.0, 40.0), (250.0, 280.0)], band), None);
}

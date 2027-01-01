//! Window tests of a fold the desktop system reports,
//! shown with a made-up fold:
//! an upright fold moves the two-pane split to the fold and keeps pane text and buttons clear of it,
//! a lying fold keeps the sideways split and moves song rows out of its band,
//! a fold that leaves the window changes nothing,
//! and every of those holds at 100 and 200 percent text.
//!
//! What:
//! each test builds the real window,
//! applies a made-up fold answer through the same window binding the system adapter will use,
//! and reads element positions or drawn pixels.
//! Why:
//! the fold only reaches the window through that binding and the markup's pane layout,
//! so a pure test of the fold rule alone would not show what a person sees.

use i_slint_backend_testing::ElementHandle;
use music_player::fold::{
    Fold,
    FoldAnswer,
    FoldBounds,
    FoldOcclusion,
    FoldOrientation,
};

use crate::AppWindow;
use crate::ui_render_support::Rendered;
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    load_library,
    settle,
};

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height,
/// which either bends or hides.
fn upright_fold_with(
    centre_x: f32,
    width: f32,
    height: f32,
    occlusion: FoldOcclusion,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: FoldOrientation::Upright,
        separating: true,
        occlusion,
    });
}

/// A made-up upright fold of `width` logical pixels centred at `centre_x`,
/// running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> FoldAnswer {
    return upright_fold_with(centre_x, width, height, FoldOcclusion::Hides);
}

/// A made-up lying fold across the whole window width at `centre_y`.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
    separating: bool,
) -> FoldAnswer {
    return FoldAnswer::Fold(Fold {
        bounds: FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: FoldOrientation::Lying,
        separating,
        occlusion: FoldOcclusion::Hides,
    });
}

/// Applies a made-up fold to the window and lets the window settle.
fn apply_fold(
    app: &AppWindow,
    answer: &FoldAnswer,
) {
    crate::ui_fold::apply_answer(app, answer);
    settle();
}

/// Gives every element with `id` as `(x, y, width, height)`,
/// in tree order.
fn boxes(
    app: &AppWindow,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(app, id)
        .map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            return (position.x, position.y, size.width, size.height);
        })
        .collect();
}

/// Gives an element's window position and size.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Gives the right-pane track list of the unfolded layout:
/// the one that starts past the left edge.
fn right_track_pane(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_type_name(app, "TrackListPane")
        .find(|pane| return box_of(pane).0 > 1.0)
        .expect("the unfolded track list pane");
}

/// Gives every track title box of the right-pane track list.
fn right_track_title_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let (pane_x, _, pane_width, _) = box_of(&right_track_pane(app));
    return ElementHandle::find_by_element_id(app, "TrackListPane::title-text")
        .map(|element| return box_of(&element))
        .filter(|(x, ..)| return *x >= pane_x - 0.5 && *x < pane_x + pane_width)
        .collect();
}

/// Gives every track supporting line box of the right-pane track list.
fn right_track_supporting_boxes(app: &AppWindow) -> Vec<(f32, f32, f32, f32)> {
    let (pane_x, _, pane_width, _) = box_of(&right_track_pane(app));
    return ElementHandle::find_by_element_id(app, "TrackListPane::supporting-text")
        .map(|element| return box_of(&element))
        .filter(|(x, ..)| return *x >= pane_x - 0.5 && *x < pane_x + pane_width)
        .collect();
}

/// Checks that pane text ends at least `clearance` before the fold centre and starts at least that far after it.
fn assert_pane_text_clears_fold(
    app: &AppWindow,
    split_x: f32,
    clearance: f32,
) {
    let left_limit = split_x - clearance;
    let right_limit = split_x + clearance;
    for (x, _y, width, _height) in boxes(app, "UnfoldedFoldersHeader::title-text") {
        assert!(
            x + width <= left_limit + 0.5,
            "left header title ends at {} past the clear limit {left_limit}",
            x + width
        );
    }
    for (x, _y, width, _height) in boxes(app, "UnfoldedFoldersHeader::open-pill") {
        assert!(
            x + width <= left_limit + 0.5,
            "left header button ends at {} past the clear limit {left_limit}",
            x + width
        );
    }
    for (x, _y, _width, _height) in boxes(app, "UnfoldedTrackHeader::pane-title") {
        assert!(
            x >= right_limit - 0.5,
            "right header title starts at {x} before the clear limit {right_limit}"
        );
    }
    for (x, _y, _width, _height) in right_track_title_boxes(app) {
        assert!(
            x >= right_limit - 0.5,
            "track title starts at {x} before the clear limit {right_limit}"
        );
    }
    for (x, _y, _width, _height) in right_track_supporting_boxes(app) {
        assert!(
            x >= right_limit - 0.5,
            "supporting line starts at {x} before the clear limit {right_limit}"
        );
    }
}

/// Checks that Settings' row titles,
/// switch buttons and editor title keep the fold clearance.
fn assert_settings_clears_fold(
    app: &AppWindow,
    split_x: f32,
    clearance: f32,
) {
    let page = ElementHandle::find_by_element_type_name(app, "SettingsPage")
        .next()
        .expect("the Settings list pane");
    let editor = ElementHandle::find_by_element_type_name(app, "TemplateEditor")
        .next()
        .expect("the Settings editor pane");
    assert_eq!(box_of(&page).2, split_x, "Settings splits at the fold");
    assert_eq!(box_of(&editor).0, split_x, "the editor starts at the fold");
    for (x, _y, width, _height) in boxes(app, "SettingsPage::row-title")
        .into_iter()
        .chain(boxes(app, "SettingsPage::row-line"))
    {
        assert!(
            x + width <= split_x - clearance + 0.5,
            "a Settings row line ends at {} past the fold clear limit",
            x + width
        );
    }
    for (x, _y, _width, _height) in boxes(app, "TemplateEditor::embedded-title") {
        assert!(
            x >= split_x + clearance - 0.5,
            "the editor title starts at {x} before the fold clear limit"
        );
    }
    for (x, _y, width, _height) in boxes(app, "SettingSwitch::track") {
        assert!(
            x + width <= split_x - clearance + 0.5,
            "a Settings switch button ends at {} past the fold clear limit",
            x + width
        );
    }
}

#[test]
fn a_made_up_upright_fold_moves_the_split_and_clears_pane_text_and_buttons_at_both_text_sizes() {
    let (app, _host) = fresh_window_at(1000.0, 900.0);
    load_library(&app);
    let fold = upright_fold(550.0, 100.0, 900.0);
    let clearance = 50.0;
    apply_fold(&app, &fold);

    let pane = right_track_pane(&app);
    assert_eq!(
        box_of(&pane).0,
        550.0,
        "the split goes to the centre of the upright fold"
    );
    assert_eq!(box_of(&pane).2, 450.0, "the right pane takes the rest");
    assert_pane_text_clears_fold(&app, 550.0, clearance);

    crate::ui_text_scale::set_text_scale(&app, 2.0);
    settle();
    assert_eq!(
        box_of(&right_track_pane(&app)).0,
        550.0,
        "200 percent text keeps the split at the fold"
    );
    assert_pane_text_clears_fold(&app, 550.0, clearance);
    crate::ui_text_scale::set_text_scale(&app, 1.0);
    settle();

    open_settings(&app);
    settle();
    assert_settings_clears_fold(&app, 550.0, clearance);
    crate::ui_text_scale::set_text_scale(&app, 2.0);
    settle();
    assert_settings_clears_fold(&app, 550.0, clearance);
    crate::ui_text_scale::set_text_scale(&app, 1.0);
    settle();
}

#[test]
fn a_moving_fold_changes_the_split_and_a_fold_that_leaves_the_window_restores_today() {
    let (app, _host) = fresh_window_at(1000.0, 900.0);
    load_library(&app);
    let baseline = right_track_pane(&app);
    assert_eq!(
        box_of(&baseline).0,
        500.0,
        "today's split is half the window"
    );

    apply_fold(&app, &upright_fold(150.0, 100.0, 900.0));
    assert_eq!(
        box_of(&right_track_pane(&app)).0,
        150.0,
        "the split follows a fold moved left"
    );
    apply_fold(&app, &upright_fold(650.0, 100.0, 900.0));
    assert_eq!(
        box_of(&right_track_pane(&app)).0,
        650.0,
        "the split follows a fold moved right"
    );
    apply_fold(&app, &FoldAnswer::NoFoldKnown);
    assert_eq!(
        box_of(&right_track_pane(&app)).0,
        500.0,
        "no fold restores the half split"
    );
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
    apply_fold(&app, &outside);
    assert_eq!(
        box_of(&right_track_pane(&app)).0,
        500.0,
        "a fold outside the window leaves the split alone"
    );
}

#[test]
fn a_lying_fold_keeps_the_sideways_split_and_hops_song_rows_clear_of_its_band() {
    let (app, _host) = fresh_window_at(1000.0, 900.0);
    load_library(&app);
    let before_titles = right_track_title_boxes(&app);
    assert!(
        !before_titles.is_empty(),
        "the test library has visible track titles"
    );
    let fold = lying_fold(180.0, 40.0, 1000.0, true);
    apply_fold(&app, &fold);

    assert_eq!(
        box_of(&right_track_pane(&app)).0,
        500.0,
        "a lying fold does not move the sideways split"
    );
    let band = (160.0, 200.0);
    for (x, y, width, height) in right_track_title_boxes(&app)
        .into_iter()
        .chain(right_track_supporting_boxes(&app))
        .chain(boxes(&app, "UnfoldedTrackHeader::pane-title"))
        .chain(boxes(&app, "UnfoldedFoldersHeader::title-text"))
    {
        let text_top = y;
        let text_bottom = y + height;
        let touches = text_bottom > band.0 && text_top < band.1;
        assert!(
            !touches,
            "text box at x {x}, y {text_top}..{text_bottom} (width {width}) sits on the lying fold band {band:?}"
        );
    }
    let after_titles = right_track_title_boxes(&app);
    assert!(
        before_titles
            .iter()
            .zip(after_titles.iter())
            .any(|(before, after)| return after.1 > before.1 + 0.5),
        "a row the band crossed moved down"
    );

    open_settings(&app);
    settle();
    let page = ElementHandle::find_by_element_type_name(&app, "SettingsPage")
        .next()
        .expect("the Settings list pane");
    assert_eq!(
        box_of(&page).2,
        (1000.0_f32 * 0.3636).round(),
        "a lying fold leaves Settings on the default ratio"
    );
}

#[test]
fn without_a_fold_and_with_a_fold_outside_or_not_separating_every_pixel_stays_as_today() {
    let rendered = Rendered::new(1000, 900);
    rendered.wait(300);
    let baseline = rendered.frame();

    crate::ui_fold::apply_answer(
        &rendered.app,
        &FoldAnswer::Fold(Fold {
            bounds: FoldBounds {
                left: 1200.0,
                top: 0.0,
                right: 1250.0,
                bottom: 900.0,
            },
            orientation: FoldOrientation::Upright,
            separating: true,
            occlusion: FoldOcclusion::Hides,
        }),
    );
    rendered.wait(300);
    assert_eq!(
        baseline.differing_box(&rendered.frame()),
        None,
        "an upright fold outside the window draws the same pixels"
    );

    crate::ui_fold::apply_answer(&rendered.app, &lying_fold(450.0, 40.0, 1000.0, false));
    rendered.wait(300);
    assert_eq!(
        baseline.differing_box(&rendered.frame()),
        None,
        "a lying fold that separates nothing draws the same pixels"
    );

    crate::ui_fold::apply_answer(&rendered.app, &FoldAnswer::NoFoldKnown);
    rendered.wait(300);
    assert_eq!(
        baseline.differing_box(&rendered.frame()),
        None,
        "no fold draws the pixels the window drew before any fold was known"
    );
}

#[test]
fn an_upright_fold_starts_the_template_field_box_past_the_fold_clearance() {
    let (app, _host) = fresh_window_at(1000.0, 500.0);
    load_library(&app);
    let clearance = 50.0;
    apply_fold(&app, &upright_fold(550.0, 100.0, 500.0));
    open_settings(&app);
    settle();
    let boxes_found = boxes(&app, "TemplateEditor::field-box");
    let inputs = boxes(&app, "TemplateEditor::field-input");
    assert!(!boxes_found.is_empty(), "the template field box is drawn");
    assert!(!inputs.is_empty(), "the template field text is drawn");
    let (box_x, _box_y, box_width, _box_height) = boxes_found[0];
    let (input_x, _input_y, input_width, _input_height) = inputs[0];
    assert!(
        box_x >= 550.0 + clearance - 0.5,
        "the template field box starts at {box_x}, left of the fold free edge {}",
        550.0 + clearance
    );
    assert!(
        input_x >= box_x - 0.5 && input_x + input_width <= box_x + box_width + 0.5,
        "the template field text at {input_x}..{} stays inside its box at {box_x}..{}",
        input_x + input_width,
        box_x + box_width
    );
}

/// Gives true when two boxes overlap by more than half a pixel in both directions.
fn boxes_overlap(
    first: (f32, f32, f32, f32),
    second: (f32, f32, f32, f32),
) -> bool {
    let overlap_x = (first.0 + first.2).min(second.0 + second.2) - first.0.max(second.0);
    let overlap_y = (first.1 + first.3).min(second.1 + second.3) - first.1.max(second.1);
    return overlap_x > 0.5 && overlap_y > 0.5;
}

#[test]
fn an_upright_fold_keeps_the_settings_scrollbar_off_controls_and_out_of_a_hinge_at_both_text_sizes()
{
    const SPLIT_X: f32 = 550.0;
    const FOLD_LEFT: f32 = 500.0;
    const ROW_IDS: [&str; 8] = [
        "SettingsPage::row-box",
        "SettingsPage::switch-row",
        "SettingsPage::volume-row",
        "SettingsPage::invert-row",
        "SettingsPage::size-toggle",
        "SettingsPage::memory-row",
        "SettingsPage::permissions-row",
        "SettingsPage::licenses-row",
    ];
    const TEXT_IDS: [&str; 14] = [
        "SettingsPage::row-title",
        "SettingsPage::row-line",
        "SettingsSwitchRow::switch-title",
        "SettingsSwitchRow::switch-line",
        "SettingsPage::volume-title",
        "SettingsPage::volume-percent-text",
        "SettingsPage::size-title",
        "SettingsPage::size-line",
        "SettingsPage::memory-title",
        "SettingsPage::memory-line",
        "SettingsPage::permissions-title",
        "SettingsPage::permissions-line",
        "SettingsPage::licenses-title",
        "SettingsPage::licenses-line",
    ];
    for occlusion in [FoldOcclusion::Bends, FoldOcclusion::Hides] {
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(1000.0, 800.0);
            load_library(&app);
            apply_fold(&app, &upright_fold_with(SPLIT_X, 100.0, 800.0, occlusion));
            open_settings(&app);
            settle();
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);

            let bar = ElementHandle::find_by_element_type_name(&app, "Scrollbar")
                .map(|bar| return box_of(&bar))
                .find(|(x, _y, width, height)| return *width > 0.0 && *height > 0.0 && *x < SPLIT_X)
                .expect("the Settings list scrolls and shows its bar");
            match occlusion {
                FoldOcclusion::Bends => {
                    assert!(
                        (bar.0 + bar.2 - SPLIT_X).abs() < 0.5,
                        "{occlusion:?} at {scale} text: the bar ends at {}, not at the pane edge {SPLIT_X}",
                        bar.0 + bar.2
                    );
                }
                FoldOcclusion::Hides => {
                    assert!(
                        bar.0 + bar.2 <= FOLD_LEFT + 0.5,
                        "{occlusion:?} at {scale} text: the bar at {}..{} reaches into the hidden hinge from {FOLD_LEFT}",
                        bar.0,
                        bar.0 + bar.2
                    );
                    assert!(
                        (bar.0 + bar.2 - FOLD_LEFT).abs() < 0.5,
                        "{occlusion:?} at {scale} text: the bar ends at {}, not at the hinge edge {FOLD_LEFT}",
                        bar.0 + bar.2
                    );
                }
            }

            let mut obstacles: Vec<(&str, (f32, f32, f32, f32))> = Vec::new();
            for id in ["SettingSwitch::track", "SettingsVolumeSlider::handle"] {
                for element in ElementHandle::find_by_element_id(&app, id) {
                    let box_found = box_of(&element);
                    if box_found.2 > 0.0 && box_found.3 > 0.0 && box_found.0 < SPLIT_X {
                        obstacles.push((id, box_found));
                    }
                }
            }
            for id in ROW_IDS.into_iter().chain(TEXT_IDS) {
                for element in ElementHandle::find_by_element_id(&app, id) {
                    let box_found = box_of(&element);
                    if box_found.2 > 0.0 && box_found.3 > 0.0 && box_found.0 < SPLIT_X {
                        obstacles.push((id, box_found));
                    }
                }
            }
            assert!(
                obstacles
                    .iter()
                    .any(|(id, _)| return *id == "SettingSwitch::track"),
                "{occlusion:?} at {scale} text: the switch is drawn"
            );
            assert!(
                obstacles
                    .iter()
                    .any(|(id, _)| return *id == "SettingsVolumeSlider::handle"),
                "{occlusion:?} at {scale} text: the slider handle is drawn"
            );
            assert!(
                obstacles.iter().any(|(id, _)| return id.contains("title")),
                "{occlusion:?} at {scale} text: the Settings text is drawn"
            );
            for (id, box_found) in obstacles {
                assert!(
                    !boxes_overlap(bar, box_found),
                    "{occlusion:?} at {scale} text: the bar at {bar:?} overlaps {id} at {box_found:?}"
                );
            }
        }
    }
}

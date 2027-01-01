//! Cost tests of the song list's resize and update steps at a thousand and a hundred thousand songs.
//!
//! What:
//! each test opens a real window on one folder page of invented names at both sizes,
//! measures what one listener action asks of the window thread's allocator,
//! and checks the larger list costs no more than the smaller one.
//! Why:
//! a resize step and a screen update are on the path a listener waits for,
//! and measuring wrapped names must not walk the whole list each time.

use std::path::PathBuf;
use std::sync::Arc;

use music_player::command::Update;
use music_player::track_measure::TrackMeasure;
use slint::{
    ComponentHandle,
    Model,
};

use super::ui_window_thread_cost_tests::{
    Cost,
    cost_of,
};
use crate::ui_screen::{
    apply_update,
    project,
    update_state,
};
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
};

const FOLDER: &str = "Aster Vale";
const PHRASES: [&str; 6] = [
    "Moonlit river carries every lantern home again tonight ",
    "夜の川を渡って長い名前の歌が静かに響く",
    "أغنية طويلة الاسم كثيرا في الليل",
    "שיר עם שם ארוך מאוד בלילה",
    "月光下的长河把每一盏灯带回家",
    "Лунная река несёт каждый фонарь домой",
];

fn title_for(index: usize) -> String {
    let target = 10 + (index * 37) % 111;
    let suffix = format!(" {:05}", index % 100_000);
    let core_len = target - suffix.chars().count();
    let phrase = PHRASES[index % PHRASES.len()];
    let core: String = phrase.chars().cycle().take(core_len).collect();
    return format!("{core}{suffix}");
}

fn names(count: usize) -> Vec<String> {
    return (0..count)
        .map(|index| return format!("{FOLDER}/{}.flac", title_for(index)))
        .collect();
}

/// A window showing one folder page of `count` invented songs,
/// each with a second line.
fn shown_window(count: usize) -> (crate::AppWindow, Vec<String>) {
    let names: Vec<String> = names(count);
    let paths: Arc<Vec<PathBuf>> = Arc::new(
        names
            .iter()
            .map(|name| return PathBuf::from("/invented-library").join(name))
            .collect(),
    );
    let (app, _host) = fresh_window_at(1200.0, 800.0);
    apply_update(&app, &Update::Library(Arc::clone(&paths)));
    update_state(|state| {
        for path in paths.iter() {
            state.measures.insert(
                path.as_path(),
                TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    let queue: music_player::queue_names::QueueNames = names.clone().into();
    apply_update(&app, &Update::Queue(queue));
    settle();
    advance(16);
    return (app, names);
}

/// What one width step of the window asks of the allocator.
fn resize_step_cost(count: usize) -> Cost {
    let (app, _names) = shown_window(count);
    let generation_before: i32 = app.global::<crate::TrackLayout>().get_generation();
    let cost: Cost = cost_of(|| {
        app.window()
            .set_size(slint::LogicalSize::new(1204.0, 800.0));
        settle();
        advance(16);
    });
    let generation_after: i32 = app.global::<crate::TrackLayout>().get_generation();
    assert!(
        generation_after > generation_before,
        "the resize step reached the track layout"
    );
    return cost;
}

/// What one upright fold move of the window asks of the allocator.
fn fold_move_step_cost(count: usize) -> Cost {
    let (app, _names) = shown_window(count);
    let generation_before: i32 = app.global::<crate::TrackLayout>().get_generation();
    let fold = music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: 350.0,
            top: 0.0,
            right: 450.0,
            bottom: 800.0,
        },
        orientation: music_player::fold::FoldOrientation::Upright,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
    let cost: Cost = cost_of(|| {
        crate::ui_fold::apply_answer(&app, &fold);
        settle();
        advance(16);
    });
    let generation_after: i32 = app.global::<crate::TrackLayout>().get_generation();
    assert!(
        generation_after > generation_before,
        "the fold move reached the track layout"
    );
    return cost;
}

#[test]
fn one_fold_move_costs_the_same_at_a_thousand_and_a_hundred_thousand_songs() {
    let few: Cost = fold_move_step_cost(1_000);
    let many: Cost = fold_move_step_cost(100_000);
    println!("fold move: {few:?} at 1,000 songs, {many:?} at 100,000");
    assert!(
        many.allocations < few.allocations * 2 + 64,
        "one fold move: {} allocations at 1,000 songs, {} at 100,000",
        few.allocations,
        many.allocations
    );
}

#[test]
fn one_resize_step_costs_the_same_at_a_thousand_and_a_hundred_thousand_songs() {
    let few: Cost = resize_step_cost(1_000);
    let many: Cost = resize_step_cost(100_000);
    println!("resize step: {few:?} at 1,000 songs, {many:?} at 100,000");
    assert!(
        many.allocations < few.allocations * 2 + 64,
        "one resize step: {} allocations at 1,000 songs, {} at 100,000",
        few.allocations,
        many.allocations
    );
}

/// What one screen update with nothing changed asks of the allocator.
fn unchanged_update_cost(count: usize) -> Cost {
    let (app, _names) = shown_window(count);
    return cost_of(|| {
        project(&app);
        settle();
        advance(16);
    });
}

/// Allocations per song the unchanged update may ask for at 100,000 songs.
/// Why:
/// before names took two lines the update asked 50.017 per song;
/// with the two-line cache it asked 52.006,
/// and with the widths kept beside the rows it asks 48.011.
const UPDATE_ALLOCATIONS_PER_SONG_MAX: u64 = 50;
/// Fixed slack of the unchanged update's allocation bar.
/// Why:
/// the per-song path has a few allocations that do not scale with the list.
const UPDATE_ALLOCATIONS_SLACK: u64 = 10_000;

#[test]
fn an_unchanged_screen_update_does_not_pay_the_two_line_cost_on_every_song() {
    let cost: Cost = unchanged_update_cost(100_000);
    println!("unchanged update: {cost:?} at 100,000 songs");
    let bar: u64 = 100_000 * UPDATE_ALLOCATIONS_PER_SONG_MAX + UPDATE_ALLOCATIONS_SLACK;
    assert!(
        cost.allocations < bar,
        "an unchanged update asked {} allocations at 100,000 songs, over the bar of {bar}",
        cost.allocations
    );
}

/// What one song change in a shown folder asks of the allocator.
///
/// The list shows the first track playing,
/// then the second starts:
/// the first row stops being current,
/// the second becomes current,
/// and the deck names its place by the playing template.
fn song_change_cost(count: usize) -> Cost {
    let (app, names) = shown_window(count);
    apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(0),
            name: names[0].clone(),
            duration: 200.0,
        },
    );
    settle();
    advance(16);
    let cost: Cost = cost_of(|| {
        apply_update(
            &app,
            &Update::NowPlaying {
                index: Some(1),
                name: names[1].clone(),
                duration: 200.0,
            },
        );
        settle();
        advance(16);
    });
    let rows = app.get_track_rows();
    let stopped = rows.row_data(0).expect("the first row is drawn");
    let started = rows.row_data(1).expect("the second row is drawn");
    assert!(
        !stopped.current,
        "the row that stops is no longer the current row"
    );
    assert!(started.current, "the row that starts is the current row");
    assert!(
        app.get_deck_subtitle()
            .as_str()
            .starts_with(&format!("2 of {count}")),
        "the playing template names the new song's place"
    );
    assert_eq!(
        app.get_deck_title().as_str(),
        started.title.as_str(),
        "the deck names the new song"
    );
    return cost;
}

#[test]
fn a_song_change_costs_the_same_in_a_list_ten_times_as_long() {
    let few: Cost = song_change_cost(10_000);
    let many: Cost = song_change_cost(100_000);
    println!("song change: {few:?} at 10,000 songs, {many:?} at 100,000");
    assert!(
        many.allocations < few.allocations * 2 + 64,
        "one song change: {} allocations at 10,000 songs, {} at 100,000",
        few.allocations,
        many.allocations
    );
}

/// What:
/// `scroll_step_cost` sends one wheel step over the song list and counts what the window thread's property
/// system and row pool allocate while it settles.
/// Why:
/// every row in view is laid out while scrolling,
/// so one step prices the layouts added inside each row.
fn scroll_step_cost(app: &crate::AppWindow) -> (Cost, f32, i32, i32) {
    let scroll_before: f32 = app.global::<crate::TrackLayout>().get_scroll_y();
    let built_before: i32 = app.global::<crate::TrackLayout>().get_built_rows();
    let cost: Cost = cost_of(|| {
        app.window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(900.0, 300.0),
            });
        app.window()
            .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                position: slint::LogicalPosition::new(900.0, 300.0),
                delta_x: 0.0,
                delta_y: -120.0,
            });
        settle();
        advance(400);
    });
    let scroll_after: f32 = app.global::<crate::TrackLayout>().get_scroll_y();
    let built_after: i32 = app.global::<crate::TrackLayout>().get_built_rows();
    assert!(
        scroll_after < scroll_before - 1.0,
        "one wheel step scrolled the list from {scroll_before} to {scroll_after}"
    );
    return (cost, scroll_after, built_before, built_after);
}

/// One wheel step over a thousand songs counts its allocations,
/// scroll offset and built rows.
#[test]
fn one_scroll_step_counts_its_allocations_and_built_rows() {
    let (app, _names) = shown_window(1_000);
    let (cost, scroll, built_before, built_after) = scroll_step_cost(&app);
    println!(
        "SCROLL property-system allocations={} scroll={scroll:.1} built-before={built_before} built-after={built_after}",
        cost.allocations
    );
}

/// What:
/// `shown_rendered` builds the real window on the software renderer with a thousand invented songs and
/// their supporting lines.
/// Why:
/// one scroll step must be priced with the renderer that draws every row in view.
fn shown_rendered(count: usize) -> crate::ui_render_support::Rendered {
    let names: Vec<String> = names(count);
    let paths: Arc<Vec<PathBuf>> = Arc::new(
        names
            .iter()
            .map(|name| return PathBuf::from("/invented-library").join(name))
            .collect(),
    );
    let rendered = crate::ui_render_support::Rendered::new(1200, 800);
    apply_update(&rendered.app, &Update::Library(Arc::clone(&paths)));
    update_state(|state| {
        for path in paths.iter() {
            state.measures.insert(
                path.as_path(),
                TrackMeasure {
                    duration_secs: Some(200.0),
                    peak_dbtp: Some(-1.0),
                    peak_exact: true,
                },
            );
        }
    });
    let queue: music_player::queue_names::QueueNames = names.clone().into();
    apply_update(&rendered.app, &Update::Queue(queue));
    rendered.wait(16);
    return rendered;
}

/// One wheel step on the software renderer counts the allocations of the frame that draws it and the pixels
/// that changed.
#[test]
fn one_scroll_step_counts_its_rendered_pixels_and_allocations() {
    let rendered = shown_rendered(1_000);
    let before = rendered.frame();
    let scroll_before: f32 = rendered.app.global::<crate::TrackLayout>().get_scroll_y();
    rendered
        .app
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(900.0, 300.0),
        });
    rendered
        .app
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
            position: slint::LogicalPosition::new(900.0, 300.0),
            delta_x: 0.0,
            delta_y: -120.0,
        });
    rendered.wait(16);
    let mut drawn: bool = false;
    let cost: Cost = cost_of(|| {
        drawn = rendered.frame_after(16);
    });
    let after = rendered.frame();
    let scroll_after: f32 = rendered.app.global::<crate::TrackLayout>().get_scroll_y();
    assert!(
        scroll_after < scroll_before - 1.0,
        "one wheel step scrolled the rendered list from {scroll_before} to {scroll_after}"
    );
    assert!(drawn, "the scroll step asked for a frame");
    let changed_pixels: usize = before
        .pixels
        .iter()
        .zip(after.pixels.iter())
        .filter(|(left, right)| {
            return left.r != right.r || left.g != right.g || left.b != right.b;
        })
        .count();
    assert!(changed_pixels > 0, "the scroll step changed the picture");
    println!(
        "SCROLL software-renderer allocations={} changed-pixels={changed_pixels} scroll={scroll_after:.1} frame-drawn={drawn}",
        cost.allocations
    );
}

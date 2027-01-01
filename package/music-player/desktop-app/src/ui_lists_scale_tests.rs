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
    return shown_window_at(1200.0, 800.0, count);
}

/// A window of the given size showing one folder page of `count` invented songs,
/// each with a second line.
fn shown_window_at(
    width: f32,
    height: f32,
    count: usize,
) -> (crate::AppWindow, Vec<String>) {
    let names: Vec<String> = names(count);
    let paths: Arc<Vec<PathBuf>> = Arc::new(
        names
            .iter()
            .map(|name| return PathBuf::from("/invented-library").join(name))
            .collect(),
    );
    let (app, _host) = fresh_window_at(width, height);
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

/// What one pixel of scrolling inside a row asks of the allocator in a window of the given height.
/// Why:
/// a frame in which no new row comes into view must not pay for the rows in the pane,
/// so a pane with a few rows and one with eighteen must cost the same for that pixel.
fn one_pixel_scroll_cost(height: f32) -> Cost {
    let (app, _names) = shown_window_at(1200.0, height, 1_000);
    let position = slint::LogicalPosition::new(900.0, 80.0);
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position,
        });
    // Warm up the row widgets and the timers; this moves ten pixels within the first row.
    app.window()
        .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y: -10.0,
        });
    settle();
    advance(400);
    let before_scroll: f32 = -app.global::<crate::TrackLayout>().get_scroll_y();
    let before_built: i32 = app.global::<crate::TrackLayout>().get_built_rows();
    let cost: Cost = cost_of(|| {
        app.window()
            .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                position,
                delta_x: 0.0,
                delta_y: -1.0,
            });
        settle();
        advance(400);
    });
    let after_scroll: f32 = -app.global::<crate::TrackLayout>().get_scroll_y();
    let after_built: i32 = app.global::<crate::TrackLayout>().get_built_rows();
    assert!(
        after_scroll > before_scroll + 0.5,
        "one pixel of wheel scrolling moved the list from {before_scroll} to {after_scroll}"
    );
    assert_eq!(
        (before_scroll / 48.0).floor(),
        (after_scroll / 48.0).floor(),
        "the measured pixel stayed inside one row"
    );
    assert_eq!(
        before_built, after_built,
        "the measured pixel built no new row"
    );
    return cost;
}

#[test]
fn one_pixel_of_scrolling_costs_the_same_with_few_rows_and_a_full_pane() {
    let few: Cost = one_pixel_scroll_cost(120.0);
    let many: Cost = one_pixel_scroll_cost(800.0);
    println!("one pixel of scrolling: {few:?} in a short pane, {many:?} in a full pane");
    assert!(
        many.allocations < few.allocations * 2 + 64,
        "one pixel of scrolling asked {} allocations in a short pane and {} in a full pane",
        few.allocations,
        many.allocations
    );
}

//! Temporary measurement harness for the track list's own costs at 1,000,
//! 10,000 and 100,000 songs.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use music_player::command::Update;
use music_player::track_measure::TrackMeasure;
use slint::ComponentHandle;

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
use super::ui_window_thread_cost_tests::cost_of;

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

fn measure_size(label: &str, count: usize) {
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
    let opening_update = Update::Queue(queue);
    let opening_started = Instant::now();
    let opening_cost = cost_of(|| {
        apply_update(&app, &opening_update);
        settle();
        advance(16);
    });
    let opening_ms = opening_started.elapsed().as_secs_f64() * 1000.0;

    let unchanged_started = Instant::now();
    let unchanged_cost = cost_of(|| {
        project(&app);
        settle();
        advance(16);
    });
    let unchanged_ms = unchanged_started.elapsed().as_secs_f64() * 1000.0;

    let middle = count / 2;
    let playing_update = Update::NowPlaying {
        index: Some(middle),
        name: names[middle].clone(),
        duration: 200.0,
    };
    let playing_started = Instant::now();
    let playing_cost = cost_of(|| {
        apply_update(&app, &playing_update);
        settle();
        advance(16);
    });
    let playing_ms = playing_started.elapsed().as_secs_f64() * 1000.0;

    let resize_started = Instant::now();
    let resize_cost = cost_of(|| {
        app.window()
            .set_size(slint::LogicalSize::new(1204.0, 800.0));
        settle();
        advance(16);
    });
    let resize_ms = resize_started.elapsed().as_secs_f64() * 1000.0;

    println!(
        "MEASURE {label} {count}: opening {opening_ms:.3} ms {} allocs {} bytes; unchanged {unchanged_ms:.3} ms {} allocs {} bytes; playing {playing_ms:.3} ms {} allocs {} bytes; resize {resize_ms:.3} ms {} allocs {} bytes",
        opening_cost.allocations,
        opening_cost.bytes,
        unchanged_cost.allocations,
        unchanged_cost.bytes,
        playing_cost.allocations,
        playing_cost.bytes,
        resize_cost.allocations,
        resize_cost.bytes,
    );
}

#[test]
fn measure_1k() {
    measure_size("small", 1_000);
}

#[test]
fn measure_10k() {
    measure_size("middle", 10_000);
}

#[test]
fn measure_100k() {
    measure_size("large", 100_000);
}

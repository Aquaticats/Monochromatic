//! Temporary measurement of opening a long list and of a song change in it.
//!
//! Unapproved,
//! non-final,
//! and removed once the numbers are recorded in the report.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use music_player::command::Update;
use music_player::track_measure::TrackMeasure;
use slint::ComponentHandle;

use super::ui_window_thread_cost_tests::cost_of;
use crate::ui_screen::{
    apply_update,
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

fn run_one(count: usize) {
    let names: Vec<String> = names(count);
    let paths: Arc<Vec<PathBuf>> = Arc::new(
        names
            .iter()
            .map(|name| return PathBuf::from("/invented-library").join(name))
            .collect(),
    );
    let (app, _host) = fresh_window_at(1200.0, 800.0);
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
    let open_started: Instant = Instant::now();
    let open_cost = cost_of(|| {
        apply_update(&app, &Update::Library(Arc::clone(&paths)));
        apply_update(&app, &Update::Queue(queue));
        settle();
        advance(16);
    });
    let open_elapsed = open_started.elapsed();
    eprintln!(
        "measure open songs={count} allocations={} micros={}",
        open_cost.allocations,
        open_elapsed.as_micros()
    );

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

    let change_started: Instant = Instant::now();
    let change_cost = cost_of(|| {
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
    let change_elapsed = change_started.elapsed();
    eprintln!(
        "measure change songs={count} allocations={} micros={}",
        change_cost.allocations,
        change_elapsed.as_micros()
    );
}

#[test]
#[ignore]
fn measure_song_change_and_open_costs() {
    for count in [1_000, 10_000, 100_000] {
        run_one(count);
    }
}

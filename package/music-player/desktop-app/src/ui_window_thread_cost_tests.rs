//! What the window's thread pays for Settings and for a new list,
//! at more than one library size.
//!
//! What:
//! a counting allocator for the test build,
//! tests that the work of opening Settings,
//! of choosing a row of it,
//! of closing it and of taking a new list does not grow with the library,
//! and an ignored measurement that prints times,
//! allocations and bytes at 100,000 and 1,000,000 tracks.
//! Why:
//! all of it runs on the thread that draws the window,
//! where a walk over a million tracks is a pause a person sees.
//! An allocation count is the same on a loaded computer and an idle one,
//! so the tests judge counts and the measurement reports times beside them.

use std::alloc::{
    GlobalAlloc,
    Layout,
    System,
};
use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
};

use music_player::command::Update;

use crate::AppWindow;
use crate::scale_library_tests::build_library;
use crate::ui_screen::{
    apply_update,
    read_screen,
};

thread_local! {
    // How many times this thread asked the allocator for memory.
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
    // The bytes this thread asked for and has not given back.
    static LIVE_BYTES: Cell<i64> = const { Cell::new(0) };
}

/// The tracks each artist of the measured libraries holds.
const TRACKS_PER_ARTIST: usize = 1000;

/// The system's allocator,
/// counting what each thread asks of it.
struct CountingAllocator;

/// Adds to this thread's counts;
/// a thread that is ending has no counts left and is not counted.
fn count(
    asked: u64,
    bytes: i64,
) {
    let _ending: Result<(), std::thread::AccessError> =
        ALLOCATIONS.try_with(|cell| cell.set(cell.get() + asked));
    let _also_ending: Result<(), std::thread::AccessError> =
        LIVE_BYTES.try_with(|cell| cell.set(cell.get() + bytes));
}

// SAFETY: every call is handed to the system's allocator unchanged, and counting allocates nothing.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        count(1, layout.size() as i64);
        // SAFETY: the caller's promises are the system allocator's.
        return unsafe { System.alloc(layout) };
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        count(0, -(layout.size() as i64));
        // SAFETY: the pointer came from the system allocator through this type.
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        count(1, new_size as i64 - layout.size() as i64);
        // SAFETY: the pointer came from the system allocator through this type.
        return unsafe { System.realloc(pointer, layout, new_size) };
    }
}

#[global_allocator]
static COUNTING: CountingAllocator = CountingAllocator;

/// What one call cost the thread that made it.
#[derive(Clone, Copy, Debug)]
struct Cost {
    time: Duration,
    allocations: u64,
    kept_bytes: i64,
}

/// Runs `call` and says what it cost this thread.
fn cost_of(call: impl FnOnce()) -> Cost {
    let allocations: u64 = ALLOCATIONS.get();
    let bytes: i64 = LIVE_BYTES.get();
    let started: Instant = Instant::now();
    call();
    return Cost {
        time: started.elapsed(),
        allocations: ALLOCATIONS.get() - allocations,
        kept_bytes: LIVE_BYTES.get() - bytes,
    };
}

/// A list as the engine holds it:
/// the shared paths and the names that go with them.
struct List {
    tracks: Arc<Vec<PathBuf>>,
    names: Vec<String>,
}

/// A folder of ten tracks,
/// which the window shows,
/// and a second folder of `others` tracks,
/// which it does not.
/// Only the part that is not shown grows,
/// so whatever grows with it is work on the whole library.
fn two_folders(others: usize) -> List {
    let mut names: Vec<String> = (0..10).map(|track| return format!("A/{track}.flac")).collect();
    names.extend((0..others).map(|track| return format!("B/{track}.flac")));
    let tracks: Vec<PathBuf> = names.iter().map(|name| return PathBuf::from("/library").join(name)).collect();
    return List {
        tracks: Arc::new(tracks),
        names,
    };
}

/// The costs of the five things measured,
/// in the order a person does them.
const STEPS: [&str; 5] = [
    "a new library",
    "a new queue",
    "Settings opens",
    "a row of Settings is chosen",
    "Settings closes",
];

/// Gives the window `list` and then takes the five steps once.
fn steps(
    app: &AppWindow,
    list: &List,
) -> [Cost; 5] {
    // The names are copied here, outside what is measured, as the engine hands each queue its own.
    let paths: Update = Update::Library(Arc::clone(&list.tracks));
    let names: Update = Update::Queue(list.names.clone().into());
    return [
        cost_of(|| apply_update(app, &paths)),
        cost_of(|| apply_update(app, &names)),
        cost_of(|| app.invoke_open_settings()),
        cost_of(|| app.invoke_settings_select_template(1)),
        cost_of(|| app.invoke_settings_back()),
    ];
}

/// A window with its callbacks wired,
/// as the application wires them.
fn window() -> AppWindow {
    let (app, _host) = crate::ui_test_support::fresh_window_at(1280.0, 800.0);
    return app;
}

#[test]
fn settings_and_a_new_list_cost_the_same_allocations_in_a_larger_library() {
    let app = window();
    let small: List = two_folders(1_000);
    let large: List = two_folders(100_000);
    // The first round builds what is built once in a process.
    let _first: [Cost; 5] = steps(&app, &small);
    let in_small: [Cost; 5] = steps(&app, &small);
    let in_large: [Cost; 5] = steps(&app, &large);
    for (step, (few, many)) in STEPS.iter().zip(in_small.iter().zip(in_large.iter())) {
        // The page index grows its two lists by doubling, a handful of requests for a hundred times the tracks.
        assert!(
            many.allocations < few.allocations * 2 + 64,
            "{step}: {} allocations with 1,000 tracks, {} with 100,000",
            few.allocations,
            many.allocations
        );
    }
}

#[test]
fn a_new_list_is_shared_with_the_window_and_not_copied() {
    let app = window();
    let list: List = two_folders(1_000);
    apply_update(&app, &Update::Library(Arc::clone(&list.tracks)));
    let queue: music_player::queue_names::QueueNames = list.names.clone().into();
    let first_name: *const String = queue.as_ptr();
    apply_update(&app, &Update::Queue(queue));
    let state = read_screen();
    assert!(std::ptr::eq(state.paths.as_ptr(), list.tracks.as_ptr()), "the paths were copied");
    assert!(std::ptr::eq(state.names.as_ptr(), first_name), "the names were copied");
}

#[test]
#[ignore = "a measurement, run by name"]
fn measure_what_the_window_thread_pays() {
    let app = window();
    for artists in [100, 1_000] {
        let library = build_library(artists, TRACKS_PER_ARTIST);
        let list: List = List {
            tracks: Arc::new(library.paths()),
            names: library.names.clone(),
        };
        let before: i64 = LIVE_BYTES.get();
        let _first: [Cost; 5] = steps(&app, &list);
        let held: i64 = LIVE_BYTES.get() - before;
        let mut rounds: Vec<[Cost; 5]> = Vec::new();
        for _ in 0..7 {
            rounds.push(steps(&app, &list));
        }
        println!("== {} tracks: {held} bytes more on the window thread with the list shown ==", list.names.len());
        // Two costs of a new list that the steps above leave out: its names, which the engine leaves for the window's
        // thread to make, and freeing the list it replaces.
        let named: Cost = cost_of(|| {
            let _names: Vec<String> = music_player::relpath::relative_display_paths_in(
                &list.tracks,
                Some(std::path::Path::new("/library")),
            );
        });
        let replaced: Vec<PathBuf> = list.tracks.to_vec();
        let freed: Cost = cost_of(|| drop(replaced));
        println!(
            "  names made and dropped {:.3} ms, a replaced list of paths freed {:.3} ms",
            named.time.as_secs_f64() * 1000.0,
            freed.time.as_secs_f64() * 1000.0
        );
        for (position, step) in STEPS.iter().enumerate() {
            let mut times: Vec<Duration> = rounds.iter().map(|round| return round[position].time).collect();
            times.sort();
            println!(
                "  {step:<28} {:>10.3} ms (min {:.3}, max {:.3}), {} allocations, {} bytes kept",
                times[times.len() / 2].as_secs_f64() * 1000.0,
                times[0].as_secs_f64() * 1000.0,
                times[times.len() - 1].as_secs_f64() * 1000.0,
                rounds[6][position].allocations,
                rounds[6][position].kept_bytes
            );
        }
    }
}

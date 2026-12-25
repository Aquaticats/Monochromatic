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
use music_player::queue::Queue;

use crate::AppWindow;
use crate::scale_library_tests::build_library;
use crate::ui_screen::{
    apply_update,
    read_screen,
};

thread_local! {
    // How many times this thread asked the allocator for memory.
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
    // How many times this thread gave memory back.
    static FREES: Cell<u64> = const { Cell::new(0) };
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
        let _ending: Result<(), std::thread::AccessError> =
            FREES.try_with(|cell| cell.set(cell.get() + 1));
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
pub(crate) struct Cost {
    pub(crate) time: Duration,
    pub(crate) allocations: u64,
    kept_bytes: i64,
}

/// Runs `call` and says what it cost this thread.
pub(crate) fn cost_of(call: impl FnOnce()) -> Cost {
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
    let mut names: Vec<String> = (0..10)
        .map(|track| return format!("A/{track}.flac"))
        .collect();
    names.extend((0..others).map(|track| return format!("B/{track}.flac")));
    let tracks: Vec<PathBuf> = names
        .iter()
        .map(|name| return PathBuf::from("/library").join(name))
        .collect();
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
    return steps_of(app, &[paths, names]);
}

/// The five steps once,
/// the new list reaching the window in `updates`.
fn steps_of(
    app: &AppWindow,
    updates: &[Update; 2],
) -> [Cost; 5] {
    return [
        cost_of(|| apply_update(app, &updates[0])),
        cost_of(|| apply_update(app, &updates[1])),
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
    assert!(
        std::ptr::eq(state.paths.as_ptr(), list.tracks.as_ptr()),
        "the paths were copied"
    );
    assert!(
        std::ptr::eq(state.names.as_ptr(), first_name),
        "the names were copied"
    );
}

/// The folder of the engine's lists in these tests.
const LIBRARY: &str = "/library";

/// The list as the engine has it once a folder was read:
/// in its queue,
/// made by the queue's own steps.
pub(crate) fn engine_queue(tracks: &[PathBuf]) -> Queue {
    let mut queue: Queue = Queue::new();
    queue.set_display_root(Some(PathBuf::from(LIBRARY)));
    queue.set_tracks(tracks.to_vec());
    return queue;
}

/// The two messages a new list reaches the window with.
fn new_list(tracks: &[PathBuf]) -> [Update; 2] {
    let queue: Queue = engine_queue(tracks);
    return [
        Update::Library(queue.shared_tracks()),
        Update::Queue(queue.names()),
    ];
}

/// What the window's thread asks of the allocator and gives back to it for the new list in `updates`,
/// with the messages themselves let go of afterwards,
/// as the event loop does.
fn taking(
    app: &AppWindow,
    updates: [Update; 2],
) -> (u64, u64) {
    let allocations: u64 = ALLOCATIONS.get();
    let frees: u64 = FREES.get();
    for update in updates {
        apply_update(app, &update);
    }
    return (ALLOCATIONS.get() - allocations, FREES.get() - frees);
}

#[test]
fn the_names_and_the_page_index_of_an_engine_list_are_held_once() {
    let app = window();
    let list: List = two_folders(1_000);
    let queue: Queue = engine_queue(&list.tracks);
    apply_update(&app, &Update::Library(queue.shared_tracks()));
    apply_update(&app, &Update::Queue(queue.names()));
    let state = read_screen();
    assert_eq!(
        *state.names, list.names,
        "the engine's names are the display names"
    );
    assert!(
        std::ptr::eq(state.names.as_ptr(), queue.names().as_ptr()),
        "the window holds names of its own"
    );
    assert!(
        Arc::ptr_eq(&state.page_index, &queue.names().pages()),
        "the window holds a page index of its own"
    );
}

#[test]
fn a_new_queue_of_the_engine_asks_nothing_of_the_window_thread_that_grows_with_the_library() {
    let app = window();
    let small: List = two_folders(1_000);
    let large: List = two_folders(100_000);
    // The first list builds what is built once in a process.
    let _first: (u64, u64) = taking(&app, new_list(&small.tracks));
    let (in_small, _replaced_small) = taking(&app, new_list(&small.tracks));
    let (in_large, _small_again) = taking(&app, new_list(&large.tracks));
    // Here the list that is replaced is the large one, and the window holds the last of it.
    let (_again_small, replaced_large) = taking(&app, new_list(&small.tracks));
    let (_once_more, replaced_small) = taking(&app, new_list(&small.tracks));
    assert!(
        in_large < in_small * 2 + 64,
        "{in_small} allocations for a new list of 1,000 tracks, {in_large} for one of 100,000"
    );
    assert!(
        replaced_large < replaced_small * 2 + 64,
        "{replaced_small} blocks freed when a list of 1,000 tracks is replaced, {replaced_large} for one of 100,000"
    );
}

/// The median,
/// the smallest and the largest of `times`,
/// in milliseconds.
/// What the engine tells the window after a song was added,
/// deleted or renamed:
/// the list and the rows as they stand now,
/// with the selected row kept.
/// `Update::Reconciled { .. }` builds the message with its named fields.
fn edited_list(tracks: &[PathBuf]) -> [Update; 2] {
    let queue: Queue = engine_queue(tracks);
    return [
        Update::Library(queue.shared_tracks()),
        Update::Reconciled {
            names: queue.names(),
            index: Some(0),
            name: queue.names()[0].clone(),
            duration: 0.0,
        },
    ];
}

/// A change of the folder reaches the window as [`edited_list`],
/// which takes another way in than a new queue does.
#[test]
fn an_edited_list_asks_nothing_of_the_window_thread_that_grows_with_the_library() {
    let app = window();
    let small: List = two_folders(1_000);
    let large: List = two_folders(100_000);
    let _first: (u64, u64) = taking(&app, edited_list(&small.tracks));
    let (in_small, _replaced_small) = taking(&app, edited_list(&small.tracks));
    let (in_large, _small_again) = taking(&app, edited_list(&large.tracks));
    let (_again_small, replaced_large) = taking(&app, edited_list(&small.tracks));
    let (_once_more, replaced_small) = taking(&app, edited_list(&small.tracks));
    assert!(
        in_large < in_small * 2 + 64,
        "{in_small} allocations for an edited list of 1,000 tracks, {in_large} for one of 100,000"
    );
    assert!(
        replaced_large < replaced_small * 2 + 64,
        "{replaced_small} blocks freed when a list of 1,000 tracks is replaced, {replaced_large} for one of 100,000"
    );
}

fn spread(mut times: Vec<Duration>) -> (f64, f64, f64) {
    times.sort();
    let milliseconds = |at: usize| return times[at].as_secs_f64() * 1000.0;
    return (
        milliseconds(times.len() / 2),
        milliseconds(0),
        milliseconds(times.len() - 1),
    );
}

#[test]
#[ignore = "a measurement, run by name"]
fn measure_what_the_window_thread_pays() {
    let app = window();
    for artists in [100, 1_000] {
        // The names of the three numbers `spread` gives differ between their two uses.
        let tracks: Vec<PathBuf> = build_library(artists, TRACKS_PER_ARTIST).paths();
        let mut rounds: Vec<[Cost; 5]> = Vec::new();
        let mut prepared: Vec<Cost> = Vec::new();
        let mut shown: Vec<Duration> = Vec::new();
        // One round that is not reported builds what is built once; each later one replaces a list of this size.
        for round in 0..8 {
            let copy: Vec<PathBuf> = tracks.clone();
            // What the thread that reads a folder does before the list is handed over, on a thread of its own as
            // there: names made on the window's thread would share its part of the allocator, and freeing them
            // behind the window's back would slow the steps measured after it.
            let reading = std::thread::spawn(move || {
                let mut queue: Queue = Queue::new();
                queue.set_display_root(Some(PathBuf::from(LIBRARY)));
                let preparing: Cost = cost_of(|| queue.set_tracks(copy));
                return (queue, preparing);
            });
            let (queue, preparing): (Queue, Cost) = reading.join().expect("the list is prepared");
            let updates: [Update; 2] = [
                Update::Library(queue.shared_tracks()),
                Update::Queue(queue.names()),
            ];
            drop(queue);
            let costs: [Cost; 5] = steps_of(&app, &updates);
            if round > 0 {
                shown.push(preparing.time + costs[0].time + costs[1].time);
                prepared.push(preparing);
                rounds.push(costs);
            }
        }
        println!("== {} tracks ==", tracks.len());
        let (typical, shortest, longest) =
            spread(prepared.iter().map(|cost| return cost.time).collect());
        println!(
            "  preparing the list {typical:.3} ms (min {shortest:.3}, max {longest:.3}), {} allocations, {} bytes kept",
            prepared[6].allocations, prepared[6].kept_bytes
        );
        let (usual, quickest, slowest) = spread(shown);
        println!("  prepared and shown {usual:.3} ms (min {quickest:.3}, max {slowest:.3})");
        for (position, step) in STEPS.iter().enumerate() {
            let (median, least, most) = spread(
                rounds
                    .iter()
                    .map(|round| return round[position].time)
                    .collect(),
            );
            println!(
                "  {step:<28} {median:>10.3} ms (min {least:.3}, max {most:.3}), {} allocations",
                rounds[6][position].allocations
            );
        }
    }
}

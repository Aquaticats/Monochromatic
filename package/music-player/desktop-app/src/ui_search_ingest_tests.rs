//! D111 on the testing backend:
//! Search while a deliberately slow scan adds tracks in batches.
//!
//! What:
//! the real window,
//! the real Search service and its feeder run on the testing backend.
//! A query is typed through the window's own callback while the feeder adds a batch every 80 ms;
//! answers are applied the way the event loop would apply them.
//! Why:
//! D111 says the open Search page must show results for the tracks known at that moment,
//! then for the tracks
//! that arrive,
//! keep the query,
//! update the one rows model in place,
//! and not move the row the user is about to tap.
//! A scan that has not finished must not claim "no results".

use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use i_slint_backend_testing::init_no_event_loop;
use music_player::search_feed::feed_library;
use music_player::search_service::SearchAnswer;
use slint::{
    ComponentHandle,
    Model,
};

use crate::AppWindow;
use crate::ui_screen::read_state;
use crate::ui_screen_view::Route;
use crate::ui_search::{
    install,
    service,
    wire_route,
};
use crate::ui_search_apply::apply_answer;
use crate::ui_search_model::SEARCH_SCANNING_TITLE;
use crate::ui_test_support::logged_by;
use music_player::wine_hang_trace::{
    trace,
    watchdog,
};

/// How long a test waits for the window to show what it expects.
const PATIENCE: Duration = Duration::from_secs(20);

/// What:
/// `Scan` is the window under test with the answers its Search service produced and not yet applied.
/// Why:
/// the event loop is not running,
/// so the test applies answers itself,
/// in the order they were produced.
struct Scan {
    /// The window.
    app: AppWindow,
    /// Answers waiting to be applied.
    inbox: Arc<Mutex<Vec<SearchAnswer>>>,
}

/// Methods of `Scan`.
impl Scan {
    /// What:
    /// `new` builds the window on the testing backend,
    /// starts the service and opens the Search route.
    /// Why:
    /// every case starts from an open,
    /// empty Search page.
    fn new() -> Scan {
        use std::sync::OnceLock;
        static WATCHDOG: OnceLock<()> = OnceLock::new();
        let _started = WATCHDOG.get_or_init(|| {
            watchdog(10);
        });
        trace("new:start");
        init_no_event_loop();
        trace("new:after-init");
        let app: AppWindow = AppWindow::new().expect("the window builds on the testing backend");
        trace("new:after-window");
        app.window().set_size(slint::LogicalSize::new(850.0, 900.0));
        let inbox: Arc<Mutex<Vec<SearchAnswer>>> = Arc::new(Mutex::new(Vec::new()));
        let sink: Arc<Mutex<Vec<SearchAnswer>>> = Arc::clone(&inbox);
        trace("new:before-install");
        install(&app, move |answer| {
            trace("deliver:before-lock");
            if let Ok(mut waiting) = sink.lock() {
                waiting.push(answer);
            }
            trace("deliver:after-lock");
        });
        trace("new:after-install");
        wire_route(&app);
        trace("new:after-wire-route");
        app.invoke_open_search();
        trace("new:after-invoke-open-search");
        assert_eq!(app.get_route(), Route::Search.to_int());
        trace("new:done");
        return Scan {
            app,
            inbox,
        };
    }

    /// What:
    /// `pump` applies waiting answers until `done` is true.
    /// Why:
    /// it stands in for the event loop that delivers answers in production.
    fn pump(
        &self,
        done: impl Fn(&AppWindow) -> bool,
    ) {
        trace("pump:enter");
        let deadline: Instant = Instant::now() + PATIENCE;
        loop {
            trace("pump:before-lock");
            let waiting: Vec<SearchAnswer> = match self.inbox.lock() {
                Ok(mut inbox) => std::mem::take(&mut *inbox),
                Err(_) => Vec::new(),
            };
            trace("pump:after-lock");
            for answer in waiting {
                trace("pump:before-apply");
                apply_answer(&self.app, answer);
                trace("pump:after-apply");
            }
            trace("pump:before-done");
            let finished = done(&self.app);
            trace("pump:after-done");
            if finished {
                trace("pump:return");
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the window never showed the expected state"
            );
            trace("pump:before-sleep");
            std::thread::sleep(Duration::from_millis(5));
            trace("pump:after-sleep");
        }
    }

    /// What:
    /// `type_query` types a query through the window's own callback.
    /// Why:
    /// this is the path a keystroke takes.
    fn type_query(
        &self,
        text: &str,
    ) {
        trace("type_query:before");
        self.app.invoke_search_query_edited(text.into());
        trace("type_query:after");
    }

    /// What:
    /// `titles` lists the first segment of every shown row title.
    /// Why:
    /// the tests compare what is shown,
    /// not how it is stored.
    fn titles(&self) -> Vec<String> {
        let rows = self.app.get_search_rows();
        return (0..rows.row_count())
            .filter_map(|position| return rows.row_data(position))
            .map(|row| {
                return row
                    .title_segments
                    .iter()
                    .map(|segment| return segment.text.to_string())
                    .collect::<String>();
            })
            .collect();
    }
}

/// Temporary probe:
/// join a thread that has already exited.
#[test]
fn probe_join_exited_thread() {
    trace("probe:start");
    let handle = std::thread::spawn(|| {
        trace("probe:thread");
    });
    std::thread::sleep(Duration::from_millis(300));
    trace("probe:after-sleep-before-join");
    let _ = handle.join();
    trace("probe:after-join");
}

/// Temporary probe:
/// join a thread that is still running.
#[test]
fn probe_join_running_thread() {
    trace("probe2:start");
    let handle = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        trace("probe2:thread");
    });
    trace("probe2:before-join");
    let _ = handle.join();
    trace("probe2:after-join");
}

/// Temporary probe:
/// a thread woken from channel recv,
/// then joined.
#[test]
fn probe_join_after_channel_recv() {
    trace("probe3:start");
    let (sender, receiver) = std::sync::mpsc::channel::<u8>();
    let handle = std::thread::spawn(move || {
        let _ = receiver.recv();
        trace("probe3:after-recv");
    });
    std::thread::sleep(Duration::from_millis(100));
    let _ = sender.send(1);
    std::thread::sleep(Duration::from_millis(300));
    trace("probe3:before-join");
    let _ = handle.join();
    trace("probe3:after-join");
}

/// Temporary probe:
/// a thread woken from channel recv_timeout,
/// then joined.
#[test]
fn probe_join_after_channel_recv_timeout() {
    trace("probe4:start");
    let (sender, receiver) = std::sync::mpsc::channel::<u8>();
    let handle = std::thread::spawn(move || {
        let _ = receiver.recv_timeout(Duration::from_secs(3600));
        trace("probe4:after-recv");
    });
    std::thread::sleep(Duration::from_millis(100));
    let _ = sender.send(1);
    std::thread::sleep(Duration::from_millis(300));
    trace("probe4:before-join");
    let _ = handle.join();
    trace("probe4:after-join");
}

/// Temporary probe:
/// a thread woken by unpark,
/// then joined,
/// with thread handle state.
#[cfg(windows)]
#[test]
fn probe_join_after_park() {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Threading::{
        GetExitCodeThread,
        WaitForSingleObject,
    };
    trace("probe5:start");
    let handle = std::thread::spawn(|| {
        std::thread::park();
        trace("probe5:after-park");
    });
    std::thread::sleep(Duration::from_millis(100));
    handle.thread().unpark();
    std::thread::sleep(Duration::from_millis(300));
    let raw = handle.as_raw_handle();
    let wait = unsafe { WaitForSingleObject(HANDLE(raw.0), 0) };
    let mut code: u32 = 0;
    let ok = unsafe { GetExitCodeThread(HANDLE(raw.0), &mut code) };
    eprintln!("[trace] probe5 wait0={wait:?} exit_ok={ok:?} exit_code={code}");
    trace("probe5:before-join");
    let _ = handle.join();
    trace("probe5:after-join");
}

/// Temporary probe:
/// a thread woken from channel recv,
/// then joined,
/// with thread handle state.
#[cfg(windows)]
#[test]
fn probe_join_after_channel_recv_handle_state() {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Threading::{
        GetExitCodeThread,
        WaitForSingleObject,
    };
    trace("probe6:start");
    let (sender, receiver) = std::sync::mpsc::channel::<u8>();
    let handle = std::thread::spawn(move || {
        let _ = receiver.recv();
        trace("probe6:after-recv");
    });
    std::thread::sleep(Duration::from_millis(100));
    let _ = sender.send(1);
    std::thread::sleep(Duration::from_millis(300));
    let raw = handle.as_raw_handle();
    let wait = unsafe { WaitForSingleObject(HANDLE(raw.0), 0) };
    let mut code: u32 = 0;
    let ok = unsafe { GetExitCodeThread(HANDLE(raw.0), &mut code) };
    eprintln!("[trace] probe6 wait0={wait:?} exit_ok={ok:?} exit_code={code}");
    trace("probe6:before-join");
    let _ = handle.join();
    trace("probe6:after-join");
}

/// What:
/// `library` builds `batches` batches of `per_batch` tracks named `Artist/Trk NNNN.flac`,
/// with a track named plainly `Trk` placed in batch index `best_in`.
/// `None` leaves that plain track out;
/// `Some` outside `0..batches` panics instead of silently omitting a track a test asked for.
/// Why:
/// the plain name is a whole-name match,
/// which ranks above every numbered name,
/// so it lands at the top when it arrives.
fn library(
    batches: usize,
    per_batch: usize,
    best_in: Option<usize>,
) -> Vec<String> {
    let plain_track_number: Option<usize> = match best_in {
        Some(batch) => {
            assert!(
                batch < batches,
                "plain track batch {batch} is outside the {batches} batches built"
            );
            Some(batch * per_batch)
        }
        None => None,
    };
    let mut names: Vec<String> = Vec::new();
    for number in 0..batches * per_batch {
        if plain_track_number == Some(number) {
            names.push("Artist/Trk.flac".to_string());
        } else {
            names.push(format!("Artist/Trk {number:04}.flac"));
        }
    }
    return names;
}

/// What:
/// Typing while the scan runs shows the known tracks,
/// then the new ones,
/// in the same rows model,
/// with the query kept.
/// Why:
/// D111:
/// results for the tracks already known and later for the new ones,
/// refreshed in place.
#[test]
fn results_grow_in_place_while_a_slow_scan_adds_tracks() {
    let scan: Scan = Scan::new();
    let running = service().expect("the service is installed");
    feed_library(
        &running,
        Arc::new(library(6, 100, None)),
        100,
        Duration::from_millis(80),
    );
    scan.pump(|_| return running.track_count() > 0);
    scan.type_query("trk");
    scan.pump(|app| return app.get_search_rows().row_count() > 0);
    let early_rows = scan.app.get_search_rows();
    let early_count: usize = early_rows.row_count();
    assert!(
        early_count > 0 && early_count < 500,
        "the first answer showed {early_count} rows"
    );
    scan.pump(|app| return app.get_search_rows().row_count() == 500);
    assert_eq!(
        early_rows.row_count(),
        500,
        "the same rows model grew; it was updated in place"
    );
    assert_eq!(
        scan.app.get_search_query().as_str(),
        "trk",
        "the refresh leaves the query alone"
    );
    let results = read_state(|state| return state.search_ui.results.len());
    assert_eq!(
        results, 500,
        "the cap of five hundred applies to the grown library"
    );
}

/// What:
/// A query that matches nothing yet shows the scanning copy while the scan runs,
/// and the verdict after it ends.
/// Why:
/// D69:
/// a partial scan cannot establish that no name matches.
#[test]
fn no_match_is_not_claimed_before_the_scan_is_complete() {
    let scan: Scan = Scan::new();
    let running = service().expect("the service is installed");
    trace("no_match:before-feed");
    feed_library(
        &running,
        Arc::new(library(5, 100, None)),
        100,
        Duration::from_millis(100),
    );
    trace("no_match:after-feed");
    scan.pump(|_| return running.track_count() > 0);
    scan.type_query("zzzz");
    scan.pump(|app| return app.get_search_status_title().as_str() == SEARCH_SCANNING_TITLE);
    scan.pump(|app| {
        return app
            .get_search_status_title()
            .as_str()
            .starts_with("No results for");
    });
    assert_eq!(scan.titles().len(), 0);
}

/// What:
/// When a better match arrives while the user has scrolled,
/// the list is anchored so the first visible row keeps its place.
/// Why:
/// D111:
/// the row the user is about to tap must not move.
#[test]
fn a_better_match_arriving_does_not_move_the_row_in_view() {
    let scan: Scan = Scan::new();
    let running = service().expect("the service is installed");
    feed_library(
        &running,
        Arc::new(library(4, 100, Some(3))),
        100,
        Duration::from_millis(150),
    );
    scan.pump(|_| return running.track_count() >= 100);
    scan.type_query("trk");
    scan.pump(|app| return app.get_search_rows().row_count() >= 100);
    // The user has scrolled two rows down.
    scan.app.set_search_scroll_y(-144.0);
    let tick_before: i32 = scan.app.get_search_anchor_tick();
    scan.pump(|app| return app.get_search_rows().row_count() == 400);
    assert_eq!(
        scan.titles()[0],
        "Trk",
        "the whole-name match ranks first once it arrives"
    );
    assert!(
        scan.app.get_search_anchor_tick() > tick_before,
        "the list was anchored after the re-rank"
    );
    assert_eq!(
        scan.app.get_search_anchor_offset(),
        144.0 + 72.0,
        "one row was inserted above the first visible row"
    );
}

/// What:
/// An answer to an older query is dropped.
/// Why:
/// a slow ranking must never overwrite the rows of a newer query.
#[test]
fn an_answer_to_an_older_query_is_dropped() {
    trace("older:start");
    let scan: Scan = Scan::new();
    let running = service().expect("the service is installed");
    trace("older:before-feed");
    feed_library(&running, Arc::new(library(1, 50, Some(0))), 50, Duration::ZERO);
    trace("older:after-feed");
    scan.pump(|_| return running.track_count() == 50);
    trace("older:after-pump-tracks");
    scan.type_query("trk");
    trace("older:after-type");
    scan.pump(|app| return app.get_search_rows().row_count() == 50);
    trace("older:after-pump-rows");
    let old_answer: SearchAnswer = SearchAnswer {
        sequence: 0,
        query: "trk".to_string(),
        state: search_core::search_results::SearchState::NoMatch("trk".to_string()),
        known_tracks: 50,
        complete: true,
        refresh: false,
    };
    trace("older:before-old-apply");
    apply_answer(&scan.app, old_answer);
    trace("older:after-old-apply");
    assert_eq!(scan.app.get_search_rows().row_count(), 50);
    trace("older:test-done");
}

/// What:
/// An applied answer writes one `ui_state` line that carries the query and the highlighted result.
/// Why:
/// the end-to-end run waits for that line to know the answer is on screen;
/// without it the run had to sleep,
/// and a key pressed before the answer moved the keyboard off the query field.
#[test]
fn an_applied_answer_writes_a_state_line_with_the_query_and_the_highlighted_result() {
    trace("applied:start");
    let scan: Scan = Scan::new();
    let running = service().expect("the service is installed");
    trace("applied:before-feed");
    feed_library(&running, Arc::new(library(1, 50, Some(0))), 50, Duration::ZERO);
    trace("applied:after-feed");
    scan.pump(|_| return running.track_count() >= 50);
    trace("applied:after-pump-tracks");
    scan.type_query("trk");
    trace("applied:after-type");
    let log: String = logged_by(|| scan.pump(|app| return app.get_search_rows().row_count() > 0));
    trace("applied:after-logged");
    let answered: bool = log.lines().any(|line| {
        return line.contains("ui_state ")
            && line.contains("\"reason\":\"search-answer\"")
            && line.contains("\"search_query\":\"trk\"")
            && line.contains("\"search_ring\":0");
    });
    assert!(
        answered,
        "a search-answer state line with the query and ring 0 was logged: {log}"
    );
}

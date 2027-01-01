//! Shared helpers of the window tests:
//! the testing-backend setup,
//! the wired test window,
//! the synthetic library and the focus and element queries.
//!
//! What:
//! `fresh_window_at` and `wire_test_window` build a window with a recording host,
//! `load_library` gives it the invented queue,
//! and `focus_label`,
//! `elements_under`,
//! `only_under` and `tab_labels` read what the window shows.
//! The sibling files hold the test clock (`ui_test_clock`),
//! the recording host (`ui_test_recording_host`),
//! and the key presses (`ui_test_key_presses`),
//! in that order.
//! Why:
//! every shortcut and layout test is run through the window's own callbacks and properties,
//! so the tests share one setup and one recording host instead of each file inventing its own.

/// Imports the cell that remembers whether the testing platform was installed on this thread.
use std::cell::Cell;
/// Imports the thread-local storage that gives each test thread one cache folder.
/// What:
/// `thread_local!` declares a variable each thread has its own copy of (sibling:
/// a `static` is shared by every thread).
/// Why:
/// a test's next window must find the cache file its earlier window wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // each test runs in its own process under nextest; a module-level `let` is already per test
/// ```
use std::cell::RefCell as ThreadCacheCell;
/// Imports the shared ownership type that shares the recording host with the test.
use std::rc::Rc;
/// Imports the atomic counter that numbers each test thread's cache folder.
/// What:
/// `AtomicUsize` is an integer two threads may change without a lock (sibling `Cell` is one thread only);
/// `Ordering` names the memory order its operations take.
/// Why:
/// two window-test threads running at once need different cache folder names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextCacheFolder = 0; // the event loop is single-threaded; this is `++nextCacheFolder`
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Imports the component handle that shows the window and reaches its globals.
use slint::ComponentHandle;
/// Imports the window event that marks the window active.
use slint::platform::WindowEvent;

/// Imports the window under test.
use crate::AppWindow;
/// Imports the host trait that the wired callbacks take.
use crate::ui_host::Host;
/// Imports the projection and the state updater of the screen.
use crate::ui_screen::{
    project,
    update_state,
};
/// Imports the screen state that tests fill.
use crate::ui_screen_view::ScreenState;
/// Imports the element handle for the row helpers.
use i_slint_backend_testing::ElementHandle;
/// The test clock and frame settling (`src/ui_test_clock.rs`).
#[path = "ui_test_clock.rs"]
mod clock;
/// File details model helpers (`src/ui_test_file_details.rs`).
#[path = "ui_test_file_details.rs"]
mod file_details;
/// What a screen reader is given for the focused element (`src/ui_test_focused_element.rs`).
#[path = "ui_test_focused_element.rs"]
mod focused_element;
/// Key presses,
/// releases and chords for the window tests (`src/ui_test_key_presses.rs`).
#[path = "ui_test_key_presses.rs"]
mod key_presses;
/// Log capture for tests that read the window's own log lines.
#[path = "ui_test_logging.rs"]
mod logging;
/// A recording host for the window tests (`src/ui_test_recording_host.rs`).
#[path = "ui_test_recording_host.rs"]
mod recording_host;
/// Re-exports the test clock and settling under the support path the window tests use.
pub(crate) use clock::{
    advance,
    settle,
};
/// Re-exports the File details model helpers.
pub(crate) use file_details::{
    file_details_rows,
    file_details_value,
};
/// Re-exports the question what the focused element is to a screen reader.
pub(crate) use focused_element::focused_accessible;
/// Re-exports the key helpers under the support path the window tests use.
pub(crate) use key_presses::{
    chord,
    key_down,
    key_up,
    tap,
};
/// Import the log-capturing helper for the tests that call it.
pub(crate) use logging::logged_by;
/// Re-exports the recording host under the support path the window tests use.
pub(crate) use recording_host::RecordingHost;

/// What:
/// `keep_records_in_scratch` gives the library a configuration folder below the build directory,
/// one for each test process.
/// Why:
/// a window saves settings as a person changes them,
/// and no test may write the session file of whoever runs the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepRecordsInScratch = () => keepRecordsIn(join(scratchRoot(), `player-config-window-${process.pid}`));
/// ```
pub(crate) fn keep_records_in_scratch() {
    // What:     `format!` builds an owned text with the process number in it, and `.join` appends it to the path.
    // Why:      Test processes run side by side and keep apart.
    let folder = crate::test_scratch::scratch_root()
        .join(format!("player-config-window-{}", std::process::id()));
    music_player::identity::keep_records_in(folder);
    // What:     `cache_folder` is this thread's cache folder, numbered when first read.
    // Why:      the cache file of one test must not be another test's.
    let cache_folder = CACHE_FOLDER.with(|slot| return slot.borrow().as_path().to_path_buf());
    music_player::identity::keep_cache_in(cache_folder);
}

thread_local! {
    /// What:
    /// the cache folder of one test thread,
    /// made under the build directory when first read.
    /// Why:
    /// a test that builds two windows reads and writes the same cache file in both.
    static CACHE_FOLDER: ThreadCacheCell<std::path::PathBuf> = ThreadCacheCell::new({
        /// Numbers this thread's cache folder among all test threads of the process.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        crate::test_scratch::scratch_root().join(format!(
            "player-cache-window-{}-{number}",
            std::process::id()
        ))
    });
}

/// What:
/// `init_platform` installs the testing backend once per test thread.
/// Why:
/// `init_no_event_loop` installs a thread-local platform,
/// and each test runs on its own thread.
pub(crate) fn init_platform() {
    keep_records_in_scratch();
    thread_local! {
        static INSTALLED: Cell<bool> = const { Cell::new(false) };
    }
    if !INSTALLED.get() {
        i_slint_backend_testing::init_no_event_loop();
        INSTALLED.set(true);
    }
}

/// What:
/// `wire_test_window` wires the window's callbacks to a fresh recording host,
/// shows the window,
/// marks it active and projects the screen state onto it.
/// Why:
/// the focus tests and the rendered tests share one setup of callbacks,
/// so a callback added for one is present in the other.
pub(crate) fn wire_test_window(app: &AppWindow) -> Rc<RecordingHost> {
    crate::ui_text_scale::reset_factor();
    let host = Rc::new(RecordingHost::default());
    let as_host: Rc<dyn Host> = Rc::clone(&host) as Rc<dyn Host>;
    crate::ui_wire::wire_host_callbacks(app, &as_host);
    crate::ui_settings::wire_callbacks(app);
    crate::ui_search::wire_route(app);
    crate::ui_search::wire_open(app, Rc::clone(&as_host));
    crate::ui_menu::wire_request(app);
    app.show().expect("the window should show");
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    project(app);
    return host;
}

/// What:
/// `fresh_window_at` builds a window with the host-only callbacks wired to a recording host.
/// Why:
/// the app wires the same callbacks to the engine;
/// the session file and the engine are never touched.
pub(crate) fn fresh_window_at(
    width: f32,
    height: f32,
) -> (AppWindow, Rc<RecordingHost>) {
    init_platform();
    // What:
    // `put_remembered_families_first` does what the application's startup does before the window is made:
    // it puts the installed remembered families at the head of SystemUi.
    // Why:
    // a window test simulates a start and its cache file must take effect before the first row is measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // putRememberedFamiliesFirst();
    // ```
    music_player::fallback_families_for_missing_characters::put_remembered_families_first();
    crate::ui_hints::set_test_clock_ms(clock::clock_ms());
    update_state(|state| {
        *state = ScreenState::default();
    });
    crate::keystore_notices::reset_for_test();
    crate::ui_settings::replace_saver(|_track_rows, _playing| return Ok(()));
    crate::ui_settings::replace_auto_play_saver(|_enabled| return Ok(()));
    crate::ui_text_size::replace_saver(|_sizes| return Ok(()));
    crate::ui_app_volume::replace_saver(|_percent| return Ok(()));
    crate::ui_app_volume::set_applier(|_percent| {});
    let app = AppWindow::new().expect("the window should build on the testing backend");
    crate::keystore_notices::attach_window(&app);
    app.window()
        .set_size(slint::LogicalSize::new(width, height));
    app.global::<crate::Theme>().set_scheme_override(1);
    let host = wire_test_window(&app);
    settle();
    return (app, host);
}

/// What:
/// `LIBRARY` is the queue the window tests load:
/// four folders,
/// the first with three tracks.
/// Why:
/// lists,
/// folder steps and the row keys need more than one folder and more than one track.
pub(crate) const LIBRARY: [&str; 8] = [
    "Abba/01 Waterloo.mp3",
    "Abba/02 Fernando.mp3",
    "Abba/03 Chiquitita.mp3",
    "Beck/01 Loser.mp3",
    "Beck/02 Devil's Haircut.mp3",
    "Cher/01 Believe.mp3",
    "Cher/02 Strong Enough.mp3",
    "Zed/01 Last.mp3",
];

/// What:
/// `load_library` gives the window the queue,
/// a playing track (the second of the first folder),
/// a duration and a position,
/// as the engine's updates would.
/// Why:
/// the keys act on the library and on the playing track,
/// and the updates are the production way to set them.
pub(crate) fn load_library(app: &AppWindow) {
    /// Imports the update type that tests send into the window.
    use music_player::command::Update;
    let names: Vec<String> = LIBRARY
        .iter()
        .map(|name| return (*name).to_owned())
        .collect();
    let paths: Vec<std::path::PathBuf> = LIBRARY
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.into()));
    crate::ui_screen::apply_update(
        app,
        &Update::NowPlaying {
            index: Some(1),
            name: LIBRARY[1].to_owned(),
            duration: 200.0,
        },
    );
    crate::ui_screen::apply_update(app, &Update::Position(100.0));
    settle();
}

/// What:
/// `focus_label` reads the name of the element that holds keyboard focus.
/// Why:
/// the tests assert where the focus is by name.
pub(crate) fn focus_label(app: &AppWindow) -> String {
    return app.global::<crate::Focus>().get_label().to_string();
}

/// What:
/// `elements_under` lists the elements with the qualified id `part_id` inside every element with the qualified id
/// `root_id`,
/// in tree order.
/// Why:
/// a Settings list row component owns its icon and text,
/// while the row's root keeps its own qualified id in
/// `SettingsPage`.
pub(crate) fn elements_under(
    app: &AppWindow,
    root_id: &str,
    part_id: &str,
) -> Vec<ElementHandle> {
    let mut found: Vec<ElementHandle> = Vec::new();
    for root in ElementHandle::find_by_element_id(app, root_id) {
        found.extend(root.query_descendants().match_id(part_id).find_all());
    }
    return found;
}

/// What:
/// `only_under` gives the one element with `part_id` inside the one element with `root_id`.
/// Why:
/// a single row's icon or text is checked by name without counting every row of the list.
pub(crate) fn only_under(
    app: &AppWindow,
    root_id: &str,
    part_id: &str,
) -> ElementHandle {
    let mut found = elements_under(app, root_id, part_id);
    assert_eq!(
        found.len(),
        1,
        "exactly one {part_id} inside {root_id}, found {}",
        found.len()
    );
    return found.remove(0);
}

/// What:
/// `tab_labels` presses Tab `count` times and lists the focus label after each press.
/// Why:
/// the focus order is the sequence of labels.
pub(crate) fn tab_labels(
    app: &AppWindow,
    count: usize,
) -> Vec<String> {
    return (0..count)
        .map(|_| {
            tap(app, "Tab");
            return focus_label(app);
        })
        .collect();
}

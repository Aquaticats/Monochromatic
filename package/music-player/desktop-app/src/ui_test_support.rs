//! Shared helpers of the window tests that press real key events.
//!
//! What:
//! a recording `Host`,
//! the testing-backend setup,
//! and helpers that dispatch key presses,
//! releases and chords to a window the way the platform backend does.
//! Why:
//! every shortcut is tested through the window's own key scope and callbacks,
//! so the tests share one setup and one recording host instead of each file inventing its own.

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
/// Imports the cell types that the recording host keeps its log in.
use std::cell::{
    Cell,
    RefCell,
};
/// Imports the shared ownership type that shares the log with the test.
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

/// Imports the command that the recording host logs.
use music_player::command::Command;
/// Imports the activation a row press carries.
use music_player::row_activation::RowActivation;
/// Imports the menu action that the recording host logs.
use music_player::track_menu::TrackMenuAction;
/// Imports the key and window event types that tests dispatch.
use slint::platform::{
    Key,
    WindowEvent,
};
/// Imports the component handle,
/// model trait and shared string that build and read events.
use slint::{
    ComponentHandle,
    SharedString,
};

/// Imports the window under test.
use crate::AppWindow;
/// Imports the host trait that the recording host implements.
use crate::ui_host::Host;
/// Imports the projection and the state updater of the screen.
use crate::ui_screen::{
    project,
    update_state,
};
/// Imports the screen state that tests fill.
use crate::ui_screen_view::ScreenState;
/// File details model helpers (`src/ui_test_file_details.rs`).
#[path = "ui_test_file_details.rs"]
mod file_details;
/// What a screen reader is given for the focused element (`src/ui_test_focused_element.rs`).
#[path = "ui_test_focused_element.rs"]
mod focused_element;
/// Log capture for tests that read the window's own log lines.
#[path = "ui_test_logging.rs"]
mod logging;
/// Re-exports the File details model helpers.
pub(crate) use file_details::{
    file_details_rows,
    file_details_value,
};
/// Re-exports the question what the focused element is to a screen reader.
pub(crate) use focused_element::focused_accessible;
/// Import the log-capturing helper for the tests that call it.
pub(crate) use logging::logged_by;

/// What:
/// `RecordingHost` is a host that records what the shortcuts ask for and does nothing else.
/// Why:
/// a test must see the request without playing audio,
/// opening a dialog,
/// trashing a file or ending the process.
#[derive(Default)]
pub(crate) struct RecordingHost {
    /// The engine commands sent,
    /// in order,
    /// described as short texts.
    pub sent: RefCell<Vec<String>>,
    /// How many times the system folder dialog was requested.
    pub dialogs: Cell<u32>,
    /// How many times quitting was requested.
    pub quits: Cell<u32>,
    /// The track menu actions run on a row,
    /// in order.
    pub row_actions: RefCell<Vec<TrackMenuAction>>,
}

/// Methods of `RecordingHost`.
impl RecordingHost {
    /// What:
    /// `describe` writes a command as a short text a test can compare.
    /// Why:
    /// `Command` is not `Debug`,
    /// and the tests need only its kind and a number or two.
    fn describe(command: &Command) -> String {
        return match command {
            Command::TogglePlay => "toggle".to_owned(),
            Command::Prev => "prev".to_owned(),
            Command::Next => "next".to_owned(),
            Command::Play => "play".to_owned(),
            Command::Pause => "pause".to_owned(),
            Command::Seek(seconds) => format!("seek {seconds}"),
            Command::SetPlaybackMode(mode) => format!("mode {mode:?}"),
            Command::SetPageScope(indices) => format!("scope {}", indices.len()),
            Command::SelectIndex(index) => format!("select {index}"),
            Command::SelectPage(identity) => format!("page {identity}"),
            Command::PressRow {
                activation: RowActivation::TogglePlay,
                ..
            } => "toggle".to_owned(),
            Command::PressRow {
                row,
                ..
            } => format!("select {row}"),
            Command::WatchFileDetails(Some(path)) => format!("watch-details {}", path.display()),
            Command::WatchFileDetails(None) => "watch-details none".to_owned(),
            _ => "other".to_owned(),
        };
    }

    /// What:
    /// `sent_texts` lists the commands sent so far.
    /// Why:
    /// tests compare the whole list.
    pub(crate) fn sent_texts(&self) -> Vec<String> {
        return self.sent.borrow().clone();
    }

    /// What:
    /// `clear` forgets everything recorded so far.
    /// Why:
    /// a test checks one key at a time.
    pub(crate) fn clear(&self) {
        self.sent.borrow_mut().clear();
        self.row_actions.borrow_mut().clear();
        self.dialogs.set(0);
        self.quits.set(0);
    }
}

/// The recording host.
impl Host for RecordingHost {
    /// What:
    /// `send` records the command.
    fn send(
        &self,
        command: Command,
    ) {
        self.sent.borrow_mut().push(Self::describe(&command));
        // A press that starts the row reads as the selection and the start it asks for.
        if matches!(
            command,
            Command::PressRow {
                activation: RowActivation::SelectAndPlay,
                ..
            }
        ) {
            self.sent.borrow_mut().push("play".to_owned());
        }
    }

    /// What:
    /// `pick_folder` counts the request instead of opening a dialog.
    fn pick_folder(&self) {
        self.dialogs.set(self.dialogs.get() + 1);
    }

    /// What:
    /// `quit` counts the request instead of ending the process.
    fn quit(&self) {
        crate::ui_file_details::cancel_pending();
        self.quits.set(self.quits.get() + 1);
    }

    /// What:
    /// `run_row_action` records the action instead of touching a file.
    fn run_row_action(
        &self,
        _window: &AppWindow,
        action: TrackMenuAction,
    ) {
        self.row_actions.borrow_mut().push(action);
    }
}

thread_local! {
    /// What:
    /// the test clock in milliseconds,
    /// which `advance` moves together with Slint's mock clock.
    static CLOCK_MS: Cell<u64> = const { Cell::new(10_000) };
}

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
    let cache_folder = CACHE_FOLDER.with(|folder| return folder.borrow().as_path().to_path_buf());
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
/// `settle` lets Slint run its pending `changed` handlers and timers,
/// as the event loop does before a frame.
pub(crate) fn settle() {
    slint::platform::update_timers_and_animations();
}

/// What:
/// `advance` moves the mock clock forward in 16 ms frames,
/// running the timers after each,
/// as a window does.
/// Why:
/// a timer fires once per update however far the clock jumped,
/// so one big jump would count as one frame.
pub(crate) fn advance(milliseconds: u64) {
    let mut remaining = milliseconds;
    while remaining > 0 {
        let step = remaining.min(16);
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(step));
        CLOCK_MS.set(CLOCK_MS.get() + step);
        crate::ui_hints::set_test_clock_ms(CLOCK_MS.get());
        settle();
        remaining -= step;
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
    crate::ui_hints::set_test_clock_ms(CLOCK_MS.get());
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
/// `key_text` gives the text a platform backend would report for a named key or a character.
/// Why:
/// Slint reports special keys as private characters.
fn key_text(key: &str) -> SharedString {
    return match key {
        "Up" => Key::UpArrow.into(),
        "Down" => Key::DownArrow.into(),
        "Left" => Key::LeftArrow.into(),
        "Right" => Key::RightArrow.into(),
        "Home" => Key::Home.into(),
        "End" => Key::End.into(),
        "PageUp" => Key::PageUp.into(),
        "PageDown" => Key::PageDown.into(),
        "Enter" => Key::Return.into(),
        "Escape" => Key::Escape.into(),
        "Delete" => Key::Delete.into(),
        "Backspace" => Key::Backspace.into(),
        "Tab" => Key::Tab.into(),
        "Backtab" => Key::Backtab.into(),
        "F5" => Key::F5.into(),
        "F10" => Key::F10.into(),
        "Menu" => Key::Menu.into(),
        "Ctrl" => Key::Control.into(),
        "Shift" => Key::Shift.into(),
        "Alt" => Key::Alt.into(),
        "Meta" => Key::Meta.into(),
        other => other.into(),
    };
}

/// What:
/// `key_down` sends one key press.
pub(crate) fn key_down(
    app: &AppWindow,
    key: &str,
) {
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: key_text(key),
    });
    settle();
}

/// What:
/// `key_up` sends one key release.
pub(crate) fn key_up(
    app: &AppWindow,
    key: &str,
) {
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: key_text(key),
    });
    settle();
}

/// What:
/// `tap` presses and releases one key.
pub(crate) fn tap(
    app: &AppWindow,
    key: &str,
) {
    key_down(app, key);
    key_up(app, key);
}

/// What:
/// `chord` holds the modifiers,
/// taps the key,
/// and releases the modifiers,
/// as a person does.
/// Why:
/// Slint tracks the modifiers from the modifier key events,
/// so a chord must press them first.
pub(crate) fn chord(
    app: &AppWindow,
    modifiers: &[&str],
    key: &str,
) {
    for modifier in modifiers {
        key_down(app, modifier);
    }
    tap(app, key);
    for modifier in modifiers.iter().rev() {
        key_up(app, modifier);
    }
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

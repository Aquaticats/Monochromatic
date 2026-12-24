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

/// Imports the cell types that the recording host keeps its log in.
use std::cell::{
    Cell,
    RefCell,
};
/// Imports the shared ownership type that shares the log with the test.
use std::rc::Rc;

/// Imports the command that the recording host logs.
use music_player::command::Command;
/// Imports the menu action that the recording host logs.
use music_player::track_menu::TrackMenuAction;
/// Imports the key and window event types that tests dispatch.
use slint::platform::{
    Key,
    WindowEvent,
};
/// Imports the component handle and the shared string that build events.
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
    }

    /// What:
    /// `pick_folder` counts the request instead of opening a dialog.
    fn pick_folder(&self) {
        self.dialogs.set(self.dialogs.get() + 1);
    }

    /// What:
    /// `quit` counts the request instead of ending the process.
    fn quit(&self) {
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
/// `init_platform` installs the testing backend once per test thread.
/// Why:
/// `init_no_event_loop` installs a thread-local platform,
/// and each test runs on its own thread.
pub(crate) fn init_platform() {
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
/// `fresh_window_at` builds a window with the host-only callbacks wired to a recording host.
/// Why:
/// the app wires the same callbacks to the engine;
/// the session file and the engine are never touched.
pub(crate) fn fresh_window_at(
    width: f32,
    height: f32,
) -> (AppWindow, Rc<RecordingHost>) {
    init_platform();
    crate::ui_hints::set_test_clock_ms(CLOCK_MS.get());
    update_state(|state| {
        *state = ScreenState::default();
    });
    crate::keystore_notices::reset_for_test();
    crate::ui_settings::replace_saver(|_track_rows, _playing| return Ok(()));
    crate::ui_settings::replace_auto_play_saver(|_enabled| return Ok(()));
    crate::ui_text_size::replace_saver(|_sizes| return Ok(()));
    let app = AppWindow::new().expect("the window should build on the testing backend");
    crate::keystore_notices::attach_window(&app);
    app.window()
        .set_size(slint::LogicalSize::new(width, height));
    app.global::<crate::Theme>().set_scheme_override(1);
    let host = Rc::new(RecordingHost::default());
    let as_host: Rc<dyn Host> = Rc::clone(&host) as Rc<dyn Host>;
    crate::ui_wire::wire_host_callbacks(&app, &as_host);
    crate::ui_settings::wire_callbacks(&app);
    crate::ui_search::wire_route(&app);
    crate::ui_search::wire_open(&app, Rc::clone(&as_host));
    crate::ui_menu::wire_request(&app);
    app.show()
        .expect("the window should show on the testing backend");
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    project(&app);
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

// What:     `use ...;` brings names from the library crate into this file: the table's row lookup, the modifier list
//           of a row, the text writer, the key labels, and the action and map enums.
// Why:      The tests take the keys and the shown text from the player's own table, so they are right on each system.
//
// In TS you'd write (pseudocode):
// ```ts
// import { bindingFor, Modifier, shortcutText, keyLabel } from "./keymapBindings";
// import { KeyboardPlatform, ShortcutAction } from "./keymap";
// ```
use music_player::keymap::{
    KeyboardPlatform,
    ShortcutAction,
};
use music_player::keymap_bindings::{
    Binding,
    HeldModifiers,
    Modifier,
    binding_for,
    key_label,
    shortcut_text,
};

/// What:
/// `on_each_keyboard` runs `body` once for each keyboard map,
/// with the player reading that map while it runs,
/// each on a thread of its own.
/// `impl Fn() + Sync` is a function or closure that takes nothing,
/// can be called more than once,
/// and may be read from another thread.
/// Why:
/// a test of a shortcut then covers the Mac's keys on Linux and the other way round.
/// The window keeps state per thread (the half of a double Shift,
/// the held badges),
/// so a second run on one thread would start where the first ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onEachKeyboard = (body: () => void) => { for (const map of ALL) runInFreshWorker(map, body); };
/// ```
pub(crate) fn on_each_keyboard(body: impl Fn() + Sync) {
    for keyboard in KeyboardPlatform::ALL {
        // What:     `eprintln!` writes a line to the error stream, which the test runner shows for a failed test.
        // Why:      A failure names the map it happened on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`keyboard map: ${keyboard}`);
        // ```
        eprintln!("keyboard map: {}", keyboard.stored_name());
        // What:     `std::thread::scope` starts threads that may borrow from this function and waits for them before
        //           it returns. `|scope| { ... }` is a closure given the handle that starts them, and `&body` lends the
        //           test body to the new thread.
        // Why:      Each map gets a fresh thread, and a failed assertion there fails this test when the scope ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runInWorker(() => { choose(keyboard); body(); });
        // ```
        std::thread::scope(|scope| {
            scope.spawn(|| {
                crate::ui_keys::choose_test_platform(Some(keyboard));
                body();
            });
        });
    }
}

/// What:
/// `row_of` finds the table row of `action` on the map the player reads now.
/// `&'static Binding` is a read-only borrow of a row that lives as long as the program.
/// Why:
/// every helper here starts from that row,
/// and a missing row is a broken test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowOf = (action: ShortcutAction): Binding => bindingFor(action, platform()) ?? fail();
/// ```
fn row_of(action: ShortcutAction) -> &'static Binding {
    // What:     `.expect("...")` takes the value out of the `Option` or stops the test with that message.
    // Why:      A test that names an action without a chord on this map is wrong.
    return binding_for(action, crate::ui_keys::platform()).expect("the action has a chord on this map");
}

/// What:
/// `modifier_keys` names the keys a test holds for a chord of `action`,
/// as the test backend spells them.
/// Slint reports a Mac's Command key as `Control` and its Control key as `Meta`.
/// Why:
/// the primary modifier is therefore `Ctrl` on each map,
/// and only the literal Control of D102 is `Meta` on a Mac.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modifierKeys = (action: ShortcutAction): string[] => rowOf(action).modifiers.map(slintName);
/// ```
pub(crate) fn modifier_keys(action: ShortcutAction) -> Vec<&'static str> {
    let mac = crate::ui_keys::platform() == KeyboardPlatform::Mac;
    // What:     `.iter().map(|modifier| ...).collect()` turns each listed modifier into a name and gathers the names
    //           into a new list; `match` picks the name by the modifier.
    // Why:      `chord` takes the names in the order they are pressed.
    return row_of(action)
        .modifiers
        .iter()
        .map(|modifier| {
            return match modifier {
                Modifier::Primary => "Ctrl",
                Modifier::Ctrl => {
                    if mac {
                        "Meta"
                    } else {
                        "Ctrl"
                    }
                }
                Modifier::Alt => "Alt",
                Modifier::Shift => "Shift",
            };
        })
        .collect();
}

/// What:
/// `action_key` names the key of `action`'s chord as `key_text` reads it:
/// the table says `ArrowLeft` where the helpers say `Left`.
/// Why:
/// the chord is pressed with the names the other tests use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actionKey = (action: ShortcutAction) => rowOf(action).keys[0].replace(/^Arrow/, "");
/// ```
pub(crate) fn action_key(action: ShortcutAction) -> &'static str {
    let name: &'static str = row_of(action).keys[0];
    // What:     `.strip_prefix("Arrow")` gives the rest of the text when it starts so, and `.unwrap_or(name)` keeps the
    //           whole name when it does not.
    // Why:      `ArrowLeft` becomes `Left`.
    return name.strip_prefix("Arrow").unwrap_or(name);
}

/// What:
/// `press` holds the modifiers of `action`'s chord,
/// taps its key and releases them.
/// Why:
/// a test then presses what a person presses on that system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const press = (app, action) => chord(app, modifierKeys(action), actionKey(action));
/// ```
pub(crate) fn press(
    app: &AppWindow,
    action: ShortcutAction,
) {
    // What:     `&modifier_keys(action)` lends the new list to `chord` without giving it away.
    // Why:      `chord` only reads the names.
    chord(app, &modifier_keys(action), action_key(action));
}

/// What:
/// `shown` is the chord text of `action` as tooltips and menu rows write it on the map read now.
/// `String` is an owned text.
/// Why:
/// the expected text is `⌘F` on a Mac and `Ctrl+F` elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = (action: ShortcutAction): string => shortcutText(action, platform());
/// ```
pub(crate) fn shown(action: ShortcutAction) -> String {
    return shortcut_text(action, crate::ui_keys::platform());
}

/// What:
/// `badge_under_primary` is the badge `action`'s control should draw while only the primary modifier is held
/// (Control,
/// or Command on a Mac):
/// its key label when the table's chord needs exactly that,
/// else nothing.
/// Why:
/// which badges that key shows differs between the maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const badgeUnderPrimary = (action) => sameFlags(rowOf(action).required(platform()), primaryOnly) ? keyLabel(rowOf(action).keys[0]) : "";
/// ```
pub(crate) fn badge_under_primary(action: ShortcutAction) -> String {
    let platform = crate::ui_keys::platform();
    let mac = platform == KeyboardPlatform::Mac;
    // What:     `HeldModifiers { ... }` builds the record of the four modifier flags.
    // Why:      The row answers which flags it needs in the same record.
    let primary = HeldModifiers {
        ctrl: !mac,
        meta: mac,
        alt: false,
        shift: false,
    };
    let row = row_of(action);
    // What:     `String::new()` is an empty owned text.
    // Why:      A control whose chord needs other keys draws no badge.
    return if row.required(platform) == primary { key_label(row.keys[0]) } else { String::new() };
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

/// What:
/// `LogSink` is a writer that keeps what a test's log subscriber wrote.
/// Why:
/// the state lines of the end-to-end run exist only in the log,
/// so a test that asserts on one reads it from a subscriber instead of from the window.
struct LogSink(
    /// The buffer every write of this sink appends to.
    std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
);

/// Append the writer's bytes to the sink's shared buffer.
impl std::io::Write for LogSink {
    /// Appends one write to the buffer and reports every byte as written.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the log buffer lock is not poisoned")
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    /// Accepts a flush without doing anything,
    /// because the buffer takes every write at once.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
/// `logged_by` runs `action` with a log subscriber for this thread that records every level,
/// and returns the log text.
/// Why:
/// the window writes its state lines from the thread that handles the input,
/// so a test that runs the click there reads exactly the lines the end-to-end run would keep.
pub(crate) fn logged_by(action: impl FnOnce()) -> String {
    let buffer: std::sync::Arc<std::sync::Mutex<Vec<u8>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let writer: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = std::sync::Arc::clone(&buffer);
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || return LogSink(std::sync::Arc::clone(&writer)))
        .finish();
    tracing::subscriber::with_default(subscriber, action);
    return String::from_utf8(
        buffer
            .lock()
            .expect("the log buffer lock is not poisoned")
            .clone(),
    )
    .expect("the log is UTF-8");
}

#![cfg(target_os = "linux")]
//! What:
//! A song menu of the built desktop player takes the keyboard in a real hidden KWin,
//! opened by the Menu key and by a right click:
//! Down,
//! Up,
//! Enter,
//! Escape and the access letter D reach it,
//! a click outside dismisses it,
//! and the main window gets the keyboard back afterwards.
//! Shift+F10 stays unbound (D114).
//! Why:
//! Since Slint 1.20 a `PopupWindow` is a window of its own on Wayland,
//! and winit asks KWin for the keyboard with `xdg_popup.grab` and the last input serial.
//! The nested compositor's end-to-end checks cannot show a real compositor passes those keys on;
//! this test starts the built player in KWin 6 with a home,
//! runtime folder and session bus of its own.
//! It is ignored in an ordinary run because it needs `kwin_wayland` and `gdbus`;
//! run it with `pants --no-pantsd export-codegen //package/music-player/desktop-app:test.wayland`.

/// The hidden KWin session helper.
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::{
    HiddenKwin,
    PointerButton,
    STEP_LIMIT,
    ended_in_time,
    require_programs,
};
/// A line of the player's `WAYLAND_DEBUG` log as a record.
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::messages_of_wayland_debug::{
    Message,
    message_of,
    object_named_by,
};
/// The first window the player's Wayland messages create.
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::window_seen_in_messages::new_window_in;
/// JSON values of the player's `ui_state` lines.
use serde_json::Value;
/// Creating and reading the player's log and the test's files.
use std::fs::{
    self,
    File,
};
/// A borrowed path.
use std::path::Path;
/// A started program and the description of one.
use std::process::{
    Child,
    Stdio,
};
/// How long one wait lasts and how often it looks.
use std::time::{
    Duration,
    Instant,
};

/// The KWin settings the other hidden-KWin tests use,
/// so the first window takes the keyboard and no test depends on a focus race.
const KWIN_CONFIGURATION: &str = "[Windows]\nFocusStealingPreventionLevel=4\n";

/// How long one wait between two reads of the player's log lasts.
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// How long the first frame is left to settle after its window took the keyboard.
const SETTLE_TIME: Duration = Duration::from_millis(200);

/// How far the card may sit from the point a right click named,
/// in logical pixels.
const MENU_POINT_TOLERANCE: f64 = 1.0;

/// The Menu key's X11 keysym (`XK_Menu`).
const KEY_MENU: u32 = 0xff67;
/// F10's X11 keysym (`XK_F10`).
const KEY_F10: u32 = 0xffc7;
/// The left Shift key's X11 keysym (`XK_Shift_L`).
const KEY_SHIFT_L: u32 = 0xffe1;
/// The left Alt key's X11 keysym (`XK_Alt_L`).
const KEY_ALT_L: u32 = 0xffe9;
/// Up's X11 keysym (`XK_Up`).
const KEY_UP: u32 = 0xff52;
/// Down's X11 keysym (`XK_Down`).
const KEY_DOWN: u32 = 0xff54;
/// Return's X11 keysym (`XK_Return`).
const KEY_RETURN: u32 = 0xff0d;
/// Escape's X11 keysym (`XK_Escape`).
const KEY_ESCAPE: u32 = 0xff1b;
/// The letter D's X11 keysym (`XK_d`).
const KEY_D: u32 = 0x64;
/// The letter C's X11 keysym (`XK_c`).
const KEY_C: u32 = 0x63;
/// The left Ctrl key's X11 keysym (`XK_Control_L`).
const KEY_CTRL_L: u32 = 0xffe3;
/// Home's X11 keysym (`XK_Home`).
const KEY_HOME: u32 = 0xff50;
/// The digit 2's X11 keysym (`XK_2`).
const KEY_2: u32 = 0x32;

/// The paced `PlaybackMode::ShufflePage` number the Shuffle from here row sets (`src/ui_playback.rs`).
const MODE_SHUFFLE_PAGE: i64 = 2;

/// The horizontal point of the first track row inside the folded player window,
/// in logical pixels.
/// The open row is 56 px below the window top (`CoverTopRow` row-height in `ui/bars.slint`) and lies 72 px tall
/// (`row-two-line-height` in `ui/tracks.slint`),
/// so its middle is 92 px down.
const TRACK_ROW_POINT_X: f64 = 100.0;
/// The vertical middle of the first track row inside the folded player window,
/// in logical pixels.
const TRACK_ROW_POINT_Y: f64 = 92.0;
/// How tall one track row is when its two lines are shown,
/// in logical pixels (`row-two-line-height` in `ui/tracks.slint`).
const TRACK_ROW_HEIGHT: f64 = 72.0;
/// Height in pixels of one row of the track menu card,
/// from `ui/menu.slint`'s `max(48px, row.preferred-height)`.
const MENU_ROW_HEIGHT: f64 = 48.0;
/// Distance in pixels from the menu card's bottom edge to the middle of the `Copy filename` row,
/// which sits directly above `Move to trash`:
/// the last row's height plus half of the `Copy filename` row.
const COPY_ROW_FROM_CARD_BOTTOM: f64 = MENU_ROW_HEIGHT + (MENU_ROW_HEIGHT / 2.0);

/// A point on the virtual desktop outside the player window,
/// in logical pixels,
/// where a left click dismisses an open popup.
const OUTSIDE_POINT: (f64, f64) = (50.0, 700.0);

/// What:
///     Makes the one-second mono PCM WAV bytes of an invented song.
/// Why:
///     The player lists and opens a valid song without a fixture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inventedSong(): Buffer;
/// ```
fn invented_song() -> Vec<u8> {
    let samples: u32 = 8_000;
    let data_bytes: u32 = samples * 2;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&8_000_u32.to_le_bytes());
    bytes.extend_from_slice(&16_000_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for index in 0..samples {
        let sample: i16 = (((index % 8) as i16) - 4) * 200;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    return bytes;
}

/// What:
///     The last `ui_state` JSON object of the player's log,
///     or nothing while it wrote none.
/// Why:
///     The player reports every observable change there and the test reads the state after each action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastState(log: string): any | undefined;
/// ```
fn last_state(log: &str) -> Option<Value> {
    let marker = "ui_state {";
    for line in log.lines().rev() {
        let Some(at) = line.find(marker) else {
            continue;
        };
        let text = &line[at + marker.len() - 1..];
        if let Ok(value) = serde_json::from_str::<Value>(text) {
            return Some(value);
        }
    }
    return None;
}

/// What:
///     The Wayland messages of the player's log.
/// Why:
///     The test reads the popup's grab,
///     its serial and which surface has the keyboard from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waylandMessages(log: string): Message[];
/// ```
fn wayland_messages(log: &str) -> Vec<Message> {
    return log.lines().filter_map(message_of).collect();
}

/// What:
///     The number of the surface the keyboard most recently entered in the player's messages.
/// Why:
///     A popup that got the keyboard has the newest enter on its own surface,
///     and after it closes the newest enter is the main window's surface again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyboardSurface(messages: Message[]): number | undefined;
/// ```
fn keyboard_surface(messages: &[Message]) -> Option<u32> {
    for message in messages.iter().rev() {
        if message.sent || message.kind != "wl_keyboard" || message.name != "enter" {
            continue;
        }
        let argument = message.arguments.get(1)?;
        let at = argument.rfind(['#', '@'])?;
        return argument[at + 1..].parse::<u32>().ok();
    }
    return None;
}

/// What:
///     The surface number of the main window in the player's messages.
/// Why:
///     The test names the surface that must have the keyboard before and after every popup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mainSurface(log: string): number | undefined;
/// ```
fn main_surface(log: &str) -> Option<u32> {
    let messages = wayland_messages(log);
    return Some(new_window_in(&messages)?.surface);
}

/// What:
///     The serial a pressed key or pointer button message carries,
///     or nothing for any other message.
/// Why:
///     A Wayland keyboard grab must name the serial of a recent press on the seat;
///     a later release of the same key has a newer serial that is not the one that opened the menu.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pressedInputSerial(message: Message): number | undefined;
/// ```
fn pressed_input_serial(message: &Message) -> Option<u32> {
    if message.sent {
        return None;
    }
    let is_key = message.kind == "wl_keyboard" && message.name == "key";
    let is_button = message.kind == "wl_pointer" && message.name == "button";
    if !is_key && !is_button {
        return None;
    }
    if message.arguments.get(3).map(String::as_str) != Some("1") {
        return None;
    }
    return message.arguments.first()?.parse::<u32>().ok();
}

/// What:
///     Checks that the popup window created since `before_messages` asked KWin for the keyboard
///     with a nonzero serial that equals the latest pressed input event's serial before the request.
/// Why:
///     KWin ignores a grab with a serial that names no recent input event,
///     and a key press must give a valid serial just as a pointer press does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertPopupGrabbedTheKeyboard(log: string, beforeMessages: number, what: string): void;
/// ```
fn assert_popup_grabbed_the_keyboard(
    log: &str,
    before_messages: usize,
    what: &str,
) {
    let messages = wayland_messages(log);
    let found = messages
        .iter()
        .enumerate()
        .skip(before_messages)
        .find(|(_, message)| {
            return message.sent && message.kind == "xdg_popup" && message.name == "grab";
        });
    let Some((at, grab)) = found else {
        panic!("{what}: no xdg_popup.grab was sent; the player's log:\n{log}");
    };
    let serial = grab
        .arguments
        .get(1)
        .and_then(|text| return text.parse::<u32>().ok())
        .expect("xdg_popup.grab carries a numeric serial");
    assert_ne!(serial, 0, "{what}: xdg_popup.grab carried serial 0");
    let latest_press = messages[..at].iter().rev().find_map(pressed_input_serial);
    assert_eq!(
        Some(serial),
        latest_press,
        "{what}: the grab serial {serial} is not the last pressed input event's serial {latest_press:?}"
    );
}

/// What:
///     Waits until `condition` sees the player's log satisfy it,
///     and answers the log text.
///     Fails with the log's tail when `what` does not happen within [`STEP_LIMIT`] or the player ends.
/// Why:
///     Every check here observes a real process through its log and must end if the player breaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitFor(logPath: string, player: ChildProcess, what: string, condition: (log: string) => boolean): string;
/// ```
fn wait_for(
    log_path: &Path,
    player: &mut Child,
    what: &str,
    condition: impl Fn(&str) -> bool,
) -> String {
    let began = Instant::now();
    loop {
        let log = fs::read_to_string(log_path).unwrap_or_default();
        if condition(&log) {
            return log;
        }
        if let Some(status) = player.try_wait().expect("ask whether the player ended") {
            panic!("{what}: the player ended ({status:?}) before it happened; its log:\n{log}");
        }
        assert!(
            began.elapsed() < STEP_LIMIT,
            "{what}: it did not happen within {STEP_LIMIT:?}; the player's log:\n{log}"
        );
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// What:
///     Waits until the popup surface `popup` has attached a buffer and committed it in the player's messages.
/// Why:
///     A pointer click lands on a popup only after its first frame is mapped;
///     clicking earlier hits the main window behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForPopupDrawn(popup: number, logPath: string, player: ChildProcess, what: string): string;
/// ```
fn wait_for_popup_drawn(
    popup: u32,
    before_messages: usize,
    log_path: &Path,
    player: &mut Child,
    what: &str,
) -> String {
    return wait_for(log_path, player, what, |log| {
        let mut attached = false;
        for message in wayland_messages(log).into_iter().skip(before_messages) {
            if !message.sent || message.kind != "wl_surface" || message.object != popup {
                continue;
            }
            if message.name == "attach" {
                attached = true;
            }
            if attached && message.name == "commit" {
                return true;
            }
        }
        return false;
    });
}

/// What:
///     Asserts that after `before_messages` the player sent `wl_data_device.set_selection`
///     with a nonzero serial that matches a pointer button event in the player's messages.
/// Why:
///     A clipboard write on Wayland names the input event that asked for it;
///     a serial that named no input event would be refused by the compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assert_selection_set(log: string, beforeMessages: number, what: string): void;
/// ```
fn assert_selection_set(
    log: &str,
    before_messages: usize,
    what: &str,
) -> u32 {
    let messages = wayland_messages(log);
    let found = messages
        .iter()
        .enumerate()
        .skip(before_messages)
        .find(|(_, message)| {
            return message.sent
                && message.kind == "wl_data_device"
                && message.name == "set_selection";
        });
    let Some((at, selection)) = found else {
        panic!("{what}: no wl_data_device.set_selection was sent; the player's log:\n{log}");
    };
    let serial = selection
        .arguments
        .get(1)
        .and_then(|text| return text.parse::<u32>().ok())
        .expect("wl_data_device.set_selection carries a source and a numeric serial");
    assert_ne!(
        serial, 0,
        "{what}: wl_data_device.set_selection carried serial 0"
    );
    let named_by_a_button = messages[..at].iter().rev().any(|message| {
        return !message.sent
            && message.kind == "wl_pointer"
            && message.name == "button"
            && message
                .arguments
                .first()
                .and_then(|text| return text.parse::<u32>().ok())
                == Some(serial);
    });
    assert!(
        named_by_a_button,
        "{what}: the selection serial {serial} named no pointer button event; the player's log:\n{log}"
    );
    return serial;
}

/// What:
///     Runs `wl-paste --no-newline` in the hidden KWin session and answers its text on success,
///     or nothing when the clipboard could not be read yet.
/// Why:
///     The test checks what a listener pasting on that display would receive,
///     without touching the owner's clipboard.
///     When `wl-paste` never answers,
///     the message shows what it and KWin said to each other,
///     because which way it reads the clipboard depends on what that KWin offers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clipboardText(kwin: HiddenKwin, name: string): string | undefined;
/// ```
fn clipboard_text(kwin: &HiddenKwin) -> Option<String> {
    let output_path = kwin.test_folder().join("clipboard-read.txt");
    let output = File::create(&output_path).expect("make the clipboard read's output file");
    let said_path = kwin.test_folder().join("clipboard-read-messages.txt");
    let said = File::create(&said_path).expect("make the clipboard read's message file");
    let mut reader = kwin
        .command("wl-paste")
        .args(["--no-newline"])
        .env("WAYLAND_DEBUG", "1")
        .stdout(Stdio::from(output))
        .stderr(Stdio::from(said))
        .spawn()
        .expect("start wl-paste in the hidden KWin session");
    let began = Instant::now();
    loop {
        if let Some(status) = reader.try_wait().expect("ask whether wl-paste ended") {
            if !status.success() {
                return None;
            }
            return Some(fs::read_to_string(&output_path).unwrap_or_default());
        }
        if began.elapsed() >= STEP_LIMIT {
            let _ = reader.kill();
            let _ = reader.wait();
            panic!(
                "wl-paste did not answer within {STEP_LIMIT:?}; it and KWin said:\n{}",
                fs::read_to_string(&said_path).unwrap_or_default()
            );
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// What:
///     Waits until the hidden KWin session's clipboard holds `expected` and answers the text read.
/// Why:
///     A clipboard write and a reader's answer are two clients of the compositor;
///     the test waits for the listener's side to show the name rather than sleeping a fixed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForClipboard(kwin: HiddenKwin, expected: string, what: string): string;
/// ```
fn wait_for_clipboard(
    kwin: &HiddenKwin,
    expected: &str,
    what: &str,
) -> String {
    let began = Instant::now();
    loop {
        let read = clipboard_text(kwin);
        if read.as_deref() == Some(expected) {
            return read.expect("the clipboard text just matched");
        }
        assert!(
            began.elapsed() < STEP_LIMIT,
            "{what}: the clipboard did not hold {expected:?} within {STEP_LIMIT:?}; the last read was {read:?}; KWin wrote:\n{}",
            kwin.log()
        );
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// What:
///     Waits until the keyboard is on `surface` in the player's messages and answers the log.
/// Why:
///     The popup taking the keyboard and the main window getting it back are Wayland events
///     that can arrive just after the player reports its menu state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForKeyboardOn(surface: number, logPath: string, player: ChildProcess, what: string): string;
/// ```
fn wait_for_keyboard_on(
    surface: u32,
    log_path: &Path,
    player: &mut Child,
    what: &str,
) -> String {
    return wait_for(log_path, player, what, |log| {
        let messages = wayland_messages(log);
        return keyboard_surface(&messages) == Some(surface);
    });
}

/// What:
///     Waits until the keyboard left the main window `main_surface` for another surface (the open popup),
///     and answers the log.
/// Why:
///     This is the real compositor giving the popup window its keyboard after a grab.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForPopupKeyboard(mainSurface: number, logPath: string, player: ChildProcess, what: string): string;
/// ```
fn wait_for_popup_keyboard(
    main_surface: u32,
    log_path: &Path,
    player: &mut Child,
    what: &str,
) -> String {
    return wait_for(log_path, player, what, |log| {
        let messages = wayland_messages(log);
        let current = keyboard_surface(&messages);
        return current.is_some() && current != Some(main_surface);
    });
}

/// What:
///     How far the player's drawing starts right of and below the corner of its window.
///     It is the negated corner of the newest `set_window_geometry` the main window sent,
///     and zero for a window that sent none.
/// Why:
///     A KWin without a decoration plugin,
///     such as the one on GitHub's runner,
///     lets the player draw its own title bar above its drawing.
///     KWin's `clientGeometry` then starts at the title bar,
///     and a click counted from there lands that much too high.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawingOffsetInWindow(messages: Message[], windowSurface: number): [number, number];
/// ```
fn drawing_offset_in_window(
    messages: &[Message],
    window_surface: u32,
) -> (f64, f64) {
    // What:     `Option<u32>` holds the number of the window's `xdg_surface` once its message was read.
    // Why:      `get_xdg_surface(new id xdg_surface#31, wl_surface#30)` pairs the two numbers, and the geometry is
    //           sent on the first of them; a popup has another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shell: number | undefined;
    // ```
    let mut shell: Option<u32> = None;
    let mut offset = (0.0, 0.0);
    for message in messages {
        if message.name == "get_xdg_surface" {
            let surface = message
                .arguments
                .get(1)
                .and_then(|argument| return object_named_by(argument));
            if surface == Some(window_surface) {
                shell = message
                    .arguments
                    .first()
                    .and_then(|argument| return object_named_by(argument));
            }
        }
        if message.name != "set_window_geometry" || Some(message.object) != shell {
            continue;
        }
        let corner: Vec<f64> = message
            .arguments
            .iter()
            .take(2)
            .filter_map(|argument| return argument.parse().ok())
            .collect();
        assert_eq!(
            corner.len(),
            2,
            "the window geometry names no corner: {message:?}"
        );
        offset = (-corner[0], -corner[1]);
    }
    return offset;
}

/// What:
///     Runs a KWin script that prints the player's `clientGeometry` in KWin's log,
///     and answers its left and top coordinates on the virtual desktop.
/// Why:
///     A right click needs a point inside the player's window,
///     and KWin decides where the window is placed on its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playerClientOrigin(kwin: HiddenKwin, pid: number, name: string): [number, number];
/// ```
fn player_client_origin(
    kwin: &HiddenKwin,
    pid: u32,
    name: &str,
) -> (f64, f64) {
    let script_path = kwin.test_folder().join(format!("{name}.js"));
    let script = format!(
        concat!(
            "var list = workspace.windowList();\n",
            "for (var i = 0; i < list.length; i++) {{\n",
            "  var w = list[i];\n",
            "  if (w.pid != {pid}) continue;\n",
            "  var g = w.clientGeometry;\n",
            "  print(\"PLAYERCLIENT \" + [g.x, g.y, g.width, g.height].join(\" \"));\n",
            "}}\n"
        ),
        pid = pid,
    );
    fs::write(&script_path, script).expect("write the window geometry script");
    let loaded = kwin
        .command("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.kde.KWin",
            "--object-path",
            "/Scripting",
            "--method",
            "org.kde.kwin.Scripting.loadScript",
            script_path.to_str().expect("script path text"),
            name,
        ])
        .output()
        .expect("load the window geometry script into KWin");
    assert!(
        loaded.status.success(),
        "KWin did not load the window geometry script: {loaded:?}; KWin wrote:\n{}",
        kwin.log()
    );
    let stdout = String::from_utf8_lossy(&loaded.stdout);
    let id: String = stdout
        .chars()
        .filter(|character| return character.is_ascii_digit())
        .collect();
    assert!(
        !id.is_empty(),
        "KWin's loadScript answered no script id: {stdout}"
    );
    let ran = kwin
        .command("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.kde.KWin",
            "--object-path",
            &format!("/Scripting/Script{id}"),
            "--method",
            "org.kde.kwin.Script.run",
        ])
        .output()
        .expect("run the window geometry script in KWin");
    assert!(
        ran.status.success(),
        "KWin did not run the window geometry script: {ran:?}; KWin wrote:\n{}",
        kwin.log()
    );
    let began = Instant::now();
    loop {
        let log = kwin.log();
        if let Some(at) = log.find("PLAYERCLIENT ") {
            let line = log[at + "PLAYERCLIENT ".len()..]
                .lines()
                .next()
                .unwrap_or("");
            let parts: Vec<&str> = line.split_whitespace().collect();
            assert!(
                parts.len() >= 4,
                "KWin's window geometry line was short: {line:?}"
            );
            let x: f64 = parts[0].parse().expect("window x coordinate");
            let y: f64 = parts[1].parse().expect("window y coordinate");
            return (x, y);
        }
        assert!(
            began.elapsed() < STEP_LIMIT,
            "KWin wrote no player client geometry within {STEP_LIMIT:?}; it wrote:\n{log}"
        );
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// What:
///     The test body on the built player.
/// Why:
///     It proves the listener can drive the song menu's keyboard in KWin
///     whether the menu came from the Menu key or from a right click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('the song menu takes the keyboard in a hidden KWin', () => { ... });
/// ```
#[test]
#[ignore = "needs kwin_wayland, gdbus and wl-paste; run with --run-ignored ignored-only"]
fn the_song_menu_takes_the_keyboard_in_a_hidden_kwin() {
    require_programs(&["gdbus", "wl-paste"]);
    let kwin = HiddenKwin::start(
        env!("CARGO_TARGET_TMPDIR"),
        "song-menu-keyboard",
        KWIN_CONFIGURATION,
    );
    let library = kwin.test_folder().join("invented-songs");
    let folder = library.join("Quiet Tones");
    fs::create_dir_all(&folder).expect("make the invented folder");
    let song = invented_song();
    for name in [
        "First Tone.wav",
        "Second Tone.wav",
        "Third Tone.wav",
        "Fourth Tone.wav",
    ] {
        fs::write(folder.join(name), &song).expect("write an invented song");
    }
    let config = kwin.home().join(".config/musicplayer");
    fs::create_dir_all(&config).expect("make the player's config folder");
    fs::write(
        config.join("session.json"),
        r#"{"auto_play_on_select":false,"app_volume_percent":0}"#,
    )
    .expect("write the silent session");
    let log_path = kwin.test_folder().join("player.log");
    let errors = File::create(&log_path).expect("make the player's log");
    let mut command = kwin.command(env!("CARGO_BIN_EXE_music-player"));
    command
        .env("WAYLAND_DEBUG", "1")
        .env("SLINT_BACKEND", "software")
        .env("RUST_LOG", "info,music_player=debug")
        .arg(&library)
        .current_dir(kwin.home())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(errors);
    let mut player = command.spawn().expect("start the music player");
    let ready = wait_for(
        &log_path,
        &mut player,
        "the invented folder's songs on the player and its window with the keyboard",
        |log| {
            let Some(state) = last_state(log) else {
                return false;
            };
            let projected =
                log.contains("queue projected") || log.contains("reconciled in the window");
            let songs_shown = state["folder"] == "Quiet Tones" && state["deck_disabled"] == false;
            let Some(window_surface) = main_surface(log) else {
                return false;
            };
            let messages = wayland_messages(log);
            return projected && songs_shown && keyboard_surface(&messages) == Some(window_surface);
        },
    );
    let window_surface = main_surface(&ready).expect("the player's main window surface");
    std::thread::sleep(SETTLE_TIME);

    // Focus the track list with Alt+2 so the Menu key and the right click open a row's menu.
    kwin.press_keysym_chord(&[KEY_ALT_L], KEY_2);
    wait_for(
        &log_path,
        &mut player,
        "the track list taking the keyboard",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["zone"] == "track-list" && state["ring_track"].is_number();
            });
        },
    );

    // The Menu key opens the menu on its first row, and its popup asks KWin for the keyboard with the key's serial.
    let messages_before_menu_key =
        wayland_messages(&fs::read_to_string(&log_path).unwrap_or_default()).len();
    kwin.press_keysym(KEY_MENU);
    wait_for(
        &log_path,
        &mut player,
        "the Menu key opening the song menu on its first row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    let after_menu_key = wait_for_popup_keyboard(
        window_surface,
        &log_path,
        &mut player,
        "the song menu's popup window taking the keyboard from the Menu key",
    );
    assert_popup_grabbed_the_keyboard(
        &after_menu_key,
        messages_before_menu_key,
        "from the Menu key",
    );
    let open_state = last_state(&after_menu_key).expect("the open menu's state");
    assert!(
        open_state["menu_width"].as_i64().unwrap_or(0) > 0
            && open_state["menu_height"].as_i64().unwrap_or(0) > 0,
        "the menu reported no size: {open_state}"
    );

    // Down and Up move the menu's ring; Enter on Shuffle from here runs the row, changes the mode and closes the menu.
    kwin.press_keysym(KEY_DOWN);
    wait_for(
        &log_path,
        &mut player,
        "Down moving the menu ring to the second row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 1;
            });
        },
    );
    kwin.press_keysym(KEY_UP);
    wait_for(
        &log_path,
        &mut player,
        "Up moving the menu ring back to the first row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    kwin.press_keysym(KEY_DOWN);
    wait_for(
        &log_path,
        &mut player,
        "Down moving the menu ring to the second row again",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 1;
            });
        },
    );
    kwin.press_keysym(KEY_RETURN);
    wait_for(
        &log_path,
        &mut player,
        "Enter running Shuffle from here, changing the mode and closing the menu",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false
                    && state["mode"] == MODE_SHUFFLE_PAGE
                    && state["zone"] == "track-list";
            });
        },
    );
    wait_for_keyboard_on(
        window_surface,
        &log_path,
        &mut player,
        "the main window getting the keyboard back after Enter",
    );

    // Escape closes the menu the Menu key opened and gives the main window its keyboard back.
    kwin.press_keysym(KEY_MENU);
    wait_for(
        &log_path,
        &mut player,
        "the Menu key opening the song menu again",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    wait_for_popup_keyboard(
        window_surface,
        &log_path,
        &mut player,
        "the song menu's popup window taking the keyboard again",
    );
    kwin.press_keysym(KEY_ESCAPE);
    wait_for(
        &log_path,
        &mut player,
        "Escape closing the song menu and returning to the track list",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false && state["zone"] == "track-list";
            });
        },
    );
    wait_for_keyboard_on(
        window_surface,
        &log_path,
        &mut player,
        "the main window getting the keyboard back after Escape",
    );

    // The access letter D runs File details and closes the menu; Escape closes the dialog.
    kwin.press_keysym(KEY_MENU);
    wait_for(
        &log_path,
        &mut player,
        "the Menu key opening the song menu for the access letter D",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    wait_for_popup_keyboard(
        window_surface,
        &log_path,
        &mut player,
        "the song menu's popup window taking the keyboard for D",
    );
    kwin.press_keysym(KEY_D);
    wait_for(
        &log_path,
        &mut player,
        "the access letter D closing the menu and opening File details on its Close button",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false && state["focus"] == "details-close";
            });
        },
    );
    kwin.press_keysym(KEY_ESCAPE);
    wait_for(
        &log_path,
        &mut player,
        "Escape closing File details and returning to the track list",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["focus"] == "track-list";
            });
        },
    );
    wait_for_keyboard_on(
        window_surface,
        &log_path,
        &mut player,
        "the main window getting the keyboard back after File details closed",
    );

    // A real right click on the first track row opens the menu at the pointer,
    // and its popup asks KWin for the keyboard with the pointer press's serial.
    let (window_x, window_y) = player_client_origin(&kwin, player.id(), "player-client-origin");
    let log_before_right_click = fs::read_to_string(&log_path).unwrap_or_default();
    let (drawing_x, drawing_y) =
        drawing_offset_in_window(&wayland_messages(&log_before_right_click), window_surface);
    let (client_x, client_y) = (window_x + drawing_x, window_y + drawing_y);
    let row_point = (client_x + TRACK_ROW_POINT_X, client_y + TRACK_ROW_POINT_Y);
    let messages_before_right_click = wayland_messages(&log_before_right_click).len();
    let menus_before_right_click = log_before_right_click.matches("track menu filled").count();
    kwin.click(row_point.0, row_point.1, PointerButton::Right);
    let after_right_click = wait_for(
        &log_path,
        &mut player,
        "a right click opening the song menu's popup window",
        |log| {
            let filled = log.matches("track menu filled").count() > menus_before_right_click;
            if !filled {
                return false;
            }
            let messages = wayland_messages(log);
            let current = keyboard_surface(&messages);
            return current.is_some() && current != Some(window_surface);
        },
    );
    assert_popup_grabbed_the_keyboard(
        &after_right_click,
        messages_before_right_click,
        "from a right click",
    );
    kwin.press_keysym(KEY_DOWN);
    let after_right_down = wait_for(
        &log_path,
        &mut player,
        "Down highlighting the pointer menu's first row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    let right_open = last_state(&after_right_down).expect("the pointer menu's open state");
    let menu_x = right_open["menu_x"].as_f64().unwrap_or(-1.0);
    let menu_y = right_open["menu_y"].as_f64().unwrap_or(-1.0);
    assert!(
        (menu_x - TRACK_ROW_POINT_X).abs() <= MENU_POINT_TOLERANCE
            && (menu_y - TRACK_ROW_POINT_Y).abs() <= MENU_POINT_TOLERANCE,
        "the pointer menu opened at ({menu_x}, {menu_y}) for a click at ({TRACK_ROW_POINT_X}, {TRACK_ROW_POINT_Y})"
    );
    kwin.press_keysym(KEY_DOWN);
    wait_for(
        &log_path,
        &mut player,
        "Down moving the pointer menu's ring to the second row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 1;
            });
        },
    );
    kwin.press_keysym(KEY_UP);
    wait_for(
        &log_path,
        &mut player,
        "Up moving the pointer menu's ring back to the first row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    kwin.press_keysym(KEY_ESCAPE);
    wait_for(
        &log_path,
        &mut player,
        "Escape closing the pointer menu and returning to the track list",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false && state["zone"] == "track-list";
            });
        },
    );
    wait_for_keyboard_on(
        window_surface,
        &log_path,
        &mut player,
        "the main window getting the keyboard back after the pointer menu closed",
    );

    // A pointer menu closes with Enter on its first row (Play) and returns the keyboard to the main window.
    let log_before_enter = fs::read_to_string(&log_path).unwrap_or_default();
    let menus_before_enter = log_before_enter.matches("track menu filled").count();
    kwin.click(row_point.0, row_point.1, PointerButton::Right);
    wait_for(
        &log_path,
        &mut player,
        "the second right click opening the song menu's popup window",
        |log| {
            if log.matches("track menu filled").count() <= menus_before_enter {
                return false;
            }
            let messages = wayland_messages(log);
            let current = keyboard_surface(&messages);
            return current.is_some() && current != Some(window_surface);
        },
    );
    kwin.press_keysym(KEY_DOWN);
    wait_for(
        &log_path,
        &mut player,
        "Down highlighting the second pointer menu's first row",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == true && state["menu_ring"] == 0;
            });
        },
    );
    kwin.press_keysym(KEY_RETURN);
    wait_for(
        &log_path,
        &mut player,
        "Enter running the pointer menu's first row and closing the menu",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false && state["zone"] == "track-list";
            });
        },
    );
    wait_for_keyboard_on(
        window_surface,
        &log_path,
        &mut player,
        "the main window getting the keyboard back after Enter in the pointer menu",
    );

    // A left click outside the player window dismisses the popup, and the main window's keys work again.
    let log_before_outside = fs::read_to_string(&log_path).unwrap_or_default();
    let menus_before_outside = log_before_outside.matches("track menu filled").count();
    kwin.click(row_point.0, row_point.1, PointerButton::Right);
    wait_for(
        &log_path,
        &mut player,
        "the third right click opening the song menu's popup window",
        |log| {
            if log.matches("track menu filled").count() <= menus_before_outside {
                return false;
            }
            let messages = wayland_messages(log);
            let current = keyboard_surface(&messages);
            return current.is_some() && current != Some(window_surface);
        },
    );
    let log_before_dismiss = fs::read_to_string(&log_path).unwrap_or_default();
    let messages_before_dismiss = wayland_messages(&log_before_dismiss).len();
    kwin.click(OUTSIDE_POINT.0, OUTSIDE_POINT.1, PointerButton::Left);
    let after_dismiss = wait_for(
        &log_path,
        &mut player,
        "a click outside closing the song menu's popup window",
        |log| {
            let messages = wayland_messages(log);
            let done = messages[messages_before_dismiss..].iter().any(|message| {
                return !message.sent
                    && message.kind == "xdg_popup"
                    && message.name == "popup_done";
            });
            return done && keyboard_surface(&messages) == Some(window_surface);
        },
    );
    assert!(
        keyboard_surface(&wayland_messages(&after_dismiss)) == Some(window_surface),
        "the main window did not get the keyboard back after the click outside"
    );
    let ring_before = last_state(&after_dismiss)
        .and_then(|state| return state["ring_track"].as_i64())
        .expect("the track list's ring before the keyboard check");
    kwin.press_keysym(KEY_DOWN);
    wait_for(
        &log_path,
        &mut player,
        "Down on the track list moving the ring after the click outside",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false
                    && state["ring_track"]
                        .as_i64()
                        .is_some_and(|ring| return ring != ring_before);
            });
        },
    );

    // Copying one name by keyboard, then choosing another song's Copy filename with the pointer,
    // puts the second song's name on the clipboard.
    kwin.press_keysym(KEY_HOME);
    wait_for(
        &log_path,
        &mut player,
        "Home moving the track list's ring to the first song",
        |log| {
            return last_state(log).is_some_and(|state| {
                return state["menu_open"] == false && state["ring_track_title"] == "First Tone";
            });
        },
    );
    kwin.press_keysym_chord(&[KEY_CTRL_L, KEY_SHIFT_L], KEY_C);
    wait_for_clipboard(&kwin, "First Tone.wav", "the first copy");

    // The player lists files by name, so the second row under `First Tone.wav` is `Fourth Tone.wav`.
    let second_row_point = (
        client_x + TRACK_ROW_POINT_X,
        client_y + TRACK_ROW_POINT_Y + TRACK_ROW_HEIGHT,
    );
    let log_before_pointer_copy = fs::read_to_string(&log_path).unwrap_or_default();
    let messages_before_pointer_copy = wayland_messages(&log_before_pointer_copy).len();
    let menus_before_pointer_copy = log_before_pointer_copy.matches("track menu filled").count();
    kwin.click(second_row_point.0, second_row_point.1, PointerButton::Right);
    let opened_for_pointer_copy = wait_for(
        &log_path,
        &mut player,
        "a right click on the second song opening the song menu's popup window",
        |log| {
            if log.matches("track menu filled").count() <= menus_before_pointer_copy {
                return false;
            }
            let messages = wayland_messages(log);
            let current = keyboard_surface(&messages);
            return current.is_some() && current != Some(window_surface);
        },
    );
    let popup_surface = keyboard_surface(&wayland_messages(&opened_for_pointer_copy))
        .expect("the popup surface that took the keyboard");
    let drawn_for_pointer_copy = wait_for_popup_drawn(
        popup_surface,
        messages_before_pointer_copy,
        &log_path,
        &mut player,
        "the pointer menu's popup drawing its first frame",
    );
    let pointer_menu = last_state(&drawn_for_pointer_copy).expect("the pointer menu's open state");
    let copy_menu_x = pointer_menu["menu_x"]
        .as_f64()
        .expect("the pointer menu's x");
    let copy_menu_y = pointer_menu["menu_y"]
        .as_f64()
        .expect("the pointer menu's y");
    let copy_menu_width = pointer_menu["menu_width"]
        .as_f64()
        .expect("the pointer menu's width");
    let copy_menu_height = pointer_menu["menu_height"]
        .as_f64()
        .expect("the pointer menu's height");
    let copy_point = (
        client_x + copy_menu_x + (copy_menu_width / 2.0),
        client_y + copy_menu_y + copy_menu_height - COPY_ROW_FROM_CARD_BOTTOM,
    );
    let log_before_copy_click = fs::read_to_string(&log_path).unwrap_or_default();
    let messages_before_copy_click = wayland_messages(&log_before_copy_click).len();
    assert_eq!(
        keyboard_surface(&wayland_messages(&log_before_copy_click)),
        Some(popup_surface),
        "the popup surface did not keep the keyboard before the Copy filename click"
    );
    kwin.click(copy_point.0, copy_point.1, PointerButton::Left);
    wait_for(
        &log_path,
        &mut player,
        "the left click on Copy filename closing the song menu",
        |log| {
            return last_state(log).is_some_and(|state| return state["menu_open"] == false);
        },
    );
    wait_for_keyboard_on(
        window_surface,
        &log_path,
        &mut player,
        "the main window getting the keyboard back after choosing Copy filename",
    );
    let copied = wait_for_clipboard(&kwin, "Fourth Tone.wav", "the pointer menu's Copy filename");
    let after_pointer_copy = fs::read_to_string(&log_path).unwrap_or_default();
    let selection_serial = assert_selection_set(
        &after_pointer_copy,
        messages_before_copy_click,
        "from the Copy filename click",
    );
    eprintln!(
        "Copy filename by pointer put {copied:?} on the clipboard: the popup surface {popup_surface} had the keyboard (main surface {window_surface}), and wl_data_device.set_selection carried serial {selection_serial}"
    );

    // Shift+F10 is unbound (D114): it opens nothing and changes no ring.
    let log_before_shift_f10 = fs::read_to_string(&log_path).unwrap_or_default();
    let menus_before_shift_f10 = log_before_shift_f10.matches("track menu filled").count();
    let state_before_shift_f10 =
        last_state(&log_before_shift_f10).expect("the state before Shift+F10");
    let ring_before_shift_f10 = state_before_shift_f10["ring_track"].clone();
    kwin.press_keysym_chord(&[KEY_SHIFT_L], KEY_F10);
    std::thread::sleep(SETTLE_TIME);
    let after_shift_f10 = fs::read_to_string(&log_path).unwrap_or_default();
    assert_eq!(
        after_shift_f10.matches("track menu filled").count(),
        menus_before_shift_f10,
        "Shift+F10 opened the song menu"
    );
    let state_after_shift_f10 = last_state(&after_shift_f10).expect("the state after Shift+F10");
    assert_eq!(
        state_after_shift_f10["menu_open"], false,
        "Shift+F10 left the song menu open"
    );
    assert_eq!(
        state_after_shift_f10["ring_track"], ring_before_shift_f10,
        "Shift+F10 moved the track list's ring"
    );

    eprintln!(
        "the song menu took Down, Up, Enter, Escape and D from the Menu key and a right click in KWin"
    );
    let _ = player.kill();
    let _ = ended_in_time(player, "music-player");
}

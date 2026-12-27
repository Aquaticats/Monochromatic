//! Window tests of the size in the track menu:
//! a drive that answers late or never keeps no menu from opening,
//! and its answer lands only in the menu that asked.

/// Imports the path type of the played reader.
use std::path::Path;
/// Imports the shared handle of the played reader.
use std::sync::Arc;
/// Imports the lock that holds the gates of the played drive.
use std::sync::Mutex;
/// Imports the channel that holds a played read back.
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
/// Imports the clock of the deadlines.
use std::time::{
    Duration,
    Instant,
};

/// Imports the handle on the elements of the window.
use i_slint_backend_testing::ElementHandle;
/// Imports the window handle and the row list methods.
use slint::Model;

/// Imports the module under test.
use super::{
    deliver,
    replace_reader,
};
/// Imports the window under test.
use crate::AppWindow;
/// Imports the window helpers that press keys.
use crate::ui_test_support::{
    advance,
    chord,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// The longest a held read waits for its answer;
/// only a test whose stand-in was never let go reaches it.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

/// A drive whose every read waits until the test lets it go,
/// in the order the reads started.
/// The `n`th read answers `n` kibibytes.
struct HeldDrive {
    /// One gate per read that started.
    gates: Arc<Mutex<Vec<Sender<()>>>>,
}

impl HeldDrive {
    /// Put the held drive in the place of the real one;
    /// the opening waits `wait` for it.
    fn install(wait: Duration) -> HeldDrive {
        let gates: Arc<Mutex<Vec<Sender<()>>>> = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&gates);
        replace_reader(
            Arc::new(move |_path: &Path| {
                let (gate, held): (Sender<()>, Receiver<()>) = channel();
                let number = {
                    let mut started = seen.lock().expect("not poisoned");
                    started.push(gate);
                    started.len()
                };
                // A test that failed leaves the read behind; it ends by itself.
                let _ = held.recv_timeout(PATIENCE);
                return Some(1024 * number as u64);
            }),
            wait,
        );
        return HeldDrive {
            gates,
        };
    }

    /// Let the read number `at`,
    /// counted from zero,
    /// answer,
    /// once it has started.
    fn answer(
        &self,
        at: usize,
    ) {
        let end = Instant::now() + PATIENCE;
        while self.gates.lock().expect("not poisoned").len() <= at {
            assert!(Instant::now() < end, "read {at} never started");
            std::thread::sleep(Duration::from_millis(1));
        }
        self.gates.lock().expect("not poisoned")[at]
            .send(())
            .expect("the read is waiting");
    }

    /// How many reads have started and are held until answered.
    fn started(&self) -> usize {
        return self.gates.lock().expect("not poisoned").len();
    }
}

/// The window with the library and its second row in the Player page.
fn window() -> AppWindow {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    chord(&app, &["Alt"], "2");
    return app;
}

/// Open the menu of the focused row.
fn open_menu(app: &AppWindow) {
    tap(app, "Menu");
    advance(32);
    assert!(app.get_menu_open(), "the menu is open");
}

/// The value of the File details row.
fn value(app: &AppWindow) -> String {
    return app
        .get_menu_items()
        .row_data(2)
        .expect("the menu has a File details row")
        .value
        .to_string();
}

/// Where every row of the menu is drawn and how large,
/// with the card.
fn places(app: &AppWindow) -> Vec<(String, f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_type_name(app, "TrackMenu")
        .chain(ElementHandle::find_by_element_id(
            app,
            "TrackMenu::row-touch",
        ))
        .map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            let id = element
                .id()
                .map(|id| return id.to_string())
                .unwrap_or_default();
            return (id, position.x, position.y, size.width, size.height);
        })
        .collect();
}

/// Run `deliver` until the row has a value.
fn deliver_until_filled(app: &AppWindow) -> String {
    let end = Instant::now() + PATIENCE;
    while value(app).is_empty() {
        assert!(Instant::now() < end, "the size never came");
        deliver(app);
        std::thread::sleep(Duration::from_millis(1));
    }
    return value(app);
}

#[test]
fn the_menu_opens_while_the_drive_does_not_answer_and_the_size_fills_its_place_later() {
    let app = window();
    let drive = HeldDrive::install(Duration::from_millis(1));
    open_menu(&app);
    // The read may start after the menu opened; it cannot answer until let go.
    let end = Instant::now() + PATIENCE;
    while drive.started() == 0 {
        assert!(Instant::now() < end, "the size read never started");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(
        drive.started(),
        1,
        "the size read stayed held while the menu opened"
    );
    assert_eq!(value(&app), "", "no size is known yet");
    let before = places(&app);
    assert_eq!(before.len(), 7, "the card and its six rows: {before:?}");
    drive.answer(0);
    assert_eq!(deliver_until_filled(&app), "1.0 KB");
    settle();
    assert_eq!(places(&app), before, "the size moved nothing");
}

#[test]
fn a_drive_that_answers_at_once_shows_the_size_from_the_first_picture() {
    let app = window();
    replace_reader(Arc::new(|_path: &Path| return Some(2048)), PATIENCE);
    open_menu(&app);
    assert_eq!(value(&app), "2.0 KB");
}

#[test]
fn an_answer_for_a_closed_menu_or_an_earlier_opening_is_dropped() {
    let app = window();
    let drive = HeldDrive::install(Duration::from_millis(1));
    open_menu(&app);
    tap(&app, "Escape");
    drive.answer(0);
    std::thread::sleep(Duration::from_millis(50));
    deliver(&app);
    assert_eq!(value(&app), "", "a closed menu takes no size");
    open_menu(&app);
    tap(&app, "Escape");
    open_menu(&app);
    drive.answer(1);
    std::thread::sleep(Duration::from_millis(50));
    deliver(&app);
    assert_eq!(
        value(&app),
        "",
        "the answer of the opening before is not this row's"
    );
    drive.answer(2);
    assert_eq!(deliver_until_filled(&app), "3.0 KB");
}

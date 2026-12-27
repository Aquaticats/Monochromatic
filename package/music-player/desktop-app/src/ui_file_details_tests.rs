//! Tests of the File details dialog:
//! the row order and words,
//! the quick and slow openings,
//! late levels that change only their rows,
//! and a thousand tags without loss.

use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

use i_slint_backend_testing::ElementHandle;
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use monochromatic_audio_file_facts::FactGroup;

use crate::AppWindow;
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
    tap,
};

use super::text::{
    format_in_zone,
    format_playback_level,
    lines,
};
use super::{
    Loaded,
    deliver,
    replace_reader,
    show_details,
    show_lines,
};

/// Longer than any step of these tests takes on a loaded host.
const PATIENCE: Duration = crate::time_limits_for_tests::A_HANG;

/// A drive whose reads wait until the test lets them go.
struct HeldDrive {
    gates: Arc<Mutex<Vec<Sender<()>>>>,
}

impl HeldDrive {
    /// Install a held reader answering `loaded` once each read is let go.
    fn install(
        wait: Duration,
        loaded: Loaded,
    ) -> HeldDrive {
        let gates: Arc<Mutex<Vec<Sender<()>>>> = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&gates);
        replace_reader(
            Arc::new(move |_path: &Path| {
                let (gate, held): (Sender<()>, Receiver<()>) = channel();
                seen.lock().expect("not poisoned").push(gate);
                let _ = held.recv_timeout(PATIENCE);
                return loaded.clone();
            }),
            wait,
        );
        return HeldDrive {
            gates,
        };
    }

    /// Let the read number `at` answer.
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
}

/// The value of the fact row named `label`.
fn fact_value(
    app: &AppWindow,
    label: &str,
) -> Option<String> {
    let rows = app.get_file_facts();
    for index in 0..rows.row_count() {
        if let Some(row) = rows.row_data(index)
            && row.label.as_str() == label
        {
            return Some(row.value.to_string());
        }
    }
    return None;
}

/// Every row's label and value,
/// in model order.
fn snapshot(app: &AppWindow) -> Vec<(String, String)> {
    let rows = app.get_file_facts();
    let mut out = Vec::with_capacity(rows.row_count());
    for index in 0..rows.row_count() {
        if let Some(row) = rows.row_data(index) {
            out.push((row.label.to_string(), row.value.to_string()));
        }
    }
    return out;
}

/// The box of an element with the qualified id.
fn box_of(
    app: &AppWindow,
    id: &str,
) -> (f32, f32, f32, f32) {
    let element = ElementHandle::find_by_element_id(app, id)
        .next()
        .unwrap_or_else(|| panic!("no element {id}"));
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Loaded rows with no tags and a readable size,
/// for drive tests.
fn sample_loaded(size_bytes: u64) -> Loaded {
    return Loaded {
        facts: None,
        size_bytes: Some(size_bytes),
        modified: Some("17 Mar 2024, 14:05".to_owned()),
        created: None,
    };
}

#[test]
fn playback_level_formats_its_tenth_db_or_zero() {
    assert_eq!(format_playback_level(None), "Not measured yet");
    assert_eq!(format_playback_level(Some(1.0)), "0 dB");
    let minus_six_tenths = 10_f32.powf(-0.6 / 20.0);
    assert_eq!(format_playback_level(Some(minus_six_tenths)), "−0.6 dB");
    assert_eq!(format_playback_level(Some(0.5)), "−6.0 dB");
    // Unity peak takes the player's own ceiling gain, one decibel down.
    let ceiling_gain = music_player::truepeak::normalization_gain(1.0);
    assert_eq!(format_playback_level(Some(ceiling_gain)), "−1.0 dB");
}

#[test]
fn a_local_date_names_its_day_month_year_and_clock() {
    let timestamp: jiff::Timestamp = "2024-03-17T14:05:00Z".parse().expect("a timestamp");
    assert_eq!(
        format_in_zone(timestamp, jiff::tz::TimeZone::UTC),
        "17 Mar 2024, 14:05"
    );
    let west = jiff::tz::TimeZone::fixed(jiff::tz::offset(-5));
    assert_eq!(format_in_zone(timestamp, west), "17 Mar 2024, 09:05");
}

#[test]
fn groups_flatten_into_headings_rows_and_texts_below_labels() {
    let groups = vec![FactGroup {
        heading: "Comments and lyrics".to_owned(),
        rows: vec![
            monochromatic_audio_file_facts::FactRow {
                label: "Comment".to_owned(),
                value: "A long story".to_owned(),
                stands_below_its_label: true,
            },
            monochromatic_audio_file_facts::FactRow {
                label: "Title".to_owned(),
                value: "Paper Kite".to_owned(),
                stands_below_its_label: false,
            },
        ],
    }];
    let flat = lines(groups);
    assert_eq!(flat.len(), 3);
    assert_eq!(flat[0].heading.as_str(), "Comments and lyrics");
    assert_eq!(flat[0].label.as_str(), "");
    assert_eq!(flat[1].stands_below_its_label, true);
    assert_eq!(flat[2].label.as_str(), "Title");
    assert_eq!(flat[2].stands_below_its_label, false);
}

#[test]
fn a_thousand_tags_fill_the_model_counting_every_one() {
    let groups = vec![FactGroup {
        heading: "Other tags".to_owned(),
        rows: (0..1000)
            .map(|index| monochromatic_audio_file_facts::FactRow {
                label: format!("TAG{index:04}"),
                value: format!("value {index}"),
                stands_below_its_label: false,
            })
            .collect(),
    }];
    let started = Instant::now();
    let flat = lines(groups);
    assert_eq!(flat.len(), 1001);
    let (app, _host) = fresh_window_at(443.0, 900.0);
    show_lines(&app, flat.clone());
    let put_ms = started.elapsed().as_millis();
    let rows = app.get_file_facts();
    assert_eq!(rows.row_count(), 1001);
    assert_eq!(
        rows.row_data(1001 - 1).map(|row| row.label.to_string()),
        Some("TAG0999".to_owned())
    );
    // A second refresh with unchanged rows keeps the same model count and cost.
    let started = Instant::now();
    show_lines(&app, flat);
    let refresh_ms = started.elapsed().as_millis();
    assert_eq!(app.get_file_facts().row_count(), 1001);
    println!("built and put 1001 rows in {put_ms} ms; refreshed in {refresh_ms} ms");
}

#[test]
fn a_quick_drive_opens_with_every_row_at_once() {
    let (app, host) = fresh_window_at(800.0, 700.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(2048)),
        PATIENCE,
    );
    show_details(
        &app,
        host.as_ref(),
        "01 Song.flac",
        Path::new("/music/Artist/01 Song.flac"),
    );
    assert!(app.get_details_open());
    let details = app.get_file_details();
    assert!(!details.reading);
    assert!(!details.tall);
    assert_eq!(details.name, "01 Song.flac");
    assert_eq!(details.folder, "/music/Artist");
    assert_eq!(fact_value(&app, "File size").as_deref(), Some("2.0 KB"));
    assert_eq!(
        fact_value(&app, "Modified").as_deref(),
        Some("17 Mar 2024, 14:05")
    );
    assert_eq!(fact_value(&app, "Created").as_deref(), Some("Unknown"));
    assert_eq!(fact_value(&app, "Format").as_deref(), Some("Unknown"));
    assert_eq!(
        fact_value(&app, "Playback level").as_deref(),
        Some("Not measured yet")
    );
}

#[test]
fn a_slow_drive_opens_tall_and_fills_without_moving_the_card() {
    let (app, host) = fresh_window_at(443.0, 600.0);
    let drive = HeldDrive::install(Duration::from_millis(1), sample_loaded(4096));
    let started = Instant::now();
    show_details(
        &app,
        host.as_ref(),
        "01 Song.flac",
        Path::new("/music/Artist/01 Song.flac"),
    );
    assert!(
        started.elapsed() < PATIENCE,
        "the window did not wait for the slow drive"
    );
    let details = app.get_file_details();
    assert!(details.reading);
    assert!(details.tall);
    assert_eq!(app.get_file_facts().row_count(), 0);
    let card_before = box_of(&app, "FileDetailsDialog::card");
    assert!(
        (card_before.3 - (600.0 - 32.0)).abs() < 1.0,
        "a slow opening is as tall as the window allows: {card_before:?}"
    );
    drive.answer(0);
    let end = Instant::now() + PATIENCE;
    while app.get_file_details().reading {
        assert!(Instant::now() < end, "the facts never arrived");
        deliver(&app);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(app.get_details_open());
    assert!(app.get_file_details().tall);
    assert_eq!(fact_value(&app, "File size").as_deref(), Some("4.0 KB"));
    let card_after = box_of(&app, "FileDetailsDialog::card");
    assert_eq!(card_before, card_after, "filling the rows moved the card");
}

#[test]
fn a_late_level_changes_only_its_row_and_keeps_the_scroll_place() {
    let (app, host) = fresh_window_at(443.0, 360.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(8192)),
        PATIENCE,
    );
    let path = PathBuf::from("/music/Artist/01 Song.flac");
    show_details(&app, host.as_ref(), "01 Song.flac", &path);
    let measure = music_player::track_measure::TrackMeasure {
        duration_secs: Some(125.0),
        peak_dbtp: Some(-1.5),
        peak_exact: true,
    };
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::Measures(vec![(path.clone(), measure)]),
    );
    // Scroll to the bottom with the keyboard.
    tap(&app, "End");
    advance(16);
    let scroll_before =
        ElementHandle::find_by_element_id(&app, "FileDetailsDialog::details-scrollbar")
            .next()
            .and_then(|bar| bar.accessible_value())
            .unwrap_or_default()
            .to_string();
    let before = snapshot(&app);
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path,
            gain: Some(10_f32.powf(-0.6 / 20.0)),
        },
    );
    // A level for another file leaves this dialog unchanged.
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path: PathBuf::from("/music/Other/other.flac"),
            gain: Some(0.2),
        },
    );
    assert_eq!(before, snapshot(&app));
    let after = snapshot(&app);
    assert_eq!(before.len(), after.len());
    let changed: Vec<usize> = before
        .iter()
        .zip(after.iter())
        .enumerate()
        .filter(|(_, (old, new))| old != new)
        .map(|(index, _)| index)
        .collect();
    assert_eq!(changed.len(), 1, "only the playback level row changed");
    assert_eq!(after[changed[0]].0, "Playback level");
    assert_eq!(after[changed[0]].1, "−0.6 dB");
    let scroll_after =
        ElementHandle::find_by_element_id(&app, "FileDetailsDialog::details-scrollbar")
            .next()
            .and_then(|bar| bar.accessible_value())
            .unwrap_or_default()
            .to_string();
    assert_eq!(scroll_before, scroll_after, "the scroll place stayed");
    settle();
}

/// The scrollbar's accessible value,
/// which is the negative content offset in pixels.
fn scroll_value(app: &AppWindow) -> f32 {
    let text = ElementHandle::find_by_element_id(app, "FileDetailsDialog::details-scrollbar")
        .next()
        .and_then(|bar| bar.accessible_value())
        .unwrap_or_default()
        .to_string();
    return text.parse::<f32>().unwrap_or(0.0);
}

/// A pointer move to `(x, y)`.
fn move_pointer(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(x, y),
    });
    settle();
}

#[test]
fn an_unreadable_file_still_lists_sound_and_file_as_unknown() {
    let (app, host) = fresh_window_at(443.0, 800.0);
    replace_reader(
        Arc::new(|_path: &Path| {
            return Loaded {
                facts: None,
                size_bytes: None,
                modified: None,
                created: None,
            };
        }),
        PATIENCE,
    );
    show_details(
        &app,
        host.as_ref(),
        "Broken.flac",
        Path::new("/music/Broken.flac"),
    );
    for label in ["Format", "Bit rate", "Sample rate", "Channels", "Duration"] {
        assert_eq!(
            fact_value(&app, label).as_deref(),
            Some("Unknown"),
            "{label}"
        );
    }
    for label in ["File size", "Modified", "Created"] {
        assert_eq!(
            fact_value(&app, label).as_deref(),
            Some("Unknown"),
            "{label}"
        );
    }
    assert_eq!(
        fact_value(&app, "True peak").as_deref(),
        Some("Not measured yet")
    );
    assert_eq!(
        fact_value(&app, "Playback level").as_deref(),
        Some("Not measured yet")
    );
    assert_eq!(fact_value(&app, "Title"), None);
}

#[test]
fn double_text_in_the_narrowest_window_keeps_rows_and_close_in_view_and_scrolls() {
    let (app, host) = fresh_window_at(360.0, 600.0);
    app.set_details_text_scale(2.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(4096)),
        PATIENCE,
    );
    let long_name = "01 A Very Long Song Name That Has To Wrap Inside The Dialog.flac";
    let long_folder =
        "/music/Field Recordings/2019/Autumn/Coastal Anthology/Volume Two/Quiet Machines";
    show_details(&app, host.as_ref(), long_name, Path::new(long_folder));
    assert!(app.get_details_open());
    let (card_x, card_y, card_w, card_h) = box_of(&app, "FileDetailsDialog::card");
    assert!(
        card_x >= 0.0 && card_y >= 0.0 && card_x + card_w <= 360.5 && card_y + card_h <= 600.5,
        "the card stays inside the narrow window: ({card_x}, {card_y}, {card_w}, {card_h})"
    );
    let (close_x, close_y, close_w, close_h) = box_of(&app, "FileDetailsDialog::close-touch");
    assert!(close_w >= 48.0 && close_h >= 48.0);
    assert!(
        close_x >= card_x
            && close_x + close_w <= card_x + card_w + 0.5
            && close_y >= card_y
            && close_y + close_h <= card_y + card_h + 0.5,
        "Close stays inside the card"
    );
    let (header_x, header_y, header_w, header_h) = box_of(&app, "FileDetailsDialog::header");
    assert!(
        header_x >= card_x
            && header_x + header_w <= card_x + card_w + 0.5
            && header_y >= card_y
            && header_y + header_h <= card_y + card_h + 0.5,
        "the heading stays inside the card"
    );
    let name = ElementHandle::find_by_element_id(&app, "FileDetailsDialog::file-name")
        .next()
        .expect("file name");
    let name_box = name.absolute_position();
    assert!(
        header_y + header_h <= name_box.y + 0.5,
        "heading above name"
    );
    assert!(
        name.size().width <= card_w,
        "the long name wraps within the card"
    );
    let folder = ElementHandle::find_by_element_id(&app, "FileDetailsDialog::folder")
        .next()
        .expect("folder");
    assert!(
        folder.size().width <= card_w,
        "the long folder wraps within the card"
    );
    // Keyboard scrolling reaches both ends.
    let top = scroll_value(&app);
    assert_eq!(top, 0.0);
    tap(&app, "End");
    advance(16);
    let bottom = scroll_value(&app);
    assert!(bottom < top - 1.0, "End scrolls down: {bottom}");
    tap(&app, "Home");
    advance(16);
    assert_eq!(scroll_value(&app), 0.0, "Home scrolls back up");
    // Wheel scrolling moves the content.
    let (body_x, body_y, body_w, body_h) = box_of(&app, "FileDetailsDialog::body");
    let center_x = body_x + body_w / 2.0;
    let center_y = body_y + body_h / 2.0;
    move_pointer(&app, center_x, center_y);
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(center_x, center_y),
        delta_x: 0.0,
        delta_y: -120.0,
    });
    advance(400);
    let wheeled = scroll_value(&app);
    assert!(wheeled < -1.0, "the wheel scrolls down: {wheeled}");
    tap(&app, "Home");
    advance(16);
    // The scrollbar drag moves the content.
    let (bar_x, bar_y, bar_w, bar_h) = box_of(&app, "FileDetailsDialog::details-scrollbar");
    assert!(bar_w > 0.0 && bar_h > 0.0);
    let thumb = ElementHandle::find_by_element_id(&app, "FileDetailsDialog::body")
        .next()
        .expect("body");
    let _ = thumb;
    let drag_x = bar_x + bar_w / 2.0;
    let drag_from = bar_y + 10.0;
    move_pointer(&app, drag_x, drag_from);
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: LogicalPosition::new(drag_x, drag_from),
        button: PointerEventButton::Left,
    });
    move_pointer(&app, drag_x, drag_from + 80.0);
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: LogicalPosition::new(drag_x, drag_from + 80.0),
        button: PointerEventButton::Left,
    });
    settle();
    let barred = scroll_value(&app);
    assert!(
        barred < -1.0,
        "dragging the scrollbar scrolls down: {barred}"
    );
    // Close is still in view after scrolling.
    let (_, close_y_after, _, close_h_after) = box_of(&app, "FileDetailsDialog::close-touch");
    assert!(close_y_after + close_h_after <= card_y + card_h + 0.5);
}

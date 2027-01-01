//! Tests of the File details dialog:
//! the cell order and words,
//! the quick and slow openings,
//! late measurements that move no other cell,
//! the columns at every width,
//! and many tags or a long text without a frozen window.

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

use i_slint_backend_testing::{
    ElementHandle,
    ElementQuery,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
    Model,
};

use monochromatic_audio_file_facts::{
    AudioFileFacts,
    FactGroup,
    FactRow,
    KnownByTheApp,
    ordered_groups,
};

use crate::ui_screen::read_state;
use crate::ui_test_support::{
    advance,
    file_details_rows,
    file_details_value,
    fresh_window_at,
    logged_by,
    settle,
    tap,
};
use crate::{
    AppWindow,
    FactCell,
    FileDetails,
    FileFact,
};

use super::cells::{
    BELOW,
    CELLS,
    CHAPTER,
    DIVIDER,
    FOLDER,
    FactMeasure,
    HEADING,
    LONG_TEXT,
    NAME,
    READING,
    dialog_rows,
};
use super::split::{
    BELOW_TEXT_LIMIT_CHARS,
    split_below_text,
};
use super::text::{
    format_in_zone,
    format_playback_level,
};
use super::{
    DETAILS_LEVEL_UPDATES,
    DETAILS_REFRESHES,
    Loaded,
    deliver,
    dialog_closed,
    open_reading,
    replace_reader,
    show_details,
    state_cell,
};

/// Longer than any step of these tests takes on a loaded host.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;
/// How many tags the many-tag song carries.
const MANY_TAGS: usize = 4096;
/// How many facts the fifty-fact song carries.
const FIFTY_FACTS: usize = 50;
/// How many bytes the long lyrics carry.
const LONG_LYRICS_BYTES: usize = 256 * 1024;
/// The frame bar for one window-thread layout step.
const FRAME_BAR: Duration = Duration::from_millis(16);
/// Far fewer rows are built than the list holds when the list is lazy.
const MOST_BUILT_ROWS: usize = 120;

/// A measurer with fixed widths for the pure layout tests.
struct FixedMeasure {
    /// Width returned for the column probe.
    label: f32,
    /// Width returned for every value.
    value: f32,
}

impl FactMeasure for FixedMeasure {
    /// Returns the fixed width for the requested kind of text.
    fn width(
        &mut self,
        text: &str,
        bold: bool,
    ) -> f32 {
        if bold {
            return self.value;
        }
        if text == "Encoder settings" {
            return self.label;
        }
        return self.label;
    }
}

/// A drive whose reads wait until the test lets them go.
struct HeldDrive {
    gates: Arc<Mutex<Vec<Sender<()>>>>,
}

impl HeldDrive {
    /// Installs a held reader answering `loaded` once each read is let go.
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

    /// Lets the read number `at` answer.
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

    /// How many reads have started.
    fn started(&self) -> usize {
        return self.gates.lock().expect("not poisoned").len();
    }
}

/// Calls `deliver` until the dialog is open with its rows,
/// whether facts opened it or the wait did.
fn deliver_until_shown(app: &AppWindow) {
    let end = Instant::now() + PATIENCE;
    while !app.get_details_open() || app.get_file_details().reading {
        assert!(Instant::now() < end, "the facts never arrived");
        deliver(app);
        std::thread::yield_now();
    }
    settle();
}

/// The box of the first element with the qualified id.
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

/// Every instance box of an id.
fn boxes_of(
    app: &AppWindow,
    id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    return ElementHandle::find_by_element_id(app, id)
        .map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            return (position.x, position.y, size.width, size.height);
        })
        .collect();
}

/// The cells of one fact row as (label,
/// value).
fn row_cells(row: &crate::FileFact) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for index in 0..row.cells.row_count() {
        if let Some(cell) = row.cells.row_data(index) {
            out.push((cell.label.to_string(), cell.value.to_string()));
        }
    }
    return out;
}

/// The label of the cell at `index`,
/// or an empty string.
fn cell_label(
    row: &crate::FileFact,
    index: usize,
) -> String {
    return row
        .cells
        .row_data(index)
        .map(|cell| return cell.label.to_string())
        .unwrap_or_default();
}

/// The value of the cell at `index`,
/// or an empty string.
fn cell_value(
    row: &crate::FileFact,
    index: usize,
) -> String {
    return row
        .cells
        .row_data(index)
        .map(|cell| return cell.value.to_string())
        .unwrap_or_default();
}

/// Whether two rows hold the same cells.
fn same_cells(
    left: &crate::FileFact,
    right: &crate::FileFact,
) -> bool {
    return row_cells(left) == row_cells(right);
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

/// What the app knows for the sample file with no peak or level yet.
fn sample_known(size_bytes: u64) -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: Some(size_bytes),
        modified: Some("17 Mar 2024, 14:05".to_owned()),
        created: None,
        duration_secs: None,
        true_peak: "Not measured yet".to_owned(),
        playback_level: "Not measured yet".to_owned(),
    };
}

/// The model's fact cells and full-width facts as (label,
/// value),
/// in order.
fn flat_model_facts(rows: &[crate::FileFact]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for row in rows {
        if row.kind == 1 {
            for (label, value) in row_cells(row) {
                if !label.is_empty() {
                    out.push((label, value));
                }
            }
        } else if row.kind == 2 || row.kind == 8 {
            out.push((row.label.to_string(), row.value.to_string()));
        }
    }
    return out;
}

/// The package's finished fact rows as (label,
/// value),
/// in order.
fn flat_package_facts(
    facts: Option<&AudioFileFacts>,
    known: &KnownByTheApp,
) -> Vec<(String, String)> {
    return ordered_groups(facts, known)
        .into_iter()
        .flat_map(|group| return group.rows)
        .map(|row| return (row.label, row.value))
        .collect();
}

/// A minuscule FLAC file carrying Vorbis comments.
fn flac_bytes(comments: &[String]) -> Vec<u8> {
    let mut out = b"fLaC".to_vec();
    let mut info: Vec<u8> = Vec::new();
    info.extend_from_slice(&4096u16.to_be_bytes());
    info.extend_from_slice(&4096u16.to_be_bytes());
    out.push(0x00);
    out.extend_from_slice(&[0, 0, 34]);
    info.extend_from_slice(&[0u8; 6]);
    // duration 0, sample rate 48000, one channel, 16 bits
    let packed: u64 = (48_000u64 << 44) | (1u64 << 41) | (15u64 << 36) | 96_000u64;
    info.extend_from_slice(&packed.to_be_bytes());
    info.extend_from_slice(&[0u8; 16]);
    out.extend_from_slice(&info);
    let mut payload: Vec<u8> = Vec::new();
    let vendor = b"invented";
    payload.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    payload.extend_from_slice(vendor);
    payload.extend_from_slice(&(comments.len() as u32).to_le_bytes());
    for comment in comments {
        let bytes = comment.as_bytes();
        payload.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        payload.extend_from_slice(bytes);
    }
    out.push(0x84);
    out.extend_from_slice(&[
        ((payload.len() >> 16) & 0xff) as u8,
        ((payload.len() >> 8) & 0xff) as u8,
        (payload.len() & 0xff) as u8,
    ]);
    out.extend_from_slice(&payload);
    let mut frame = vec![0xFF, 0xF8, 0xCA, 0x18, 0x00];
    let mut crc: u8 = 0;
    for byte in &frame {
        crc ^= *byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 {
                (crc << 1) ^ 0x07
            } else {
                crc << 1
            };
        }
    }
    frame.push(crc);
    out.extend_from_slice(&frame);
    out.extend_from_slice(&[0u8; 6]);
    return out;
}

/// Reads the facts of invented FLAC bytes through a disposable scratch file.
fn facts_of_bytes(
    label: &str,
    bytes: &[u8],
) -> Option<AudioFileFacts> {
    let folder = crate::test_scratch::scratch_root();
    let path = folder.join(format!("file-details-{label}-{}.flac", std::process::id()));
    std::fs::write(&path, bytes).expect("write the invented FLAC");
    let facts = music_player::audio_file_facts::read_from_file(&path);
    let _ = std::fs::remove_file(&path);
    return facts;
}

/// Loaded facts of a song with fifty tags.
fn fifty_fact_loaded() -> Loaded {
    let mut comments = vec![
        "TITLE=Fifty Facts Song".to_owned(),
        "ARTIST=Invented Player".to_owned(),
        "ALBUM=Kitchen Sink".to_owned(),
    ];
    for index in comments.len()..FIFTY_FACTS {
        comments.push(format!("TAG{index:02}=Value {index}"));
    }
    assert_eq!(comments.len(), FIFTY_FACTS);
    let facts = facts_of_bytes("fifty-facts", &flac_bytes(&comments));
    assert!(facts.is_some(), "the invented fifty-fact FLAC reads");
    return Loaded {
        facts,
        size_bytes: Some(1_000_000),
        modified: Some("17 Mar 2024, 14:05".to_owned()),
        created: None,
    };
}

/// Loaded facts of a song with many tags.
fn many_tag_loaded() -> Loaded {
    let mut comments = vec![
        "TITLE=Many Tags Song".to_owned(),
        "ARTIST=Invented Player".to_owned(),
        "ALBUM=Kitchen Sink".to_owned(),
    ];
    for index in 0..MANY_TAGS {
        comments.push(format!("TAG{index:04}=Value {index}"));
    }
    let facts = facts_of_bytes("many-tags", &flac_bytes(&comments));
    assert!(facts.is_some(), "the invented many-tag FLAC reads");
    return Loaded {
        facts,
        size_bytes: Some(1_000_000),
        modified: Some("17 Mar 2024, 14:05".to_owned()),
        created: None,
    };
}

/// Loaded facts of a song whose lyrics hold 256 KiB in paragraphs.
fn long_lyrics_loaded() -> Loaded {
    let paragraph = "These invented words repeat across the wide screen. ";
    let mut lyrics = String::new();
    while lyrics.len() < LONG_LYRICS_BYTES {
        lyrics.push_str(paragraph);
        lyrics.push_str("\n\n");
    }
    lyrics.truncate(LONG_LYRICS_BYTES);
    let comments = vec![
        "TITLE=Long Lyrics Song".to_owned(),
        "ARTIST=Invented Player".to_owned(),
        format!("LYRICS={lyrics}"),
    ];
    let facts = facts_of_bytes("long-lyrics", &flac_bytes(&comments));
    assert!(facts.is_some(), "the invented lyrics FLAC reads");
    return Loaded {
        facts,
        size_bytes: Some(1_000_000),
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
    let ceiling_gain = music_player::truepeak::normalization_gain(1.0);
    assert_eq!(format_playback_level(Some(ceiling_gain)), "−1.0 dB");
}

#[test]
fn a_named_zone_has_the_right_hour_in_summer_and_winter() {
    let zone = jiff::tz::TimeZone::get("America/Toronto").expect("the zone database has Toronto");
    let summer: jiff::Timestamp = "2024-07-01T16:00:00Z".parse().expect("a timestamp");
    let winter: jiff::Timestamp = "2024-01-01T17:00:00Z".parse().expect("a timestamp");
    assert_eq!(format_in_zone(summer, zone.clone()), "01 Jul 2024, 12:00");
    assert_eq!(format_in_zone(winter, zone), "01 Jan 2024, 12:00");
    let from_tz = jiff::tz::TimeZone::try_system_with_tz_env(Some(b"America/Toronto"))
        .expect("a TZ name finds its zone");
    assert_eq!(format_in_zone(summer, from_tz), "01 Jul 2024, 12:00");
}

#[test]
fn cells_fill_the_row_left_to_right_then_downwards() {
    let groups = vec![
        FactGroup {
            heading: "Sound".to_owned(),
            rows: vec![
                FactRow {
                    label: "Format".to_owned(),
                    value: "FLAC".to_owned(),
                    stands_below_its_label: false,
                },
                FactRow {
                    label: "Sample rate".to_owned(),
                    value: "96,000 Hz".to_owned(),
                    stands_below_its_label: false,
                },
                FactRow {
                    label: "Channels".to_owned(),
                    value: "2 (stereo)".to_owned(),
                    stands_below_its_label: false,
                },
            ],
        },
        FactGroup {
            heading: "File".to_owned(),
            rows: vec![FactRow {
                label: "File size".to_owned(),
                value: "2.0 KB".to_owned(),
                stands_below_its_label: false,
            }],
        },
    ];
    let mut measure = FixedMeasure {
        label: 100.0,
        value: 40.0,
    };
    let (wide_columns, _, wide_rows) = dialog_rows(
        "Song.flac",
        "/music",
        false,
        groups.clone(),
        700.0,
        &mut measure,
    );
    assert_eq!(wide_columns, 5);
    let wide_cells: Vec<&crate::FileFact> = wide_rows
        .iter()
        .filter(|row| return row.kind == CELLS)
        .collect();
    assert_eq!(wide_cells.len(), 2, "each group starts a new row");
    assert_eq!(cell_label(wide_cells[0], 0), "Format");
    assert_eq!(cell_label(wide_cells[0], 1), "Sample rate");
    assert_eq!(cell_label(wide_cells[0], 2), "Channels");
    assert_eq!(cell_label(wide_cells[1], 0), "File size");
    assert_eq!(cell_label(wide_cells[1], 1), "");
    let (narrow_columns, _, narrow_rows) =
        dialog_rows("Song.flac", "/music", false, groups, 150.0, &mut measure);
    assert_eq!(narrow_columns, 1);
    let narrow_cells: Vec<&crate::FileFact> = narrow_rows
        .iter()
        .filter(|row| return row.kind == CELLS)
        .collect();
    assert_eq!(narrow_cells.len(), 4, "one fact stands below the last");
    assert_eq!(cell_label(narrow_cells[1], 0), "Sample rate");
    assert_eq!(cell_label(narrow_cells[1], 1), "");
    assert_eq!(cell_label(narrow_cells[3], 0), "File size");
    let format_at = narrow_rows
        .iter()
        .position(|row| return row.kind == CELLS && cell_label(row, 0) == "Format")
        .expect("Format row");
    let sample_at = narrow_rows
        .iter()
        .position(|row| return row.kind == CELLS && cell_label(row, 0) == "Sample rate")
        .expect("Sample rate row");
    assert!(
        sample_at > format_at,
        "the second fact stands below the first"
    );
}

#[test]
fn a_long_value_takes_a_whole_row_and_long_text_splits_into_paragraphs() {
    let long_value = "a value too wide for its cell on one line";
    let long_text = "word ".repeat(600);
    let groups = vec![
        FactGroup {
            heading: "Release".to_owned(),
            rows: vec![
                FactRow {
                    label: "Label".to_owned(),
                    value: long_value.to_owned(),
                    stands_below_its_label: false,
                },
                FactRow {
                    label: "Copyright".to_owned(),
                    value: "2024 Someone".to_owned(),
                    stands_below_its_label: false,
                },
            ],
        },
        FactGroup {
            heading: "Comments and lyrics".to_owned(),
            rows: vec![FactRow {
                label: "Lyrics".to_owned(),
                value: long_text,
                stands_below_its_label: true,
            }],
        },
    ];
    let mut measure = FixedMeasure {
        label: 100.0,
        value: 400.0,
    };
    let (_, _, rows) = dialog_rows("Song.flac", "/music", false, groups, 700.0, &mut measure);
    let below: Vec<&crate::FileFact> = rows
        .iter()
        .filter(|row| return row.kind == BELOW && row.label.as_str() == "Label")
        .collect();
    assert_eq!(below.len(), 1);
    assert_eq!(below[0].value.as_str(), long_value);
    let lyric_rows: Vec<&crate::FileFact> = rows
        .iter()
        .filter(|row| {
            return (row.kind == LONG_TEXT && row.label.as_str() == "Lyrics")
                || (row.kind == LONG_TEXT
                    && row.label.as_str() == ""
                    && row
                        .value
                        .as_str()
                        .chars()
                        .all(|ch| return ch == ' ' || ch.is_alphabetic()));
        })
        .collect();
    assert!(lyric_rows.len() > 1, "the long text became paragraphs");
    assert_eq!(lyric_rows[0].label.as_str(), "Lyrics");
    assert!(
        lyric_rows[1..]
            .iter()
            .all(|row| return row.label.is_empty())
    );
    assert!(lyric_rows.iter().all(|row| {
        return row.value.as_str().chars().count() <= BELOW_TEXT_LIMIT_CHARS;
    }));
}

#[test]
fn headings_and_chapters_are_their_own_rows() {
    let groups = vec![
        FactGroup {
            heading: "Chapters".to_owned(),
            rows: vec![
                FactRow {
                    label: "0:30".to_owned(),
                    value: "Opening".to_owned(),
                    stands_below_its_label: false,
                },
                FactRow {
                    label: "12:00".to_owned(),
                    value: "Finale".to_owned(),
                    stands_below_its_label: false,
                },
            ],
        },
        FactGroup {
            heading: "Other tags".to_owned(),
            rows: vec![FactRow {
                label: "MOOD".to_owned(),
                value: "calm".to_owned(),
                stands_below_its_label: false,
            }],
        },
    ];
    let mut measure = FixedMeasure {
        label: 100.0,
        value: 40.0,
    };
    let (_, _, rows) = dialog_rows("Song.flac", "/music", false, groups, 700.0, &mut measure);
    let chapters: Vec<&crate::FileFact> = rows
        .iter()
        .filter(|row| return row.kind == CHAPTER)
        .collect();
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].label.as_str(), "0:30");
    assert_eq!(chapters[1].value.as_str(), "Finale");
    assert_eq!(chapters[0].label_width, chapters[1].label_width);
    assert!(
        rows.iter()
            .any(|row| return row.kind == HEADING && row.heading.as_str() == "Other tags")
    );
}

#[test]
fn a_quick_drive_opens_with_every_row_when_the_facts_arrive() {
    let (app, host) = fresh_window_at(1200.0, 800.0);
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
    assert!(
        !app.get_details_open(),
        "the click opens no dialog before the facts or the wait"
    );
    deliver_until_shown(&app);
    assert!(app.get_details_open());
    let details = app.get_file_details();
    assert!(!details.reading);
    assert!(!details.tall);
    assert_eq!(details.name, "01 Song.flac");
    assert_eq!(details.folder, "/music/Artist");
    let rows = file_details_rows(&app);
    assert_eq!(rows[0].kind, NAME);
    assert_eq!(rows[1].kind, FOLDER);
    assert_eq!(rows[2].kind, DIVIDER);
    assert_eq!(
        flat_model_facts(&rows),
        flat_package_facts(None, &sample_known(2048))
    );
    assert!(app.get_file_fact_columns() >= 1);
}

#[test]
fn a_wait_first_opening_is_tall_and_late_facts_fill_it_without_moving_the_card() {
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
    assert!(
        !app.get_details_open(),
        "the dialog waits for facts or the timer"
    );
    open_reading(&app);
    settle();
    let details = app.get_file_details();
    assert!(details.reading);
    assert!(details.tall);
    let rows = file_details_rows(&app);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[3].kind, READING);
    let card_before = box_of(&app, "FileDetailsDialog::card");
    assert!(
        (card_before.3 - (600.0 - 32.0)).abs() < 1.0,
        "a slow opening is as tall as the window allows: {card_before:?}"
    );
    drive.answer(0);
    let log: String = logged_by(|| return deliver_until_shown(&app));
    assert!(
        log.contains("file details shown"),
        "late facts log that they are shown: {log}"
    );
    assert!(app.get_details_open());
    assert!(app.get_file_details().tall);
    assert_eq!(
        flat_model_facts(&file_details_rows(&app)),
        flat_package_facts(None, &sample_known(4096))
    );
    let card_after = box_of(&app, "FileDetailsDialog::card");
    assert_eq!(card_before, card_after, "filling the rows moved the card");
}

#[test]
fn a_second_request_before_opening_wins() {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    let drive = HeldDrive::install(Duration::from_millis(1), sample_loaded(4096));
    show_details(
        &app,
        host.as_ref(),
        "01 First.flac",
        Path::new("/music/01 First.flac"),
    );
    let end = Instant::now() + PATIENCE;
    while drive.started() < 1 {
        assert!(Instant::now() < end, "the first read started");
        std::thread::yield_now();
    }
    show_details(
        &app,
        host.as_ref(),
        "02 Second.flac",
        Path::new("/music/02 Second.flac"),
    );
    while drive.started() < 2 {
        assert!(Instant::now() < end, "both reads started");
        std::thread::yield_now();
    }
    drive.answer(0);
    std::thread::sleep(Duration::from_millis(30));
    deliver(&app);
    assert!(
        !app.get_details_open(),
        "the earlier answer opens no dialog after the second request"
    );
    drive.answer(1);
    deliver_until_shown(&app);
    assert_eq!(app.get_file_details().name, "02 Second.flac");
    assert_eq!(app.get_file_details().folder, "/music");
}

#[test]
fn closing_before_opening_leaves_no_dialog_opening_later() {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    let drive = HeldDrive::install(Duration::from_millis(1), sample_loaded(4096));
    show_details(
        &app,
        host.as_ref(),
        "01 Song.flac",
        Path::new("/music/Artist/01 Song.flac"),
    );
    dialog_closed(&app);
    assert!(!app.get_details_open());
    {
        let state = state_cell().borrow();
        assert!(state.pending.is_none(), "the pending opening is gone");
        assert!(state.loaded.is_none(), "the read facts are gone");
    }
    drive.answer(0);
    std::thread::sleep(Duration::from_millis(30));
    deliver(&app);
    assert!(
        !app.get_details_open(),
        "a closed opening opens nothing later"
    );
    assert!(file_details_rows(&app).is_empty());
}

#[test]
fn a_new_folder_or_quit_before_opening_leaves_no_dialog_opening_later() {
    for cancel in ["folder", "quit"] {
        let (app, host) = fresh_window_at(1200.0, 800.0);
        let drive = HeldDrive::install(Duration::from_millis(1), sample_loaded(4096));
        show_details(
            &app,
            host.as_ref(),
            "01 Song.flac",
            Path::new("/music/Artist/01 Song.flac"),
        );
        if cancel == "folder" {
            crate::ui_screen::apply_update(
                &app,
                &music_player::command::Update::SourceRoot(Some("Other".to_owned())),
            );
        } else {
            let context = crate::ui_keys::context_of(&app);
            crate::ui_keys_actions::run(
                &app,
                host.as_ref(),
                music_player::keymap::ShortcutAction::Quit,
                &context,
            );
        }
        drive.answer(0);
        std::thread::sleep(Duration::from_millis(30));
        deliver(&app);
        assert!(
            !app.get_details_open(),
            "{cancel}: a cancelled opening opens nothing later"
        );
        assert!(file_details_rows(&app).is_empty(), "{cancel}");
    }
}

#[test]
fn a_late_level_changes_only_its_cell_and_keeps_scroll_and_other_boxes() {
    let (app, host) = fresh_window_at(443.0, 360.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(8192)),
        PATIENCE,
    );
    let path = PathBuf::from("/music/Artist/01 Song.flac");
    show_details(&app, host.as_ref(), "01 Song.flac", &path);
    deliver_until_shown(&app);
    let measure = music_player::track_measure::TrackMeasure {
        duration_secs: Some(125.0),
        peak_dbtp: Some(-1.5),
        peak_exact: true,
    };
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::Measures(vec![(path.clone(), measure)]),
    );
    tap(&app, "End");
    advance(16);
    let scroll_before =
        ElementHandle::find_by_element_id(&app, "FileDetailsDialog::details-scrollbar")
            .next()
            .and_then(|bar| return bar.accessible_value())
            .unwrap_or_default()
            .to_string();
    let rows_before = file_details_rows(&app);
    let boxes_before = boxes_of(&app, "FileDetailsDialog::fact-line");
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path: path.clone(),
            gain: Some(10_f32.powf(-0.6 / 20.0)),
        },
    );
    let rows_after = file_details_rows(&app);
    assert_eq!(rows_before.len(), rows_after.len());
    let changed: Vec<usize> = rows_before
        .iter()
        .zip(rows_after.iter())
        .enumerate()
        .filter(|(_, (old, new))| {
            return !same_cells(old, new)
                || old.value != new.value
                || old.label != new.label
                || old.kind != new.kind;
        })
        .map(|(index, _)| return index)
        .collect();
    assert_eq!(changed.len(), 1, "only the playback level cell changed");
    assert_eq!(
        file_details_value(&app, "Playback level").as_deref(),
        Some(format_playback_level(Some(10_f32.powf(-0.6 / 20.0))).as_str())
    );
    let boxes_after = boxes_of(&app, "FileDetailsDialog::fact-line");
    assert_eq!(boxes_before, boxes_after, "no other cell moved");
    let scroll_after =
        ElementHandle::find_by_element_id(&app, "FileDetailsDialog::details-scrollbar")
            .next()
            .and_then(|bar| return bar.accessible_value())
            .unwrap_or_default()
            .to_string();
    assert_eq!(scroll_before, scroll_after, "the scroll place stayed");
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
    deliver_until_shown(&app);
    let known = KnownByTheApp {
        size_bytes: None,
        modified: None,
        created: None,
        duration_secs: None,
        true_peak: "Not measured yet".to_owned(),
        playback_level: "Not measured yet".to_owned(),
    };
    assert_eq!(
        flat_model_facts(&file_details_rows(&app)),
        flat_package_facts(None, &known)
    );
    assert_eq!(file_details_value(&app, "Title"), None);
}

#[test]
fn double_text_in_the_narrowest_window_keeps_rows_and_close_in_view_and_scrolls() {
    let (app, host) = fresh_window_at(360.0, 360.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(4096)),
        PATIENCE,
    );
    let long_name = "01 A Very Long Song Name That Has To Wrap Inside The Dialog.flac";
    let long_folder =
        "/music/Field Recordings/2019/Autumn/Coastal Anthology/Volume Two/Quiet Machines";
    show_details(&app, host.as_ref(), long_name, Path::new(long_folder));
    deliver_until_shown(&app);
    assert!(app.get_details_open());
    let (card_x, card_y, card_w, card_h) = box_of(&app, "FileDetailsDialog::card");
    assert!(
        card_x >= 0.0 && card_y >= 0.0 && card_x + card_w <= 360.5 && card_y + card_h <= 360.5,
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
    let name = ElementHandle::find_by_element_id(&app, "FactLine::file-name")
        .next()
        .unwrap_or_else(|| panic!("file name"));
    let name_box = name.absolute_position();
    assert!(
        header_y + header_h <= name_box.y + 0.5,
        "heading above name"
    );
    assert!(
        name.size().width <= card_w,
        "the long name wraps within the card"
    );
    let folder = ElementHandle::find_by_element_id(&app, "FactLine::folder")
        .next()
        .unwrap_or_else(|| panic!("folder"));
    assert!(
        folder.size().width <= card_w,
        "the long folder wraps within the card"
    );
    let top = scroll_value(&app);
    assert_eq!(top, 0.0);
    tap(&app, "End");
    advance(16);
    let bottom = scroll_value(&app);
    assert!(bottom > top + 1.0, "End scrolls down: {bottom}");
    tap(&app, "Home");
    advance(16);
    assert_eq!(scroll_value(&app), 0.0, "Home scrolls back up");
    let (body_x, body_y, body_w, body_h) = box_of(&app, "FileDetailsDialog::short-body");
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
    assert!(wheeled > 1.0, "the wheel scrolls down: {wheeled}");
    tap(&app, "Home");
    advance(16);
    let (bar_x, bar_y, bar_w, bar_h) = box_of(&app, "FileDetailsDialog::details-scrollbar");
    assert!(bar_w > 0.0 && bar_h > 0.0);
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
        barred > 1.0,
        "dragging the scrollbar scrolls down: {barred}"
    );
    let (_, close_y_after, _, close_h_after) = box_of(&app, "FileDetailsDialog::close-touch");
    assert!(close_y_after + close_h_after <= card_y + card_h + 0.5);
}

#[test]
fn large_text_scale_factor_puts_one_cell_per_row() {
    let (app, host) = fresh_window_at(443.0, 900.0);
    app.window()
        .dispatch_event(WindowEvent::ScaleFactorChanged {
            scale_factor: 2.0,
        });
    settle();
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(4096)),
        PATIENCE,
    );
    show_details(
        &app,
        host.as_ref(),
        "01 Song.flac",
        Path::new("/music/Artist/01 Song.flac"),
    );
    deliver_until_shown(&app);
    assert_eq!(app.get_file_fact_columns(), 1);
    let cell_rows: Vec<crate::FileFact> = file_details_rows(&app)
        .into_iter()
        .filter(|row| return row.kind == CELLS)
        .collect();
    assert!(cell_rows.len() > 1);
    assert_ne!(cell_label(&cell_rows[1], 0), cell_label(&cell_rows[0], 0));
    assert!(
        cell_rows
            .iter()
            .all(|row| return cell_label(row, 1).is_empty())
    );
}

#[test]
fn closing_drops_the_facts_the_awaited_answer_and_the_target() {
    let (app, host) = fresh_window_at(443.0, 600.0);
    let drive = HeldDrive::install(Duration::from_millis(1), sample_loaded(4096));
    show_details(
        &app,
        host.as_ref(),
        "01 Song.flac",
        Path::new("/music/Artist/01 Song.flac"),
    );
    open_reading(&app);
    tap(&app, "Escape");
    assert!(!app.get_details_open());
    {
        let state = state_cell().borrow();
        assert!(state.loaded.is_none(), "the read facts are gone");
        assert!(state.pending.is_none(), "the awaited answer is gone");
    }
    assert!(
        read_state(|state| return state.details_target.is_none()),
        "the target is gone"
    );
    assert!(file_details_rows(&app).is_empty());
    drive.answer(0);
    std::thread::sleep(Duration::from_millis(30));
    deliver(&app);
    assert!(file_details_rows(&app).is_empty());
}

#[test]
fn only_the_inspected_measure_or_level_refreshes_the_dialog() {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(4096)),
        PATIENCE,
    );
    let path = PathBuf::from("/music/Artist/01 Song.flac");
    show_details(&app, host.as_ref(), "01 Song.flac", &path);
    deliver_until_shown(&app);
    DETAILS_REFRESHES.store(0, std::sync::atomic::Ordering::Relaxed);
    DETAILS_LEVEL_UPDATES.store(0, std::sync::atomic::Ordering::Relaxed);
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::Measures(vec![(
            PathBuf::from("/music/Other/other.flac"),
            music_player::track_measure::TrackMeasure {
                duration_secs: Some(3.0),
                peak_dbtp: Some(-1.0),
                peak_exact: true,
            },
        )]),
    );
    assert_eq!(
        DETAILS_REFRESHES.load(std::sync::atomic::Ordering::Relaxed),
        0,
        "another file's measure rebuilds nothing"
    );
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path: PathBuf::from("/music/Other/other.flac"),
            gain: Some(0.5),
        },
    );
    assert_eq!(
        DETAILS_LEVEL_UPDATES.load(std::sync::atomic::Ordering::Relaxed),
        0
    );
    let inspected = music_player::track_measure::TrackMeasure {
        duration_secs: Some(125.0),
        peak_dbtp: Some(-1.5),
        peak_exact: true,
    };
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::Measures(vec![(path.clone(), inspected)]),
    );
    assert_eq!(
        DETAILS_REFRESHES.load(std::sync::atomic::Ordering::Relaxed),
        1
    );
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::Measures(vec![(path.clone(), inspected)]),
    );
    assert_eq!(
        DETAILS_REFRESHES.load(std::sync::atomic::Ordering::Relaxed),
        1,
        "the same measure refreshes nothing"
    );
    let gain = Some(10_f32.powf(-0.6 / 20.0));
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path: path.clone(),
            gain,
        },
    );
    assert_eq!(
        DETAILS_LEVEL_UPDATES.load(std::sync::atomic::Ordering::Relaxed),
        1
    );
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path,
            gain,
        },
    );
    assert_eq!(
        DETAILS_LEVEL_UPDATES.load(std::sync::atomic::Ordering::Relaxed),
        1,
        "the same level refreshes nothing"
    );
}

#[test]
fn many_tags_and_long_lyrics_open_a_window_through_few_built_rows() {
    for (name, loaded) in [
        ("many", many_tag_loaded()),
        ("lyrics", long_lyrics_loaded()),
    ] {
        let (app, host) = fresh_window_at(1200.0, 800.0);
        replace_reader(
            Arc::new(move |_path: &Path| return loaded.clone()),
            PATIENCE,
        );
        let started = Instant::now();
        show_details(
            &app,
            host.as_ref(),
            "01 Song.flac",
            Path::new("/music/Artist/01 Song.flac"),
        );
        deliver_until_shown(&app);
        let built = ElementHandle::find_by_element_id(&app, "FileDetailsDialog::fact-line").count();
        let open_ms = started.elapsed().as_millis();
        let rows = file_details_rows(&app);
        assert!(
            rows.len() > MOST_BUILT_ROWS,
            "{name}: the model holds many rows: {}",
            rows.len()
        );
        assert!(
            built > 0 && built <= MOST_BUILT_ROWS,
            "{name}: only a screenful is built, got {built} of {} rows",
            rows.len()
        );
        assert!(
            open_ms < 1000,
            "{name}: opening in a debug test took {open_ms} ms"
        );
        let level_started = Instant::now();
        crate::ui_screen::apply_update(
            &app,
            &music_player::command::Update::PlaybackLevel {
                path: PathBuf::from("/music/Artist/01 Song.flac"),
                gain: Some(0.933),
            },
        );
        settle();
        let level_ms = level_started.elapsed().as_millis();
        assert!(level_ms < 1000, "{name}: level took {level_ms} ms");
        let scroll_started = Instant::now();
        tap(&app, "End");
        advance(16);
        let scroll_ms = scroll_started.elapsed().as_millis();
        assert!(scroll_ms < 1000, "{name}: scrolling took {scroll_ms} ms");
        println!(
            "DETAILS-SCROLL {name}: rows={} built={built} open_ms={open_ms} level_ms={level_ms} scroll_ms={scroll_ms}",
            rows.len()
        );
    }
}

/// The scrollbar's accessible value,
/// which is the content offset in pixels.
fn scroll_value(app: &AppWindow) -> f32 {
    let text = ElementHandle::find_by_element_id(app, "FileDetailsDialog::details-scrollbar")
        .next()
        .and_then(|bar| return bar.accessible_value())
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

/// Reads the timer fixture for the limits profile.
#[test]
fn file_details_many_tags_opens_levels_and_scrolls_within_the_frame_bar() {
    measure_open_level_scroll(many_tag_loaded(), "many tags");
}

/// Reads the timer fixture for the limits profile.
#[test]
fn file_details_fifty_facts_opens_levels_and_scrolls_within_the_frame_bar() {
    measure_open_level_scroll(fifty_fact_loaded(), "fifty facts");
}

/// Reads the timer fixture for the limits profile.
#[test]
fn file_details_long_lyrics_opens_levels_and_scrolls_within_the_frame_bar() {
    measure_open_level_scroll(long_lyrics_loaded(), "long lyrics");
}

/// Times one opening,
/// one late level and one scroll in an optimized build.
fn measure_open_level_scroll(
    loaded: Loaded,
    what: &str,
) {
    let (app, host) = fresh_window_at(1200.0, 800.0);
    replace_reader(
        Arc::new(move |_path: &Path| return loaded.clone()),
        PATIENCE,
    );
    let open_started = Instant::now();
    show_details(
        &app,
        host.as_ref(),
        "01 Song.flac",
        Path::new("/music/Artist/01 Song.flac"),
    );
    deliver_until_shown(&app);
    let layout_probe =
        ElementHandle::find_by_element_id(&app, "FileDetailsDialog::fact-line").count();
    let open_time = open_started.elapsed();
    crate::test_modules::time_limits_for_tests::hold_to_the_limit(
        open_time,
        FRAME_BAR,
        &format!("opening {what} ({layout_probe} rows built)"),
    );
    let level_started = Instant::now();
    crate::ui_screen::apply_update(
        &app,
        &music_player::command::Update::PlaybackLevel {
            path: PathBuf::from("/music/Artist/01 Song.flac"),
            gain: Some(0.933),
        },
    );
    settle();
    let level_time = level_started.elapsed();
    crate::test_modules::time_limits_for_tests::hold_to_the_limit(
        level_time,
        FRAME_BAR,
        &format!("late level for {what}"),
    );
    let scroll_started = Instant::now();
    tap(&app, "PageDown");
    advance(16);
    let scroll_time = scroll_started.elapsed();
    crate::test_modules::time_limits_for_tests::hold_to_the_limit(
        scroll_time,
        FRAME_BAR,
        &format!("scrolling {what}"),
    );
}

#[test]
fn long_text_cuts_at_line_breaks_spaces_and_keeps_blank_lines() {
    let first = "a".repeat(1_500);
    let second = "b".repeat(1_500);
    let verses = format!("{first}\n\n{second}");
    assert_eq!(
        split_below_text(&verses),
        vec![first, String::new(), second],
        "lines split before the limit and the blank line stays"
    );
    let with_space = format!("{} {}", "x".repeat(1_900), "y".repeat(300));
    let spaced = split_below_text(&with_space);
    assert_eq!(spaced.len(), 2);
    assert_eq!(spaced[0].chars().count(), 1_901);
    assert_eq!(spaced[1], "y".repeat(300));
    let unbroken = "z".repeat(2_500);
    let hard = split_below_text(&unbroken);
    assert_eq!(hard.len(), 2);
    assert_eq!(hard[0].chars().count(), BELOW_TEXT_LIMIT_CHARS);
    assert_eq!(hard[1].chars().count(), 2_500 - BELOW_TEXT_LIMIT_CHARS);
}

#[test]
fn cell_rows_share_column_starts_and_a_long_chapter_stays_inside() {
    let (app, host) = fresh_window_at(1_200.0, 800.0);
    replace_reader(
        Arc::new(|_path: &Path| return sample_loaded(4096)),
        PATIENCE,
    );
    let cells_row = |cells: Vec<(&str, &str)>| -> FileFact {
        let built: Vec<FactCell> = cells
            .into_iter()
            .map(|(label, value)| {
                return FactCell {
                    label: label.into(),
                    value: value.into(),
                };
            })
            .collect();
        return FileFact {
            kind: CELLS,
            heading: "".into(),
            cells: crate::ui_screen::model_of(built),
            label: "".into(),
            value: "".into(),
            label_width: 0.0,
        };
    };
    let chapter_title = "A very long chapter title that has to wrap inside the card instead of running past its right edge";
    let rows = vec![
        cells_row(vec![
            ("Short", "x"),
            ("Long", "a much longer value than the first one"),
            ("Third", "value"),
        ]),
        cells_row(vec![
            ("Other", "abc"),
            ("Second", "short"),
            ("Third", "another long value here"),
        ]),
        FileFact {
            kind: CHAPTER,
            heading: "".into(),
            cells: slint::ModelRc::default(),
            label: "0:30".into(),
            value: chapter_title.into(),
            label_width: 40.0,
        },
    ];
    app.set_file_details(FileDetails {
        name: "Song.flac".into(),
        folder: "/music".into(),
        reading: false,
        tall: true,
    });
    app.set_file_fact_cell_width(200.0);
    app.set_file_facts(crate::ui_screen::model_of(rows));
    app.set_details_open(true);
    settle();
    let cells: Vec<(f32, f32, f32, f32)> = boxes_of(&app, "FactCellView::root");
    assert!(
        cells.len() >= 6,
        "both cell rows are built: {}",
        cells.len()
    );
    for column in 0..3 {
        assert!(
            (cells[column].0 - cells[3 + column].0).abs() < 0.5,
            "column {column} starts at the same x in both rows: {:?} vs {:?}",
            cells[column],
            cells[3 + column]
        );
        assert!(
            (cells[column].2 - 200.0).abs() < 0.5,
            "column {column} has the width Rust computed"
        );
    }
    assert!(cells[1].2 == cells[4].2);
    let (card_x, _, card_w, _) = box_of(&app, "FileDetailsDialog::card");
    let (title_x, _, title_w, title_h) = box_of(&app, "FactLine::chapter-title");
    assert!(
        title_x >= card_x && title_x + title_w <= card_x + card_w + 0.5,
        "the long chapter title stays inside the card: x={title_x} w={title_w} card=({card_x}, {card_w})"
    );
    assert!(title_h > 0.0);
    drop(host);
}

#[test]
fn long_text_rows_are_regular_and_short_values_stay_bold() {
    let groups = vec![FactGroup {
        heading: "Release".to_owned(),
        rows: vec![
            FactRow {
                label: "Label".to_owned(),
                value: "short".to_owned(),
                stands_below_its_label: false,
            },
            FactRow {
                label: "Comment".to_owned(),
                value: "very long text ".repeat(200),
                stands_below_its_label: true,
            },
        ],
    }];
    let mut measure = FixedMeasure {
        label: 100.0,
        value: 400.0,
    };
    let (_, _, rows) = dialog_rows("Song.flac", "/music", false, groups, 700.0, &mut measure);
    let long_rows: Vec<&FileFact> = rows
        .iter()
        .filter(|row| return row.kind == LONG_TEXT)
        .collect();
    assert!(!long_rows.is_empty());
    assert!(
        rows.iter()
            .any(|row| return row.kind == CELLS && cell_value(row, 0) == "short")
    );
}

/// Gives every visible text inside the File details card as `(x, y, width, height)` in window pixels.
fn file_details_text_boxes(
    app: &AppWindow,
    card_id: &str,
) -> Vec<(f32, f32, f32, f32)> {
    let card = ElementHandle::find_by_element_id(app, card_id)
        .next()
        .expect("the File details card");
    return card
        .query_descendants()
        .match_inherits("Text")
        .find_all()
        .into_iter()
        .filter_map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            if size.width <= 0.0 || size.height <= 0.0 || element.computed_opacity() <= 0.05 {
                return None;
            }
            return Some((position.x, position.y, size.width, size.height));
        })
        .collect();
}

/// Opens File details on the invented Matroska fixture at `width` and `height` with the system text scale at
/// `scale`.
fn details_at(
    width: f32,
    height: f32,
    scale: f32,
) -> (
    AppWindow,
    std::rc::Rc<crate::ui_test_support::RecordingHost>,
) {
    let (app, host) = fresh_window_at(width, height);
    crate::ui_text_scale::set_text_scale(&app, scale);
    settle();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join("invented-matroska.mka");
    show_details(&app, host.as_ref(), "invented-matroska.mka", &path);
    deliver_until_shown(&app);
    return (app, host);
}

/// One card is built whether or not a lying fold crosses the window:
/// one header,
/// one Close and one fact row per row of the dialog's model.
#[test]
fn file_details_builds_one_card_with_and_without_a_lying_fold() {
    const WINDOW_HEIGHT: f32 = 1200.0;
    for lying in [false, true] {
        let (app, _host) = details_at(850.0, WINDOW_HEIGHT, 1.0);
        let rows = file_details_rows(&app).len();
        if lying {
            let mut before = file_details_text_boxes(&app, "FileDetailsDialog::card");
            before.sort_by(|left, right| return left.1.total_cmp(&right.1));
            let middle = before[before.len() / 2];
            let fold = lying_fold(middle.1 + middle.3 / 2.0, 40.0, 850.0);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
        }
        for id in [
            "FileDetailsDialog::header",
            "FileDetailsDialog::close-touch",
            "FileDetailsDialog::close-stop",
        ] {
            let found = ElementHandle::find_by_element_id(&app, id).count();
            assert_eq!(found, 1, "lying {lying}: exactly one {id}, found {found}");
        }
        let facts = ElementHandle::find_by_element_id(&app, "FileDetailsDialog::fact-line").count()
            + ElementHandle::find_by_element_id(&app, "FileDetailsDialog::fact-line-lying").count();
        assert_eq!(
            facts, rows,
            "lying {lying}: one fact row per visible fact row of the model"
        );
        let lying_named: Vec<String> = ElementQuery::from_root(&app)
            .match_descendants()
            .find_all()
            .into_iter()
            .filter_map(|element| return element.id().map(|id| return id.to_string()))
            .filter(|id| return id.contains("-lying"))
            .collect();
        assert!(
            lying_named.is_empty(),
            "lying {lying}: no part has a -lying id: {lying_named:?}"
        );
        let closes = ElementQuery::from_root(&app)
            .match_descendants()
            .match_accessible_label("Close file details")
            .find_all()
            .len();
        assert_eq!(closes, 1, "lying {lying}: a screen reader finds one Close");
    }
}

/// A made-up lying fold across the whole window width at `centre_y`.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
) -> music_player::fold::FoldAnswer {
    return music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: music_player::fold::FoldOrientation::Lying,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
}

/// A made-up upright fold centred at `centre_x` and running the whole window height.
fn upright_fold(
    centre_x: f32,
    width: f32,
    height: f32,
) -> music_player::fold::FoldAnswer {
    return music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: centre_x - width / 2.0,
            top: 0.0,
            right: centre_x + width / 2.0,
            bottom: height,
        },
        orientation: music_player::fold::FoldOrientation::Upright,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
}

/// A lying fold across File details moves every text of the dialog off its band at every width and text size.
#[test]
fn a_lying_fold_keeps_every_text_of_file_details_off_its_band() {
    const WINDOW_HEIGHT: f32 = 1200.0;
    const FOLD_HEIGHT: f32 = 40.0;
    for width in [443.0_f32, 850.0, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = details_at(width, WINDOW_HEIGHT, scale);
            let mut before = file_details_text_boxes(&app, "FileDetailsDialog::card");
            before.sort_by(|left, right| return left.1.total_cmp(&right.1));
            let middle = before
                .get(before.len() / 2)
                .copied()
                .expect("the dialog draws its texts");
            let centre = middle.1 + middle.3 / 2.0;
            let fold = lying_fold(centre, FOLD_HEIGHT, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let after = file_details_text_boxes(&app, "FileDetailsDialog::lying-card");
            for (x, y, text_width, text_height) in &after {
                let top = *y;
                let bottom = *y + *text_height;
                let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                );
            }
            assert!(
                after
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                "at {width} px and {scale} scale the dialog moved text below the band {band:?}"
            );
        }
    }
}

/// An upright fold keeps the whole File details dialog,
/// texts and Close,
/// in the right half clear of the crease.
#[test]
fn an_upright_fold_keeps_file_details_clear_of_its_band() {
    const WINDOW_HEIGHT: f32 = 1000.0;
    for width in [850.0_f32, 1100.0] {
        let centre = width * 0.43;
        let fold = upright_fold(centre, 100.0, WINDOW_HEIGHT);
        let split_x = centre.round();
        let clearance = 50.0;
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = details_at(width, WINDOW_HEIGHT, scale);
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let (card_x, card_y, card_w, card_h) = box_of(&app, "FileDetailsDialog::card");
            assert!(
                card_x >= split_x + clearance - 0.5,
                "at {width} px and {scale} scale the card starts at {card_x} before the fold clearance {}",
                split_x + clearance
            );
            assert!(
                card_x + card_w <= width + 0.5
                    && card_y >= 0.0
                    && card_y + card_h <= WINDOW_HEIGHT + 0.5,
                "at {width} px and {scale} scale the card stays inside the window: ({card_x}, {card_y}, {card_w}, {card_h})"
            );
            for (x, y, text_width, text_height) in
                file_details_text_boxes(&app, "FileDetailsDialog::card")
            {
                assert!(
                    x >= split_x + clearance - 0.5,
                    "at {width} px and {scale} scale a text box at x {x}, y {y}..{} (width {text_width}, height {text_height}) starts left of the fold clearance {}",
                    y + text_height,
                    split_x + clearance
                );
            }
            let (close_x, _, close_w, _) = box_of(&app, "FileDetailsDialog::close-touch");
            assert!(
                close_x >= split_x + clearance - 0.5,
                "at {width} px and {scale} scale Close starts at {close_x} before the fold clearance {}",
                split_x + clearance
            );
            assert!(close_w >= 48.0);
        }
    }
}

/// File details rows and Close grow with the system text size,
/// and every Close target is at least 48 by 48.
#[test]
fn file_details_rows_and_close_grow_with_the_text_and_keep_the_48_px_target() {
    for width in [443.0_f32, 850.0, 1100.0] {
        let (small, _small_host) = details_at(width, 1200.0, 1.0);
        let (large, _large_host) = details_at(width, 1200.0, 2.0);
        let small_card = box_of(&small, "FileDetailsDialog::card");
        let large_card = box_of(&large, "FileDetailsDialog::card");
        assert!(
            large_card.3 > small_card.3 + 1.0,
            "at {width} px the card is {} px tall at 100 percent and {} px at 200 percent",
            small_card.3,
            large_card.3
        );
        let small_close = box_of(&small, "FileDetailsDialog::close-touch");
        let large_close = box_of(&large, "FileDetailsDialog::close-touch");
        assert!(
            large_close.2 > small_close.2 + 1.0,
            "at {width} px Close is {} px wide at 100 percent and {} px at 200 percent",
            small_close.2,
            large_close.2
        );
        for (id, (_, _, close_width, close_height)) in [
            ("FileDetailsDialog::close-touch", small_close),
            ("FileDetailsDialog::close-touch", large_close),
            (
                "FileDetailsDialog::close-stop",
                box_of(&small, "FileDetailsDialog::close-stop"),
            ),
            (
                "FileDetailsDialog::close-stop",
                box_of(&large, "FileDetailsDialog::close-stop"),
            ),
        ] {
            assert!(
                close_width >= 48.0 && close_height >= 48.0,
                "at {width} px {id} is {close_width} by {close_height} px"
            );
        }
    }
}

/// File details of the invented Matroska fixture shows the cells its facts give.
#[test]
fn invented_matroska_file_details_shows_the_cells_its_facts_give() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join("invented-matroska.mka");
    let (app, host) = fresh_window_at(1200.0, 800.0);
    show_details(&app, host.as_ref(), "invented-matroska.mka", &path);
    deliver_until_shown(&app);
    let facts = flat_model_facts(&file_details_rows(&app));
    for (label, value) in [
        ("Format", "FLAC in Matroska, 16-bit"),
        ("Sample rate", "44,100 Hz"),
        ("Channels", "2 (stereo)"),
        ("Title", "Invented title"),
    ] {
        assert!(
            facts
                .iter()
                .any(|found| return found.0 == label && found.1 == value),
            "{label} is {value}: {facts:?}"
        );
    }
}

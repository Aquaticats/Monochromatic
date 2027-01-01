//! Fixtures and shared-rule tests for the playback session crate.

use std::path::PathBuf;

use play_queue::PlaybackMode;
use play_session::desktop;
use play_session::restore::{
    FolderPlace,
    PlaceSource,
    Resumption,
    choose_place,
    resumption_for,
    whole_seconds,
};
use play_session::stored;
use play_session::text_size::{
    TextElement,
    TextSizes,
};

/// A real desktop session file written by 0.2.1-alpha.6,
/// with invented names.
const DESKTOP_ALPHA6: &str = include_str!("fixtures/desktop-session-v0.2.1-alpha.6.json");

/// The largest whole-MB memory a test device offers.
const LARGEST_FOR_TEST: usize = 16 * 1024;

/// The released 0.2.1-alpha.6 desktop file loads whole,
/// and saving it again writes the same JSON.
#[test]
fn the_released_desktop_session_round_trips_without_losing_a_field() {
    let original: serde_json::Value =
        serde_json::from_str(DESKTOP_ALPHA6).expect("the fixture is JSON");
    let session =
        desktop::parse_json(DESKTOP_ALPHA6, LARGEST_FOR_TEST).expect("the released session parses");
    assert_eq!(session.source_root, Some(PathBuf::from("/invented/Music")));
    assert_eq!(session.selected_sealed.as_deref(), Some("0011223344556677"));
    assert_eq!(session.playback_mode, PlaybackMode::ShufflePage);
    assert_eq!(
        session.track_rows_template.as_deref(),
        Some("$mi(title)$ by $mi(folder)$")
    );
    assert_eq!(
        session.playing_template.as_deref(),
        Some("$mi(track)$ of $mi(total)$")
    );
    assert!(session.auto_play_on_select);
    assert!(session.invert_theme);
    assert_eq!(session.memory_limit_mb, Some(64));
    assert_eq!(session.app_volume_percent, 40);
    assert_eq!(
        session.text_sizes,
        TextSizes::default()
            .with(TextElement::PaneTitle, 22)
            .with(TextElement::GroupHeading, 21)
            .with(TextElement::FolderName, 15)
            .with(TextElement::TrackTitle, 16)
    );
    let saved: serde_json::Value =
        serde_json::to_value(&session).expect("the loaded session serializes");
    assert_eq!(
        saved, original,
        "the new writer keeps every released key and value"
    );
}

/// One broken setting costs only that setting,
/// and the rest of the released file stays whole.
#[test]
fn a_broken_desktop_field_keeps_the_other_values() {
    let text = r#"{"position_secs":12.5,"playback_mode":"repeat","auto_play_on_select":"perhaps","invert_theme":"yes","last_place":{"track":7}}"#;
    let session = desktop::parse_json(text, LARGEST_FOR_TEST).expect("the session still parses");
    assert!((session.position_secs - 12.5).abs() < f64::EPSILON);
    assert_eq!(session.playback_mode, PlaybackMode::Repeat);
    assert!(session.auto_play_on_select);
    assert!(!session.invert_theme);
    assert_eq!(session.last_place, None);
}

/// The shared place rule takes the newer app place,
/// and the folder place when the times tie.
#[test]
fn the_place_written_last_wins_and_a_tie_takes_the_folder() {
    let folder = FolderPlace {
        track_uri: Some("content://invented/folder/one".to_owned()),
        path: "Folder/one.flac".to_owned(),
        position_secs: 30.0,
        written_at_nanos: 10,
    };
    assert_eq!(
        choose_place(Some(folder.clone()), true, Some(10)),
        PlaceSource::Folder,
    );
    assert_eq!(
        choose_place(Some(folder.clone()), true, Some(11)),
        PlaceSource::App,
    );
    assert_eq!(
        choose_place(Some(folder), false, Some(11)),
        PlaceSource::Folder,
    );
    assert_eq!(choose_place(None, true, Some(11)), PlaceSource::App);
    assert_eq!(choose_place(None, false, Some(11)), PlaceSource::None);
}

/// A Play request resumes the saved song only while the library holds it or has not delivered one.
#[test]
fn a_play_request_resumes_only_a_song_the_library_keeps() {
    let uri = "content://invented/beta/three".to_owned();
    assert_eq!(
        resumption_for(Some(uri.clone()), Some(vec![uri.clone()]), 12.5),
        Resumption::Resume {
            uri: uri.clone(),
            position_secs: 12.5,
        },
    );
    assert_eq!(
        resumption_for(Some(uri.clone()), None, -4.0),
        Resumption::Resume {
            uri: uri.clone(),
            position_secs: 0.0,
        },
    );
    assert_eq!(
        resumption_for(Some(uri.clone()), Some(Vec::new()), 12.5),
        Resumption::SavedTrackGone {
            uri,
        },
    );
    assert_eq!(
        resumption_for(None, Some(Vec::new()), 12.5),
        Resumption::NothingSaved,
    );
}

/// Whole seconds never go negative,
/// and a damaged position starts at the beginning.
#[test]
fn positions_fall_back_and_cut_to_whole_seconds() {
    assert_eq!(stored::resolve_position(f64::NAN, None), 0.0);
    assert_eq!(stored::resolve_position(-3.0, None), 0.0);
    assert_eq!(stored::resolve_position(12.5, Some(10.0)), 0.0);
    assert_eq!(stored::resolve_position(8.5, Some(10.0)), 8.5);
    assert_eq!(whole_seconds(-1.0), 0);
    assert_eq!(whole_seconds(f64::NAN), 0);
    assert_eq!(whole_seconds(9.8), 9);
}

/// Volume and memory rules clamp or fall back without losing the other settings.
#[test]
fn volume_and_memory_rules_keep_their_defaults() {
    assert_eq!(stored::resolve_app_volume(None), 100);
    assert_eq!(stored::resolve_app_volume(Some(-1)), 100);
    assert_eq!(stored::resolve_app_volume(Some(40)), 40);
    assert_eq!(stored::resolve_app_volume(Some(150)), 100);
    assert_eq!(stored::resolve_memory_limit(None, 2048), None);
    assert_eq!(stored::resolve_memory_limit(Some(0), 2048), None);
    assert_eq!(stored::resolve_memory_limit(Some(64), 2048), Some(64));
    assert_eq!(stored::resolve_memory_limit(Some(8192), 2048), Some(2048));
}

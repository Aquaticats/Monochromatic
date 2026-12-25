//! What `playwire` is filled with.

use std::time::Duration;

use super::TRACK_ID_PREFIX;
use super::bus_name;
use super::playback_state;
use super::player_config;
use crate::what_the_app_says_and_hears::Identity;
use crate::what_the_app_says_and_hears::NowPlaying;

fn now_playing() -> NowPlaying {
    return NowPlaying {
        track_number: 7,
        title: "Title".to_string(),
        artist_line: "Folder".to_string(),
        duration: Some(Duration::from_secs(200)),
        position: Duration::from_secs(50),
        playing: true,
    };
}

#[test]
fn the_bus_name_holds_the_process_and_the_start() {
    let started = Duration::from_nanos(42);
    assert_eq!(
        bus_name("a.b", 9, started),
        format!("a.b.instance9_{}", started.as_nanos())
    );
}

#[test]
fn the_library_is_told_who_the_app_is() {
    let identity = Identity {
        app_name: "Name".to_string(),
        app_id: "a.b".to_string(),
        desktop_entry: "a.b.desktop-entry".to_string(),
        windows_app_user_model_id: "A.B".to_string(),
        windows_window_handle: Some(5),
    };
    let config = player_config(&identity, "bus".to_string());
    assert_eq!(config.identity, identity.app_name);
    assert_eq!(config.bus_name, "bus");
    assert_eq!(config.desktop_entry, identity.desktop_entry);
    assert_eq!(config.track_id_prefix, TRACK_ID_PREFIX);
    assert_eq!(config.hwnd, identity.windows_window_handle);
    assert_eq!(
        config.app_media_id,
        Some(identity.windows_app_user_model_id)
    );
    assert!(config.supported_uri_schemes.is_empty());
    assert!(config.supported_mime_types.is_empty());
}

#[test]
fn the_snapshot_holds_the_publication_at_full_volume() {
    let published = now_playing();
    let state = playback_state(&published, "Name");
    let track = state.track.expect("a publication is a track");
    assert_eq!(track.id, published.track_number.to_string());
    assert_eq!(track.title, published.title);
    assert_eq!(track.artists, vec![published.artist_line]);
    assert_eq!(track.album, "");
    assert_eq!(state.playing, published.playing);
    assert_eq!(state.position, published.position);
    assert_eq!(state.duration, published.duration);
    assert!((state.volume - 1.0).abs() < f64::EPSILON);
    assert!(state.capabilities.can_seek);
    assert!(state.capabilities.can_go_next);
    assert!(state.capabilities.can_go_previous);
}

#[test]
fn empty_texts_and_an_unknown_length_are_filled_as_the_systems_need() {
    let published = NowPlaying {
        title: String::new(),
        artist_line: String::new(),
        duration: None,
        ..now_playing()
    };
    let state = playback_state(&published, "Name");
    let track = state.track.expect("a publication is a track");
    assert_eq!(track.title, "Name");
    assert!(track.artists.is_empty());
    assert!(!state.capabilities.can_seek);
}

//! Tests of the songs a later start hands to the running player (D171).

use super::*;
use music_player::command::PlaybackMode;
use music_player::session::Session;

#[test]
fn a_received_open_becomes_an_open_named_visit_with_the_running_players_settings() {
    let paths = vec![PathBuf::from("/music/a.flac"), PathBuf::from("/music/b.flac")];
    let opened = Opened {
        paths: paths.clone(),
        activation_token: Some("token".to_string()),
    };
    let session = Session {
        auto_play_on_select: false,
        playback_mode: PlaybackMode::Repeat,
        ..Session::default()
    };
    let command = visit_command(opened, &session);
    match command {
        Command::OpenNamed {
            paths: got_paths,
            start_playing,
            auto_play,
            playback_mode,
        } => {
            assert_eq!(got_paths, paths);
            assert!(!start_playing, "a later start cannot pass --start-playing over the bus");
            assert!(!auto_play, "the running player's Auto-play setting is kept");
            assert_eq!(playback_mode, PlaybackMode::Repeat, "the running player's mode is kept");
        }
        _ => panic!("the visit must be Command::OpenNamed"),
    }
}

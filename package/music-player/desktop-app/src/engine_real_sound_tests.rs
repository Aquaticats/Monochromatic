//! The engine playing through a real sound server,
//! which a script restarts or takes apart meanwhile
//! while it records what is heard.
//! Ignored by default:
//! it needs a sound server of its own,
//! never the one of a person's session.
//! `MUSIC_PLAYER_PROBE_FOLDER` names a folder with one long track;
//! `MUSIC_PLAYER_PROBE_SECONDS` how long to play.
//! It uses only what the engine offered before the player opened outputs again,
//! so the same file records the player before that change.

use std::time::{
    Duration,
    Instant,
};

use super::Engine;
use crate::command::{
    Command,
    Update,
};

#[test]
#[ignore = "needs a sound server of its own, taken apart by a script"]
fn plays_while_the_sound_server_is_taken_apart() {
    let folder = std::env::var("MUSIC_PLAYER_PROBE_FOLDER").expect("a folder with one track");
    let seconds: u64 = std::env::var("MUSIC_PLAYER_PROBE_SECONDS")
        .expect("how long to play")
        .parse()
        .expect("a number of seconds");
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let start = Instant::now();
    let identity = crate::analysis_notification::Identity {
        windows_toast_body_scheme: None,
        bundle_identifier: crate::identity::MACOS_BUNDLE_IDENTIFIER.to_string(),
        windows_app_user_model_id: crate::identity::WINDOWS_APP_USER_MODEL_ID.to_string(),
        icon_file: None,
        desktop_entry: crate::identity::APP_ID.to_string(),
        app_name: "Music Player".to_string(),
        app_icon: env!("CARGO_PKG_NAME").to_string(),
    };
    let notifier = crate::folder_write_notification::FolderWriteNotifier::spawn(
        crate::folder_write_notification::FolderWriteNotificationConfig::session(identity),
    );
    let engine = Engine::spawn(notifier, None, move |update| {
        let at = start.elapsed().as_secs_f64();
        match update {
            Update::Position(position) => eprintln!("probe {at:.2} position {position:.2}"),
            Update::AudioUnavailable {
                ..
            } => eprintln!("probe {at:.2} told: notification"),
            Update::PlayUnheard => eprintln!("probe {at:.2} told: in the window"),
            _ => {}
        }
    });
    engine.send(Command::OpenRoot {
        root: folder.into(),
        select: None,
        play: false,
    });
    engine.send(Command::Play);
    std::thread::sleep(Duration::from_secs(seconds));
}

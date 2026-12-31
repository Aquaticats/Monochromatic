//! The engine playing through a real sound server,
//! which the test takes apart and starts again while it plays.
//! Ignored by default:
//! it starts a sound server of its own,
//! never the one of a person's session.
//! The desktop sound tests job runs it.

/// The test of the engine against a private sound server.
#[cfg(all(target_os = "linux", not(feature = "alsa-fallback")))]
mod private_sound_server {
    use std::path::{
        Path,
        PathBuf,
    };
    use std::sync::mpsc;
    use std::time::{
        Duration,
        Instant,
    };

    use crate::command::{
        Command,
        Update,
    };
    use crate::engine::Engine;
    use crate::private_server::{
        ask_to_take_the_servers_apart,
        in_a_private_server_taken_apart,
        let_the_servers_start_again,
        wait_until_the_servers_are_back,
        wait_until_the_servers_are_stopped,
    };

    /// The seconds of a track that plays long enough to be taken apart while it plays.
    const TRACK_SECONDS: u32 = 5;
    /// The rate of the test track.
    const RATE: u32 = 48_000;
    /// The pitch of the test track.
    const HZ: f64 = 440.0;
    /// The amplitude of the test track,
    /// below half of a 16-bit sample.
    const AMPLITUDE: f64 = 8_000.0;
    /// How long the test waits for one step.
    const PATIENCE: Duration = Duration::from_secs(30);
    /// How far the position must move before the test goes on.
    const HEARD_SECONDS: f64 = 0.1;

    /// Writes a mono 16-bit PCM WAV that plays for `TRACK_SECONDS`.
    fn write_long_tone(path: &Path) {
        let frames = RATE * TRACK_SECONDS;
        let data_bytes = frames * 2;
        let mut bytes: Vec<u8> = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16_u32.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&RATE.to_le_bytes());
        bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        bytes.extend_from_slice(&16_u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_bytes.to_le_bytes());
        for n in 0..frames {
            let phase = 2.0 * std::f64::consts::PI * HZ * f64::from(n) / f64::from(RATE);
            let sample = (phase.sin() * AMPLITUDE) as i16;
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        std::fs::write(path, bytes).expect("the test track is written");
    }

    /// A fresh folder for one test.
    fn scratch(label: &str) -> PathBuf {
        let root = crate::test_scratch::scratch_root()
            .join(format!("mp-real-sound-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("the test folder is made");
        return root;
    }

    /// Waits until an update line satisfies `met`,
    /// keeping every line seen in `seen`.
    fn wait_for(
        rx: &mpsc::Receiver<String>,
        seen: &mut Vec<String>,
        what: &str,
        mut met: impl FnMut(&str) -> bool,
    ) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            assert!(
                Instant::now() < deadline,
                "waited in vain for {what}; updates seen: {seen:?}"
            );
            let remaining = deadline.saturating_duration_since(Instant::now());
            let line = rx
                .recv_timeout(remaining)
                .unwrap_or_else(|_| panic!("waited in vain for {what}; updates seen: {seen:?}"));
            let satisfied = met(&line);
            seen.push(line);
            if satisfied {
                return;
            }
        }
    }

    /// The position a position update carries,
    /// or `None` for any other update.
    fn position_of(line: &str) -> Option<f64> {
        return line
            .strip_prefix("position:")
            .and_then(|text| return text.parse().ok());
    }

    #[test]
    #[ignore = "starts a private sound server of its own and takes it apart: the desktop sound tests job runs it"]
    fn plays_while_the_sound_server_is_taken_apart() {
        in_a_private_server_taken_apart(
            module_path!(),
            "plays_while_the_sound_server_is_taken_apart",
            || {
                let folder = scratch("taken-apart");
                write_long_tone(&folder.join("track.wav"));
                let (tx, rx) = mpsc::channel::<String>();
                let identity = crate::analysis_notification::Identity {
                    bundle_identifier: crate::identity::MACOS_BUNDLE_IDENTIFIER.to_string(),
                    windows_app_user_model_id: crate::identity::WINDOWS_APP_USER_MODEL_ID
                        .to_string(),
                    icon_file: None,
                    desktop_entry: crate::identity::APP_ID.to_string(),
                    app_name: "Music Player".to_string(),
                    app_icon: env!("CARGO_PKG_NAME").to_string(),
                };
                let notifier = crate::folder_write_notification::FolderWriteNotifier::spawn(
                    crate::folder_write_notification::FolderWriteNotificationConfig::session(
                        identity,
                    ),
                );
                let engine = Engine::spawn(notifier, None, move |update| {
                    let line = match update {
                        Update::Playing(true) => Some("playing:true".to_string()),
                        Update::Playing(false) => Some("playing:false".to_string()),
                        Update::Position(secs) => Some(format!("position:{secs}")),
                        Update::AudioOutputLost => Some("lost".to_string()),
                        Update::AudioOutputBack => Some("back".to_string()),
                        Update::AudioUnavailable {
                            ..
                        } => Some("unavailable".to_string()),
                        Update::PlayUnheard => Some("unheard".to_string()),
                        _ => None,
                    };
                    if let Some(line) = line {
                        drop(tx.send(line));
                    }
                });
                engine.send(Command::OpenRoot {
                    root: folder.clone(),
                    select: None,
                    play: false,
                });
                engine.send(Command::Play);
                let mut seen: Vec<String> = Vec::new();
                wait_for(&rx, &mut seen, "playback starts", |line| {
                    return line == "playing:true";
                });
                // Opening the folder reports it is not playing yet; only a stop after this point is a failure.
                let after_playing_started = seen.len();
                let mut before = 0.0;
                wait_for(
                    &rx,
                    &mut seen,
                    "the track reaches the sound server",
                    |line| {
                        let Some(secs) = position_of(line) else {
                            return false;
                        };
                        if secs > HEARD_SECONDS {
                            before = secs;
                            return true;
                        }
                        return false;
                    },
                );
                ask_to_take_the_servers_apart();
                wait_until_the_servers_are_stopped();
                wait_for(
                    &rx,
                    &mut seen,
                    "the window is told the output was lost",
                    |line| return line == "lost",
                );
                let lost_at = before;
                let_the_servers_start_again();
                wait_until_the_servers_are_back();
                wait_for(
                    &rx,
                    &mut seen,
                    "the window is told the output came back",
                    |line| return line == "back",
                );
                wait_for(
                    &rx,
                    &mut seen,
                    "the position goes on after the server is back",
                    |line| {
                        return position_of(line)
                            .is_some_and(|secs| return secs > lost_at + HEARD_SECONDS);
                    },
                );
                assert!(
                    !seen.iter().any(|line| return line == "unavailable"),
                    "the listener was told the sound output cannot open: {seen:?}"
                );
                assert!(
                    !seen.iter().any(|line| return line == "unheard"),
                    "the listener was told the press was unheard: {seen:?}"
                );
                assert!(
                    !seen[after_playing_started..]
                        .iter()
                        .any(|line| return line == "playing:false"),
                    "playback stopped when the server was taken apart: {seen:?}"
                );
                engine.send(Command::Quit);
            },
        );
    }
}

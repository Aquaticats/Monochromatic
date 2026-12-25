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
            assert!(
                !start_playing,
                "a later start cannot pass --start-playing over the bus"
            );
            assert!(!auto_play, "the running player's Auto-play setting is kept");
            assert_eq!(
                playback_mode,
                PlaybackMode::Repeat,
                "the running player's mode is kept"
            );
        }
        _ => panic!("the visit must be Command::OpenNamed"),
    }
}

#[cfg(target_os = "linux")]
mod private_bus_to_a_running_player {
    use super::*;
    use std::io::{
        BufRead,
        BufReader,
        Write,
    };
    use std::process::{
        Child,
        ChildStdin,
        Command as ProcessCommand,
        Stdio,
    };
    use std::sync::mpsc;
    use std::sync::mpsc::Receiver;
    use std::time::Duration;

    /// How long a test waits for the bus or the child's answer.
    const PATIENCE: Duration = Duration::from_secs(15);
    /// The variable that says a process is a child of these tests.
    const ROLE: &str = "SONGS_HANDOVER_TEST_ROLE";
    /// The role of the running player's holder.
    const HOLDER: &str = "holder";
    /// The role of the later start with songs.
    const LATER_START: &str = "later-start";
    /// The variable that names the child's profile folder.
    const PROFILE: &str = "SONGS_HANDOVER_TEST_PROFILE";
    /// The variable that names the song of the later start.
    const SONG: &str = "SONGS_HANDOVER_TEST_SONG";
    /// What starts every answer line of a child.
    const ANSWER: &str = "ANSWER ";

    /// A `dbus-daemon` on an abstract socket,
    /// killed on drop.
    struct PrivateBus {
        daemon: Child,
        address: String,
    }

    impl Drop for PrivateBus {
        fn drop(&mut self) {
            let _ = self.daemon.kill();
            let _ = self.daemon.wait();
        }
    }

    /// Starts a `dbus-daemon` on an abstract socket,
    /// which leaves no file.
    fn start_bus() -> PrivateBus {
        let mut daemon = ProcessCommand::new("dbus-daemon")
            .args([
                "--session",
                "--nofork",
                "--print-address",
                "--address=unix:tmpdir=/tmp",
            ])
            .stdout(Stdio::piped())
            .spawn()
            .expect("dbus-daemon starts for the hand-over test");
        let mut address = String::new();
        BufReader::new(daemon.stdout.take().expect("piped"))
            .read_line(&mut address)
            .expect("the daemon prints an address");
        return PrivateBus {
            daemon,
            address: address.trim().to_string(),
        };
    }

    /// A fresh scratch folder for one test.
    fn scratch(label: &str) -> PathBuf {
        let root = crate::test_scratch::scratch_root().join(format!(
            "mp_songs_handover_{label}_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("the clock is after the Unix epoch")
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).expect("the scratch folder is created");
        return root;
    }

    /// The running holder as a child process,
    /// killed on drop.
    struct HolderChild {
        child: Child,
        commands: ChildStdin,
        answers: Receiver<String>,
    }

    impl HolderChild {
        fn start(
            address: &str,
            profile: &PathBuf,
        ) -> HolderChild {
            let mut child = ProcessCommand::new(
                std::env::current_exe().expect("the test binary has a path"),
            )
            .args([
                "--exact",
                "songs_from_a_later_start::tests::private_bus_to_a_running_player::holder_in_a_child_process",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(ROLE, HOLDER)
            .env(PROFILE, profile)
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            .env_remove("XDG_RUNTIME_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the holder child starts");
            let commands = child.stdin.take().expect("the holder's stdin is piped");
            let stdout = child.stdout.take().expect("the holder's stdout is piped");
            let (sender, answers) = mpsc::channel::<String>();
            std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    let Ok(text) = line else {
                        return;
                    };
                    if let Some((_, answer)) = text.split_once(ANSWER)
                        && sender.send(answer.to_string()).is_err()
                    {
                        return;
                    }
                }
            });
            return HolderChild {
                child,
                commands,
                answers,
            };
        }

        fn answer(&self) -> String {
            return self
                .answers
                .recv_timeout(PATIENCE)
                .expect("the holder child answers");
        }

        fn command(
            &mut self,
            line: &str,
        ) {
            writeln!(self.commands, "{line}").expect("the holder child reads stdin");
        }
    }

    impl Drop for HolderChild {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    /// A running holder,
    /// started as the child of a private-bus test.
    #[test]
    #[ignore = "runs only as the child of a private-bus test"]
    fn holder_in_a_child_process() {
        if std::env::var_os(ROLE).as_deref() != Some(std::ffi::OsStr::new(HOLDER)) {
            return;
        }
        let profile = PathBuf::from(std::env::var_os(PROFILE).expect("the profile variable"));
        music_player::identity::keep_records_in(profile);
        let holder = match hand_over_at_start(&[]) {
            AtStart::Holding(holder) => holder,
            _ => {
                println!("{ANSWER}not-holding");
                return;
            }
        };
        let (sender, received) = mpsc::channel::<Vec<PathBuf>>();
        holder.deliver_to(move |opened| {
            sender.send(opened.paths).expect("the holder's main loop reads");
        });
        println!("{ANSWER}holding");
        let mut stdin = std::io::stdin().lock();
        loop {
            let mut line = String::new();
            if stdin.read_line(&mut line).expect("the holder reads stdin") == 0 {
                return;
            }
            if line.trim() == "end" {
                return;
            }
            let paths = received.recv_timeout(PATIENCE).expect("an open arrives");
            println!("{ANSWER}open {}", paths.len());
            for path in paths {
                println!("{ANSWER}path {}", path.display());
            }
        }
    }

    /// A later start with songs,
    /// run as a child and expected to hand them over.
    #[test]
    #[ignore = "runs only as the child of a private-bus test"]
    fn later_start_in_a_child_process() {
        if std::env::var_os(ROLE).as_deref() != Some(std::ffi::OsStr::new(LATER_START)) {
            return;
        }
        let profile = PathBuf::from(std::env::var_os(PROFILE).expect("the profile variable"));
        let song = PathBuf::from(std::env::var_os(SONG).expect("the song variable"));
        music_player::identity::keep_records_in(profile);
        match hand_over_at_start(std::slice::from_ref(&song)) {
            AtStart::HandedOver => println!("{ANSWER}handed-over"),
            _ => panic!("the later start did not hand its song over"),
        }
    }

    #[test]
    fn a_running_player_takes_a_later_starts_song_and_the_later_start_leaves_the_session_file_alone() {
        let bus = start_bus();
        let root = scratch("visit");
        let profile = root.join("profile");
        std::fs::create_dir_all(&profile).expect("the profile folder is made");
        let session_file = profile.join("session.json");
        let before = br#"{"playback_mode":"repeat"}"#;
        std::fs::write(&session_file, before).expect("the session before is written");
        let mut holder = HolderChild::start(&bus.address, &profile);
        assert_eq!(holder.answer(), "holding");
        let song = PathBuf::from("/music/handed over ü.flac");
        let output = ProcessCommand::new(
            std::env::current_exe().expect("the test binary has a path"),
        )
        .args([
            "--exact",
            "songs_from_a_later_start::tests::private_bus_to_a_running_player::later_start_in_a_child_process",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ROLE, LATER_START)
        .env(PROFILE, &profile)
        .env(SONG, &song)
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        .env_remove("XDG_RUNTIME_DIR")
        .output()
        .expect("the later start runs");
        assert!(
            output.status.success(),
            "the later start failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("ANSWER handed-over"),
            "the later start did not answer: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        let after = std::fs::read(&session_file).expect("the session file is still there");
        assert_eq!(after, before, "the later start changed the session file");
        holder.command("go");
        assert_eq!(holder.answer(), "open 1");
        assert_eq!(holder.answer(), format!("path {}", song.display()));
        holder.command("end");
        let status = holder.child.wait().expect("the holder ends");
        assert!(status.success(), "the holder ended with {status}");
    }
}

//! Tests of the songs a later start hands to the running player (D171).

use super::*;

#[cfg(windows)]
#[test]
fn a_start_that_names_the_toast_click_scheme_opens_no_songs_and_plays_nothing() {
    let scheme = monochromatic_desktop_notification::windows::TOAST_BODY_SCHEME;
    let address = monochromatic_desktop_notification::windows::TOAST_BODY_ADDRESS;
    let empty = Cli {
        start_playing: false,
        licenses: false,
        paths: Vec::new(),
    };
    assert_eq!(
        toast_click_cli(&[std::ffi::OsString::from(address)]),
        Some(empty)
    );
    let empty = Cli {
        start_playing: false,
        licenses: false,
        paths: Vec::new(),
    };
    assert_eq!(
        toast_click_cli(&[
            std::ffi::OsString::from(format!("{scheme}:bring-to-front C:\\music\\song.flac")),
            std::ffi::OsString::from("--start-playing"),
            std::ffi::OsString::from("C:\\music\\other.flac"),
        ]),
        Some(empty)
    );
    assert_eq!(
        toast_click_cli(&[
            std::ffi::OsString::from("--start-playing"),
            std::ffi::OsString::from("C:\\music\\song.flac"),
        ]),
        None
    );
}

#[test]
fn a_received_open_becomes_a_named_visit_whose_engine_reads_the_saved_settings() {
    let paths = vec![
        PathBuf::from("/music/a.flac"),
        PathBuf::from("/music/b.flac"),
    ];
    let opened = Opened {
        paths: paths.clone(),
        activation_token: Some("token".to_string()),
        start_playing: true,
    };
    let command = visit_command(opened);
    match command {
        Command::OpenNamedWithSavedSettings {
            paths: got_paths,
            start_playing,
        } => {
            assert_eq!(got_paths, paths);
            assert!(
                start_playing,
                "the later start's --start-playing reaches the visit"
            );
        }
        _ => panic!("the visit must be Command::OpenNamedWithSavedSettings"),
    }
}

#[test]
fn an_activation_with_start_playing_asks_for_play_and_one_without_does_nothing() {
    let quiet = Opened {
        paths: Vec::new(),
        activation_token: None,
        start_playing: false,
    };
    assert!(activation_command(&quiet).is_none());
    let play = Opened {
        paths: Vec::new(),
        activation_token: None,
        start_playing: true,
    };
    assert!(matches!(activation_command(&play), Some(Command::Play)));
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
    /// The variable that names the song or folder of the later start.
    const SONG: &str = "SONGS_HANDOVER_TEST_SONG";
    /// The variable that says the later start passed `--start-playing`.
    const START_PLAYING: &str = "SONGS_HANDOVER_TEST_START_PLAYING";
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
        let holder = match hand_over_at_start(&[], false) {
            AtStart::Holding(holder) => holder,
            _ => {
                println!("{ANSWER}not-holding");
                return;
            }
        };
        let (sender, received) = mpsc::channel::<Opened>();
        holder.deliver_to(move |opened| {
            sender.send(opened).expect("the holder's main loop reads");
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
            let opened = received.recv_timeout(PATIENCE).expect("an open arrives");
            println!("{ANSWER}open {}", opened.paths.len());
            for path in opened.paths {
                println!("{ANSWER}path {}", path.display());
            }
            match opened.activation_token {
                Some(token) => println!("{ANSWER}token {token}"),
                None => println!("{ANSWER}token none"),
            }
            println!("{ANSWER}play {}", opened.start_playing);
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
        music_player::identity::keep_records_in(profile);
        let paths: Vec<PathBuf> = match std::env::var_os(SONG) {
            Some(song) => vec![PathBuf::from(song)],
            None => Vec::new(),
        };
        let start_playing: bool = std::env::var_os(START_PLAYING).is_some();
        match hand_over_at_start(&paths, start_playing) {
            AtStart::HandedOver => println!("{ANSWER}handed-over"),
            _ => panic!("the later start did not hand its open over"),
        }
    }

    /// Runs one later start as a child and requires that it handed over.
    fn later_start_child(
        address: &str,
        profile: &PathBuf,
        song: Option<&PathBuf>,
        start_playing: bool,
        activation_token: Option<&str>,
    ) {
        let mut command =
            ProcessCommand::new(std::env::current_exe().expect("the test binary has a path"));
        command.args([
            "--exact",
            "songs_from_a_later_start::tests::private_bus_to_a_running_player::later_start_in_a_child_process",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ]);
        command
            .env(ROLE, LATER_START)
            .env(PROFILE, profile)
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove(SONG)
            .env_remove(START_PLAYING)
            .env_remove("XDG_ACTIVATION_TOKEN");
        if let Some(path) = song {
            command.env(SONG, path);
        }
        if start_playing {
            command.env(START_PLAYING, "yes");
        }
        if let Some(token) = activation_token {
            command.env("XDG_ACTIVATION_TOKEN", token);
        }
        let output = command.output().expect("the later start runs");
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
    }

    #[test]
    fn a_running_player_takes_a_later_starts_song_and_the_later_start_leaves_the_session_file_alone()
     {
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
        later_start_child(&bus.address, &profile, Some(&song), false, None);
        let after = std::fs::read(&session_file).expect("the session file is still there");
        assert_eq!(after, before, "the later start changed the session file");
        holder.command("go");
        assert_eq!(holder.answer(), "open 1");
        assert_eq!(holder.answer(), format!("path {}", song.display()));
        assert_eq!(holder.answer(), "token none");
        assert_eq!(holder.answer(), "play false");
        holder.command("end");
        let status = holder.child.wait().expect("the holder ends");
        assert!(status.success(), "the holder ended with {status}");
    }

    #[test]
    fn a_later_start_without_songs_asks_the_running_player_to_come_forward_with_its_token() {
        let bus = start_bus();
        let root = scratch("activate");
        let profile = root.join("profile");
        std::fs::create_dir_all(&profile).expect("the profile folder is made");
        let mut holder = HolderChild::start(&bus.address, &profile);
        assert_eq!(holder.answer(), "holding");
        later_start_child(
            &bus.address,
            &profile,
            None,
            false,
            Some("activation-token-for-the-running-player"),
        );
        holder.command("go");
        assert_eq!(holder.answer(), "open 0");
        assert_eq!(
            holder.answer(),
            "token activation-token-for-the-running-player"
        );
        assert_eq!(holder.answer(), "play false");
        holder.command("end");
        let status = holder.child.wait().expect("the holder ends");
        assert!(status.success(), "the holder ended with {status}");
    }

    #[test]
    fn a_later_start_with_a_folder_hands_the_folder_to_the_running_player() {
        let bus = start_bus();
        let root = scratch("folder");
        let profile = root.join("profile");
        std::fs::create_dir_all(&profile).expect("the profile folder is made");
        let mut holder = HolderChild::start(&bus.address, &profile);
        assert_eq!(holder.answer(), "holding");
        let folder = PathBuf::from("/music/a folder");
        later_start_child(&bus.address, &profile, Some(&folder), false, None);
        holder.command("go");
        assert_eq!(holder.answer(), "open 1");
        assert_eq!(holder.answer(), format!("path {}", folder.display()));
        assert_eq!(holder.answer(), "token none");
        assert_eq!(holder.answer(), "play false");
        holder.command("end");
        let status = holder.child.wait().expect("the holder ends");
        assert!(status.success(), "the holder ended with {status}");
    }

    #[test]
    fn a_later_start_with_start_playing_hands_the_flag_to_the_running_player() {
        let bus = start_bus();
        let root = scratch("play");
        let profile = root.join("profile");
        std::fs::create_dir_all(&profile).expect("the profile folder is made");
        let mut holder = HolderChild::start(&bus.address, &profile);
        assert_eq!(holder.answer(), "holding");
        let folder = PathBuf::from("/music/now");
        later_start_child(&bus.address, &profile, Some(&folder), true, None);
        holder.command("go");
        assert_eq!(holder.answer(), "open 1");
        assert_eq!(holder.answer(), format!("path {}", folder.display()));
        assert_eq!(holder.answer(), "token none");
        assert_eq!(holder.answer(), "play true");
        holder.command("end");
        let status = holder.child.wait().expect("the holder ends");
        assert!(status.success(), "the holder ended with {status}");
    }
}

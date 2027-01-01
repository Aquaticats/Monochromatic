//! The player side of the private-bus tests,
//! and the handle the tests hold on it.
//! `playwire` takes the session bus from `DBUS_SESSION_BUS_ADDRESS`,
//! so the player runs in a child process of the test program,
//! with that variable set to the private bus.
//! It never sees this person's session bus.
//!
//! The test writes one command a line,
//! fields split by a tab;
//! the child answers on lines starting `CHILD `.

use std::io::BufRead;
use std::io::BufReader;
use std::io::Write;
use std::process::Child;
use std::process::ChildStdin;
use std::process::Command;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use std::time::Instant;

use crate::Identity;
use crate::MediaControlsThread;
use crate::NowPlaying;
use monochromatic_waiting_in_tests::A_HANG;

/// The variable that says a process is such a child.
const ROLE: &str = "MEDIA_CONTROLS_TEST_CHILD";
/// What starts each answer of the child.
const ANSWER: &str = "CHILD ";

pub(crate) const APP_NAME: &str = "Test Player";
pub(crate) const APP_ID: &str = "dev.monochromatic.test-player";

/// The player:
/// a test only so that the test program can be started as it.
/// It does nothing by itself.
#[test]
#[ignore = "runs only as the child of a private-bus test"]
fn player_in_a_child_process() {
    if std::env::var_os(ROLE).is_none() {
        return;
    }
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_max_level(tracing::Level::WARN)
        .init();
    let identity = Identity {
        app_name: APP_NAME.to_string(),
        app_id: APP_ID.to_string(),
        desktop_entry: APP_ID.to_string(),
        windows_app_user_model_id: "Monochromatic.TestPlayer".to_string(),
        windows_window_handle: None,
    };
    let controls = MediaControlsThread::spawn(identity, |request| {
        return println!("{ANSWER}request {request:?}");
    });
    let origin = Instant::now();
    for line in std::io::stdin().lock().lines() {
        let command = line.expect("the test writes text");
        let fields: Vec<&str> = command.split('\t').collect();
        match fields.as_slice() {
            ["publish", number, title, position, playing] => {
                controls.publish(Some(NowPlaying {
                    track_number: number.parse().expect("a number"),
                    title: (*title).to_string(),
                    artist_line: "Folder".to_string(),
                    duration: Some(DURATION),
                    position: Duration::from_millis(position.parse().expect("milliseconds")),
                    playing: *playing == "playing",
                }));
            }
            ["publish-at", number, title, position, playing, at] => {
                controls.publish_at(
                    origin + Duration::from_millis(at.parse().expect("milliseconds")),
                    Some(NowPlaying {
                        track_number: number.parse().expect("a number"),
                        title: (*title).to_string(),
                        artist_line: "Folder".to_string(),
                        duration: Some(DURATION),
                        position: Duration::from_millis(position.parse().expect("milliseconds")),
                        playing: *playing == "playing",
                    }),
                );
            }
            ["none"] => controls.publish(None),
            ["ping"] => println!("{ANSWER}pong"),
            _ => break,
        }
    }
}

/// The length of every track the child publishes.
pub(crate) const DURATION: Duration = Duration::from_secs(200);

/// A running player,
/// killed on drop.
pub(crate) struct Player {
    child: Child,
    commands: ChildStdin,
    answers: Receiver<String>,
    complaints: Arc<Mutex<String>>,
    stderr_reader: Option<std::thread::JoinHandle<()>>,
}

impl Player {
    /// Starts a player on the bus at `address`.
    pub(crate) fn start(address: &str) -> Player {
        let mut child = Command::new(std::env::current_exe().expect("the test program has a path"))
            .args([
                "--exact",
                "linux_player_in_a_child_process_tests::player_in_a_child_process",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(ROLE, "yes")
            .env("DBUS_SESSION_BUS_ADDRESS", address)
            // Without the address a client would look for a bus there.
            .env_remove("XDG_RUNTIME_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the test program starts again");
        let commands = child.stdin.take().expect("the child's stdin is piped");
        let stdout = child.stdout.take().expect("the child's stdout is piped");
        let (sender, answers) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(text) = line else {
                    return;
                };
                // The test harness's own words can stand before the first answer on its line.
                if let Some((_, answer)) = text.split_once(ANSWER)
                    && sender.send(answer.to_string()).is_err()
                {
                    return;
                }
            }
        });
        let complaints: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
        let collected = Arc::clone(&complaints);
        let stderr = child.stderr.take().expect("the child's stderr is piped");
        let stderr_reader = std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(text) = line else {
                    return;
                };
                if let Ok(mut written) = collected.lock() {
                    written.push_str(&text);
                    written.push('\n');
                }
            }
        });
        return Player {
            child,
            commands,
            answers,
            complaints,
            stderr_reader: Some(stderr_reader),
        };
    }

    pub(crate) fn id(&self) -> u32 {
        return self.child.id();
    }

    fn command(
        &mut self,
        line: &str,
    ) {
        writeln!(self.commands, "{line}").expect("the child reads its stdin");
    }

    pub(crate) fn publish(
        &mut self,
        number: u64,
        title: &str,
        position: Duration,
        playing: bool,
    ) {
        let state = if playing { "playing" } else { "paused" };
        self.command(&format!(
            "publish\t{number}\t{title}\t{}\t{state}",
            position.as_millis()
        ));
    }

    /// Publishes at a moment the test names on the child's own clock.
    pub(crate) fn publish_at(
        &mut self,
        number: u64,
        title: &str,
        position: Duration,
        playing: bool,
        at: Duration,
    ) {
        let state = if playing { "playing" } else { "paused" };
        self.command(&format!(
            "publish-at\t{number}\t{title}\t{}\t{state}\t{}",
            position.as_millis(),
            at.as_millis()
        ));
    }

    pub(crate) fn publish_nothing(&mut self) {
        self.command("none");
    }

    /// The child's next answer.
    pub(crate) fn answer(&self) -> String {
        return self
            .answers
            .recv_timeout(A_HANG)
            .expect("the player answers");
    }

    /// Waits until the child's stderr holds `wanted`.
    pub(crate) fn wait_for_complaint(
        &self,
        wanted: &str,
    ) {
        let deadline = Instant::now() + A_HANG;
        loop {
            if let Ok(written) = self.complaints.lock()
                && written.contains(wanted)
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the child never wrote {wanted:?}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Whether the player still answers.
    pub(crate) fn ping(&mut self) {
        self.command("ping");
        assert_eq!(self.answer(), "pong");
    }

    /// Ends the player and returns what it wrote to stderr.
    pub(crate) fn end(mut self) -> String {
        self.command("end");
        let status = self.child.wait().expect("the child ends");
        if let Some(reader) = self.stderr_reader.take() {
            reader.join().expect("the stderr reader ends");
        }
        let complaints = self
            .complaints
            .lock()
            .expect("the stderr text lock is not poisoned")
            .clone();
        assert!(
            status.success(),
            "the player ended with {status}: {complaints}"
        );
        return complaints;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // Both fail when the player already ended, which is what is wanted.
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.stderr_reader.take() {
            let _ = reader.join();
        }
    }
}

//! Tests of the Windows side,
//! read and pressed from a second process:
//! the test starts itself again as a player with a window of its own,
//! finds that player's entry through `GlobalSystemMediaTransportControlsSessionManager`
//! (what Windows' media panel reads),
//! and presses its controls through the same entry,
//! so no media key is sent to the system.
//! They are marked ignored because they need a signed-in Windows session:
//! run them there with `cargo nextest run --run-ignored all`.
//! The entry shows in the signed-in person's media panel while a test runs.

/// Import the reader of the child's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::{
    BufRead,
    BufReader,
    Write,
};
/// Import the handles of another program:
/// starting it,
/// and its input pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
/// Import the one-way queue between two threads.
/// What:
///     `mpsc::channel` gives a sending end and a receiving end.
/// Why:
///     A thread reads the child's lines,
/// so the test can wait for one with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc;
/// Import the span of time and the clock that only goes forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()` and numbers of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import Windows' list of what is playing,
/// and one entry of it.
/// What:
///     `windows` is Microsoft's own Rust library for the Windows API.
/// Why:
///     This is what Windows' media panel itself reads,
/// so it sees what a person would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No TypeScript library offers this; a native addon would.
/// ```
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as SessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
/// Import the functions that make a window and serve its messages.
/// What:
///     `CreateWindowExW` makes a window;
///     `GetMessageW` and `DispatchMessageW` are the loop every Windows window needs.
/// Why:
///     Windows gives media controls to a window,
/// so the stand-in player needs one.
///     It is never shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BrowserWindow } from 'electron';
/// ```
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW,
    DispatchMessageW,
    GetMessageW,
    MSG,
    WINDOW_EX_STYLE,
    WS_OVERLAPPEDWINDOW,
};
/// Import the macro that makes a Windows text out of a literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every string is one.
/// ```
use windows::core::w;

/// Import the words the app and this crate exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MediaControlsThread, type Identity, type NowPlaying } from './lib.ts';
/// ```
use crate::{
    Identity,
    MediaControlsThread,
    NowPlaying,
};

/// The variable that says this run of the test program is the player;
/// its value begins every title.
const ROLE: &str = "MEDIA_CONTROLS_WINDOWS_PLAYER";
/// Marks the player's answers apart from the test harness's own lines.
const ANSWER: &str = "ANSWER ";
/// How long an entry,
/// a change or a press is waited for.
const PATIENCE: Duration = Duration::from_secs(20);
/// The pause between two looks.
const LOOK_AGAIN: Duration = Duration::from_millis(100);
/// The length of the stand-in track.
const LENGTH: Duration = Duration::from_secs(200);
/// Where the stand-in track stands.
const PLACE: Duration = Duration::from_secs(42);
/// Windows counts time in steps of 100 nanoseconds.
const TICKS_PER_SECOND: i64 = 10_000_000;

/// The player:
/// not a test of its own.
#[test]
#[ignore = "runs only as the child of a session test"]
fn player_with_a_window_in_a_child_process() {
    // `let Ok(...) else`: without the variable this is an ordinary run, and nothing happens.
    let Ok(prefix) = std::env::var(ROLE) else {
        return;
    };
    // What:     `unsafe` marks a call into Windows that the compiler cannot check. `w!` writes a Windows text.
    //           "STATIC" is a window kind Windows already knows. The window is never shown.
    // Why:      The controls belong to a window of this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const window = new BrowserWindow({ show: false });
    // ```
    let window = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            w!("media controls test player"),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
    }
    .expect("a window can be made");
    let identity = Identity {
        app_name: "Media controls test".to_string(),
        app_id: "monochromatic.media-controls-test".to_string(),
        desktop_entry: "monochromatic.media-controls-test".to_string(),
        windows_app_user_model_id: "Monochromatic.TestPlayer".to_string(),
        // `as` reads the pointer inside the handle as a plain number.
        windows_window_handle: Some(window.0 as usize as u64),
    };
    let controls = MediaControlsThread::spawn(identity, |request| {
        return println!("{ANSWER}request {request:?}");
    });
    // `move` hands `controls` to the new thread, which reads the test's commands.
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let command = line.expect("the test writes text");
            let fields: Vec<&str> = command.split('\t').collect();
            match fields.as_slice() {
                ["publish", title, playing] => controls.publish(Some(NowPlaying {
                    track_number: 1,
                    title: format!("{prefix} {title}"),
                    artist_line: "Folder".to_string(),
                    duration: Some(LENGTH),
                    position: PLACE,
                    playing: *playing == "playing",
                })),
                ["none"] => controls.publish(None),
                // Ends the whole process, as closing an app does.
                ["end"] => std::process::exit(0),
                other => panic!("an unknown command: {other:?}"),
            }
        }
    });
    // What:     the message loop: `GetMessageW` waits for the next message of this thread's windows, and
    //           `DispatchMessageW` hands it to the window. It answers zero only when asked to quit.
    // Why:      Windows may ask a window something while it sets up its controls.
    let mut message = MSG::default();
    // `&raw mut` lends the record to Windows to fill in.
    while unsafe { GetMessageW(&raw mut message, None, 0, 0) }.as_bool() {
        unsafe { DispatchMessageW(&raw const message) };
    }
}

/// The player as the test sees it.
struct Player {
    child: Child,
    commands: ChildStdin,
    answers: mpsc::Receiver<String>,
    /// What its titles begin with,
    /// so no other entry is taken for it.
    prefix: String,
}

impl Player {
    /// Starts this test program again as a player.
    fn start(name: &str) -> Player {
        let prefix = format!("media-controls-test {} {name}", std::process::id());
        let mut child = Command::new(std::env::current_exe().expect("the test program's path"))
            .args([
                "--exact",
                "windows_media_controls_session_tests::player_with_a_window_in_a_child_process",
                "--ignored",
                "--nocapture",
            ])
            .env(ROLE, &prefix)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the player starts");
        // `take` moves each pipe out of the handle.
        let commands = child.stdin.take().expect("piped");
        let output = child.stdout.take().expect("piped");
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let text = line.expect("the player writes text");
                if let Some((_, answer)) = text.split_once(ANSWER)
                    && sender.send(answer.to_string()).is_err()
                {
                    return;
                }
            }
        });
        return Player {
            child,
            commands,
            answers,
            prefix,
        };
    }

    fn command(
        &mut self,
        line: &str,
    ) {
        writeln!(self.commands, "{line}").expect("the player reads");
    }

    /// The next thing the player was asked to do.
    fn asked(&self) -> String {
        return self
            .answers
            .recv_timeout(PATIENCE)
            .expect("the player is asked");
    }

    /// Ends the player's process and waits for it.
    fn end(&mut self) {
        self.command("end");
        assert!(self.child.wait().expect("the player ends").success());
    }

    /// Its entry in Windows' list,
    /// if there is one now.
    fn entry_now(
        &self,
        manager: &SessionManager,
    ) -> Option<Session> {
        // `?` is not used: an entry that goes while it is read is skipped.
        let entries = manager.GetSessions().expect("the list of entries");
        for entry in entries {
            let read = entry
                .TryGetMediaPropertiesAsync()
                .and_then(|asked| return asked.join())
                .and_then(|properties| return properties.Title());
            if read.is_ok_and(|title| return title.to_string_lossy().starts_with(&self.prefix)) {
                return Some(entry);
            }
        }
        return None;
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // Both fail when the player already ended, which is what is wanted.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Windows' list of what is playing,
/// as a second process sees it.
fn manager() -> SessionManager {
    return SessionManager::RequestAsync()
        .expect("the list can be asked for")
        .join()
        .expect("a signed-in session has the list");
}

/// Looks again and again until `look` answers,
/// or fails naming what was waited for.
fn wait_for<Found>(
    what: &str,
    mut look: impl FnMut() -> Option<Found>,
) -> Found {
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        if let Some(found) = look() {
            return found;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
    panic!("{what} did not happen within {PATIENCE:?}");
}

/// Waits for the player's entry to show this state.
fn entry_in_state(
    player: &Player,
    manager: &SessionManager,
    status: Status,
) -> Session {
    return wait_for("the entry in the wanted state", || {
        let entry = player.entry_now(manager)?;
        let shown = entry.GetPlaybackInfo().ok()?.PlaybackStatus().ok()?;
        return (shown == status).then_some(entry);
    });
}

#[test]
#[ignore = "needs a signed-in Windows session"]
fn a_second_process_reads_and_presses_the_controls() {
    let manager = manager();
    let mut player = Player::start("read and pressed");
    player.command("publish\tSong\tpaused");
    let entry = entry_in_state(&player, &manager, Status::Paused);
    let properties = entry
        .TryGetMediaPropertiesAsync()
        .and_then(|asked| return asked.join())
        .expect("the texts");
    assert_eq!(
        properties.Artist().expect("the artist").to_string_lossy(),
        "Folder"
    );
    let timeline = wait_for("the timeline", || {
        let timeline = entry.GetTimelineProperties().ok()?;
        return (timeline.EndTime().ok()?.duration != 0).then_some(timeline);
    });
    let seconds = |ticks: i64| return ticks / TICKS_PER_SECOND;
    assert_eq!(
        seconds(timeline.EndTime().expect("the end").duration),
        LENGTH.as_secs().cast_signed()
    );
    assert_eq!(
        seconds(timeline.Position().expect("the position").duration),
        PLACE.as_secs().cast_signed()
    );
    // What:     `println!` writes to the test's own output.
    // Why:      The entry's id is what Windows would look a name and icon up by.
    println!(
        "source app user model id: {}",
        entry
            .SourceAppUserModelId()
            .expect("the source")
            .to_string_lossy()
    );
    // Each press goes through this entry alone; `true` means Windows accepted it.
    let accepted = |asked: windows::core::Result<bool>| {
        return assert!(
            asked.expect("the press is accepted"),
            "Windows refused the press"
        );
    };
    accepted(entry.TryPlayAsync().and_then(|asked| return asked.join()));
    assert_eq!(player.asked(), "request Play");
    // Another track takes the first one's place in the same entry.
    player.command("publish\tAnother\tpaused");
    wait_for("the next track's title", || {
        let title = player
            .entry_now(&manager)?
            .TryGetMediaPropertiesAsync()
            .and_then(|asked| return asked.join())
            .and_then(|read| return read.Title())
            .ok()?;
        return title.to_string_lossy().ends_with("Another").then_some(());
    });
    player.command("publish\tSong\tplaying");
    let playing = entry_in_state(&player, &manager, Status::Playing);
    accepted(
        playing
            .TryPauseAsync()
            .and_then(|asked| return asked.join()),
    );
    assert_eq!(player.asked(), "request Pause");
    accepted(
        playing
            .TrySkipNextAsync()
            .and_then(|asked| return asked.join()),
    );
    assert_eq!(player.asked(), "request Next");
    accepted(
        playing
            .TrySkipPreviousAsync()
            .and_then(|asked| return asked.join()),
    );
    assert_eq!(player.asked(), "request Previous");
    accepted(playing.TryStopAsync().and_then(|asked| return asked.join()));
    assert_eq!(player.asked(), "request Stop");
    let halfway = LENGTH.as_secs().cast_signed() / 2;
    accepted(
        playing
            .TryChangePlaybackPositionAsync(halfway * TICKS_PER_SECOND)
            .and_then(|asked| return asked.join()),
    );
    assert_eq!(player.asked(), format!("request SeekTo({halfway}s)"));
    player.end();
}

#[test]
#[ignore = "needs a signed-in Windows session"]
fn taken_down_controls_and_an_ended_player_leave_no_entry() {
    let manager = manager();
    let mut player = Player::start("taken down");
    let gone = |ending: &Player| {
        return wait_for("the entry going", || {
            return ending.entry_now(&manager).is_none().then_some(());
        });
    };
    player.command("publish\tSong\tpaused");
    entry_in_state(&player, &manager, Status::Paused);
    player.command("none");
    gone(&player);
    player.command("publish\tSong\tpaused");
    entry_in_state(&player, &manager, Status::Paused);
    player.end();
    gone(&player);
}

#[test]
#[ignore = "needs a signed-in Windows session"]
fn two_players_have_an_entry_each() {
    let manager = manager();
    let mut first = Player::start("first");
    let mut second = Player::start("second");
    first.command("publish\tSong\tpaused");
    second.command("publish\tSong\tplaying");
    entry_in_state(&first, &manager, Status::Paused);
    let entry = entry_in_state(&second, &manager, Status::Playing);
    // A press reaches the player whose entry it was made on, and only that one.
    assert!(
        entry
            .TrySkipNextAsync()
            .and_then(|asked| return asked.join())
            .expect("the press is accepted")
    );
    assert_eq!(second.asked(), "request Next");
    assert!(first.answers.try_recv().is_err());
    first.end();
    wait_for("the first entry going", || {
        return first.entry_now(&manager).is_none().then_some(());
    });
    entry_in_state(&second, &manager, Status::Playing);
    second.end();
}

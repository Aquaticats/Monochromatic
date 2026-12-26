//! The disposable music folder,
//! the nested compositor session and one turn of the desktop player speed test.
//!
//! What:
//! Builds a folder of invented songs,
//! starts each turn in a fresh `HOME` as a client of one headless compositor,
//! and times the first songs on the screen,
//! a click until the player says it plays,
//! and closing the window until the process is gone.
//! Why:
//! the test in `tests/how_fast_the_desktop_player_is.rs` compares those times in turns between two builds.

/// Owned paths to the program and the test's folders.
use std::path::{
    Path,
    PathBuf,
};

/// File handles for the player's own log and its redirection.
use std::fs::{
    self,
    File,
};

/// Reading the compositor's one-line replies and writing its commands.
use std::io::{
    BufRead,
    BufReader,
    Write,
};

/// The control socket of the compositor.
use std::os::unix::net::UnixStream;

/// The process handle and the command builder.
use std::process::{
    Child,
    Command,
};

/// How a process ended.
use std::process::ExitStatus;

/// Durations and the clock that never goes back.
use std::time::{
    Duration,
    Instant,
};

/// The crate that starts a program in this checkout's headless nested compositor.
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// The crates that take the turns and judge the times.
pub use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
    WhichArms,
};
/// The crate that takes the turns.
pub use monochromatic_speed_comparison_in_turns::taking_turns::{
    TakeATurn,
    Turns,
};

/// The folder that holds the invented library inside the test's folder.
const LIBRARY_FOLDER: &str = "songs";

/// How many artist folders the invented library has.
const ARTIST_FOLDERS: usize = 20;

/// How many songs each artist folder holds.
/// Together with `ARTIST_FOLDERS` this makes some thousands of songs.
const TRACKS_PER_ARTIST: usize = 150;

/// Sample rate of each invented song's mono 16-bit PCM.
const SAMPLE_RATE_HZ: u32 = 8_000;

/// Bytes in one mono 16-bit sample.
const SAMPLE_BYTES: u32 = 2;

/// Seconds of sound in each invented song.
const TRACK_SECONDS: u32 = 1;

/// Bytes in the PCM WAV header before the sample data.
const WAV_HEADER_BYTES: u32 = 44;

/// What:
/// How long a test waits for something another thread has to do before it says that it never came.
/// Why:
/// The same figure and reason as the crate's own tests:
/// it only ends a test that would wait for ever,
/// so it says nothing about how fast the player is.
const A_HANG: Duration = Duration::from_secs(300);

/// What:
/// Pause between two looks at the screen or the log.
/// Why:
/// It is the finest difference the test can see.
/// Closing 0.1.21 takes about 30 ms,
/// and with a look every 5 ms the same program differed from itself by a sixth
/// (rented machine,
/// 2026-12-26).
const LOOK_EVERY: Duration = Duration::from_millis(1);

/// Pause after a turn before the next one starts.
const PAUSE_BETWEEN_TURNS: Duration = Duration::from_millis(100);

/// What:
/// How long the window is left to come to rest before the click and before the close.
/// Why:
/// A person neither clicks nor closes in the frame in which something appears;
/// the first frame after the click compiles Mesa's shaders on a machine whose shader cache was empty,
/// which is not wait time a person sees.
/// No time is counted in this pause.
const REACTION_PAUSE: Duration = Duration::from_millis(250);

/// The folder under the test's folder where Mesa keeps its compiled shaders for every turn of a run.
const SHADER_CACHE_FOLDER: &str = "mesa-shader-cache";

/// The click point on the first track row of the wide window,
/// in pixels.
const FIRST_ROW_CLICK_X: i32 = 700;

/// The vertical click point on the first track row,
/// in pixels.
const FIRST_ROW_CLICK_Y: i32 = 80;

/// What the compositor answers to `windows` while it shows none.
const NO_WINDOW: &str = "ok 0";

/// The environment variable that names the other player's program.
pub const BASELINE_VARIABLE: &str = "MUSIC_PLAYER_SPEED_BASELINE";

/// The colors the test fixes so the screenshot's dark canvas and bright text are known.
const COLOR_SCHEME: &str = "dark";

/// The environment variable the player reads to fix its color scheme.
const COLOR_SCHEME_VARIABLE: &str = "MUSIC_PLAYER_COLOR_SCHEME";

/// What:
/// Maker of the PCM WAV bytes of one invented song:
/// one second of a quiet tone.
/// Why:
/// The player decodes a song on a click;
/// a silent valid WAV is enough and has no fixture file to read.
fn invented_song() -> Vec<u8> {
    let samples: u32 = SAMPLE_RATE_HZ * TRACK_SECONDS;
    let data_bytes: u32 = samples * SAMPLE_BYTES;
    let mut bytes: Vec<u8> = Vec::with_capacity((WAV_HEADER_BYTES + data_bytes) as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RATE_HZ.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE_HZ * SAMPLE_BYTES).to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_BYTES as u16).to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for index in 0..samples {
        let sample: i16 = (((index % 8) as i16) - 4) * 200;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    return bytes;
}

/// What:
/// Makes a folder of invented songs below `parent` and answers its path.
/// Why:
/// Both players are timed on the same folder with some thousands of songs.
pub fn make_songs(parent: &Path) -> PathBuf {
    let library: PathBuf = parent.join(LIBRARY_FOLDER);
    let song: Vec<u8> = invented_song();
    for artist in 1..=ARTIST_FOLDERS {
        let artist_folder: PathBuf = library.join(format!("Artist {artist:02}"));
        fs::create_dir_all(&artist_folder).expect("make an artist folder");
        for track in 1..=TRACKS_PER_ARTIST {
            let path: PathBuf = artist_folder.join(format!("Track {track:03}.wav"));
            fs::write(&path, &song).expect("write an invented song");
        }
    }
    return library;
}

/// What:
/// Sends one command line to the compositor and answers its one reply line,
/// or empty text if it did not answer.
/// Why:
/// The compositor's control protocol is one command and one answer on a Unix socket.
fn ask(
    socket: &Path,
    line: &str,
) -> String {
    let mut stream: UnixStream = match UnixStream::connect(socket) {
        Ok(connected) => connected,
        Err(_) => return String::new(),
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    if stream.write_all(format!("{line}\n").as_bytes()).is_err() {
        return String::new();
    }
    let mut reply: String = String::new();
    if BufReader::new(stream).read_line(&mut reply).is_err() {
        return String::new();
    }
    return reply.trim_end().to_owned();
}

/// What:
/// Says whether the player's log says its first songs were put into the window.
/// Why:
/// Both 0.1.21 and this build print one of these lines once the folder's list is projected;
/// a folder opened whole prints "queue projected",
/// and rows put together from batches print the reconciled line.
fn rows_are_in_the_window(log: &str) -> bool {
    return log.contains("queue projected") || log.contains("reconciled in the window");
}

/// What:
/// One program the test times:
/// its name in the log and its executable path.
/// Why:
/// Fast and slow builds are named apart;
/// the last release and this build are two programs.
pub struct Arm {
    /// The name the report prints.
    pub label: &'static str,
    /// The executable file.
    pub program: PathBuf,
}

/// What:
/// The compositor,
/// the invented folder and the four arms whose turns the test takes.
/// Why:
/// One compositor stays up while every turn starts its own player as a further client.
pub struct PlayerArms {
    /// The headless compositor with a sleeping hosted script.
    compositor: headless::CompositorForTimedStarts,
    /// The compositor's control socket.
    socket: PathBuf,
    /// The test's own folder,
    /// where turn homes,
    /// logs go.
    folder: PathBuf,
    /// The shader cache folder shared by every turn of a run.
    shader_cache: PathBuf,
    /// The invented songs folder every turn opens.
    pub library: PathBuf,
    /// The programs that take turns,
    /// in arm order.
    pub arms: Vec<Arm>,
    /// The number of turns taken so far,
    /// naming each turn's files.
    turns_taken: usize,
}

/// What:
/// Starts the compositor and the buses and sockets a player in the test gets.
/// Why:
/// Every turn connects to one compositor and none of the person's session.
pub fn open_player_arms(
    folder: &headless::TestFolder,
    arms: Vec<Arm>,
) -> PlayerArms {
    let socket: PathBuf = folder.runtime().join("control");
    let library: PathBuf = make_songs(&folder.path);
    let shader_cache: PathBuf = folder.path.join(SHADER_CACHE_FOLDER);
    fs::create_dir_all(&shader_cache).expect("make the shared shader cache folder");
    let compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(folder);
    return PlayerArms {
        compositor,
        socket,
        folder: folder.path.clone(),
        shader_cache,
        library,
        arms,
        turns_taken: 0,
    };
}

/// What:
/// Waits until the child process ends and answers its status,
/// failing with the player's log on timeout.
/// Why:
/// The time from closing the window ends when the process is gone.
fn wait_for_exit(
    child: &mut Child,
    log: &Path,
) -> ExitStatus {
    let began: Instant = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("ask whether the player ended") {
            return status;
        }
        assert!(
            began.elapsed() < A_HANG,
            "the player did not end within {A_HANG:?} after its window closed:\n{}",
            fs::read_to_string(log).unwrap_or_default()
        );
        std::thread::sleep(LOOK_EVERY);
    }
}

/// What:
/// Waits until the player's log holds the first `ui_state` line that says it is playing.
/// Why:
/// Both player versions print that line when the clicked song starts to play.
fn wait_until_playing(
    log: &Path,
    child: &mut Child,
    began: Instant,
) {
    loop {
        let text: String = fs::read_to_string(log).unwrap_or_default();
        if text.contains("\"playing\":true") {
            return;
        }
        let ended: Option<ExitStatus> = child.try_wait().expect("ask whether the player ended");
        assert!(
            ended.is_none(),
            "the player ended ({ended:?}) before it said it plays:\n{text}"
        );
        assert!(
            began.elapsed() < A_HANG,
            "the player did not say it plays within {A_HANG:?}:\n{text}"
        );
        std::thread::sleep(LOOK_EVERY);
    }
}

/// What:
/// Waits until the compositor's window list holds no window.
/// Why:
/// The next turn's window must be its own.
fn wait_for_no_window(
    socket: &Path,
    began: Instant,
) {
    loop {
        if ask(socket, "windows") == NO_WINDOW {
            return;
        }
        assert!(
            began.elapsed() < A_HANG,
            "a window was still listed after {A_HANG:?}"
        );
        std::thread::sleep(LOOK_EVERY);
    }
}

/// What:
/// Says whether the compositor lists a window,
/// which it does from the player's first drawn frame on.
/// Why:
/// The player's log says that its list is in the window before the window has drawn anything.
/// Only both together mean that a person sees songs,
/// and a click before the first frame reaches nothing.
fn a_window_is_on_the_screen(socket: &Path) -> bool {
    let reply: String = ask(socket, "windows");
    return reply.starts_with("ok ") && reply != NO_WINDOW;
}

impl PlayerArms {
    /// What:
    /// Takes one whole turn of `arm_index` and answers the three spans it took.
    /// Why:
    /// Each turn starts the player in a fresh throwaway home,
    /// sees the first songs on the screen,
    /// clicks the first song until the player says it plays,
    /// closes the window and waits until the process is gone.
    pub fn take_turn(
        &mut self,
        arm_index: usize,
    ) -> Vec<Duration> {
        let turn: usize = self.turns_taken;
        self.turns_taken += 1;
        // The songs folder may hold the newer player's own kept list from the warm-up turns; it is the folder
        // the player knows, and the older release walks it each time.
        let home: PathBuf = self.folder.join(format!("home-{turn}"));
        let config_dir: PathBuf = home.join(".config/musicplayer");
        fs::create_dir_all(&config_dir).expect("make the turn's config folder");
        fs::write(
            config_dir.join("session.json"),
            r#"{"auto_play_on_select":true}"#,
        )
        .expect("write the turn's session file");
        let log_path: PathBuf = self.folder.join(format!("turn-{turn}.log"));
        let log: File = File::create(&log_path).expect("make the turn's log file");
        let program: PathBuf = self.arms[arm_index].program.clone();
        let mut command: Command = self.compositor.command(&program);
        command
            .env("HOME", &home)
            // A person's computer keeps Mesa's compiled shaders;
            // every turn gets a fresh HOME, so one cache folder is shared by all turns and the warm-up fills it.
            .env("MESA_SHADER_CACHE_DIR", &self.shader_cache)
            .env(COLOR_SCHEME_VARIABLE, COLOR_SCHEME)
            .current_dir(&home)
            .arg(&self.library)
            .stdin(std::process::Stdio::null())
            .stdout(log.try_clone().expect("a second handle on the turn's log"))
            .stderr(log);
        let started: Instant = Instant::now();
        let mut child: Child = command.spawn().expect("start the music player");
        let until_songs: Duration = loop {
            let text: String = fs::read_to_string(&log_path).unwrap_or_default();
            if rows_are_in_the_window(&text) && a_window_is_on_the_screen(&self.socket) {
                break started.elapsed();
            }
            let ended: Option<ExitStatus> = child.try_wait().expect("ask whether the player ended");
            assert!(
                ended.is_none(),
                "the player ended ({ended:?}) before its first songs showed:\n{text}"
            );
            assert!(
                started.elapsed() < A_HANG,
                "no song was drawn within {A_HANG:?}:\n{text}"
            );
            std::thread::sleep(LOOK_EVERY);
        };
        std::thread::sleep(REACTION_PAUSE);
        let before_click: String = fs::read_to_string(&log_path).unwrap_or_default();
        assert!(
            !before_click.contains("\"playing\":true"),
            "the player already played before the click:\n{before_click}"
        );
        let click_started: Instant = Instant::now();
        let click_reply: String = ask(
            &self.socket,
            &format!("click {FIRST_ROW_CLICK_X} {FIRST_ROW_CLICK_Y} left"),
        );
        assert_eq!(
            click_reply,
            "ok",
            "the compositor clicked the first song:\n{}",
            fs::read_to_string(&log_path).unwrap_or_default()
        );
        wait_until_playing(&log_path, &mut child, click_started);
        let until_plays: Duration = click_started.elapsed();
        std::thread::sleep(REACTION_PAUSE);
        let close_started: Instant = Instant::now();
        let close_reply: String = ask(&self.socket, "close 0");
        assert_eq!(
            close_reply,
            "ok",
            "the compositor asked the window to close:\n{}",
            fs::read_to_string(&log_path).unwrap_or_default()
        );
        let status: ExitStatus = wait_for_exit(&mut child, &log_path);
        let until_gone: Duration = close_started.elapsed();
        assert!(
            status.success(),
            "the player ended with {status} after its window closed:\n{}",
            fs::read_to_string(&log_path).unwrap_or_default()
        );
        wait_for_no_window(&self.socket, Instant::now());
        std::thread::sleep(PAUSE_BETWEEN_TURNS);
        return vec![until_songs, until_plays, until_gone];
    }
}

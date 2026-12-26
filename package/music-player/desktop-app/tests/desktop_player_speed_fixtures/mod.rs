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

/// The largest wait for any one step of a turn.
const WAIT_LIMIT: Duration = Duration::from_secs(60);

/// Pause between two looks at the screen or the log.
const LOOK_EVERY: Duration = Duration::from_millis(5);

/// Pause after a turn before the next one starts.
const PAUSE_BETWEEN_TURNS: Duration = Duration::from_millis(100);

/// The click point on the first track row of the wide window,
/// in pixels.
const FIRST_ROW_CLICK_X: i32 = 700;

/// The vertical click point on the first track row,
/// in pixels.
const FIRST_ROW_CLICK_Y: i32 = 80;

/// Inset from the window's edges where the track pane's text is counted.
const PANE_INSET: u32 = 16;

/// Extra inset from the middle split so the left pane's folder names are not counted.
const SPLIT_INSET: u32 = 24;

/// Top of the track list area,
/// below the 56 px header.
const LIST_TOP: u32 = 64;

/// Luma at or above which a pixel counts as text on the dark canvas.
const BRIGHT_LUMA: u32 = 140;

/// Bright pixels one scanline needs to count as part of a text line.
const MIN_BRIGHT_PER_SCANLINE: usize = 20;

/// Blank scanlines that end a text line band.
const MAX_BLANK_SCANLINES: usize = 2;

/// Text line bands needed to call songs drawn:
/// the reading notice has one,
/// track rows have several.
const MIN_TEXT_BANDS: usize = 4;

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
/// Says whether a window list reply names at least one window.
/// Why:
/// `ok 0` is the compositor's answer for no window;
/// an unanswered request is empty text and names none.
fn lists_a_window(reply: &str) -> bool {
    return reply.starts_with("ok ") && reply != "ok 0";
}

/// What:
/// Takes a picture of the compositor's screen and counts its horizontal bright text bands in the track pane.
/// Why:
/// The reading notice has one line and the songs have one title and one supporting line per row,
/// so several bands mean songs are drawn on the screen.
fn songs_are_drawn(
    socket: &Path,
    picture: &Path,
) -> bool {
    let reply: String = ask(socket, &format!("screenshot {}", picture.display()));
    if reply != "ok" {
        return false;
    }
    let decoded = match image::open(picture) {
        Ok(image) => image,
        Err(_) => return false,
    };
    let pixels: image::RgbImage = decoded.to_rgb8();
    let (width, height) = pixels.dimensions();
    let left: u32 = width / 2 + SPLIT_INSET;
    let right: u32 = width.saturating_sub(PANE_INSET);
    let bottom: u32 = height.saturating_sub(PANE_INSET);
    if left >= right || LIST_TOP >= bottom {
        return false;
    }
    let mut bands: usize = 0;
    let mut in_band: bool = false;
    let mut blank_rows: usize = 0;
    for y in LIST_TOP..bottom {
        let mut bright: usize = 0;
        for x in left..right {
            let pixel = pixels.get_pixel(x, y);
            let luma: u32 =
                (u32::from(pixel[0]) * 299 + u32::from(pixel[1]) * 587 + u32::from(pixel[2]) * 114)
                    / 1000;
            if luma > BRIGHT_LUMA {
                bright += 1;
            }
        }
        if bright >= MIN_BRIGHT_PER_SCANLINE {
            if !in_band {
                bands += 1;
                in_band = true;
            }
            blank_rows = 0;
            if bands >= MIN_TEXT_BANDS {
                return true;
            }
        } else if in_band {
            blank_rows += 1;
            if blank_rows > MAX_BLANK_SCANLINES {
                in_band = false;
                blank_rows = 0;
            }
        }
    }
    return false;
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
    /// logs and pictures go.
    folder: PathBuf,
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
    let compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(folder);
    return PlayerArms {
        compositor,
        socket,
        folder: folder.path.clone(),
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
            began.elapsed() < WAIT_LIMIT,
            "the player did not end within {WAIT_LIMIT:?} after its window closed:\n{}",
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
            began.elapsed() < WAIT_LIMIT,
            "the player did not say it plays within {WAIT_LIMIT:?}:\n{text}"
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
        if ask(socket, "windows") == "ok 0" {
            return;
        }
        assert!(
            began.elapsed() < WAIT_LIMIT,
            "a window was still listed after {WAIT_LIMIT:?}"
        );
        std::thread::sleep(LOOK_EVERY);
    }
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
        let picture: PathBuf = self.folder.join(format!("turn-{turn}.png"));
        let program: PathBuf = self.arms[arm_index].program.clone();
        let mut command: Command = self.compositor.command(&program);
        command
            .env("HOME", &home)
            .env(COLOR_SCHEME_VARIABLE, COLOR_SCHEME)
            .current_dir(&home)
            .arg(&self.library)
            .stdin(std::process::Stdio::null())
            .stdout(log.try_clone().expect("a second handle on the turn's log"))
            .stderr(log);
        let started: Instant = Instant::now();
        let mut child: Child = command.spawn().expect("start the music player");
        let until_songs: Duration = loop {
            if songs_are_drawn(&self.socket, &picture) {
                break started.elapsed();
            }
            let ended: Option<ExitStatus> =
                child.try_wait().expect("ask whether the player ended");
            assert!(
                ended.is_none(),
                "the player ended ({ended:?}) before its first songs showed:\n{}",
                fs::read_to_string(&log_path).unwrap_or_default()
            );
            assert!(
                started.elapsed() < WAIT_LIMIT,
                "no song was drawn within {WAIT_LIMIT:?}:\n{}",
                fs::read_to_string(&log_path).unwrap_or_default()
            );
            std::thread::sleep(LOOK_EVERY);
        };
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

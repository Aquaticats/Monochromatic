//! What:
//! Checks the parts of reading a shell's screen that are easy to get wrong:
//! a wrapped row and its wrap mark,
//! a wide character,
//! a scroll,
//! and the answer to the terminal cursor-position query ESC[6n.
//! Why:
//! A screen reader that loses a wide character's width,
//! forgets a wrap mark or never answers ESC[6n makes a real shell hang or shows a person the wrong rows.

use monochromatic_empty_home as _;

/// Import the sorted environment map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its sibling `HashMap` has no order.
/// Why:
/// The test shell receives its complete environment in one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system text type.
/// What:
/// `OsString` owns text whose bytes may be any the operating system allows;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// Environment values are passed as the operating system gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` makes the disposable home folder and removes it when the test ends.
/// Why:
/// Every test gets a home folder of its own and leaves none behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `PathBuf` owns a path (sibling:
/// `&Path`,
/// borrowed).
/// Why:
/// The test shell's home and working folder are owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the atomic counter.
/// What:
/// `AtomicU64` is a 64-bit whole number changed safely from several threads.
/// Why:
/// Each scratch folder gets a unique number even when tests run beside each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS runs on one thread.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Import the clock and span types.
/// What:
/// `Duration` is a span of time;
/// `SystemTime` is the wall clock and `UNIX_EPOCH` the moment it counts from.
/// Why:
/// Every wait has a deadline and each scratch folder name needs a unique time number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() uses milliseconds.
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the shared screen session and its starting record.
/// What:
/// `ScreenSession` owns a shell on a pseudo-terminal and reads its screen;
/// `ShellToStart` carries the program,
/// arguments,
/// environment,
/// folder and screen size;
/// `start_shell` starts it.
/// Why:
/// These tests are the package's own check of the screen it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenSession, ShellToStart, startShell } from '@monochromatic-dev/reading-a-shells-screen';
/// ```
use monochromatic_reading_a_shells_screen::{
    ScreenSession,
    ShellToStart,
    start_shell,
};

/// What:
/// The limit on every screen wait in these tests.
/// Why:
/// A stuck shell must fail with its screen instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = 10000;
/// ```
const WAIT_LIMIT: Duration = Duration::from_secs(10);

/// What:
/// The counter that gives each scratch folder a unique number in its process.
/// Why:
/// Tests running beside each other must never share one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFolderNumber = 0n;
/// ```
static NEXT_FOLDER_NUMBER: AtomicU64 = AtomicU64::new(0);

/// What:
/// One disposable folder holding the test shell's home and working folder.
/// Why:
/// No test reads or changes the home folder of the person running it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scratch { path: string; root(): string; }
/// ```
struct Scratch {
    /// The owned folder path this test removes when it ends.
    path: PathBuf,
}

impl Scratch {
    /// What:
    /// Makes a fresh scratch folder below this package's build folder.
    /// `name` is borrowed to name the test's folder.
    /// Why:
    /// Parallel tests and parallel runs need different folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function makeScratch(name: string): Scratch
    /// ```
    fn new(name: &str) -> Scratch {
        // `CARGO_MANIFEST_DIR` is this package's folder known at compile time.
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("screen-reading-test-scratch");
        fs::create_dir_all(&root).expect("make screen reading scratch root");
        // The time number and counter keep parallel processes apart.
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let next: u64 = NEXT_FOLDER_NUMBER.fetch_add(1, Ordering::Relaxed);
        let path: PathBuf = root.join(format!(
            "{name}-{}-{time_number}-{next}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("make disposable test folder");
        return Scratch {
            path,
        };
    }
}

impl Drop for Scratch {
    /// What:
    /// Removes the disposable folder when the test ends.
    /// Why:
    /// A failed assertion still drops the fixture and leaves no folder behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // rmSync(this.path, { recursive: true, force: true });
    /// ```
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// What:
/// Starts an interactive bash without user startup files on a pseudo-terminal.
/// `scratch` and `columns` and `rows` size the terminal and give the shell its home.
/// Why:
/// Every test types into a real shell and reads the rows a person would see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startBash(scratch: Scratch, columns: number, rows: number): ScreenSession
/// ```
fn start_bash(
    scratch: &Scratch,
    columns: u16,
    rows: u16,
) -> ScreenSession {
    // The environment replaces every variable of the person running the test.
    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::new();
    environment.insert(
        OsString::from("HOME"),
        scratch.path.clone().into_os_string(),
    );
    environment.insert(OsString::from("PATH"), OsString::from("/usr/bin:/bin"));
    environment.insert(OsString::from("TERM"), OsString::from("xterm-256color"));
    environment.insert(OsString::from("LANG"), OsString::from("C.UTF-8"));
    environment.insert(OsString::from("LC_ALL"), OsString::from("C.UTF-8"));
    environment.insert(OsString::from("PS1"), OsString::from("P> "));
    return start_shell(ShellToStart {
        program: PathBuf::from("bash"),
        arguments: vec![
            String::from("--norc"),
            String::from("--noprofile"),
            String::from("-i"),
        ],
        environment,
        working_folder: scratch.path.clone(),
        columns,
        rows,
    });
}

/// What:
/// Ends a test's shell cleanly and returns its collected bytes.
/// `session` is taken whole.
/// Why:
/// A finished shell leaves no process behind and the bytes show what it printed on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finish(session: ScreenSession): Uint8Array { return session.finish(); }
/// ```
fn finish(session: ScreenSession) -> Vec<u8> {
    // `session.finish()` asks the shell to exit, waits for it and closes the terminal.
    return session.finish();
}

/// A line wider than the window stands on two rows and the first row keeps its wrap mark.
#[test]
fn a_wrapped_row_keeps_its_wrap_mark() {
    let scratch: Scratch = Scratch::new("wrapped-row");
    let mut session: ScreenSession = start_bash(&scratch, 10, 6);
    session.wait_for_screen("first prompt", WAIT_LIMIT, |screen| {
        return screen.text().contains("P>");
    });
    session.send_line("printf 'abcdefghijklmno\\n'");
    let screen = session.wait_for_screen("wrapped output", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|text| return text.trim_end() == "klmno");
    });
    let row: usize = screen
        .rows
        .iter()
        .position(|text| return text == "abcdefghij")
        .expect("the first wrapped row shows its ten columns");
    assert!(
        screen.rows_that_continue[row],
        "the row that ran past the edge carries its wrap mark: {:?}",
        screen.rows
    );
    assert!(
        screen.rows[row + 1].starts_with("klmno"),
        "the rest of the line continues on the next row: {:?}",
        screen.rows
    );
    assert!(
        screen
            .text_with_wrapped_rows_joined()
            .contains("abcdefghijklmno"),
        "joining rows with their wrap marks gives the whole line: {:?}",
        screen.rows
    );
    let _output: Vec<u8> = finish(session);
}

/// A wide character keeps its two columns and shows on one row.
#[test]
fn a_wide_character_shows_on_one_row() {
    let scratch: Scratch = Scratch::new("wide-character");
    let mut session: ScreenSession = start_bash(&scratch, 10, 5);
    session.wait_for_screen("first prompt", WAIT_LIMIT, |screen| {
        return screen.text().contains("P>");
    });
    session.send_line("printf 'a界b\\n'");
    let screen = session.wait_for_screen("wide character output", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|text| return text.trim_end() == "a界b");
    });
    let row: &String = screen
        .rows
        .iter()
        .find(|text| return text.trim_end() == "a界b")
        .expect("the wide character is on one row");
    assert_eq!(
        row.trim_end(),
        "a界b",
        "the wide character takes two cells without a gap: {:?}",
        screen.rows
    );
    let _output: Vec<u8> = finish(session);
}

/// New lines past the screen's last row scroll the earlier rows away.
#[test]
fn printing_past_the_last_row_scrolls_the_screen() {
    let scratch: Scratch = Scratch::new("scroll");
    let mut session: ScreenSession = start_bash(&scratch, 20, 4);
    session.wait_for_screen("first prompt", WAIT_LIMIT, |screen| {
        return screen.text().contains("P>");
    });
    session.send_line("printf 'row-one\\nrow-two\\nrow-three\\nrow-four\\nrow-five\\nrow-six\\n'");
    // What: a row that holds nothing but the last printed word, and the next prompt in the row below it.
    // Why: the shell shows the typed command before it runs it, and that text names `row-six` too.
    let screen = session.wait_for_screen("last printed row", WAIT_LIMIT, |screen| {
        return screen.rows.array_windows().any(|[printed, next]| {
            return printed.trim_end() == "row-six" && next.starts_with("P>");
        });
    });
    assert_eq!(screen.rows.len(), 4, "the screen keeps its four rows");
    assert!(
        !screen.text().contains("row-one"),
        "the first line scrolled off the screen: {:?}",
        screen.rows
    );
    assert!(
        screen.text().contains("row-six"),
        "the last line stands on the screen: {:?}",
        screen.rows
    );
    let _output: Vec<u8> = finish(session);
}

/// A terminal answers the cursor-position query ESC[6n with its cursor row and column.
#[test]
fn the_terminal_answers_the_cursor_position_query() {
    let scratch: Scratch = Scratch::new("cursor-position-query");
    let mut session: ScreenSession = start_bash(&scratch, 80, 6);
    session.wait_for_screen("first prompt", WAIT_LIMIT, |screen| {
        return screen.text().contains("P>");
    });
    // The shell moves the cursor to the first row and first column, asks where it is,
    // reads the terminal's six answer bytes and prints them as hexadecimal digits.
    session.send_line(
        "stty -icanon -echo; printf '\\033[1;1H\\033[6n'; dd bs=1 count=6 2>/dev/null | od -An -tx1; stty sane",
    );
    let screen = session.wait_for_screen("cursor position answer", WAIT_LIMIT, |screen| {
        return screen.text().contains("1b 5b 31 3b 31 52");
    });
    assert!(
        screen.text().contains("1b 5b 31 3b 31 52"),
        "ESC[6n was answered with row 1 and column 1: {:?}",
        screen.rows
    );
    let _output: Vec<u8> = finish(session);
}

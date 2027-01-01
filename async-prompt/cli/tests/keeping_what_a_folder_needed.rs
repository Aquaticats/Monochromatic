#![cfg(unix)]

//! What:
//! Checks the state files that keep what each folder needed between prompts:
//! their one file per folder,
//! replacement whole by rename,
//! missing unreadable files and modes.
//! Why:
//! A torn file or a file shared by the wrong folder would show a wrong prompt,
//! and only real files in a disposable folder show those failures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/keeping_what_a_folder_needed.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the environment variables.
/// What:
/// `env` is the part of the standard library that reads variables of this process.
/// Why:
/// One test checks that `state_directory` passes the system and variables on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const home = process.env.HOME;
/// ```
use std::env;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes;
/// its sibling `str` is always valid UTF-8.
/// Why:
/// The path-building function takes environment values as borrowed `OsStr` slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// const home: string | undefined = process.env.HOME;
/// ```
use std::ffi::OsStr;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes,
/// lists,
/// makes and removes files and folders.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Every test arranges real folders and state files in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the file modes of Unix.
/// What:
/// `PermissionsExt` is a trait that adds numeric modes such as `0o600` to the standard library's file permissions.
/// It is under `os::unix` because Windows has no such modes.
/// Why:
/// One test sets a state file unreadable,
/// and another checks the modes the state folder and its file got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the way to make a symbolic link.
/// What:
/// `symlink` creates a link that another path can be reached through.
/// Its siblings are a hard link,
/// which shares one file's bytes,
/// and a copied path.
/// Why:
/// One test reaches one folder through a link and its real name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The disposable folder hands out its path for the test functions to join names onto.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Each test builds the paths of its working folder and state folder from the disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the integer that names each disposable folder.
/// What:
/// `AtomicU64` is a whole number of 64 bits that can be changed safely from several threads at once,
/// unlike a plain `u64`,
/// and without a lock unlike `Mutex<u64>`.
/// Why:
/// Each test gets a folder number of its own even when the tests run beside each other in one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// let nextFolderNumber: bigint = 0n;
/// ```
use std::sync::atomic::AtomicU64;

/// Import the memory-order choice for that shared number.
/// What:
/// `Ordering` says how strictly an atomic operation orders other memory operations;
/// `Relaxed` only guarantees that the operation itself is one indivisible step.
/// Why:
/// The folder number only has to be different for each test,
/// so no other memory needs ordering around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS changes numbers on one thread.
/// ```
use std::sync::atomic::Ordering;

/// Import the data one folder keeps.
/// What:
/// `KeptForFolder` holds the row count for each width and the last shown text of each slow segment.
/// Why:
/// Every test builds one of these and compares what reading gives back with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptForFolder } from '../src/keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the reader of a folder's state.
/// What:
/// `read_kept_state` returns a folder's kept state or the empty state when it cannot read it.
/// Why:
/// Most tests check what reading gives after a write or after a broken file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState } from '../src/keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::read_kept_state;

/// Import the writer of a folder's state.
/// What:
/// `write_kept_state` writes the whole state file and renames it into place.
/// Why:
/// Each test sets up state through the real writer before checking a read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeKeptState } from '../src/keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::write_kept_state;

/// Import the state folder for this account.
/// What:
/// `state_directory` reads the operating system and environment variables and returns the state folder.
/// Why:
/// One test checks that it passes the process's environment on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateDirectory } from '../src/keeping_what_a_folder_needed/where_the_state_of_a_folder_lives.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::where_the_state_of_a_folder_lives::state_directory;

/// Import the state folder path built from stated environment values.
/// What:
/// `state_directory_from` takes the operating system and environment values directly and returns the folder path.
/// Why:
/// Tests can check every case without changing the process's own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateDirectoryFrom } from '../src/keeping_what_a_folder_needed/where_the_state_of_a_folder_lives.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::where_the_state_of_a_folder_lives::state_directory_from;

/// What:
/// Import the operating system choice and the chooser for this process.
/// Why:
/// Tests pick the Unix rule this machine runs under or the Windows rule the owner chose,
/// and one test checks the wrapper passes the real system on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   OperatingSystem,
///   operatingSystemOfThisProcess,
/// } from '@monochromatic-dev/async-prompt/knowing_the_operating_system/operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::operating_system::{
    OperatingSystem,
    operating_system_of_this_process,
};

/// Import the namer of one folder's state file.
/// What:
/// `state_file_for` canonicalizes a folder and returns its file under the state folder.
/// Why:
/// Tests must find the exact file the writer used to break it or read its mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateFileFor } from '../src/keeping_what_a_folder_needed/where_the_state_of_a_folder_lives.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::where_the_state_of_a_folder_lives::state_file_for;

/// What:
/// The folder mode the design requires:
/// only the owner may enter it.
/// Why:
/// The test compares the real folder's bits with this required value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_ONLY_FOLDER_MODE = 0o700;
/// ```
const OWNER_ONLY_FOLDER_MODE: u32 = 0o700;

/// What:
/// The file mode the design requires:
/// only the owner may read or write it.
/// Why:
/// The test compares the real file's bits with this required value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_ONLY_FILE_MODE = 0o600;
/// ```
const OWNER_ONLY_FILE_MODE: u32 = 0o600;

/// What:
/// The bits that hold a file's Unix permissions.
/// Why:
/// Metadata also carries bits that say what kind of file it is,
/// and masking keeps those out of the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_BITS = 0o777;
/// ```
const PERMISSION_BITS: u32 = 0o777;

/// What:
/// The mode that takes every permission away from a state file.
/// Why:
/// One test needs a file the owner cannot read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREADABLE_FILE_MODE = 0o000;
/// ```
const UNREADABLE_FILE_MODE: u32 = 0o000;

/// What:
/// The first folder number a test can get in a process.
/// Why:
/// The counter starts at its first whole number,
/// named here instead of written in the static's initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FIXTURE_NUMBER = 0n;
/// ```
const FIRST_FIXTURE_NUMBER: u64 = 0;

/// What:
/// How much the folder number grows for each new test folder.
/// Why:
/// Each test must get the next number,
/// so the step is one and is named beside the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXT_FIXTURE_NUMBER_STEP = 1n;
/// ```
const NEXT_FIXTURE_NUMBER_STEP: u64 = 1;

/// What:
/// The last folder number given to a test in this process.
/// Why:
/// Two tests running beside each other must never share a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFixtureNumber = FIRST_FIXTURE_NUMBER;
/// ```
static NEXT_FIXTURE_NUMBER: AtomicU64 = AtomicU64::new(FIRST_FIXTURE_NUMBER);

/// What:
/// One fresh folder under the build output that is removed when the test ends.
/// Why:
/// Tests use disposable folders,
/// never a real home or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DisposableFolder {
///   readonly path: string;
///   constructor(name: string) { /* make a unique folder under target/test-scratch */ }
/// }
/// ```
struct DisposableFolder {
    /// Where the test's folders and files live.
    path: PathBuf,
}

impl DisposableFolder {
    /// What:
    /// Makes a new empty folder whose name includes the test name,
    /// this process's number and a number of its own.
    /// Why:
    /// The name shows which test left a folder behind,
    /// and no two tests can remove each other's folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function makeDisposableFolder(name: string): DisposableFolder
    /// ```
    fn new(name: &str) -> DisposableFolder {
        // What:
        // `.fetch_add(NEXT_FIXTURE_NUMBER_STEP, Ordering::Relaxed)` returns the old number
        // and adds the named step in one indivisible step.
        // Why:
        // Each call gets a number no other call in this process got.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = nextFixtureNumber;
        // nextFixtureNumber += NEXT_FIXTURE_NUMBER_STEP;
        // ```
        let number: u64 =
            NEXT_FIXTURE_NUMBER.fetch_add(NEXT_FIXTURE_NUMBER_STEP, Ordering::Relaxed);
        // `std::process::id()` gives this test process's number.
        let process_number: u32 = std::process::id();
        // `format!` puts the test name and both numbers into one folder name.
        let folder_name: String = format!("{name}-{process_number}-{number}");
        // What:
        // `PathBuf::from(env!("CARGO_MANIFEST_DIR"))` starts at this package's folder,
        // and `join` adds one path part at a time.
        // `env!` is a macro that inserts the value while the test is compiled.
        // Why:
        // The folder sits in the build directory,
        // never under the system temporary folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(packageFolder, 'target', 'test-scratch');
        // ```
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch");
        // `create_dir_all` makes the scratch root and the new folder inside it,
        // also when some of them already exist.
        fs::create_dir_all(&root).expect("make the test scratch root");
        // `join` adds this test's own folder name under the scratch root.
        let path: PathBuf = root.join(folder_name);
        // `create_dir_all` makes the new folder; `.expect` ends the test with a message if that fails.
        fs::create_dir_all(&path).expect("make the disposable test folder");
        // What:
        // `DisposableFolder { path }` builds the struct value,
        // which is returned as the tail expression.
        // Why:
        // The caller gets a value whose drop removes everything under `path`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DisposableFolder(path);
        // ```
        return DisposableFolder {
            path,
        };
    }

    /// What:
    /// Borrows the folder's path for a test to join names onto.
    /// Why:
    /// The test does not own or remove the path;
    /// the disposable folder does that when it drops.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.path; }
    /// ```
    fn path(&self) -> &Path {
        // `&self.path` borrows the path field as a `&Path`.
        return &self.path;
    }
}

impl Drop for DisposableFolder {
    /// What:
    /// Removes the disposable folder and everything inside it when it leaves scope.
    /// Why:
    /// A failed assertion still unwinds and drops the fixture,
    /// so no test leaves folders under the build output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct TS equivalent; a finalizer removes the folder
    /// ```
    fn drop(&mut self) {
        // A cleanup failure must not hide the test's own failure, so its result is left unused.
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Two writes in a row leave the second state whole,
/// never part of each.
#[test]
fn two_writers_in_a_row_replace_the_whole_state() {
    let fixture: DisposableFolder = DisposableFolder::new("two-writers");
    let working: PathBuf = fixture.path().join("working");
    fs::create_dir_all(&working).expect("make working folder");
    let state_directory: PathBuf = fixture.path().join("state");
    // The widths and row counts are this test's input values.
    let mut first: KeptForFolder = KeptForFolder::default();
    first.rows_by_width.insert(80, 3);
    first.rows_by_width.insert(120, 2);
    // `String::from` copies a borrowed text literal into an owned `String`,
    // because the map keeps its keys and values after the literal's line ends.
    first
        .last_values
        .insert(String::from("git-status"), String::from("main *"));
    write_kept_state(&working, &state_directory, &first).expect("write the first state");
    assert_eq!(read_kept_state(&working, &state_directory), first);
    let mut second: KeptForFolder = KeptForFolder::default();
    second.rows_by_width.insert(80, 1);
    // `String::from` copies the second segment name and shown text into owned strings.
    second
        .last_values
        .insert(String::from("gcloud"), String::from("account region"));
    write_kept_state(&working, &state_directory, &second).expect("write the second state");
    // If the old file were appended to instead of replaced, its extra width and segment would remain.
    assert_eq!(read_kept_state(&working, &state_directory), second);
}

/// A file that cannot be read is treated exactly like a folder with no state file.
#[test]
fn a_file_that_cannot_be_read_is_treated_as_missing() {
    let fixture: DisposableFolder = DisposableFolder::new("unreadable");
    let working: PathBuf = fixture.path().join("working");
    fs::create_dir_all(&working).expect("make working folder");
    let state_directory: PathBuf = fixture.path().join("state");
    let kept: KeptForFolder = KeptForFolder::default();
    write_kept_state(&working, &state_directory, &kept).expect("write a state file");
    let path: PathBuf = state_file_for(&working, &state_directory).expect("name the state file");
    // A folder where the state file should be makes reading fail with no permissions involved.
    fs::remove_file(&path).expect("remove the state file");
    fs::create_dir(&path).expect("make a folder where the state file was");
    assert_eq!(read_kept_state(&working, &state_directory), kept);
    // Bytes that are not valid text also make reading fail on every account, including root.
    fs::remove_dir(&path).expect("remove the folder in the state file's place");
    // `0xff_u8` is one byte value that is never valid UTF-8.
    fs::write(&path, [0xff_u8]).expect("write bytes that are not text");
    assert_eq!(read_kept_state(&working, &state_directory), kept);
    // A file whose owner has no read permission is unreadable to this ordinary account.
    fs::write(&path, "rows\t80\t3\n").expect("write a readable state file");
    fs::set_permissions(&path, fs::Permissions::from_mode(UNREADABLE_FILE_MODE))
        .expect("make the state file unreadable");
    if fs::read_to_string(&path).is_err() {
        assert_eq!(read_kept_state(&working, &state_directory), kept);
    }
}

/// A record that does not fit the format makes the whole state file count as missing.
#[test]
fn a_state_file_with_a_broken_record_is_treated_as_missing() {
    let fixture: DisposableFolder = DisposableFolder::new("malformed");
    let working: PathBuf = fixture.path().join("working");
    fs::create_dir_all(&working).expect("make working folder");
    let state_directory: PathBuf = fixture.path().join("state");
    fs::create_dir_all(&state_directory).expect("make state folder");
    let path: PathBuf = state_file_for(&working, &state_directory).expect("name the state file");
    // Each entry is a file this program did not write: wrong field counts,
    // an unknown record kind, numbers that are not numbers, and broken escapes.
    let malformed = [
        "rows",
        "rows\t80",
        "value\tname",
        "rows\t80\t3\textra",
        "unknown\t80\t3",
        "rows\twide\t3",
        "rows\t80\tmany",
        "value\tname\tbad\\q",
        "value\tbad\\q\ttext",
        "value\tname\text\\",
    ];
    for content in malformed {
        fs::write(&path, content).expect("write a malformed state file");
        assert_eq!(
            read_kept_state(&working, &state_directory),
            KeptForFolder::default(),
            "{content}"
        );
    }
}

/// Escaped separators and backslashes in names and shown values come back unchanged.
#[test]
fn segment_names_and_values_with_separators_survive_a_round_trip() {
    let fixture: DisposableFolder = DisposableFolder::new("escapes");
    let working: PathBuf = fixture.path().join("working");
    fs::create_dir_all(&working).expect("make working folder");
    let state_directory: PathBuf = fixture.path().join("state");
    let mut kept: KeptForFolder = KeptForFolder::default();
    // The width and row count are this test's input values.
    kept.rows_by_width.insert(80, 2);
    // The name and value hold a backslash, a tab, a newline, a carriage return and an ordinary character.
    kept.last_values.insert(
        String::from("segment\\name\twith\nlines\r"),
        String::from("value\\with\ttab\nnewline\rcr é"),
    );
    write_kept_state(&working, &state_directory, &kept).expect("write escaped state");
    assert_eq!(read_kept_state(&working, &state_directory), kept);
}

/// A folder reached through a link shares one state file with its real path.
#[test]
fn a_folder_reached_through_a_link_uses_one_state_file() {
    let fixture: DisposableFolder = DisposableFolder::new("linked");
    let real_folder: PathBuf = fixture.path().join("real-folder");
    fs::create_dir(&real_folder).expect("make the real folder");
    let linked_folder: PathBuf = fixture.path().join("linked-folder");
    // The link points at the real folder, so both paths reach the same directory.
    symlink(&real_folder, &linked_folder).expect("make a link to the folder");
    let state_directory: PathBuf = fixture.path().join("state");
    let real_file: PathBuf =
        state_file_for(&real_folder, &state_directory).expect("name the real state file");
    let linked_file: PathBuf =
        state_file_for(&linked_folder, &state_directory).expect("name the linked state file");
    assert_eq!(real_file, linked_file);
    // The width and row counts are this test's input values.
    let mut kept: KeptForFolder = KeptForFolder::default();
    kept.rows_by_width.insert(100, 4);
    write_kept_state(&real_folder, &state_directory, &kept).expect("write through the real path");
    assert_eq!(read_kept_state(&linked_folder, &state_directory), kept);
    let mut later: KeptForFolder = KeptForFolder::default();
    later.rows_by_width.insert(100, 5);
    write_kept_state(&linked_folder, &state_directory, &later).expect("write through the link");
    assert_eq!(read_kept_state(&real_folder, &state_directory), later);
}

/// The state folder and each state file may be used only by their owner.
#[test]
fn the_state_folder_and_its_files_are_readable_only_by_the_owner() {
    let fixture: DisposableFolder = DisposableFolder::new("modes");
    let working: PathBuf = fixture.path().join("working");
    fs::create_dir_all(&working).expect("make working folder");
    let state_directory: PathBuf = fixture.path().join("state");
    let kept: KeptForFolder = KeptForFolder::default();
    write_kept_state(&working, &state_directory, &kept).expect("write a state file");
    let folder_metadata = fs::metadata(&state_directory).expect("read state folder metadata");
    let folder_mode: u32 = folder_metadata.permissions().mode() & PERMISSION_BITS;
    assert_eq!(folder_mode, OWNER_ONLY_FOLDER_MODE);
    let path: PathBuf = state_file_for(&working, &state_directory).expect("name the state file");
    let file_metadata = fs::metadata(&path).expect("read state file metadata");
    let file_mode: u32 = file_metadata.permissions().mode() & PERMISSION_BITS;
    assert_eq!(file_mode, OWNER_ONLY_FILE_MODE);
}

/// The Unix state folder follows `XDG_STATE_HOME`,
/// then the home folder,
/// and refuses to guess without both.
#[test]
fn state_directory_from_follows_the_xdg_state_home_or_the_home_folder() {
    let xdg_state = OsStr::new("/xdg-state");
    let home_folder = OsStr::new("/home/person");
    let expected_xdg: PathBuf = PathBuf::from("/xdg-state/monochromatic-dev/async-prompt");
    let expected_home: PathBuf =
        PathBuf::from("/home/person/.local/state/monochromatic-dev/async-prompt");
    assert_eq!(
        state_directory_from(
            OperatingSystem::Unix,
            Some(xdg_state),
            Some(home_folder),
            None
        ),
        Some(expected_xdg)
    );
    // What:
    // `.clone()` makes a second owned copy of the PathBuf;
    // its sibling borrowing with `&` would only lend it for this call.
    // Why:
    // Both this assertion and the next one compare against the same expected path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = expected_home;
    // ```
    assert_eq!(
        state_directory_from(
            OperatingSystem::Unix,
            Some(OsStr::new("")),
            Some(home_folder),
            None
        ),
        Some(expected_home.clone())
    );
    assert_eq!(
        state_directory_from(OperatingSystem::Unix, None, Some(home_folder), None),
        Some(expected_home)
    );
    // The XDG value alone is enough even when the home folder is not set.
    assert_eq!(
        state_directory_from(OperatingSystem::Unix, Some(xdg_state), None, None),
        Some(PathBuf::from("/xdg-state/monochromatic-dev/async-prompt"))
    );
    assert_eq!(
        state_directory_from(OperatingSystem::Unix, None, None, None),
        None
    );
    assert_eq!(
        state_directory_from(
            OperatingSystem::Unix,
            Some(OsStr::new("")),
            Some(OsStr::new("")),
            None
        ),
        None
    );
}

/// What:
/// Checks that Unix passes over a relative `XDG_STATE_HOME`.
/// Why:
/// The XDG standard says to ignore it,
/// and it would put a state folder into every folder a person stands in.
#[test]
fn state_directory_on_unix_passes_over_a_relative_xdg_state_home() {
    assert_eq!(
        state_directory_from(
            OperatingSystem::Unix,
            Some(OsStr::new("relative/state")),
            Some(OsStr::new("/home/person")),
            None
        ),
        Some(PathBuf::from(
            "/home/person/.local/state/monochromatic-dev/async-prompt"
        ))
    );
}

/// What:
/// Checks that Windows prefers an absolute `XDG_STATE_HOME` over `LOCALAPPDATA`.
/// Why:
/// The owner chose Windows folders by default,
/// with a set absolute XDG variable winning there as on Linux.
#[test]
fn state_directory_on_windows_uses_an_absolute_xdg_state_home() {
    let expected: Option<PathBuf> = Some(PathBuf::from(
        "D:\\shared\\state\\monochromatic-dev\\async-prompt",
    ));
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("D:\\shared\\state")),
            Some(OsStr::new("C:\\Users\\example")),
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local"))
        ),
        expected
    );
    // An absolute XDG folder needs neither HOME nor LOCALAPPDATA.
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("D:\\shared\\state")),
            None,
            None
        ),
        expected
    );
}

/// What:
/// Checks that Windows falls back to `LOCALAPPDATA` when `XDG_STATE_HOME` is relative.
/// Why:
/// Only an absolute XDG variable wins on Windows,
/// so a relative one leaves the Windows folder in place.
#[test]
fn state_directory_on_windows_falls_back_when_xdg_state_home_is_relative() {
    let expected: Option<PathBuf> = Some(PathBuf::from(
        "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\async-prompt",
    ));
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("shared\\state")),
            Some(OsStr::new("C:\\Users\\example")),
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local"))
        ),
        expected
    );
    // A drive-relative value such as `C:shared` is relative under Windows rules too.
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("C:shared")),
            Some(OsStr::new("C:\\Users\\example")),
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local"))
        ),
        expected
    );
}

/// What:
/// Checks that Windows falls back to `LOCALAPPDATA` when `XDG_STATE_HOME` is empty or unset.
/// Why:
/// An empty variable counts as unset,
/// and the Windows local folder is the default there.
#[test]
fn state_directory_on_windows_falls_back_when_xdg_state_home_is_empty_or_unset() {
    let expected: Option<PathBuf> = Some(PathBuf::from(
        "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\async-prompt",
    ));
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            Some(OsStr::new("")),
            Some(OsStr::new("C:\\Users\\example")),
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local"))
        ),
        expected
    );
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            None,
            Some(OsStr::new("C:\\Users\\example")),
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local"))
        ),
        expected
    );
}

/// What:
/// Checks that Windows joins `LOCALAPPDATA` without doubling a trailing separator.
/// Why:
/// A variable ending in a backslash or slash names the same folder.
#[test]
fn state_directory_on_windows_joins_a_trailing_separator_once() {
    let expected: Option<PathBuf> = Some(PathBuf::from(
        "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\async-prompt",
    ));
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            None,
            None,
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local\\"))
        ),
        expected
    );
    assert_eq!(
        state_directory_from(
            OperatingSystem::Windows,
            None,
            None,
            Some(OsStr::new("C:\\Users\\example\\AppData\\Local/"))
        ),
        expected
    );
}

/// What:
/// Checks that Windows takes the usual folder below the home folder when `LOCALAPPDATA` names none,
/// and has no state folder when nothing names one.
/// Why:
/// Every tool of this repository does so,
/// and without a folder the prompt still draws,
/// only without kept values.
#[test]
fn state_directory_on_windows_falls_back_to_the_home_folder_and_then_to_none() {
    for local_appdata in [None, Some(OsStr::new(""))] {
        assert_eq!(
            state_directory_from(
                OperatingSystem::Windows,
                Some(OsStr::new("relative\\state")),
                Some(OsStr::new("C:\\Users\\example")),
                local_appdata
            ),
            Some(PathBuf::from(
                "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\async-prompt"
            ))
        );
        assert_eq!(
            state_directory_from(OperatingSystem::Windows, None, None, local_appdata),
            None
        );
    }
}

/// The convenience wrapper passes this process's own system and environment to the tested builder.
#[test]
fn state_directory_reads_the_environment() {
    // `.as_deref()` borrows the owned environment value out of the `Option` as `Option<&OsStr>`.
    let operating_system: OperatingSystem = operating_system_of_this_process();
    let expected: Option<PathBuf> = state_directory_from(
        operating_system,
        env::var_os("XDG_STATE_HOME").as_deref(),
        env::var_os(operating_system.home_variable()).as_deref(),
        env::var_os("LOCALAPPDATA").as_deref(),
    );
    assert_eq!(state_directory(), expected);
}

/// A folder that cannot be found or a state folder that cannot be made reports a failure.
#[test]
fn writing_that_cannot_finish_reports_a_failure() {
    let fixture: DisposableFolder = DisposableFolder::new("write-failures");
    let state_directory: PathBuf = fixture.path().join("state");
    let missing_folder: PathBuf = fixture.path().join("missing");
    let kept: KeptForFolder = KeptForFolder::default();
    assert!(
        state_file_for(&missing_folder, &state_directory).is_none(),
        "a missing folder has no canonical path"
    );
    assert!(write_kept_state(&missing_folder, &state_directory, &kept).is_err());
    assert_eq!(
        read_kept_state(&missing_folder, &state_directory),
        KeptForFolder::default()
    );
    // A file where the state folder should be makes creating that folder fail.
    let working: PathBuf = fixture.path().join("working");
    fs::create_dir_all(&working).expect("make working folder");
    let blocked_state: PathBuf = fixture.path().join("blocked-state");
    fs::write(&blocked_state, "not a folder").expect("make a file where the state folder goes");
    assert!(write_kept_state(&working, &blocked_state, &kept).is_err());
    // A folder where the state file should be makes the final rename fail.
    let rename_state: PathBuf = fixture.path().join("rename-state");
    fs::create_dir_all(&rename_state).expect("make the rename state folder");
    let destination: PathBuf =
        state_file_for(&working, &rename_state).expect("name the destination state file");
    fs::create_dir(&destination).expect("make a folder where the state file goes");
    assert!(write_kept_state(&working, &rename_state, &kept).is_err());
}

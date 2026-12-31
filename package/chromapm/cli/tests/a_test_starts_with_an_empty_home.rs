//! What:
//! The check that every test of this crate starts with a fresh,
//! empty home,
//! its own XDG folders and its own temporary folder,
//! without the test doing anything for it,
//! and that every test file of `tests/` carries the line that gives it that home.
//! Why:
//! A forgetful test must not write into the home of the person running it,
//! and a test that needs something real names it (doc/decision/every-test-gets-an-empty-home-by-default.md).
//! A new test file that forgets the line would run in the person's home,
//! so a test reads the files of `tests/` and says which one lacks it.

/// What:
/// `use monochromatic_empty_home as _;` imports the crate whose constructor gives this test binary an empty home
/// and its own folders before `main`.
/// Why:
/// The import looks unused and is the whole point:
/// its static constructor runs before any test,
/// and the line in every test file is what the check below reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import 'monochromatic-empty-home';
/// ```
use monochromatic_empty_home as _;

/// What:
/// `std::env` reads the process environment the constructor filled before `main`.
/// Its siblings are `std::process::Command::env` (one child's environment) and `std::process::Command::env_clear`
/// (an empty environment for one child).
/// Why:
/// Each fresh folder is named by an environment variable this test reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = process.env[name];
/// ```
use std::env;

/// What:
/// `std::fs` reads the fresh folders and every file in `tests/`.
/// Its siblings are `std::path` (names a path without touching disk) and `std::io` (errors and streams).
/// Why:
/// The check proves each fresh folder is empty and reads each test file's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `Path` borrows a file-system path and `PathBuf` owns one.
/// Their siblings are `&str` (plain text without path operations) and `OsString` (owned text that need not be UTF-8).
/// Why:
/// The fresh folder paths are owned values from the environment,
/// and the package folder is a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const EMPTY_FOLDERS: &[&str]` lists every environment variable that must name an existing empty folder.
/// Its sibling `[&str; 10]` would store a hand-counted length every added name must edit.
/// Why:
/// Each name is read from the environment,
/// and its folder must hold no entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_FOLDERS = ['HOME', 'USERPROFILE', 'TMPDIR', 'TMP', 'TEMP', 'XDG_CACHE_HOME', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_RUNTIME_DIR', 'XDG_STATE_HOME'];
/// ```
const EMPTY_FOLDERS: &[&str] = &[
    "HOME",
    "USERPROFILE",
    "TMPDIR",
    "TMP",
    "TEMP",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
];

/// What:
/// `const REAL_TOOL_FOLDERS: &[&str]` lists the homes Cargo and rustup read,
/// which keep naming the real folders.
/// Its sibling `[&str; 2]` would store a hand-counted length.
/// Why:
/// A fresh empty folder there would hide the real toolchain from a test that starts Cargo or rustup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_TOOL_FOLDERS = ['CARGO_HOME', 'RUSTUP_HOME'];
/// ```
const REAL_TOOL_FOLDERS: &[&str] = &["CARGO_HOME", "RUSTUP_HOME"];

/// What:
/// `const THE_LINE: &str` is the exact import a test file of `tests/` carries to take in the empty-home crate.
/// Its sibling is a looser search for the crate name,
/// which a comment or another import could satisfy.
/// Why:
/// The check reads this exact line in each test file,
/// so a file that only mentions the crate is still found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINE = 'use monochromatic_empty_home as _;';
/// ```
const THE_LINE: &str = "use monochromatic_empty_home as _;";

/// What:
/// `const TESTS_FOLDER_NAME: &str` is the folder beside this crate's manifest that holds its test files.
/// Its sibling is a spelled path from the repository root,
/// which would depend on where the crate is checked out.
/// Why:
/// The check joins this name to the crate's own manifest folder to find the test files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TESTS_FOLDER_NAME = 'tests';
/// ```
const TESTS_FOLDER_NAME: &str = "tests";

/// What:
/// `const RUST_FILE_SUFFIX: &str` is the extension of a test file the check reads.
/// Its sibling is a search for every file,
/// which would read folders and fixtures with no Rust line.
/// Why:
/// Cargo builds each top-level `.rs` file of `tests/` as an integration test binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_FILE_SUFFIX = 'rs';
/// ```
const RUST_FILE_SUFFIX: &str = "rs";

/// What:
/// `fn a_test_starts_with_an_empty_home_and_temporary_folders()` proves this test process received its fresh
/// environment before `main`.
/// Why:
/// A test that needs nothing real must see every folder empty and Cargo's and rustup's homes real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a test starts with an empty home and temporary folders', () => {
///   for (const name of EMPTY_FOLDERS) expect(readdirSync(process.env[name]!)).toEqual([]);
/// });
/// ```
#[test]
fn a_test_starts_with_an_empty_home_and_temporary_folders() {
    // What: `fresh` holds each fresh folder this test read, so the home's parent can be found below.
    // Why:  the tool folders must lie outside the fresh root the constructor made.
    let mut fresh: Vec<PathBuf> = Vec::new();
    for name in EMPTY_FOLDERS {
        // What: `env::var_os(name)` reads the folder path for this variable, and the panic names a missing variable.
        // Why:  every listed variable must name an existing fresh folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = process.env[name] ?? panic(`${name} names this test's own folder`);
        // ```
        let path: PathBuf = PathBuf::from(
            env::var_os(name).unwrap_or_else(|| panic!("{name} names this test's own folder")),
        );
        // What: `fs::read_dir(&path)` lists the folder's entries, and `.collect()` gathers them.
        // Why:  an empty folder starts with no entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = [...readdirSync(path)];
        // ```
        let entries: Vec<_> = fs::read_dir(&path)
            .unwrap_or_else(|error| panic!("{name} {} is readable: {error}", path.display()))
            .collect();
        assert!(
            entries.is_empty(),
            "{name} {} starts empty: {entries:?}",
            path.display()
        );
        fresh.push(path);
    }
    // What: `fresh.first().expect(...).parent().expect(...)` finds the fresh root above the home folder.
    // Why:  Cargo's and rustup's real homes must not lie inside this process's fresh root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = dirname(fresh[0]!);
    // ```
    let root: &Path = fresh
        .first()
        .expect("the home is the first folder")
        .parent()
        .expect("the home has a parent");
    for name in REAL_TOOL_FOLDERS {
        // What: `env::var_os(name)` reads the tool folder path, and the panic names a missing variable.
        // Why:  a test that starts Cargo or rustup needs its real home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = process.env[name] ?? panic(`${name} stays named for Cargo and rustup`);
        // ```
        let path: PathBuf = PathBuf::from(
            env::var_os(name).unwrap_or_else(|| panic!("{name} stays named for Cargo and rustup")),
        );
        assert!(
            !path.starts_with(root),
            "{name} {} names the real tool folder, not this test's fresh folder",
            path.display()
        );
    }
}

/// What:
/// `fn every_file_in_tests_carries_the_empty_home_line()` reads every top-level `.rs` file of `tests/`
/// and says which one lacks the import that gives its test binary an empty home.
/// Why:
/// A test file that forgets the line would run its tests in the person's home,
/// so a new file that omits it turns this test red and names itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every file in tests carries the empty home line', () => {
///   const missing = readdirSync('tests').filter((name) => name.endsWith('.rs') && !readFileSync(join('tests', name), 'utf8').split('\n').some((line) => line.trim() === THE_LINE));
///   expect(missing).toEqual([]);
/// });
/// ```
#[test]
fn every_file_in_tests_carries_the_empty_home_line() {
    // What: `tests_folder` is this crate's top-level `tests/` folder, built from its manifest folder.
    // Why:  every integration test binary has a file directly in that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testsFolder = join(manifestFolder, TESTS_FOLDER_NAME);
    // ```
    let tests_folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(TESTS_FOLDER_NAME);
    // What: `missing` holds the file names that lack the line, and `seen` counts the files read.
    // Why:  the test names each file to fix and cannot pass when the folder was read as empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing: string[] = [];
    // let seen = 0;
    // ```
    let mut missing: Vec<String> = Vec::new();
    let mut seen: usize = 0;
    for entry in fs::read_dir(&tests_folder).expect("read the tests folder") {
        // What: `entry.path()` owns the path of one listed name in `tests/`.
        // Why:  its extension decides whether it is a test file, and its name goes in the finding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(testsFolder, entry.name());
        // ```
        let path: PathBuf = entry.expect("read one entry of tests").path();
        // What: `path.extension().and_then(...)` compares the file's extension with `rs`.
        // Why:  only Cargo's integration test files carry the line this check reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (extname(path) !== '.' + RUST_FILE_SUFFIX) continue;
        // ```
        if path
            .extension()
            .and_then(|extension| return extension.to_str())
            != Some(RUST_FILE_SUFFIX)
        {
            continue;
        }
        seen += 1;
        // What: `fs::read_to_string(&path)` reads one test file's whole source.
        // Why:  the line is matched against its own lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(path, 'utf8');
        // ```
        let text: String = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        // What: `text.lines().any(...)` asks whether any line, trimmed, equals the import line.
        // Why:  the line must stand as code in the file, not in a comment or a longer import.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const carries = text.split('\n').some((line) => line.trim() === THE_LINE);
        // ```
        if !text.lines().any(|line| return line.trim() == THE_LINE) {
            // What: `path.file_name().expect(...).to_string_lossy().into_owned()` names the file in the finding.
            // Why:  a reader sees which test file to edit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // missing.push(basename(path));
            // ```
            let name: String = path
                .file_name()
                .expect("a test file has a name")
                .to_string_lossy()
                .into_owned();
            missing.push(name);
        }
    }
    assert!(seen > 0, "the tests folder holds at least one test file");
    missing.sort();
    assert!(
        missing.is_empty(),
        "these files of tests/ lack `{THE_LINE}`: {}",
        missing.join(", ")
    );
}

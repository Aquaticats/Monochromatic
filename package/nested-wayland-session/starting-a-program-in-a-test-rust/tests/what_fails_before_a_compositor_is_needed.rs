//! What the crate refuses or removes without starting a compositor:
//! a compositor that is not built,
//! a log line that reports a failure,
//! and the folders of a test after the test.

use monochromatic_empty_home as _;

/// The crate under test.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
///     Its names are then written `headless::start`.
/// Why:
///     The window tests of the terminal and of the file manager write it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '../dist/final/node/index.mjs';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of the owned `PathBuf`.
/// Why:
///     The compositor that is not built is named by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const compositor: string`.
/// ```
use std::path::Path;

/// What:
///     A test that names a compositor which is not there.
///     `#[test]` marks a function the test runner calls,
///     and `#[should_panic(expected = "...")]` says it passes only when the function stops
///     with a message that holds that text.
/// Why:
///     A missing compositor has to fail a test and name it,
///     not let it pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => startWithCompositor('/nonexistent/...', ...)).toThrow('the nested compositor is not built: ...');
/// ```
#[test]
#[should_panic(
    expected = "the nested compositor is not built: /nonexistent/monochromatic-nested-wayland-session"
)]
fn a_start_without_a_built_compositor_fails_and_names_it() {
    // What:     `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files, written
    //           into the test while it is built; the `!` marks a macro, code that writes code. `let` declares a
    //           local that owns the record, and `::` walks a path of names, as `.` walks an object.
    // Why:      A start needs the test's folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, 'no-compositor');
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "no-compositor");
    // What:     `&folder` lends the record, `Path::new` views the text as a path and `&[]` lends an empty list.
    // Why:      The start stops before it starts anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // headless.startWithCompositor('/nonexistent/monochromatic-nested-wayland-session', folder, '/bin/true', []);
    // ```
    let _session: headless::Session = headless::start_with_compositor(
        Path::new("/nonexistent/monochromatic-nested-wayland-session"),
        &folder,
        "/bin/true",
        &[],
    );
}

/// What:
///     A test that each kind of failure line is picked,
///     and no other line.
/// Why:
///     The window tests expect this list to be empty,
///     which would be worth nothing if a mark were missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linesReportingAFailure(log)).toEqual([...]);
/// ```
#[test]
fn each_kind_of_failure_line_is_picked_and_no_other() {
    // What:     `const FAILING: [&str; 5]` is a fixed list of five borrowed texts.
    //           `&str` is borrowed text, the sibling of the owned `String`.
    // Why:      One line for each mark: the form a `tracing` subscriber gives an error, a Rust panic,
    //           the two GLib levels, and the line Rust prints when `main` returns an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const FAILING = [...] as const;
    // ```
    const FAILING: [&str; 5] = [
        "2026-12-24T22:58:22.403613Z ERROR sctk_adwaita::config: XDG Settings Portal did not return response in time",
        "thread 'main' panicked at src/main.rs:1:1:",
        "(program:1): GLib-ERROR **: 18:00:00.000: failed",
        "(program:1): Gtk-CRITICAL **: 18:00:00.000: assertion failed",
        "Error: no Slint platform",
    ];
    // Lines that report no failure, a warning and a mention of an error among them.
    const PASSING: [&str; 3] = [
        "2026-12-24T22:58:22.403613Z  INFO file_manager: monochromatic file manager starting",
        "(program:1): Gtk-WARNING **: 18:00:00.000: Unable to acquire the address of the accessibility bus",
        "2026-12-24T22:58:22.403613Z  WARN zbus::proxy: an Error: in the middle of a line",
    ];
    // What:     `[PASSING.join("\n"), FAILING.join("\n")].join("\n")` puts all the lines into one text,
    //           the passing ones first.
    // Why:      A log is one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = [...PASSING, ...FAILING].join('\n');
    // ```
    let log: String = [PASSING.join("\n"), FAILING.join("\n")].join("\n");
    // What:     `assert_eq!(left, right)` stops the test when the two differ and shows both.
    //           `.to_vec()` copies the fixed list into a growable one, the shape the function answers.
    // Why:      Exactly the failing lines, in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(headless.linesReportingAFailure(log), [...FAILING]);
    // ```
    assert_eq!(headless::lines_reporting_a_failure(&log), FAILING.to_vec());
}

/// What:
///     A test that a test's folder has a `home` and is gone when its record is dropped.
/// Why:
///     A test must leave nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using folder = TestFolder.create(...); // gone at the end of the block
/// ```
#[test]
fn a_test_folder_holds_a_home_and_is_removed_when_dropped() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "folders");
    // What:     `.path.clone()` copies the folder's path into one that lives on after the record.
    // Why:      It is looked at after the record is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = folder.path;
    // ```
    let path: std::path::PathBuf = folder.path.clone();
    // What:     `assert!(condition, message)` stops the test with the message when the condition is false.
    // Why:      The program's `HOME` has to be there before it starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(statSync(folder.home()).isDirectory());
    // ```
    assert!(folder.home().is_dir(), "the home folder is made");
    // What:     `drop(folder)` ends the record here and runs its clean-up; Rust would do it at the end of the
    //           function on its own.
    // Why:      The clean-up is what is tested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folder[Symbol.dispose]();
    // ```
    drop(folder);
    // `!` before a value is "not".
    assert!(!path.exists(), "the folder is removed with its record");
}

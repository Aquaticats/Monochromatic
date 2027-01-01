//! The smallest window program of each toolkit the repository's window programs use,
//! made at test time,
//! to time them against:
//! what a program takes beyond its toolkit's smallest window is what its own code adds.

/// Import the folders of one test.
/// What:
///     `TestFolder` is the pair of folders a test writes in.
/// Why:
///     The controls are written and built there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestFolder } from './folders_a_test_gets.ts';
/// ```
use crate::folders_a_test_gets::TestFolder;

/// Import what is timed.
/// What:
///     `TimedProgram` is a program with its arguments and variables.
/// Why:
///     Each smallest window is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimedProgram } from './how_soon_the_first_window_shows.ts';
/// ```
use crate::how_soon_the_first_window_shows::TimedProgram;

/// Import the owned path type.
/// What:
///     `PathBuf` owns its text (sibling:
/// `Path`,
/// borrowed).
/// Why:
///     A built control's path is kept in its `TimedProgram`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string in TS.
/// ```
use std::path::PathBuf;

/// Import the description of a process to start.
/// What:
///     `Command` collects a program and its arguments before it runs.
/// Why:
///     The GTK control is built by the runner's C compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::Command;

/// The GTK control's source.
/// What:
///     `include_str!` puts the file's text into the program while it is built.
/// Why:
///     The source is C,
/// so it has a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import source from './smallest_gtk_window.c' with { type: 'text' };
/// ```
const GTK_SOURCE: &str = include_str!("smallest_gtk_window.c");

/// The Qt control's source.
const QT_SOURCE: &str = include_str!("smallest_qt_window.qml");

/// The Slint control's source.
const SLINT_SOURCE: &str = include_str!("smallest_slint_window.slint");

/// What:
///     Qt's `qml` tool where Ubuntu's `qml-qt6` package and Arch's `qt6-declarative` put it.
///     `&str` is borrowed text written into the program.
/// Why:
///     It shows a QML file's window with nothing built first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QML_TOOL = '/usr/lib/qt6/bin/qml';
/// ```
const QML_TOOL: &str = "/usr/lib/qt6/bin/qml";

/// What:
///     Builds the smallest GTK 4 window into `folder` with `cc`,
///     taking GTK's compiler options from `pkg-config`.
/// Why:
///     There is no smaller GTK program to find,
///     so one is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smallestGtkWindow(folder: TestFolder): TimedProgram
/// ```
pub fn smallest_gtk_window(folder: &TestFolder) -> TimedProgram {
    // What:     `.join` appends a name to the folder's path.
    // Why:      The source is written there for the compiler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = join(folder.path, 'smallest_gtk_window.c');
    // ```
    let source: PathBuf = folder.path.join("smallest_gtk_window.c");
    // Where the built program goes.
    let built: PathBuf = folder.path.join("smallest-gtk-window");
    // What:     `std::fs::write` creates the file; `.expect` stops the test with its words on an error.
    // Why:      The compiler reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(source, GTK_SOURCE);
    // ```
    std::fs::write(&source, GTK_SOURCE).expect("write the smallest GTK window's source");
    // What:     `.output()` runs the program to its end and answers its status and what it wrote.
    //           `["--cflags", "--libs", "gtk4"]` asks for the include paths and libraries of GTK 4.
    // Why:      The compiler needs them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = execFileSync('pkg-config', ['--cflags', '--libs', 'gtk4']);
    // ```
    let options: std::process::Output = Command::new("pkg-config")
        .args(["--cflags", "--libs", "gtk4"])
        .output()
        .expect("run pkg-config");
    assert!(
        options.status.success(),
        "pkg-config found no gtk4: {options:?}"
    );
    // What:     `String::from_utf8_lossy` reads bytes as text; `.split_whitespace()` cuts it at spaces and lines.
    // Why:      Each option is an argument of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flags = options.toString().split(/\s+/);
    // ```
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&options.stdout);
    // The compiler's run.
    let compiled: std::process::ExitStatus = Command::new("cc")
        .arg(&source)
        .arg("-o")
        .arg(&built)
        .args(text.split_whitespace())
        .status()
        .expect("run the C compiler");
    assert!(
        compiled.success(),
        "the smallest GTK window did not build: {compiled}"
    );
    // What:     `Vec::new()` is an empty list. No `;` after the value: it is the answer.
    // Why:      The program takes no arguments and no variables of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { path: built, arguments: [], environment: [] };
    // ```
    return TimedProgram {
        path: built,
        arguments: Vec::new(),
        environment: Vec::new(),
    };
}

/// The smallest Qt Quick window,
/// shown by Qt's `qml` tool.
pub fn smallest_qt_window(folder: &TestFolder) -> TimedProgram {
    // Where the QML file goes.
    let source: PathBuf = folder.path.join("smallest_qt_window.qml");
    std::fs::write(&source, QT_SOURCE).expect("write the smallest Qt window's source");
    // What:     `PathBuf::from` makes a path from text; `.into()` turns the path into an argument.
    //           `vec![x]` is a list of one.
    // Why:      The tool takes the file as its argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { path: QML_TOOL, arguments: [source], environment: [] };
    // ```
    return TimedProgram {
        path: PathBuf::from(QML_TOOL),
        arguments: vec![source.into()],
        environment: Vec::new(),
    };
}

/// The smallest Slint window,
/// shown by `slint-viewer`,
/// which the test finds on `PATH`.
pub fn smallest_slint_window(folder: &TestFolder) -> TimedProgram {
    // Where the Slint file goes.
    let source: PathBuf = folder.path.join("smallest_slint_window.slint");
    std::fs::write(&source, SLINT_SOURCE).expect("write the smallest Slint window's source");
    return TimedProgram {
        path: PathBuf::from("slint-viewer"),
        arguments: vec![source.into()],
        environment: Vec::new(),
    };
}

//! Builds the small Qt 6 program that the input method test runs in a hidden KWin,
//! and writes the KWin script that reports window geometry.

/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The test folder is only read and joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns.
/// Why:
///     The built program's path is handed back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `string`.
/// ```
use std::path::PathBuf;
/// A command to run.
/// What:
///     `Command` describes a program and its arguments.
/// Why:
///     `pkg-config` and `g++` build the probe at test time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     The source of the Qt 6 probe program.
/// Why:
///     It is written beside the test's files and compiled with the host's Qt 6.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_SOURCE = source;
/// ```
const PROBE_SOURCE: &str = include_str!("ime_probe.cpp");

/// What:
///     The KWin script that reports window geometry over D-Bus.
/// Why:
///     A test reads the candidate panel's position from KWin's own window list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_REPORT_SCRIPT = source;
/// ```
const WINDOW_REPORT_SCRIPT: &str = include_str!("kwin_windows_report.kwin");

/// What:
///     Compiles the Qt 6 probe in `folder` and answers its path.
///     Stops the test naming what is missing when `pkg-config` finds no Qt 6.
/// Why:
///     The test needs a real program that speaks `text-input-v3` through GTK 4 or Qt 6.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(folder: string): string
/// ```
pub fn build(folder: &Path) -> PathBuf {
    let source = folder.join("ime_probe.cpp");
    std::fs::write(&source, PROBE_SOURCE).expect("write the input method probe source");
    let options = Command::new("pkg-config")
        .args(["--cflags", "--libs", "Qt6Widgets", "Qt6DBus"])
        .output()
        .expect("run pkg-config for Qt 6");
    assert!(
        options.status.success(),
        "an input method hidden-KWin session needs Qt 6 development files: pkg-config gave {}; install \
         qt6-base (Qt6Widgets and Qt6DBus) and qt6-wayland",
        String::from_utf8_lossy(&options.stderr)
    );
    let flags = String::from_utf8_lossy(&options.stdout);
    let binary = folder.join("ime_probe");
    let mut command = Command::new("g++");
    command.args(["-O0", "-fPIC", "-o"]);
    command.arg(&binary);
    command.arg(&source);
    for flag in flags.split_whitespace() {
        command.arg(flag);
    }
    let compiled = command
        .status()
        .expect("run the C++ compiler for the input method probe");
    assert!(
        compiled.success(),
        "the input method probe did not build: {compiled}"
    );
    return binary;
}

/// What:
///     Writes the KWin window report script into `folder` and answers its path.
/// Why:
///     KWin loads scripts from files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeWindowReportScript(folder: string): string
/// ```
pub fn write_window_report_script(folder: &Path) -> PathBuf {
    let script = folder.join("kwin_windows_report.kwin");
    std::fs::write(&script, WINDOW_REPORT_SCRIPT).expect("write the KWin window report script");
    return script;
}

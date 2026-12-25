//! What the two programs do without a window,
//! which needs no compositor and runs with the plain tests.

/// The fixtures of a home,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     The open mode needs a registered application.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from './fixtures.ts';
/// ```
use crate::fixtures;
/// Waiting for a started program.
/// What:
///     `ended_in_time` and `wait_without_a_session` of the harness.
/// Why:
///     No wait of a test is without a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endedInTime } from './running_server.ts';
/// ```
use crate::running_server::ended_in_time;
/// Waiting for a record.
/// What:
///     `wait_without_a_session` of the harness.
/// Why:
///     The application records after the open mode has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithoutASession } from './running_server.ts';
/// ```
use crate::running_server::wait_without_a_session;
/// The server program's path.
/// What:
///     `SERVER_PROGRAM` of the harness.
/// Why:
///     The open mode is a mode of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM } from './running_server.ts';
/// ```
use crate::running_server::SERVER_PROGRAM;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The home folder of a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A started process.
/// What:
///     `Command` describes a process before it starts.
/// Why:
///     The programs are started here directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// Catch what a program writes.
/// What:
///     `Stdio` says where a process's output goes;
///     `Stdio::from(file)` sends it into a file.
/// Why:
///     The failure's words are what the client shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StdioOptions } from 'node:child_process';
/// ```
use std::process::Stdio;

/// What:
///     A program with nothing of this machine but its path:
///     the given home,
///     no desktop entries of the system,
///     no display and no session bus.
/// Why:
///     No test reads this machine's browsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isolated(program: string, home: string): Command;
/// ```
fn isolated(
    program: &str,
    home: &Path,
) -> Command {
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
        .env("HOME", home)
        .env("XDG_DATA_DIRS", home.join("no-system-data"));
    return command;
}

/// What:
///     A new empty home under the folder Cargo gives this test for its files.
/// Why:
///     Each test has its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyHome(name: string): string;
/// ```
fn empty_home(name: &str) -> std::path::PathBuf {
    // `env!("CARGO_TARGET_TMPDIR")` is that folder; `std::process::id()` keeps two runs apart.
    let home = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("{name}-{}", std::process::id()));
    // A killed run may have left it; usually it is not there.
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("make a home");
    return home;
}

/// What:
///     The open mode starts the registered application with the address and ends with success.
///     `#[test]` marks a test.
/// Why:
///     The client waits for this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the open mode opens', () => { });
/// ```
#[test]
fn the_open_mode_opens_the_address_with_the_registered_application() {
    let home = empty_home("open-mode");
    let fixtures = fixtures::make(&home);
    let address = "https://example.test/opened \"here\" #1 雪";
    let child = isolated(SERVER_PROGRAM, &home)
        .args(["--open-with-registered-application", "alpha-browser.desktop", address])
        .spawn()
        .expect("start the open mode");
    // `.success()` is true for exit status 0.
    assert!(ended_in_time(child).success());
    wait_without_a_session("record of the browser", || {
        return std::fs::read_link(&fixtures.plain_record).is_ok();
    });
    let got = std::fs::read_link(&fixtures.plain_record).expect("read the record");
    assert_eq!(got.to_str(), Some(address));
    let _ = std::fs::remove_dir_all(&home);
}

/// What:
///     An application that is not registered ends the open mode with a failure whose words name it.
/// Why:
///     The client passes those words to the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the open mode refuses an unknown application', () => { });
/// ```
#[test]
fn the_open_mode_says_that_an_application_is_not_registered() {
    let home = empty_home("open-mode-unknown");
    // What:     `File::create` makes the file the program's error output goes into.
    // Why:      A file cannot block the program, as a pipe nobody reads could.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const errors = openSync(join(home, 'errors'), 'w');
    // ```
    let errors = home.join("errors");
    let file = std::fs::File::create(&errors).expect("make the error file");
    let child = isolated(SERVER_PROGRAM, &home)
        .args(["--open-with-registered-application", "gone.desktop", "https://example.test/x"])
        .stderr(Stdio::from(file))
        .spawn()
        .expect("start the open mode");
    assert!(!ended_in_time(child).success());
    let said = std::fs::read_to_string(&errors).expect("read the error output");
    assert_eq!(said, "The application gone.desktop is no longer registered.\n");
    let _ = std::fs::remove_dir_all(&home);
}

/// The picker on its own prints how to use it and opens no window.
#[test]
fn the_picker_on_its_own_prints_its_usage() {
    let home = empty_home("usage");
    // `.output()` runs the program and collects what it printed.
    let answered = isolated(env!("CARGO_BIN_EXE_monochromatic-browser-selector"), &home)
        .arg("--help")
        .output()
        .expect("run the picker");
    assert!(answered.status.success());
    assert_eq!(
        String::from_utf8_lossy(&answered.stdout),
        "Usage: monochromatic-browser-selector URL-or-file\n"
    );
    let _ = std::fs::remove_dir_all(&home);
}

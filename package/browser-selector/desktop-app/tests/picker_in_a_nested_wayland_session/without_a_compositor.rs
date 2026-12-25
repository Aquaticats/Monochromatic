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
/// The client's program path.
/// What:
///     `CLIENT_PROGRAM` of the client's harness.
/// Why:
///     Its usage,
/// its libraries and its behavior without a server program are checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_PROGRAM } from './running_client.ts';
/// ```
use crate::running_client::CLIENT_PROGRAM;
/// The words that make the server program the picker on its own.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     Its usage is checked too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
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

/// The client and the picker on its own print how to use the program the desktop runs,
/// and open no window.
#[test]
fn the_client_and_the_picker_on_its_own_print_the_same_usage() {
    let home = empty_home("usage");
    for command in [
        isolated(CLIENT_PROGRAM, &home).arg("--help").output(),
        isolated(SERVER_PROGRAM, &home)
            .args([PICKER_ON_ITS_OWN_ARGUMENT, "--help"])
            .output(),
    ] {
        // `.output()` runs the program and collects what it printed.
        let answered = command.expect("run the program");
        assert!(answered.status.success());
        assert_eq!(
            String::from_utf8_lossy(&answered.stdout),
            "Usage: monochromatic-browser-selector URL-or-file\n"
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// What:
///     What a browser started by the open mode writes on its standard error goes to the open mode's standard
///     output,
///     and the open mode's standard error stays empty.
/// Why:
///     The client reads the open mode's standard error as the words of a failure,
///     from a file of its own memory,
///     and a browser that kept it would write there for as long as it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the browser does not inherit the capture', () => { });
/// ```
#[test]
fn a_browser_the_open_mode_starts_does_not_keep_its_standard_error() {
    let home = empty_home("open-mode-streams");
    let noisy = home.join("noisy-browser");
    fixtures::write_program(
        &noisy,
        "#!/bin/sh\necho 'the browser speaks' >&2\nprintf done > \"$0.done\"\n",
    );
    fixtures::register(
        &home,
        "noisy.desktop",
        "Noisy Browser",
        &format!("\"{}\" %U", noisy.display()),
    );
    let output = home.join("standard-output");
    let errors = home.join("standard-error");
    let child = isolated(SERVER_PROGRAM, &home)
        .args(["--open-with-registered-application", "noisy.desktop", "https://example.test/x"])
        .stdout(Stdio::from(std::fs::File::create(&output).expect("make the output file")))
        .stderr(Stdio::from(std::fs::File::create(&errors).expect("make the error file")))
        .spawn()
        .expect("start the open mode");
    assert!(ended_in_time(child).success());
    wait_without_a_session("the browser's end", || {
        return std::path::PathBuf::from(format!("{}.done", noisy.display())).is_file();
    });
    let written = std::fs::read_to_string(&output).expect("read the output");
    assert!(written.contains("the browser speaks"), "{written}");
    assert_eq!(std::fs::read_to_string(&errors).expect("read the errors"), "");
    let _ = std::fs::remove_dir_all(&home);
}

/// What:
///     The file names of the libraries a text names:
///     the words that hold `.so`,
///     without their folders,
///     each once.
///     The text is a program's mapped files (`/proc/<number>/maps`) or what `ldd` prints.
///     `BTreeSet` is a set kept in order.
/// Why:
///     Both ways of asking name libraries so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const librariesNamedIn = (text: string) => [...new Set(text.split(/\s+/).filter((w) => w.includes('.so')).map(basename))];
/// ```
pub fn libraries_named_in(text: &str) -> Vec<String> {
    let names: std::collections::BTreeSet<String> = text
        .split_whitespace()
        .filter(|word| return word.contains(".so"))
        .filter_map(|word| {
            return Path::new(word)
                .file_name()
                .map(|name| return name.to_string_lossy().into_owned());
        })
        .collect();
    return names.into_iter().collect();
}

/// What:
///     The libraries of `loaded` that are not the C library's own:
///     the C library,
///     its loader,
///     the kernel's shared
///     page and the compiler's runtime library,
///     which the C library's own build and Rust's standard library use.
/// Why:
///     The client must load nothing else:
///     no GIO,
///     Slint,
///     SQLite or fontconfig.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const librariesBeyondTheCLibrarysOwn = (loaded: string[]) => loaded.filter((name) => !allowed(name));
/// ```
pub fn libraries_beyond_the_c_library_s_own(loaded: &[String]) -> Vec<String> {
    return loaded
        .iter()
        .filter(|name| {
            return !(*name == "libc.so.6"
                || *name == "libgcc_s.so.1"
                || name.starts_with("ld-linux")
                || name.starts_with("linux-vdso"));
        })
        .cloned()
        .collect();
}

/// The built client,
/// as the loader reads it,
/// names no library but the C library's own.
#[test]
fn the_built_client_needs_no_library_but_the_c_library_s_own() {
    let home = empty_home("client-libraries");
    // `ldd` asks the loader which libraries the program would load, without running it.
    let answered = isolated("ldd", &home)
        .arg(CLIENT_PROGRAM)
        .output()
        .expect("run ldd");
    assert!(answered.status.success(), "{answered:?}");
    let said = String::from_utf8_lossy(&answered.stdout);
    let loaded = libraries_named_in(&said);
    assert!(loaded.iter().any(|name| return name == "libc.so.6"), "{said}");
    assert_eq!(libraries_beyond_the_c_library_s_own(&loaded), Vec::<String>::new(), "{said}");
    let _ = std::fs::remove_dir_all(&home);
}

/// What:
///     A client with no server program beside it says why and ends with a failure.
/// Why:
///     Without the program there is neither a server nor a picker on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no server program', () => { });
/// ```
#[test]
fn a_client_with_no_server_program_beside_it_says_why_and_fails() {
    let home = empty_home("client-alone");
    let runtime = home.join("runtime");
    std::fs::create_dir_all(&runtime).expect("make a runtime folder");
    let alone = home.join("monochromatic-browser-selector");
    std::fs::copy(CLIENT_PROGRAM, &alone).expect("copy the client");
    let answered = isolated(alone.to_str().expect("a UTF-8 path"), &home)
        .env("XDG_RUNTIME_DIR", &runtime)
        .arg("https://example.test/alone")
        .output()
        .expect("run the client");
    assert!(!answered.status.success());
    let said = String::from_utf8_lossy(&answered.stderr);
    assert!(said.contains("the picker server ended before it answered"), "{said}");
    assert!(said.contains("monochromatic-browser-selector-server could not be run"), "{said}");
    let _ = std::fs::remove_dir_all(&home);
}

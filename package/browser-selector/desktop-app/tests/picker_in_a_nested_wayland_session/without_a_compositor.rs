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
/// The methods GIO adds to a registered application.
/// What:
///     `AppInfoExt` is the trait with `id` and `launch_uris`.
/// Why:
///     The desktop entry tests start an entry and ask for its identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppInfo } from 'gio';
/// ```
use gio::prelude::AppInfoExt;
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
    let home =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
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
        .args([
            "--open-with-registered-application",
            "alpha-browser.desktop",
            address,
        ])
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
        .args([
            "--open-with-registered-application",
            "gone.desktop",
            "https://example.test/x",
        ])
        .stderr(Stdio::from(file))
        .spawn()
        .expect("start the open mode");
    assert!(!ended_in_time(child).success());
    let said = std::fs::read_to_string(&errors).expect("read the error output");
    assert_eq!(
        said,
        "The application gone.desktop is no longer registered.\n"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// What:
///     The helper program this test run built.
///     `env!("CARGO_BIN_EXE_...")` is its path,
///     written into the test while it is built.
/// Why:
///     Its version answer is checked beside the client's and the server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_PROGRAM = import.meta.env.CARGO_BIN_EXE;
/// ```
const HELPER_PROGRAM: &str = env!("CARGO_BIN_EXE_monochromatic-browser-selector-file-pages-holder");

/// What:
///     Each released program prints its own name and the package's version for `--version`,
///     with an empty environment and from an empty folder.
///     A second word after `--version` changes nothing.
/// Why:
///     A release asks each program for its version,
///     and a version question starts nothing and writes no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('each program prints its name and the package version', () => { });
/// ```
#[test]
fn each_program_prints_its_name_and_the_package_version() {
    let folder = empty_home("versions");
    let cases: [(&str, &str, &[&str]); 8] = [
        (
            CLIENT_PROGRAM,
            "monochromatic-browser-selector",
            &["--version"],
        ),
        (
            CLIENT_PROGRAM,
            "monochromatic-browser-selector",
            &["--version", "extra"],
        ),
        (
            SERVER_PROGRAM,
            "monochromatic-browser-selector-server",
            &["--version"],
        ),
        (
            SERVER_PROGRAM,
            "monochromatic-browser-selector-server",
            &["--version", "extra"],
        ),
        (
            HELPER_PROGRAM,
            "monochromatic-browser-selector-file-pages-holder",
            &["--version"],
        ),
        (
            HELPER_PROGRAM,
            "monochromatic-browser-selector-file-pages-holder",
            &["--version", "extra"],
        ),
        (
            SERVER_PROGRAM,
            "monochromatic-browser-selector",
            &[PICKER_ON_ITS_OWN_ARGUMENT, "--version"],
        ),
        (
            SERVER_PROGRAM,
            "monochromatic-browser-selector",
            &[PICKER_ON_ITS_OWN_ARGUMENT, "--version", "extra"],
        ),
    ];
    for (program, name, arguments) in cases {
        // What:     `Command::new(program)` describes the program by its path;
        //           `.env_clear()` removes every inherited variable,
        //           `.current_dir(&folder)` runs it in the empty folder,
        //           `.args(arguments)` passes the words of the case,
        //           and `.output()` runs it and collects its output and status.
        // Why:      A release asks with nothing set and the answer must touch no file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answered = spawnSync(program, arguments, { env: {}, cwd: folder });
        // ```
        let answered = Command::new(program)
            .env_clear()
            .current_dir(&folder)
            .args(arguments)
            .output()
            .expect("run the program");
        assert!(
            answered.status.success(),
            "{name} ended with {}: {}",
            answered.status,
            String::from_utf8_lossy(&answered.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&answered.stdout),
            format!("{name} {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(String::from_utf8_lossy(&answered.stderr), "");
    }
    // `.read_dir(&folder).count()` counts the folder's entries; `usize` is the count's type (not `u32` or `u64`).
    let entries = std::fs::read_dir(&folder).expect("list the folder").count();
    assert_eq!(entries, 0, "a version question wrote a file");
    let _ = std::fs::remove_dir_all(&folder);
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
///     What a browser started by the open mode writes on its standard error goes to the open mode's standard output,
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
    let address = "https://example.test/x";
    // `cp` is the browser: it complains on its standard error that the address is no file, then copies the mark.
    // A script of the test's own would never start where AppArmor holds GIO's launcher to installed programs.
    let mark = home.join("mark");
    std::fs::write(&mark, "").expect("write the mark");
    let opened = home.join("opened");
    std::fs::create_dir(&opened).expect("make the folder of the copy");
    fixtures::register(
        &home,
        "noisy.desktop",
        "Noisy Browser",
        &format!(
            "/usr/bin/cp \"--target-directory={}\" -- %U \"{}\"",
            opened.display(),
            mark.display()
        ),
    );
    let output = home.join("standard-output");
    let errors = home.join("standard-error");
    let child = isolated(SERVER_PROGRAM, &home)
        .args([
            "--open-with-registered-application",
            "noisy.desktop",
            address,
        ])
        .stdout(Stdio::from(
            std::fs::File::create(&output).expect("make the output file"),
        ))
        .stderr(Stdio::from(
            std::fs::File::create(&errors).expect("make the error file"),
        ))
        .spawn()
        .expect("start the open mode");
    assert!(ended_in_time(child).success());
    wait_without_a_session("the browser's end", || {
        return opened.join("mark").is_file();
    });
    let written = std::fs::read_to_string(&output).expect("read the output");
    assert!(written.contains(address), "{written}");
    assert_eq!(
        std::fs::read_to_string(&errors).expect("read the errors"),
        ""
    );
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
///     its mathematics library (which the linker names on arm64 and not on x64),
///     its loader and the index of libraries that loader reads,
///     the kernel's shared page and the compiler's runtime library,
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
                || *name == "libm.so.6"
                || *name == "libgcc_s.so.1"
                || name.starts_with("ld-linux")
                || *name == "ld.so.cache"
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
    assert!(
        loaded.iter().any(|name| return name == "libc.so.6"),
        "{said}"
    );
    assert_eq!(
        libraries_beyond_the_c_library_s_own(&loaded),
        Vec::<String>::new(),
        "{said}"
    );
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
    // The client asks for a Wayland desktop first and only looks at the name of one,
    // so a name is enough to reach the start of the server.
    let answered = isolated(alone.to_str().expect("a UTF-8 path"), &home)
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("WAYLAND_DISPLAY", "wayland-0")
        .arg("https://example.test/alone")
        .output()
        .expect("run the client");
    assert!(!answered.status.success());
    let said = String::from_utf8_lossy(&answered.stderr);
    assert!(
        said.contains("the picker server ended before it answered"),
        "{said}"
    );
    assert!(
        said.contains("monochromatic-browser-selector-server could not be run"),
        "{said}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// The desktop file name the install task writes.
const DESKTOP_ENTRY_DESKTOP_ID: &str = "monochromatic.browser-selector.desktop";
/// An address with quotes,
/// spaces,
/// a number sign,
/// a percent sign and a non-Latin character.
const DESKTOP_ENTRY_TEST_ADDRESS: &str = "https://example.test/a \"b\" 'c' #d %e 雪";
/// The environment variable naming the TypeScript module under test.
const DESKTOP_ENTRY_MODULE_ENVIRONMENT: &str = "BROWSER_SELECTOR_DESKTOP_ENTRY_MODULE";
/// The environment variable naming the client path passed to the module.
const DESKTOP_ENTRY_CLIENT_ENVIRONMENT: &str = "BROWSER_SELECTOR_DESKTOP_ENTRY_CLIENT";
/// The Node program that prints the Exec value for one client path.
const DESKTOP_ENTRY_NODE_PROGRAM: &str = "const { pathToFileURL } = await import('node:url');\nconst { execValueForClientAt } = await import(pathToFileURL(process.env.BROWSER_SELECTOR_DESKTOP_ENTRY_MODULE).href);\nprocess.stdout.write(execValueForClientAt(process.env.BROWSER_SELECTOR_DESKTOP_ENTRY_CLIENT));";
/// The filter naming the helper test this test binary spawns for GIO.
const GIO_LAUNCH_HELPER_FILTER: &str = "serves_as_the_gio_launch_helper_for_the_desktop_entry_test";
/// The environment variable telling the helper which desktop entry to launch.
const GIO_LAUNCH_HELPER_DESKTOP_ID_ENVIRONMENT: &str = "BROWSER_SELECTOR_GIO_LAUNCH_DESKTOP_ID";
/// The environment variable telling the helper which address to open.
const GIO_LAUNCH_HELPER_ADDRESS_ENVIRONMENT: &str = "BROWSER_SELECTOR_GIO_LAUNCH_ADDRESS";
/// The environment variable telling the helper which record to wait for.
const GIO_LAUNCH_HELPER_RECORD_ENVIRONMENT: &str = "BROWSER_SELECTOR_GIO_LAUNCH_RECORD";
/// The environment variable carrying GIO's start helper recording path to the replacement helper.
const GIO_LAUNCH_RECORD_ENVIRONMENT: &str = "BROWSER_SELECTOR_GIO_LAUNCH_RECORD_PATH";
/// A stand-in client that records its argument and its parent program,
/// then moves its record into place.
const DESKTOP_ENTRY_RECORDING_CLIENT: &str = "#!/bin/sh\n{\n  printf 'arg1=%s\\n' \"$1\"\n  printf 'argc=%s\\n' \"$#\"\n  printf 'ppid=%s\\n' \"$PPID\"\n  printf 'parent_comm=%s\\n' \"$(cat /proc/$PPID/comm)\"\n} > \"$HOME/client-record.writing\" && mv \"$HOME/client-record.writing\" \"$HOME/client-record\"\n";
/// A stand-in for GIO's start helper that records the first program GIO asks to start,
/// then replaces itself with that program.
/// It is Python so it is not a shell that could blur the check.
const GIO_LAUNCH_DESKTOP_RECORDER: &str = "#!/usr/bin/python3\nimport os\nimport sys\nwith open(os.environ['BROWSER_SELECTOR_GIO_LAUNCH_RECORD_PATH'], 'ab') as record:\n    record.write(os.fsencode(sys.argv[1]) + b'\\n')\nos.execv(sys.argv[1], sys.argv[1:])\n";

/// What:
///     The Exec value the install script's TypeScript function makes for `client_path`.
/// Why:
///     The test calls the same function the install task calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execValueForClientAt(clientPath: string): string;
/// ```
fn exec_value_for_client_path(client_path: &Path) -> String {
    // `join` makes the module path from the package folder Cargo gives this test.
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("bin/desktop-entry-exec-line.ts");
    // `Command::new("node")` starts Node with its TypeScript stripping mode and our module.
    let answered = Command::new("node")
        .args([
            "--input-type=module-typescript",
            "--eval",
            DESKTOP_ENTRY_NODE_PROGRAM,
        ])
        .env(DESKTOP_ENTRY_MODULE_ENVIRONMENT, &module)
        .env(DESKTOP_ENTRY_CLIENT_ENVIRONMENT, client_path)
        .output()
        .expect("run node on the desktop entry builder");
    assert!(
        answered.status.success(),
        "node failed: {}",
        String::from_utf8_lossy(&answered.stderr)
    );
    // `String::from_utf8` turns Node's captured bytes into Rust text.
    return String::from_utf8(answered.stdout).expect("the Exec value is UTF-8");
}

/// What:
///     A disposable home with a stand-in client at `client_path`,
///     a desktop entry whose Exec value is `exec_value`,
///     the user association that registers it,
///     and GIO's recording start helper.
/// Why:
///     Each test opens its address through a real desktop entry and GIO.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareDesktopEntry(home: string, dataHome: string, configHome: string, clientPath: string, execValue: string): void;
/// ```
fn prepare_desktop_entry(
    home: &Path,
    data_home: &Path,
    config_home: &Path,
    client_path: &Path,
    exec_value: &str,
) {
    std::fs::create_dir_all(client_path.parent().expect("the client has a folder"))
        .expect("make the client's folder");
    fixtures::write_program(client_path, DESKTOP_ENTRY_RECORDING_CLIENT);
    let applications = data_home.join("applications");
    std::fs::create_dir_all(&applications).expect("make the applications folder");
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Browser Selector\nExec={exec_value}\n\
         Terminal=false\nMimeType=x-scheme-handler/http;x-scheme-handler/https;\n"
    );
    std::fs::write(applications.join(DESKTOP_ENTRY_DESKTOP_ID), entry)
        .expect("write the desktop entry");
    std::fs::create_dir_all(config_home).expect("make the configuration folder");
    let associations = format!(
        "[Added Associations]\nx-scheme-handler/http={DESKTOP_ENTRY_DESKTOP_ID};\n\
         x-scheme-handler/https={DESKTOP_ENTRY_DESKTOP_ID};\n"
    );
    std::fs::write(config_home.join("mimeapps.list"), associations)
        .expect("write the associations");
    fixtures::write_program(
        &home.join("gio-launch-desktop-recorder"),
        GIO_LAUNCH_DESKTOP_RECORDER,
    );
    std::fs::create_dir_all(home.join("no-system-data")).expect("make the empty data folder");
}

/// What:
///     Opens `address` through GIO from a fresh helper process,
///     checks what GIO was asked to start and what the stand-in client received,
///     and checks that the client's parent is not a shell.
/// Why:
///     This is the user boundary:
///     the desktop entry decides which program GIO starts
///     and the address must arrive unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openThroughGio(home: string, dataHome: string, configHome: string, expectedProgram: string, address: string): void;
/// ```
fn open_through_gio(
    home: &Path,
    data_home: &Path,
    config_home: &Path,
    expected_launched_program: &str,
    address: &str,
) {
    let launch_record = home.join("launched-program");
    let client_record = home.join("client-record");
    // `current_exe` is this test binary; the helper is a fresh copy of it.
    let helper_program = std::env::current_exe().expect("the test binary path");
    let mut helper = Command::new(&helper_program);
    helper
        .args(["--ignored", "--nocapture", GIO_LAUNCH_HELPER_FILTER])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("PATH is set"))
        .env("LANG", "C.UTF-8")
        .env("HOME", home)
        .env("XDG_DATA_HOME", data_home)
        .env("XDG_CONFIG_HOME", config_home)
        .env("XDG_DATA_DIRS", home.join("no-system-data"))
        .env(
            "GIO_LAUNCH_DESKTOP",
            home.join("gio-launch-desktop-recorder"),
        )
        .env(GIO_LAUNCH_RECORD_ENVIRONMENT, &launch_record)
        .env(
            GIO_LAUNCH_HELPER_DESKTOP_ID_ENVIRONMENT,
            DESKTOP_ENTRY_DESKTOP_ID,
        )
        .env(GIO_LAUNCH_HELPER_ADDRESS_ENVIRONMENT, address)
        .env(GIO_LAUNCH_HELPER_RECORD_ENVIRONMENT, &client_record)
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    let child = helper.spawn().expect("start the GIO launch helper");
    let status = ended_in_time(child);
    assert!(
        status.success(),
        "the GIO launch helper ended with {status}"
    );
    let launched = std::fs::read_to_string(&launch_record).expect("read the launch record");
    assert_eq!(
        launched.trim_end(),
        expected_launched_program,
        "GIO starts the program the entry names"
    );
    let record = std::fs::read_to_string(&client_record).expect("read the client record");
    let lines: Vec<&str> = record.lines().collect();
    assert_eq!(lines.len(), 4, "{record}");
    assert_eq!(
        lines[0],
        format!("arg1={address}"),
        "the address arrived unchanged"
    );
    assert_eq!(lines[1], "argc=1", "the address is one argument");
    assert!(
        lines[2].starts_with("ppid="),
        "a pid was recorded: {record}"
    );
    let parent_comm = lines[3]
        .strip_prefix("parent_comm=")
        .expect("the parent program name is recorded");
    // GLib detaches a launched program, so its parent can be a reaper such as mvm's goproc
    // rather than the helper process; a shell that did not exec would still be the parent.
    // The first process adopts what lost its parent, and in a container it can be a shell itself:
    // on a Namespace machine it is `bash`.
    // The parent is asked for its name and not for its program file:
    // an ordinary user may not read the latter when the parent is the system's first process.
    assert!(
        lines[2] == "ppid=1" || !["sh", "dash", "bash"].contains(&parent_comm),
        "a shell stood between GIO and the client: {parent_comm}"
    );
}

/// What:
///     The helper process `open_through_gio` starts:
///     it finds the test desktop entry through GIO,
///     opens the address with it,
///     and stays alive until the stand-in client has written its record.
/// Why:
///     A fresh process sees the test's XDG folders before GLib reads them once,
///     and waits until the stand-in client has written its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('GIO launch helper', () => { });
/// ```
#[test]
#[ignore = "run as a helper process by the desktop entry tests"]
fn serves_as_the_gio_launch_helper_for_the_desktop_entry_test() {
    // What:     `let Ok(desktop_id) = ... else { return; };` takes the identifier out of the answer, or leaves the
    //           function when the variable is not set.
    // Why:      `test.wayland` runs every ignored test, this one too, and then nobody asked for a helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const desktopId = process.env[NAME]; if (desktopId === undefined) return;
    // ```
    let Ok(desktop_id) = std::env::var(GIO_LAUNCH_HELPER_DESKTOP_ID_ENVIRONMENT) else {
        return;
    };
    let address = std::env::var(GIO_LAUNCH_HELPER_ADDRESS_ENVIRONMENT)
        .expect("the helper is given its address");
    let record = std::env::var(GIO_LAUNCH_HELPER_RECORD_ENVIRONMENT)
        .expect("the helper is given its record path");
    let application = gio::AppInfo::all_for_type("x-scheme-handler/http")
        .into_iter()
        .find(|application| {
            return application
                .id()
                .is_some_and(|identifier| return identifier.as_str() == desktop_id);
        })
        .expect("the test desktop entry is registered");
    application
        .launch_uris(&[address.as_str()], gio::AppLaunchContext::NONE)
        .expect("GIO launches the desktop entry");
    wait_without_a_session("the stand-in client's record", || {
        return Path::new(&record).is_file();
    });
}

/// What:
///     An ordinary install path's desktop entry names the client itself,
///     GIO starts it directly with the address unchanged,
///     and the client's parent is not a shell.
/// Why:
///     Each link should not start a shell before the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the ordinary desktop entry starts the client without a shell', () => { });
/// ```
#[test]
fn the_desktop_entry_runs_an_ordinary_client_without_a_shell() {
    let home = empty_home("desktop-entry-ordinary");
    let data_home = home.join("xdg-data");
    let config_home = home.join("xdg-config");
    let client = home.join("bin").join("monochromatic-browser-selector");
    let exec_value = exec_value_for_client_path(&client);
    assert_eq!(
        exec_value,
        format!("{} %u", client.display()),
        "the ordinary path names the client directly"
    );
    prepare_desktop_entry(&home, &data_home, &config_home, &client, &exec_value);
    open_through_gio(
        &home,
        &data_home,
        &config_home,
        client.to_str().expect("a UTF-8 client path"),
        DESKTOP_ENTRY_TEST_ADDRESS,
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// What:
///     A client path with a space,
///     a percent field-code start and a double quote keeps the shell form,
///     and GIO still delivers the address unchanged.
/// Why:
///     Such a path cannot be written unquoted in the Exec key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a path that needs quoting keeps the shell form', () => { });
/// ```
#[test]
fn the_desktop_entry_keeps_the_shell_for_a_client_path_that_needs_quoting() {
    let home = empty_home("desktop-entry-shell");
    let data_home = home.join("xdg-data");
    let config_home = home.join("xdg-config");
    let client = home
        .join("bin with space %f and \"quote\"")
        .join("monochromatic-browser-selector");
    let exec_value = exec_value_for_client_path(&client);
    assert!(
        exec_value.starts_with("/bin/sh -c "),
        "the path needed the shell form: {exec_value}"
    );
    assert!(
        exec_value.contains("%%f"),
        "the percent sign is doubled for the desktop entry: {exec_value}"
    );
    prepare_desktop_entry(&home, &data_home, &config_home, &client, &exec_value);
    open_through_gio(
        &home,
        &data_home,
        &config_home,
        "/bin/sh",
        DESKTOP_ENTRY_TEST_ADDRESS,
    );
    let _ = std::fs::remove_dir_all(&home);
}

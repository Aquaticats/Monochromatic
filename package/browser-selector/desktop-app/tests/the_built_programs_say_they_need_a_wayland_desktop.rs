//! What:
//!     Starts the built browser selector programs with `DISPLAY` set and neither `WAYLAND_DISPLAY` nor
//!     `WAYLAND_SOCKET`.
//! Why:
//!     The browser selector speaks Wayland alone on Linux.
//!     Where no Wayland desktop is offered it says in plain words that it needs a Wayland desktop
//!     and ends with a failing status,
//!     even when an X11 display is offered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the built programs where there is no Wayland', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// What:
///     The words every window program must say when no Wayland desktop is offered.
/// Why:
///     The client,
///     the server and the picker on its own all open windows and must name the desktop they
///     need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEEDS_WAYLAND = 'needs a Wayland desktop';
/// ```
const NEEDS_WAYLAND: &str = "needs a Wayland desktop";

/// What:
///     Starts the built program with an empty environment,
///     an X11 display offered,
///     and its own home and runtime folders.
/// Why:
///     `env_clear` removes `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` of the computer that runs the test,
///     so an X11 server is offered and must not be taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runWithX11Offered = (program: string, args: string[]): ChildProcessOutput => { ... };
/// ```
fn run_with_x11_offered(
    program: &str,
    arguments: &[&str],
) -> std::process::Output {
    return run_with_x11_offered_and(program, arguments, |_| {}, &[]);
}

/// What:
///     As `run_with_x11_offered`,
///     with `prepare_runtime` making files in the runtime folder before the start and `extra_environment`
///     adding variables beside the display,
///     home and runtime folder.
///     `impl FnOnce(&std::path::Path)` is any function that takes the runtime folder once.
///     `&[(&str, &str)]` lends a list of names with values.
/// Why:
///     A test tells apart a socket from an ordinary file and sees what empty variables do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithX11OfferedAnd(program: string, args: string[], prepareRuntime: (runtime: string) => void, extra: [string, string][]): Output;
/// ```
fn run_with_x11_offered_and(
    program: &str,
    arguments: &[&str],
    prepare_runtime: impl FnOnce(&std::path::Path),
    extra_environment: &[(&str, &str)],
) -> std::process::Output {
    // What: `tempfile::tempdir_in(...)` makes a disposable folder inside the given folder, removed when the
    //     value goes out of use; `env!("CARGO_TARGET_TMPDIR")` is the build folder's temporary folder.
    // Why: The program gets its own home and runtime folder under the build folder and leaves nothing behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mkdtempSync(join(CARGO_TARGET_TMPDIR, 'browser-selector-'));
    // ```
    let folder = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a disposable home");
    let runtime = folder.path().join("runtime");
    std::fs::create_dir(&runtime).expect("make a runtime folder");
    // `prepare_runtime(&runtime)` lends the runtime folder to the test's setup before the program starts.
    prepare_runtime(&runtime);
    let standard_output = folder.path().join("stdout");
    let standard_error = folder.path().join("stderr");
    // What: `Command::new(program)` describes a program; each `.env...` sets one variable and `.spawn()`
    //     starts it. `.stdout(...)` and `.stderr(...)` send the two streams into files, which cannot block
    //     the program the way an unread pipe could.
    // Why: The test runs the built program as a person would, not a function inside it, and reads what it
    //     printed after it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, arguments, { env: { DISPLAY: ':99', HOME: folder, XDG_RUNTIME_DIR: runtime }, stdio: ['ignore', out, err] });
    // ```
    let mut child = std::process::Command::new(program)
        .args(arguments)
        .env_clear()
        .env("DISPLAY", ":99")
        .env("HOME", folder.path())
        .env("XDG_RUNTIME_DIR", &runtime)
        .envs(extra_environment.iter().copied())
        .stdout(std::process::Stdio::from(
            std::fs::File::create(&standard_output).expect("make the output file"),
        ))
        .stderr(std::process::Stdio::from(
            std::fs::File::create(&standard_error).expect("make the error file"),
        ))
        .spawn()
        .expect("the built program can be started");
    // What: `Instant::now()` takes a moment that only moves forward; `try_wait()` answers a status once the
    //     program ended or nothing while it runs; `loop` with `break value` repeats until a break.
    // Why: A program that hangs must fail the test instead of holding it forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // for (;;) { const status = child.tryWait(); if (status) break status; if (late) { child.kill(); throw new Error(...); } await sleep(20); }
    // ```
    let began = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("ask about the program") {
            break status;
        }
        if began.elapsed() > std::time::Duration::from_secs(20) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{program} did not end without Wayland");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    // What: `Output { ... }` builds the record `std::process::Output` of a finished program: its status,
    //     its standard output and its standard error.
    // Why: The test reads all three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, stdout: readFileSync(out), stderr: readFileSync(err) };
    // ```
    return std::process::Output {
        status,
        stdout: std::fs::read(&standard_output).expect("read the program's output"),
        stderr: std::fs::read(&standard_error).expect("read the program's errors"),
    };
}

/// What:
///     The client,
///     the server and the picker on its own each name the Wayland desktop they need and end failing.
/// Why:
///     A desktop starts the client for a link,
///     the server keeps the picker,
///     and the picker on its own shows a window when no server can be used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('each window program says it needs a Wayland desktop', () => { });
/// ```
#[test]
fn each_window_program_says_it_needs_a_wayland_desktop() {
    // What: `[(&str, &[&str]); 3]` is a fixed list of three pairs, each a program path and its arguments.
    // Why: All three programs open a window and must answer the same way without Wayland.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = [[CLIENT, ['https://example.test/needs-wayland']], [SERVER, []], [SERVER, [ON_ITS_OWN, '...']]];
    // ```
    let cases: [(&str, &[&str]); 3] = [
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector"),
            &["https://example.test/needs-wayland"],
        ),
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector-server"),
            &[],
        ),
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector-server"),
            &[
                browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT,
                "https://example.test/needs-wayland",
            ],
        ),
    ];
    // What: `Vec::new()` starts an empty list; `messages.push(...)` appends one sentence per program.
    // Why: The programs must say it in the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const messages: string[] = [];
    // ```
    let mut messages: Vec<String> = Vec::new();
    for (program, arguments) in cases {
        let output = run_with_x11_offered(program, arguments);
        assert!(
            !output.status.success(),
            "{program} ended with success: {:?}",
            output.status
        );
        assert_eq!(
            output.stdout,
            b"",
            "{program} printed on standard output: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        // What: `String::from_utf8(...).expect(...)` turns the captured bytes into text; `.trim_end()`
        //     drops the trailing line end; `.to_owned()` copies it into an owned text.
        // Why: The message is read as text and compared across the three programs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stderr = new TextDecoder().decode(output.stderr);
        // ```
        let stderr = String::from_utf8(output.stderr).expect("the message is UTF-8");
        assert!(
            stderr.contains(NEEDS_WAYLAND),
            "{program} did not say it needs a Wayland desktop: {stderr}"
        );
        messages.push(stderr.trim_end().to_owned());
    }
    // What: `.windows(2)` walks every adjacent pair; `.all(|pair| ...)` is true when the test holds for
    //     each pair.
    // Why: All three programs say it in the same words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(messages.every((message) => message === messages[0]), `... ${messages}`);
    // ```
    assert!(
        messages.windows(2).all(|pair| return pair[0] == pair[1]),
        "the programs say it in different words: {messages:?}"
    );
}

/// What:
///     Each window program says it needs a Wayland desktop when its runtime folder holds an ordinary file named
///     `wayland-0` and no Wayland variable is set.
/// Why:
///     Only a real socket reaches a compositor,
///     so a file of the usual name must not be taken for a desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an ordinary file named wayland-0 is no socket', () => { });
/// ```
#[test]
fn an_ordinary_file_named_wayland_0_is_no_socket() {
    let cases: [(&str, &[&str]); 3] = [
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector"),
            &["https://example.test/wayland-file"],
        ),
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector-server"),
            &[],
        ),
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector-server"),
            &[
                browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT,
                "https://example.test/wayland-file",
            ],
        ),
    ];
    for (program, arguments) in cases {
        let output = run_with_x11_offered_and(
            program,
            arguments,
            |runtime| {
                std::fs::write(runtime.join("wayland-0"), b"")
                    .expect("write an ordinary file named wayland-0");
            },
            &[],
        );
        assert!(
            !output.status.success(),
            "{program} ended with success: {:?}",
            output.status
        );
        let stderr = String::from_utf8(output.stderr).expect("the message is UTF-8");
        assert!(
            stderr.contains(NEEDS_WAYLAND),
            "{program} did not say it needs a Wayland desktop: {stderr}"
        );
    }
}

/// What:
///     Each window program says it needs a Wayland desktop when `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` are empty
///     and no socket named `wayland-0` stands in its runtime folder.
/// Why:
///     Empty Wayland variables with no usual socket name no desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('empty Wayland variables without the usual socket need a Wayland desktop', () => { });
/// ```
#[test]
fn empty_wayland_variables_without_the_usual_socket_need_a_wayland_desktop() {
    let cases: [(&str, &[&str]); 3] = [
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector"),
            &["https://example.test/empty-wayland"],
        ),
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector-server"),
            &[],
        ),
        (
            env!("CARGO_BIN_EXE_monochromatic-browser-selector-server"),
            &[
                browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT,
                "https://example.test/empty-wayland",
            ],
        ),
    ];
    for (program, arguments) in cases {
        let output = run_with_x11_offered_and(
            program,
            arguments,
            |_| {},
            &[("WAYLAND_DISPLAY", ""), ("WAYLAND_SOCKET", "")],
        );
        assert!(
            !output.status.success(),
            "{program} ended with success: {:?}",
            output.status
        );
        let stderr = String::from_utf8(output.stderr).expect("the message is UTF-8");
        assert!(
            stderr.contains(NEEDS_WAYLAND),
            "{program} did not say it needs a Wayland desktop: {stderr}"
        );
    }
}

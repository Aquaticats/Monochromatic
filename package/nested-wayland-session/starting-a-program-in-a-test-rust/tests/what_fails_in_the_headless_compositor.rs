//! What a test is told when the program it started does not do what a window program does:
//! it ends without a window,
//! never shows one,
//! ends with a failure or never ends,
//! that a session left behind is ended,
//! and that a failed test keeps its logs and a picture.
//!
//! Run through
//! `pants --no-pantsd export-codegen //package/nested-wayland-session/starting-a-program-in-a-test-rust:test.wayland`,
//! which builds the compositor first.
//! The window tests of the terminal and of the file manager cover a program that does what it should.

use monochromatic_empty_home as _;

/// The crate under test.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
/// Why:
///     The window tests write it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '../dist/final/node/index.mjs';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;
/// Set a file's permission bits.
/// What:
///     `PermissionsExt` is the Unix addition to `std::fs::Permissions` that builds one from mode bits.
/// Why:
///     A fixture program has to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod } from 'node:fs/promises';
/// ```
use std::os::unix::fs::PermissionsExt;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     A test of a wait that must fail shortens the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const limitMs: number = 5_000`.
/// ```
use std::time::Duration;

/// What:
///     How long the waits that must fail are given.
///     `from_secs(5)` builds the `Duration` from a count of seconds.
/// Why:
///     Long enough for the compositor to start its program on a slow runner,
///     short enough that the test does not sit for the usual minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_LIMIT_MS = 5_000;
/// ```
const SHORT_LIMIT: Duration = Duration::from_secs(5);

/// What:
///     Writes a shell script into the test's folder and makes it executable.
///     `&headless::TestFolder` and `&str` lend the folder and the script's text;
///     `->` names the type of the answer,
///     `String`,
///     owned text.
/// Why:
///     Each test starts a program that fails in its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureProgram(folder: TestFolder, script: string): string
/// ```
fn fixture_program(
    folder: &headless::TestFolder,
    script: &str,
) -> String {
    // `.join` appends a name to the folder's path.
    let program: std::path::PathBuf = folder.path.join("fixture-program");
    // What:     `std::fs::write` writes a whole file and `.expect(text)` stops the test with that text on failure.
    //           `format!` builds text from a template; the `!` marks a macro, code that writes code, and
    //           `{script}` is the variable of that name. `&program` lends the path.
    // Why:      The first line makes the system run the file with the shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(program, `#!/bin/sh\n${script}\n`);
    // ```
    std::fs::write(&program, format!("#!/bin/sh\n{script}\n")).expect("write the fixture program");
    // What:     `from_mode(0o755)` is "owner may write, everyone may read and run"; `0o` starts an octal number.
    // Why:      A file that cannot be run is not a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(program, 0o755);
    // ```
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("make the fixture program executable");
    // What:     `.to_str()` views the path as text, `None` when it is not valid UTF-8, and `.to_owned()` copies it.
    // Why:      `start` takes the program's path as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return program;
    // ```
    return program
        .to_str()
        .expect("the fixture's path is text")
        .to_owned();
}

/// What:
///     A test that a wait for a window fails when the program ends without one,
///     also with exit status 0.
///     `#[ignore = "..."]` leaves it out of an ordinary run and says why,
///     and `#[should_panic(expected = "...")]` passes it only when it stops with that text.
/// Why:
///     A program that returns at once must not pass a window test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => session.waitUntil('window', ...)).toThrow('before any window');
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
#[should_panic(expected = "before any window of the fixture")]
fn a_program_that_ends_without_a_window_fails_the_wait_for_one() {
    // What:     `env!("CARGO_TARGET_TMPDIR")` is a folder under Cargo's build folder for a test's files, written
    //           into the test while it is built. `::` walks a path of names, as `.` walks an object.
    // Why:      A start needs the test's folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using folder = headless.TestFolder.create(buildFolderForTests, 'ends-without-a-window');
    // ```
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "ends-without-a-window");
    // What:     `let mut` declares a local that may change. `&folder` lends the record and `&[]` an empty list.
    // Why:      The wait below moves the session's state on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = headless.start(folder, '/bin/true', []);
    // ```
    let mut session: headless::Session = headless::start(&folder, "/bin/true", &[]);
    // What:     `|current| ...` is a function without a name that takes the session.
    // Why:      It asks for a window that will never be there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session.waitUntil('window of the fixture', (current) => current.windows().startsWith('ok 1'));
    // ```
    session.wait_until("window of the fixture", |current| {
        return current.windows().starts_with("ok 1");
    });
}

/// What:
///     A test that a wait for a window fails at its limit when the program runs and draws none.
/// Why:
///     A program that hangs before its window must not hang the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => session.waitUntil(...)).toThrow('no window of the fixture within 5s');
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
#[should_panic(expected = "no window of the fixture within 5s")]
fn a_program_that_never_shows_a_window_fails_the_wait_at_its_limit() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "never-shows-a-window");
    // A program that runs and opens no window; it ends by itself if the test fails to end it.
    let program: String = fixture_program(&folder, "exec sleep 120");
    // The started program.
    let mut session: headless::Session = headless::start(&folder, &program, &[]);
    // What:     `session.step_limit = ...` changes the record's field.
    // Why:      The wait below is meant to fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session.stepLimit = SHORT_LIMIT_MS;
    // ```
    session.step_limit = SHORT_LIMIT;
    // The wait that has to give up.
    session.wait_until("window of the fixture", |current| {
        return current.windows().starts_with("ok 1");
    });
}

/// What:
///     A test that an end with a failure fails the test,
///     with the status named.
/// Why:
///     The window tests require exit status 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => session.waitForEnd()).toThrow('the program ended with exit status: 3');
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
#[should_panic(expected = "the program ended with exit status: 3")]
fn a_program_that_ends_with_a_failure_fails_the_test() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "ends-with-a-failure");
    // A program that ends with status 3.
    let program: String = fixture_program(&folder, "exit 3");
    // What:     `.wait_for_end()` waits, requires status 0 and answers the program's log.
    //           `let _log` with a leading underscore says the answer is not used.
    // Why:      The wait itself has to fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // headless.start(folder, program, []).waitForEnd();
    // ```
    let _log: String = headless::start(&folder, &program, &[]).wait_for_end();
}

/// What:
///     A test that a wait for the end fails at its limit when the program keeps running.
/// Why:
///     A program that ignores the request to end must not hang the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => session.waitForEnd()).toThrow('the program did not end within 5s');
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
#[should_panic(expected = "the program did not end within 5s")]
fn a_program_that_never_ends_fails_the_wait_for_its_end() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "never-ends");
    // A program that keeps running.
    let program: String = fixture_program(&folder, "exec sleep 120");
    // The started program.
    let mut session: headless::Session = headless::start(&folder, &program, &[]);
    // The wait below is meant to fail.
    session.step_limit = SHORT_LIMIT;
    // The wait that has to give up.
    let _log: String = session.wait_for_end();
}

/// What:
///     A test that dropping a session ends the compositor's program.
/// Why:
///     A test that fails halfway must leave no program running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// session[Symbol.dispose](); expect(existsSync(`/proc/${pid}`)).toBe(false);
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn a_program_still_running_when_its_session_is_dropped_is_ended() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "dropped-while-running");
    // What:     The script writes its process number (`$$`) into a file in its `HOME`, whole, by writing
    //           another name and renaming it, and then becomes `sleep` with the same number.
    // Why:      The test has to know which process to look for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = fixtureProgram(folder, 'echo $$ >"$HOME/number.new"; mv ...; exec sleep 120');
    // ```
    let program: String = fixture_program(
        &folder,
        "echo $$ >\"$HOME/number.new\" && mv \"$HOME/number.new\" \"$HOME/number\"\nexec sleep 120",
    );
    // Where the script writes its number.
    let number_file: std::path::PathBuf = folder.home().join("number");
    // The started program.
    let mut session: headless::Session = headless::start(&folder, &program, &[]);
    // Wait until the program has said which process it is.
    session.wait_until("process number of the fixture", |_current| {
        return number_file.exists();
    });
    // What:     `read_to_string` reads the file and `.trim()` drops the newline. `Path::new(...)` views text as
    //           a path; `/proc/<number>` exists exactly while that process does.
    // Why:      The check before the drop shows the look can see the process at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processFolder = `/proc/${readFileSync(numberFile, 'utf8').trim()}`;
    // ```
    let number: String = std::fs::read_to_string(&number_file).expect("read the process number");
    let process_folder: String = format!("/proc/{}", number.trim());
    assert!(
        std::path::Path::new(&process_folder).exists(),
        "the fixture program runs"
    );
    // What:     `drop(session)` ends the record here and runs its clean-up.
    // Why:      The clean-up is what is tested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session[Symbol.dispose]();
    // ```
    drop(session);
    // `!` before a value is "not".
    assert!(
        !std::path::Path::new(&process_folder).exists(),
        "the fixture program is ended with its session"
    );
}

/// What:
///     The first bytes of every PNG picture.
///     `[u8; 4]` is an array of exactly four bytes,
///     the sibling of the growable `Vec<u8>`,
///     and `b'P'` is the byte of the character `P`.
/// Why:
///     A file that starts with them is a picture,
///     not an empty or a text file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PNG_SIGNATURE = new Uint8Array([0x89, 0x50, 0x4e, 0x47]);
/// ```
const PNG_SIGNATURE: [u8; 4] = [0x89, b'P', b'N', b'G'];

/// What:
///     A test that fails a wait on purpose,
///     in a thread of its own so that the failure ends that thread and not this test,
///     and then reads what was kept.
/// Why:
///     The logs and the picture are what a person has of a red window test in CI.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'keeps the logs and a picture of a failed test', skip: !askedFor, fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn a_failed_test_keeps_the_logs_and_a_picture_of_the_window() {
    // `::new` makes the test's folders; `env!` is the folder Cargo gives a test for its files.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "keeps-its-evidence");
    let program: String = fixture_program(&folder, "echo started\nexec sleep 120");
    // What:     `std::thread::scope` runs threads that may use the locals of this function and waits for
    //           them; `|scope| { ... }` is a function without a name that receives the thing that starts them.
    //           `scope.spawn(...)` starts one, `.join()` waits for it and answers "its value or the panic
    //           that ended it", and `.is_err()` asks whether it was the panic.
    // Why:      The thread fails as a test does: its values are dropped while the panic unwinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = await runSeparately(() => { ... }).then(() => false, () => true);
    // ```
    let failed: bool = std::thread::scope(|scope| {
        return scope
            .spawn(|| {
                let mut session: headless::Session = headless::start(&folder, &program, &[]);
                session.step_limit = SHORT_LIMIT;
                session.wait_until("window of the fixture", |current| {
                    return current.windows().starts_with("ok 1");
                });
            })
            .join()
            .is_err();
    });
    assert!(failed, "the wait for a window that never comes fails");
    // What:     `std::path::Path::new` views a text as a path, `.join` appends to it, `.file_name()` is the
    //           last name of a path as "a name or nothing" and `.expect(text)` takes the name or stops the
    //           test with that text.
    // Why:      The evidence of a test lies under the checkout, in a folder named as its own folder is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = join(crateFolder, '../../../target/window-test-evidence/from-the-tests', basename(folder.path));
    // ```
    let evidence: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../target/window-test-evidence/from-the-tests")
        .join(
            folder
                .path
                .file_name()
                .expect("the test's folder has a name"),
        );
    // `std::fs::read_to_string` reads a whole file as text.
    let program_log: String =
        std::fs::read_to_string(evidence.join("program.log")).expect("the program's log was kept");
    assert!(
        program_log.contains("started"),
        "the program's log: {program_log}"
    );
    assert!(
        evidence.join("compositor.log").is_file(),
        "the compositor's log was kept"
    );
    // `std::fs::read` reads a whole file as bytes, a `Vec<u8>`.
    let picture: Vec<u8> =
        std::fs::read(evidence.join("window.png")).expect("the picture of the window was kept");
    // `.starts_with` compares the file's first bytes; `&` lends the array.
    assert!(picture.starts_with(&PNG_SIGNATURE), "the picture is a PNG");
    // What:     `std::fs::remove_dir_all` removes a folder with what is in it; `.expect` as above.
    // Why:      This failure is expected, so nothing of it stays for a person to look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(evidence, { recursive: true });
    // ```
    std::fs::remove_dir_all(&evidence).expect("remove the evidence of an expected failure");
}

/// What:
///     A program that is timed and ends before any window.
/// Why:
///     A timing that went on,
///     or counted no window as one,
///     would call a program that never shows one fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(compositor.timeToFirstWindow({ path: '/bin/true' })).rejects.toThrow('before it showed a window');
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
#[should_panic(expected = "before it showed a window")]
fn a_timed_program_that_ends_without_a_window_fails_the_timing() {
    // The test's folders.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "timed-without-window");
    // The compositor programs are timed in.
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    // What:     `"/bin/true".into()` turns the text into the path the field holds; `Vec::new()` is an empty list.
    // Why:      `true` ends at once with status 0 and opens nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = { path: '/bin/true', arguments: [], environment: [] };
    // ```
    let program: headless::TimedProgram = headless::TimedProgram {
        path: "/bin/true".into(),
        arguments: Vec::new(),
        environment: Vec::new(),
    };
    compositor.time_to_first_window(&program);
}

//! What the client does when the server it meets cannot serve it:
//! a server of another build,
//! of another desktop session,
//! one that cannot be started,
//! and ones that never answer.

/// The name of a server's desktop session.
/// What:
///     `desktop_session` names it from the display's socket and the server's home.
/// Why:
///     The request this file sends itself has to name the older server's session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { desktopSession } from './fixtures.ts';
/// ```
use crate::fixtures::desktop_session;
/// The fixtures' way of writing a program.
/// What:
///     `write_program` writes a script and makes it executable.
/// Why:
///     The stand-in servers are scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeProgram } from './fixtures.ts';
/// ```
use crate::fixtures::write_program;
/// The client's program.
/// What:
///     The path Cargo built it at.
/// Why:
///     Some tests copy it beside a stand-in server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_PROGRAM } from './running_client.ts';
/// ```
use crate::running_client::CLIENT_PROGRAM;
/// The client's desk.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Every test uses one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Desk } from './running_client.ts';
/// ```
use crate::running_client::Desk;
/// The server's program.
/// What:
///     The path Cargo built it at.
/// Why:
///     The server of another build is a changed copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM } from './running_server.ts';
/// ```
use crate::running_server::SERVER_PROGRAM;
/// Wait for a condition that no window shows.
/// What:
///     `wait_without_a_session` asks a closure until it answers true,
/// within a bound.
/// Why:
///     A server starting to listen changes no window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithoutASession } from './running_server.ts';
/// ```
use crate::running_server::wait_without_a_session;
/// The identity of this build.
/// What:
///     `BUILD_ID` of the package's library.
/// Why:
///     The copy of the server gets another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUILD_ID } from '@monochromatic-dev/browser-selector/identity-of-this-build';
/// ```
use browser_selector::identity_of_this_build::BUILD_ID;
/// The words that make the server program the picker on its own.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     The stand-in servers hand those calls to the real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
/// The server program's file name.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     A stand-in stands under it beside a copy of the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM_NAME } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// The socket between a client and a server.
/// What:
///     The shared crate's connection module.
/// Why:
///     A test talks to the older server itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector-shared/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server as connection;
/// Send one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     The test's own request is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::write_message;
/// A request.
/// What:
///     `Request` of the shared crate.
/// Why:
///     The test asks the older server for a window of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The permission bits of a file.
/// What:
///     `PermissionsExt` adds Unix permission bits to the standard permissions.
/// Why:
///     The changed copy of the server must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `chmodSync(path, 0o755)`.
/// ```
use std::os::unix::fs::PermissionsExt;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     Programs are named by one.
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
///     The changed copy's path is handed back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     A copy of the server program that holds another build identity:
///     every place its bytes hold this build's
///     identity holds a changed one.
///     Answers the copy's path and the changed identity.
///     `(PathBuf, String)` is a pair.
/// Why:
///     A server of another build without building the package a second time:
///     everything but the identity is the
///     server that is shipped.
///     The test that uses it first checks that the copy takes the changed identity as its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serverOfAnotherBuild(folder: string): [program: string, identity: string];
/// ```
fn server_of_another_build(folder: &Path) -> (PathBuf, String) {
    // What:     `std::fs::read` reads the whole program as bytes.
    // Why:      The identity is replaced in them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(SERVER_PROGRAM);
    // ```
    let mut bytes = std::fs::read(SERVER_PROGRAM).expect("read the server program");
    // What:     The identity is hexadecimal text; its first digit becomes another one, so the length stays.
    //           `.chars().enumerate().map(...)` walks the characters with their places and `.collect()` joins them.
    // Why:      A change of length would move everything after it in the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const other = (BUILD_ID[0] === '0' ? '1' : '0') + BUILD_ID.slice(1);
    // ```
    let other: String = BUILD_ID
        .chars()
        .enumerate()
        .map(|(place, digit)| {
            if place > 0 {
                return digit;
            }
            if digit == '0' {
                return '1';
            }
            return '0';
        })
        .collect();
    // `.windows(n)` walks every run of `n` bytes; `.filter(...)` keeps the places where it is the identity.
    let places: Vec<usize> = bytes
        .windows(BUILD_ID.len())
        .enumerate()
        .filter(|(_, run)| return *run == BUILD_ID.as_bytes())
        .map(|(place, _)| return place)
        .collect();
    assert!(
        !places.is_empty(),
        "the server program does not hold its build identity as bytes"
    );
    for place in places {
        // `.copy_from_slice(...)` writes the new bytes over that run.
        bytes[place..place + other.len()].copy_from_slice(other.as_bytes());
    }
    let copies = folder.join("another-build");
    std::fs::create_dir_all(&copies).expect("make the folder of the other build");
    let program = copies.join(SERVER_PROGRAM_NAME);
    std::fs::write(&program, bytes).expect("write the server of another build");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("make the copy executable");
    return (program, other);
}

/// What:
///     A copy of the client beside a stand-in server script.
/// Why:
///     The client starts the program beside its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientBeside(folder: string, standIn: string): string;
/// ```
fn client_beside_a_stand_in(
    folder: &Path,
    stand_in: &str,
) -> PathBuf {
    let copies = folder.join("beside-a-stand-in");
    std::fs::create_dir_all(&copies).expect("make the copies' folder");
    let client = copies.join("monochromatic-browser-selector");
    std::fs::copy(CLIENT_PROGRAM, &client).expect("copy the client");
    write_program(&copies.join(SERVER_PROGRAM_NAME), stand_in);
    return client;
}

/// A stand-in server that hands the picker on its own to the real program and otherwise does `$instead`.
/// It is a stand-in:
/// no real server ends or waits this way on purpose.
fn stand_in_server(instead: &str) -> String {
    // What:     `format!` fills `{instead}` in; `{{` would write a brace.
    // Why:      The two stand-ins differ in what they do when started as a server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `#!/bin/sh\n...${instead}`;
    // ```
    return format!(
        "#!/bin/sh\nif [ \"$1\" = \"$ON_ITS_OWN\" ]; then exec \"$REAL_SERVER\" \"$@\"; fi\n{instead}\n"
    );
}

/// What:
///     Starts the client beside a stand-in server,
///     expects the picker on its own with the reason said,
///     cancels it
///     and checks the client ended with success.
/// Why:
///     Every way a server cannot be used ends the same way for the user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectThePickerOnItsOwn(desk: Desk, client: string, reason: string): void;
/// ```
fn expect_the_picker_on_its_own(
    desk: &mut Desk,
    client: &Path,
    reason: &str,
) {
    let mut command = desk.command(client);
    command
        .arg("https://example.test/a \"link\" #on-its-own 雪")
        .env("ON_ITS_OWN", PICKER_ON_ITS_OWN_ARGUMENT)
        .env("REAL_SERVER", SERVER_PROGRAM);
    let mut started = desk.start(command);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Alpha Browser");
    let said = started.said();
    assert!(said.contains(reason), "{said}");
    assert!(
        said.contains("the picker runs on its own instead"),
        "{said}"
    );
    desk.hosting.key("esc");
    started.succeeded();
    desk.hosting.wait_for_windows(0);
}

/// What:
///     A running server of another build is replaced,
///     with its open window left alone,
///     and the newer client's
///     link gets its window from the newer server.
/// Why:
///     This is what an install of a newer build meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an older server is replaced', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_of_another_build_is_replaced_and_the_link_still_gets_its_window() {
    let mut desk = Desk::new("client-replaces-a-server");
    let (program, identity) = server_of_another_build(&desk.hosting.folder.path);
    let command = desk.command(&program);
    let mut older = desk.start(command);
    let address =
        connection::address_for_runtime_folder(&desk.hosting.runtime).expect("an address");
    let open = std::cell::RefCell::new(None);
    wait_without_a_session("the older server", || {
        open.replace(connection::connect(&address).ok());
        return open.borrow().is_some();
    });
    let mut connected = open.into_inner().expect("a connection");
    // The control: the copy serves a request of the changed identity, so it is a server of another build.
    let request = Request {
        build_id: identity.into_bytes(),
        desktop_session: desktop_session(
            &desk.hosting.runtime.join(&desk.display),
            &desk.hosting.folder.home(),
        ),
        focus_permission: Default::default(),
        current_folder: desk.hosting.folder.home().into_os_string(),
        arguments: vec!["https://example.test/open-on-the-older".into()],
    };
    write_message(&mut connected, &request.to_fields()).expect("send a request");
    desk.hosting.wait_for_windows(1);
    desk.hosting
        .wait_for_text("https://example.test/open-on-the-older");
    let mut client = desk.client("https://example.test/from-the-newer-build");
    desk.hosting.wait_for_windows(2);
    desk.hosting
        .wait_for_text("https://example.test/from-the-newer-build");
    assert_eq!(client.said(), "", "{}", older.said());
    let newer = desk.listening_server();
    assert_ne!(Ok(newer), i32::try_from(older.child.id()));
    assert_eq!(desk.server_processes(Path::new(SERVER_PROGRAM)), [newer]);
    let older_said = older.said();
    assert!(
        older_said.contains("from another build: accepting no more requests"),
        "{older_said}"
    );
    // Closing the test's connection closes the older server's window, and the older server ends.
    drop(connected);
    desk.hosting.wait_for_windows(1);
    older.succeeded();
    desk.hosting.key("esc");
    client.succeeded();
    desk.end_the_servers();
}

/// What:
///     A server that shows its windows in another desktop session leaves the link to a picker on its own,
///     which
///     opens in the client's session.
/// Why:
///     The window must appear where the link was opened.
///     The other session is the same compositor under a second name,
///     which is another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('another desktop session', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_of_another_desktop_session_leaves_the_link_to_a_picker_on_its_own() {
    let mut desk = Desk::new("client-other-session");
    let mut here = desk.client("https://example.test/here");
    desk.hosting.wait_for_windows(1);
    let server = desk.listening_server();
    // `symlink` makes a second name for the compositor's socket.
    std::os::unix::fs::symlink(
        desk.hosting.runtime.join(&desk.display),
        desk.hosting.runtime.join("wayland-by-another-name"),
    )
    .expect("make a second name of the display");
    let mut command = desk.command(Path::new(CLIENT_PROGRAM));
    command
        .arg("https://example.test/elsewhere")
        .env("WAYLAND_DISPLAY", "wayland-by-another-name");
    let mut elsewhere = desk.start(command);
    desk.hosting.wait_for_windows(2);
    desk.hosting.wait_for_text("https://example.test/elsewhere");
    let said = elsewhere.said();
    assert!(said.contains("another desktop session"), "{said}");
    // The client's process is now the server program as the picker on its own.
    let line = std::fs::read(format!("/proc/{}/cmdline", elsewhere.child.id()))
        .expect("read the process's command line");
    let words: Vec<&[u8]> = line.split(|byte| return *byte == 0).collect();
    assert_eq!(words.get(1), Some(&PICKER_ON_ITS_OWN_ARGUMENT.as_bytes()));
    assert_eq!(
        words.get(2),
        Some(&b"https://example.test/elsewhere".as_slice())
    );
    assert_eq!(desk.listening_server(), server);
    desk.hosting.key("esc");
    desk.hosting.wait_for_windows(1);
    desk.hosting.key("esc");
    desk.hosting.wait_for_windows(0);
    here.succeeded();
    elsewhere.succeeded();
    desk.end_the_servers();
}

/// What:
///     A server program that ends before it answers leaves the link to a picker on its own.
/// Why:
///     A link always opens a picker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a server that ends', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_that_ends_before_it_answers_leaves_the_link_to_a_picker_on_its_own() {
    let mut desk = Desk::new("client-server-ends");
    let client = client_beside_a_stand_in(
        &desk.hosting.folder.path,
        &stand_in_server("echo 'a stand-in server that ends at once' >&2\nexit 1"),
    );
    expect_the_picker_on_its_own(&mut desk, &client, "ended before it answered");
    // Its words are in the log, which the reason names.
    assert!(
        desk.server_log()
            .contains("a stand-in server that ends at once")
    );
}

/// What:
///     A server that runs and never answers is given up after the wait,
///     and the picker on its own opens.
/// Why:
///     The wait for a server is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a silent server', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_that_never_answers_is_given_up_after_the_wait() {
    let mut desk = Desk::new("client-server-silent");
    // It ends by itself a little after the client's wait.
    let client =
        client_beside_a_stand_in(&desk.hosting.folder.path, &stand_in_server("exec sleep 15"));
    let began = std::time::Instant::now();
    expect_the_picker_on_its_own(&mut desk, &client, "did not answer within 10 seconds");
    assert!(began.elapsed() >= std::time::Duration::from_secs(10));
}

/// What:
///     A server that cannot be started at all leaves the link to a picker on its own.
/// Why:
///     Here the log's name is a folder,
///     which the start refuses,
///     also for the system's administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no log, no server', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_server_that_cannot_be_started_leaves_the_link_to_a_picker_on_its_own() {
    let mut desk = Desk::new("client-server-unstartable");
    std::fs::create_dir_all(desk.log_path()).expect("put a folder where the log goes");
    expect_the_picker_on_its_own(
        &mut desk,
        Path::new(CLIENT_PROGRAM),
        "the picker server could not be started",
    );
    assert!(desk.server_processes(Path::new(SERVER_PROGRAM)).is_empty());
}

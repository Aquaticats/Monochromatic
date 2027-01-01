//! The real client with the real server:
//! how a link travels from the desktop to the browser.

/// The fixture browsers' tools.
/// What:
///     The module `fixtures`:
/// writing programs and registering browsers.
/// Why:
///     Some tests replace a fixture browser with one that says more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from './fixtures.ts';
/// ```
use crate::fixtures;
/// The client's program.
/// What:
///     The path Cargo built it at.
/// Why:
///     Tests with their own environment or arguments start it themselves.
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
///     The tests look for its processes.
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
///     Processes and records appear without a window changing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithoutASession } from './running_server.ts';
/// ```
use crate::running_server::wait_without_a_session;
/// The method that makes a file's `file://` address.
/// What:
///     `FileExt` is GIO's trait with `for_path` and `uri`.
/// Why:
///     The picker makes the address the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathToFileURL } from 'node:url';
/// ```
use gio::prelude::FileExt;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     Programs and records are named by one.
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
///     Record files are named after the programs that write them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// An address with quotes,
/// spaces,
/// a number sign and a character outside the Latin script.
const HOSTILE_LINK: &str = "https://example.test/a \"b\" 'c' #d 雪";

/// A file name with the same,
/// for a relative path.
const HOSTILE_PAGE: &str = "a \"b\" 'c' #d 雪.html";

/// What:
///     A browser that records its arguments,
///     its current folder,
///     one variable of its environment,
///     its parent's number and its own,
///     Wayland's activation token,
///     which holds the permission to take the focus,
///     then stays until a file named `<program>.stop` appears,
///     at most a minute.
///     `"$0"` is the script's own path.
/// Why:
///     The records show what the browser got and from whom,
///     and that it runs on after the server ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAYING_BROWSER = '#!/bin/sh ...';
/// ```
const STAYING_BROWSER: &str = "#!/bin/sh\n\
printf '%s\\0' \"$@\" > \"$0.writing\" && mv \"$0.writing\" \"$0.arguments\"\n\
printf '%s\\n%s\\n%s\\n%s\\n%s\\n%s\\n' \"$(pwd -P)\" \"$MARKER\" \"$PPID\" \"$$\" \"${XDG_ACTIVATION_TOKEN-unset}\" \"${DESKTOP_STARTUP_ID-unset}\" > \"$0.surroundings.writing\" && mv \"$0.surroundings.writing\" \"$0.surroundings\"\n\
tries=0\n\
while [ ! -e \"$0.stop\" ] && [ \"$tries\" -lt 600 ]; do sleep 0.1; tries=$((tries + 1)); done\n\
printf ended > \"$0.ended\"\n";

/// What:
///     The record file `<program>.<kind>`.
/// Why:
///     The fixture browsers name their records after themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = (program: string, kind: string) => `${program}.${kind}`;
/// ```
fn record(
    program: &Path,
    kind: &str,
) -> PathBuf {
    return PathBuf::from(format!("{}.{kind}", program.display()));
}

/// What:
///     The number of a process's parent,
///     from the fourth field of `/proc/<number>/stat`,
///     or nothing when there is no such process or it is only a record of an ended one (state `Z`).
/// Why:
///     A browser that runs on has a parent that is not the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentOfARunningProcess(process: number): number | undefined;
/// ```
fn parent_of_a_running_process(process: i32) -> Option<i32> {
    // What:     The file holds "number (name) state parent ..."; the name may hold spaces and parentheses, so the
    //           fields are counted after its last `)`. `.rsplit_once(')')?` splits there, and `?` answers nothing.
    // Why:      See above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [state, parent] = stat.slice(stat.lastIndexOf(')') + 2).split(' ');
    // ```
    let stat = std::fs::read_to_string(format!("/proc/{process}/stat")).ok()?;
    let (_, after_the_name) = stat.rsplit_once(')')?;
    let mut fields = after_the_name.split_whitespace();
    if fields.next()? == "Z" {
        return None;
    }
    return fields.next()?.parse().ok();
}

/// What:
///     With no server running,
///     the client starts one and its window appears;
///     a second client is served by the same server process,
///     and both end with success when their windows are cancelled.
/// Why:
///     The server is started once and kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one server for two links', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_link_starts_the_server_and_the_next_link_is_served_by_it() {
    let mut desk = Desk::new("client-starts-the-server");
    assert!(desk.server_processes(Path::new(SERVER_PROGRAM)).is_empty());
    let mut first = desk.client("https://example.test/first");
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("https://example.test/first");
    let server = desk.listening_server();
    let mut second = desk.client("https://example.test/second");
    desk.hosting.wait_for_windows(2);
    desk.hosting.wait_for_text("https://example.test/second");
    assert_eq!(desk.listening_server(), server);
    assert_eq!(desk.server_processes(Path::new(SERVER_PROGRAM)), [server]);
    let log = desk.server_log();
    assert_eq!(log.matches("window opened").count(), 2, "{log}");
    desk.hosting.key("esc");
    desk.hosting.wait_for_windows(1);
    desk.hosting.key("esc");
    first.succeeded();
    second.succeeded();
    desk.hosting.wait_for_windows(0);
    assert_eq!(first.said(), "");
    assert_eq!(second.said(), "");
    desk.end_the_servers();
}

/// What:
///     Two clients started at once with no server get one server and two windows.
/// Why:
///     Both start a server;
///     only one can hold the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two clients at once', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn two_links_at_once_with_no_server_get_one_server_and_two_windows() {
    let mut desk = Desk::new("two-clients-at-once");
    let mut first = desk.client("https://example.test/at-once-1");
    let mut second = desk.client("https://example.test/at-once-2");
    desk.hosting.wait_for_windows(2);
    desk.hosting.wait_for_text("https://example.test/at-once-1");
    desk.hosting.wait_for_text("https://example.test/at-once-2");
    let server = desk.listening_server();
    // The server that lost the address ends by itself.
    wait_without_a_session("one server", || {
        return desk.server_processes(Path::new(SERVER_PROGRAM)) == [server];
    });
    desk.hosting.key("esc");
    desk.hosting.wait_for_windows(1);
    desk.hosting.key("esc");
    first.succeeded();
    second.succeeded();
    desk.end_the_servers();
}

/// What:
///     The plain row records exactly the address,
///     for a link with quotes,
///     spaces,
///     a number sign and a non-Latin character,
///     and for a relative path read against the client's folder.
///     For a file,
///     GIO hands a `%u` application the local path in place of the `file:` address it was given,
///     so the path is what that browser records.
/// Why:
///     The client starts the program that opens it,
///     with the server's arguments unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the plain browser gets the address', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_plain_row_gets_the_exact_link_and_a_relative_path_of_the_client_s_folder() {
    let mut desk = Desk::new("client-plain-row");
    let mut link = desk.client(HOSTILE_LINK);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Alpha Browser");
    desk.hosting.key("enter");
    link.succeeded();
    desk.hosting.wait_for_windows(0);
    assert_eq!(desk.hosting.opened_by_the_plain_browser(), HOSTILE_LINK);
    let pages = desk.hosting.folder.home().join("pages of #1");
    std::fs::create_dir_all(&pages).expect("make the client's folder");
    std::fs::write(pages.join(HOSTILE_PAGE), "<title>Fixture</title>").expect("write a page");
    std::fs::remove_file(&desk.hosting.fixtures.plain_record).expect("forget the first address");
    let mut command = desk.command(Path::new(CLIENT_PROGRAM));
    command.arg(HOSTILE_PAGE).current_dir(&pages);
    let mut relative = desk.start(command);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Alpha Browser");
    desk.hosting.key("enter");
    relative.succeeded();
    // What GIO makes of the address of a file for this application: the file's full path.
    let path = pages.join(HOSTILE_PAGE);
    assert_eq!(Path::new(&desk.hosting.opened_by_the_plain_browser()), path);
    desk.end_the_servers();
}

/// What:
///     A profile row's browser gets the exact arguments,
///     the client's current folder and environment (not the server's,
///     which the first client started),
///     is started by the client,
///     and runs on after the server ended.
/// Why:
///     The browser belongs to the desktop's call,
///     never to the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the profile browser belongs to the client', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_profile_row_gives_the_browser_the_client_s_surroundings_and_it_outlives_the_server() {
    let mut desk = Desk::new("client-profile-row");
    let browser = desk.hosting.fixtures.helium_wrapper.clone();
    fixtures::write_program(&browser, STAYING_BROWSER);
    // The first client starts the server, with its own folder and variable.
    let mut starting = desk.command(Path::new(CLIENT_PROGRAM));
    starting
        .arg("https://example.test/starts-the-server")
        .env("MARKER", "of the first client");
    let mut first = desk.start(starting);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Helium · Work");
    desk.hosting.key("esc");
    first.succeeded();
    desk.hosting.wait_for_windows(0);
    let server = desk.listening_server();
    let pages = desk.hosting.folder.home().join("pages of #1");
    std::fs::create_dir_all(&pages).expect("make the client's folder");
    std::fs::write(pages.join(HOSTILE_PAGE), "<title>Fixture</title>").expect("write a page");
    let mut command = desk.command(Path::new(CLIENT_PROGRAM));
    command
        .arg(HOSTILE_PAGE)
        .current_dir(&pages)
        .env("MARKER", "of the second \"client\" #2 雪")
        .env("XDG_ACTIVATION_TOKEN", "a-permission-of-this-test");
    let mut second = desk.start(command);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Helium · Work");
    desk.hosting.key("down");
    desk.hosting.key("down");
    desk.hosting.key("enter");
    second.succeeded();
    desk.hosting.wait_for_windows(0);
    let arguments = desk.hosting.started_with(&browser);
    let data = std::fs::canonicalize(&desk.hosting.fixtures.helium_data).expect("the profile data");
    let address = gio::File::for_path(pages.join(HOSTILE_PAGE))
        .uri()
        .to_string();
    assert_eq!(
        arguments,
        [
            "fixed argument".to_owned(),
            format!("--user-data-dir={}", data.display()),
            "--profile-directory=Profile 7".to_owned(),
            address,
        ]
    );
    let surroundings = record(&browser, "surroundings");
    wait_without_a_session("the browser's surroundings", || {
        return surroundings.is_file();
    });
    let written = std::fs::read_to_string(&surroundings).expect("read the surroundings");
    let lines: Vec<&str> = written.lines().collect();
    assert_eq!(lines.len(), 6, "{written}");
    // The permission to take the focus went to the picker's window and not to the browser.
    assert_eq!(&lines[4..], ["unset", "unset"]);
    let pages_as_the_system_names_them =
        std::fs::canonicalize(&pages).expect("the client's folder");
    assert_eq!(Path::new(lines[0]), pages_as_the_system_names_them);
    assert_eq!(lines[1], "of the second \"client\" #2 雪");
    let parent_at_its_start: i32 = lines[2].parse().expect("a process number");
    assert_ne!(
        parent_at_its_start, server,
        "the server started the browser"
    );
    let process: i32 = lines[3].parse().expect("a process number");
    desk.end_the_servers();
    // An ending process gives up its program's name first and is a running one for a moment longer.
    wait_without_a_session("end of the server's process", || {
        return parent_of_a_running_process(server).is_none();
    });
    let parent = parent_of_a_running_process(process).expect("the browser still runs");
    assert_ne!(parent, server);
    assert!(!record(&browser, "ended").exists(), "the browser was ended");
    std::fs::write(record(&browser, "stop"), "").expect("tell the browser to end");
    wait_without_a_session("the browser's end", || {
        return record(&browser, "ended").is_file();
    });
}

/// What:
///     A browser removed while its window is open is reported in that window with its path,
///     and another row still works.
/// Why:
///     The client reports what it could not start,
///     and the server's window stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing program shows why', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_browser_that_cannot_be_started_shows_why_and_another_row_still_works() {
    let mut desk = Desk::new("client-missing-browser");
    let mut client = desk.client("https://example.test/missing");
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Helium · Work");
    std::fs::remove_file(&desk.hosting.fixtures.helium_wrapper).expect("remove the browser");
    desk.hosting.key("down");
    desk.hosting.key("down");
    desk.hosting.key("enter");
    desk.hosting.wait_for_text(&format!(
        "Could not open Helium · Work. {} could not be started: No such file or directory",
        desk.hosting.fixtures.helium_wrapper.display()
    ));
    desk.hosting.wait_for_windows(1);
    desk.hosting.key("up");
    desk.hosting.key("up");
    desk.hosting.key("enter");
    client.succeeded();
    desk.hosting.wait_for_windows(0);
    assert_eq!(
        desk.hosting.opened_by_the_plain_browser(),
        "https://example.test/missing"
    );
    desk.end_the_servers();
}

/// What:
///     A plain row whose application is gone shows the words of the program that opens it,
///     captured by the client,
///     and another row still works.
/// Why:
///     The words of a waited-for program reach the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a failed waited-for program shows its words', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_plain_row_that_fails_shows_the_program_s_words_and_another_row_still_works() {
    let mut desk = Desk::new("client-failing-application");
    let mut client = desk.client("https://example.test/unregistered");
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Alpha Browser");
    let applications = desk.hosting.folder.home().join(".local/share/applications");
    std::fs::remove_file(applications.join("alpha-browser.desktop"))
        .expect("remove the application");
    desk.hosting.key("enter");
    desk.hosting.wait_for_text(
        "Could not open Alpha Browser. The application alpha-browser.desktop is no longer registered.",
    );
    desk.hosting.key("down");
    desk.hosting.key("down");
    desk.hosting.key("enter");
    client.succeeded();
    let browser = desk.hosting.fixtures.helium_wrapper.clone();
    let arguments = desk.hosting.started_with(&browser);
    assert_eq!(
        arguments.last().map(String::as_str),
        Some("https://example.test/unregistered")
    );
    desk.end_the_servers();
}

/// What:
///     The permission to take the focus reaches the window from Wayland's activation token,
///     and an older X11 startup identifier gives none.
/// Why:
///     The client reads Wayland's variable from its environment and puts it into the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('focus permission', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_client_s_focus_permission_reaches_its_window() {
    let mut desk = Desk::new("client-focus-permission");
    let mut clients = Vec::new();
    for (number, variable) in ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"]
        .into_iter()
        .enumerate()
    {
        let mut command = desk.command(Path::new(CLIENT_PROGRAM));
        command
            .arg("https://example.test/focus")
            .env(variable, "a-permission-of-this-test");
        clients.push(desk.start(command));
        desk.hosting.wait_for_windows(number + 1);
    }
    let mut plain = desk.client("https://example.test/no-permission");
    desk.hosting.wait_for_windows(3);
    let log = desk.server_log();
    assert_eq!(
        log.matches("window opened with its focus permission\n")
            .count(),
        1,
        "{log}"
    );
    assert_eq!(log.matches("window opened\n").count(), 2, "{log}");
    for left in [2, 1, 0] {
        desk.hosting.key("esc");
        desk.hosting.wait_for_windows(left);
    }
    plain.succeeded();
    for client in &mut clients {
        client.succeeded();
    }
    desk.end_the_servers();
}

/// What:
///     A client started without `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` opens its picker
///     through the socket named `wayland-0` in its runtime folder,
///     and a second client with empty Wayland variables is served by the same server process.
/// Why:
///     Programs started through XWayland take `WAYLAND_DISPLAY` away and hand that environment to the program
///     that opens a link;
///     the link must still reach the desktop's browser selector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client without the Wayland variables reaches the server of the usual socket', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_client_without_the_wayland_variables_reaches_the_server_of_the_usual_socket() {
    let mut desk = Desk::new("client-without-wayland-variables");
    desk.put_the_usual_wayland_socket_in_place();
    let first_link = "https://example.test/without-wayland-variable";
    let mut command = desk.command(Path::new(CLIENT_PROGRAM));
    command.arg(first_link).env_remove("WAYLAND_DISPLAY");
    let mut missing = desk.start(command);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text(first_link);
    desk.hosting.key("enter");
    missing.succeeded();
    desk.hosting.wait_for_windows(0);
    assert_eq!(desk.hosting.opened_by_the_plain_browser(), first_link);
    let server = desk.listening_server();
    let second_link = "https://example.test/without-wayland-variable-second";
    let mut empty_command = desk.command(Path::new(CLIENT_PROGRAM));
    empty_command
        .arg(second_link)
        .env("WAYLAND_DISPLAY", "")
        .env("WAYLAND_SOCKET", "");
    let mut empty = desk.start(empty_command);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text(second_link);
    desk.hosting.key("esc");
    empty.succeeded();
    desk.hosting.wait_for_windows(0);
    assert_eq!(desk.listening_server(), server);
    assert_eq!(missing.said(), "");
    assert_eq!(empty.said(), "");
    desk.end_the_servers();
}

/// What:
///     A client waiting for its window's choice has loaded no library but the C library's own.
/// Why:
///     A client that loads GIO or Slint would start as slowly as the picker does.
///     The running process's maps also show a library it would load only while running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a small client', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_waiting_client_has_loaded_no_library_but_the_c_library_s_own() {
    let mut desk = Desk::new("client-libraries");
    let mut client = desk.client("https://example.test/libraries");
    desk.hosting.wait_for_windows(1);
    let maps = std::fs::read_to_string(format!("/proc/{}/maps", client.child.id()))
        .expect("read the client's mapped files");
    let loaded = crate::without_a_compositor::libraries_named_in(&maps);
    assert!(
        loaded.iter().any(|name| return name.starts_with("libc.so")),
        "{maps}"
    );
    assert_eq!(
        crate::without_a_compositor::libraries_beyond_the_c_library_s_own(&loaded),
        Vec::<String>::new(),
        "{maps}"
    );
    desk.hosting.key("esc");
    client.succeeded();
    desk.end_the_servers();
}

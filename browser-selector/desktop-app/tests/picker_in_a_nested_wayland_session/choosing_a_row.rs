//! What a choice answers,
//! and what the browser gets when the client does as told.

/// The harness,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Each test runs one server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { start } from './running_server.ts';
/// ```
use crate::running_server;
/// The server program's path.
/// What:
///     `SERVER_PROGRAM` of the harness.
/// Why:
///     A plain row names it as the program to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM } from './running_server.ts';
/// ```
use crate::running_server::SERVER_PROGRAM;
/// Reading an answer.
/// What:
///     `answer` of the harness.
/// Why:
///     Each test reads the server's answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './running_server.ts';
/// ```
use crate::running_server::answer;
/// Sending a report.
/// What:
///     `report` of the harness.
/// Why:
///     The test reports as a client does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { report } from './running_server.ts';
/// ```
use crate::running_server::report;
/// The answers.
/// What:
///     `Answer` of the library's shared module.
/// Why:
///     The tests compare with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// Whether to wait.
/// What:
///     `HowToStart` of the shared module.
/// Why:
///     Each kind of row has its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::HowToStart;
/// The client's reports.
/// What:
///     `Report` of the shared module.
/// Why:
///     The tests send them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// The methods of a file object.
/// What:
///     `FileExt` gives `gio::File` its `uri`.
/// Why:
///     The expected address of a local file is made with GIO,
///     as the server makes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathToFileURL } from 'node:url';
/// ```
use gio::prelude::FileExt;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is what an answer's program and arguments are.
/// Why:
///     The expected values are built as such.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;

/// What:
///     An address with quotes,
///     spaces,
///     a number sign and a non-Latin character.
/// Why:
///     Each of them has been lost by some launcher somewhere;
///     it must arrive unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTILE_LINK = 'https://example.test/a "b" \'c\' #d 雪';
/// ```
const HOSTILE_LINK: &str = "https://example.test/a \"b\" 'c' #d 雪";

/// What:
///     The message that ends the arguments of a test's expectation:
///     the parts of a "start" answer.
///     Fails the test when the answer is anything else.
/// Why:
///     Each test below starts from a choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function started(received: Answer | undefined): [HowToStart, string, string[]];
/// ```
fn start_of(received: Option<Answer>) -> (HowToStart, OsString, Vec<OsString>) {
    // What:     `let Some(Answer::Start { ... }) = received else { panic!(...) };` takes the three values out of
    //           the case it expects, and fails the test with the message otherwise. `panic!` ends the test.
    // Why:      A test cannot go on after another answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (received?.name !== 'start') throw new Error(`not a start: ${received}`);
    // ```
    let Some(Answer::Start {
        how,
        program,
        arguments,
    }) = received
    else {
        panic!("not a \"start\" answer: {received:?}");
    };
    return (how, program, arguments);
}

/// What:
///     A plain row answers "wait" with this server program,
///     its opening option,
///     the application's name and the address;
///     running that gives the browser exactly the address,
///     and "started" closes the window and the connection.
///     `#[test]` marks a test and `#[ignore = "..."]` leaves it out of a plain test run.
/// Why:
///     This is the common path of a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a plain row', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_plain_row_is_opened_through_this_program_with_the_address_unchanged() {
    let mut server = running_server::start("plain-row", 300);
    let mut connection = server.send_link(HOSTILE_LINK);
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    // The first row, "Alpha Browser", is selected when a window opens.
    server.key("enter");
    let (how, program, arguments) = start_of(answer(&mut connection));
    assert_eq!(how, HowToStart::WaitUntilItEnds);
    // `canonicalize` resolves links, so two spellings of one file compare equal.
    assert_eq!(
        std::fs::canonicalize(&program).expect("the program exists"),
        std::fs::canonicalize(SERVER_PROGRAM).expect("the built server exists")
    );
    assert_eq!(
        arguments,
        [
            "--open-with-registered-application",
            "alpha-browser.desktop",
            HOSTILE_LINK
        ]
    );
    server.start_as_a_client_would(how, &program, &arguments);
    assert_eq!(server.opened_by_the_plain_browser(), HOSTILE_LINK);
    report(&mut connection, &Report::Started);
    // `None` is the end of the connection.
    assert_eq!(answer(&mut connection), None);
    server.wait_for_windows(0);
}

/// What:
///     A profile row answers "leave" with the browser's own program,
///     the wrapper's argument,
///     the profile's arguments and the address of a file named relative to the client's folder.
/// Why:
///     A named profile is started directly,
///     and a relative path belongs to the client's folder and not the server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a profile row', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_profile_row_is_started_directly_with_a_relative_path_read_from_the_client_s_folder() {
    let mut server = running_server::start("profile-row", 300);
    let pages = server.folder.home().join("pages of #1");
    std::fs::create_dir_all(&pages).expect("make the client's folder");
    let file_name = "a \"b\" 'c' #d 雪.html";
    std::fs::write(pages.join(file_name), "<title>Fixture</title>").expect("write a page");
    let request = server.request(&pages, &[file_name]);
    let mut connection = server.send(&request);
    server.wait_for_windows(1);
    server.wait_for_text("Helium · Work");
    // Two rows down: "Alpha Browser", "Helium", "Helium · Work".
    server.key("down");
    server.key("down");
    server.key("enter");
    let (how, program, arguments) = start_of(answer(&mut connection));
    assert_eq!(how, HowToStart::LeaveItRunning);
    assert_eq!(program, server.fixtures.helium_wrapper.as_os_str());
    // What:     `gio::File::for_path(...).uri()` is the file's address as GIO writes it.
    // Why:      The spaces, quotes, number sign and Chinese character are escaped in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = pathToFileURL(join(pages, fileName)).href;
    // ```
    let address = gio::File::for_path(pages.join(file_name)).uri().to_string();
    assert!(address.contains("%22"), "quotes are escaped in {address}");
    assert!(
        address.contains("%23"),
        "the number sign is escaped in {address}"
    );
    assert!(
        address.contains("%E9%9B%AA"),
        "the character is escaped in {address}"
    );
    let data = std::fs::canonicalize(&server.fixtures.helium_data).expect("the profile data");
    let expected = [
        OsString::from("fixed argument"),
        OsString::from(format!("--user-data-dir={}", data.display())),
        OsString::from("--profile-directory=Profile 7"),
        OsString::from(&address),
    ];
    assert_eq!(arguments, expected);
    server.start_as_a_client_would(how, &program, &arguments);
    // `.clone()` copies the path, so the server can be changed while it is used.
    let browser = server.fixtures.helium_wrapper.clone();
    let got = server.started_with(&browser);
    assert_eq!(got.last(), Some(&address));
    assert_eq!(got.len(), expected.len());
    report(&mut connection, &Report::Started);
    assert_eq!(answer(&mut connection), None);
    server.wait_for_windows(0);
}

/// What:
///     "failed" keeps the window,
///     which shows the message of the picker with the client's text,
///     and the user can choose again.
/// Why:
///     A browser that does not start must not take the link with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a failed start', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_failed_start_keeps_the_window_and_shows_why() {
    let mut server = running_server::start("failed-start", 300);
    let mut connection = server.send_link("https://example.test/fails");
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    server.key("enter");
    start_of(answer(&mut connection));
    // A second press while the client is starting must not ask for a second start.
    server.key("enter");
    report(
        &mut connection,
        &Report::Failed {
            text: "The fixture says \"no\" to #1 雪.".to_owned(),
        },
    );
    server.wait_for_text("Could not open Alpha Browser. The fixture says \"no\" to #1 雪.");
    server.wait_for_windows(1);
    // The window takes another choice, which is answered in full.
    server.key("enter");
    let (_, _, arguments) = start_of(answer(&mut connection));
    assert_eq!(
        arguments.last(),
        Some(&OsString::from("https://example.test/fails"))
    );
    // Escape while the client is still starting: the user gives up.
    server.key("esc");
    assert_eq!(answer(&mut connection), Some(Answer::Done));
    assert_eq!(answer(&mut connection), None);
    server.wait_for_windows(0);
}

/// What:
///     A profile whose folder is gone is reported in the window,
///     and the client is told to start nothing.
/// Why:
///     A browser given a missing profile folder would make an empty profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a vanished profile', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_profile_that_is_gone_is_reported_and_nothing_is_started() {
    let mut server = running_server::start("profile-gone", 300);
    let mut connection = server.send_link("https://example.test/profile-gone");
    server.wait_for_windows(1);
    server.wait_for_text("Helium · Work");
    // `remove_dir` removes the empty folder the fixtures made for the profile.
    std::fs::remove_dir(server.fixtures.helium_data.join("Profile 7")).expect("remove the profile");
    server.key("down");
    server.key("down");
    server.key("enter");
    server.wait_for_text(
        "Could not open Helium · Work. The profile directory is no longer available.",
    );
    // The next answer is the cancel, so no "start" was sent for the gone profile.
    server.key("esc");
    assert_eq!(answer(&mut connection), Some(Answer::Done));
}

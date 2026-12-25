//! The windows of requests:
//! several at once,
//! cancelled,
//! closed,
//! and left behind by a client that disappeared.

/// The harness,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     Each test runs one server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use crate::running_server;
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
///     One test reports when nobody asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { report } from './running_server.ts';
/// ```
use crate::running_server::report;
/// The client's reports.
/// What:
///     `Report` of the shared module.
/// Why:
///     The same test builds one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// Write one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     The same test sends a message that no report type can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::write_message;
/// Writing the registration of another browser.
/// What:
///     `register` of the fixtures.
/// Why:
///     One test adds a browser while the server runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { register } from './fixtures.ts';
/// ```
use crate::fixtures::register;
/// One end of a conversation.
/// What:
///     `Connection` of the library.
/// Why:
///     A helper asks which of two has an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Connection;
/// Read one message.
/// What:
///     `read_message` of the message format.
/// Why:
///     The same helper reads without waiting long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::read_message;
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
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Asking whether an answer has come waits only briefly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment.
/// Why:
///     The slow-file tests measure how long a window waited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     The page whose look at the disk the slow-file tests delay.
///     `&str` is text built into the test.
/// Why:
///     A name with spaces shows the path stays whole.
const SLOW_PAGE: &str = "a page on a slow disk.html";
/// What:
///     How long `strace` delays the page's `statx`,
///     long enough for a web link to show before it ends.
/// Why:
///     The slow-file tests tell the page's window from the web link's by time.
const SLOW_PAGE_DELAY: Duration = Duration::from_secs(6);
/// What:
///     How long the web link's window may take while the page's look waits.
/// Why:
///     A few seconds is far less than the page's delay,
///     so a held-up event loop fails.
const WEB_LINK_LIMIT: Duration = Duration::from_secs(3);
/// What:
///     How long after the page's delay its request has finished,
///     for a test that looks at the server's log afterwards.
/// Why:
///     No event names the end of a request whose client is gone.
const AFTER_THE_DELAY: Duration = Duration::from_secs(1);

/// What:
///     Whether an answer is waiting on `connection`;
///     it is read,
///     and must be "done".
///     The read limit is short,
///     and is set long again afterwards.
/// Why:
///     Of two windows open at once,
///     Escape answers the one that has the keyboard,
///     and the test does not choose which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDone(connection: Connection): boolean;
/// ```
fn has_been_answered_done(connection: &mut Connection) -> bool {
    // What:     `Duration::from_millis(500)` is half a second.
    // Why:      The server wrote the answer before the window went, so it is here already if it is this one's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // connection.setTimeout(500);
    // ```
    connection
        .set_read_limit(Duration::from_millis(500))
        .expect("limit a read");
    // What:     `match` on the `Result` of the read: fields arrived, or the limit passed.
    // Why:      A passed limit means "not this one".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const fields = readMessage(connection); } catch { return false; }
    // ```
    let read = read_message(connection);
    connection
        .set_read_limit(Duration::from_secs(60))
        .expect("limit a read");
    match read {
        Ok(Some(fields)) => {
            assert_eq!(
                Answer::from_fields(fields).expect("an answer"),
                Answer::Done
            );
            return true;
        }
        Ok(None) => panic!("the connection ended without an answer"),
        Err(_) => return false,
    }
}

/// What:
///     Two requests sent one right after the other get two windows,
///     each showing its own link,
///     and each is answered on its own connection.
/// Why:
///     Links can be opened faster than a user chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('two windows', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn two_requests_at_once_get_two_windows_and_each_is_answered() {
    let mut server = running_server::start("two-windows", 300);
    let mut first = server.send_link("https://example.test/first");
    let mut second = server.send_link("https://example.test/second");
    server.wait_for_windows(2);
    server.wait_for_text("https://example.test/first");
    server.wait_for_text("https://example.test/second");
    server.key("esc");
    server.wait_for_windows(1);
    // What:     `let answered_first = ...` asks one connection; exactly one of the two holds the answer.
    // Why:      Escape closed one window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answeredFirst = isDone(first);
    // ```
    let answered_first = has_been_answered_done(&mut first);
    let answered_second = has_been_answered_done(&mut second);
    assert!(answered_first != answered_second, "exactly one window was answered");
    server.key("esc");
    server.wait_for_windows(0);
    // `if ... { &mut second } else { &mut first }` picks the other connection.
    let other = if answered_first {
        &mut second
    } else {
        &mut first
    };
    assert_eq!(answer(other), Some(Answer::Done));
    assert_eq!(answer(other), None);
}

/// Escape and the window's close button both answer "done" and end the connection.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn cancelling_and_closing_answer_done() {
    let mut server = running_server::start("cancel-and-close", 300);
    let mut cancelled = server.send_link("https://example.test/cancelled");
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    server.key("esc");
    assert_eq!(answer(&mut cancelled), Some(Answer::Done));
    assert_eq!(answer(&mut cancelled), None);
    server.wait_for_windows(0);
    let mut closed = server.send_link("https://example.test/closed");
    server.wait_for_windows(1);
    // `close` asks the window to close, as its close button does.
    assert_eq!(server.session.ask("close"), "ok");
    assert_eq!(answer(&mut closed), Some(Answer::Done));
    assert_eq!(answer(&mut closed), None);
    server.wait_for_windows(0);
}

/// What:
///     A client that goes away takes exactly its own window with it,
///     and the server goes on.
/// Why:
///     A killed client must not leave a window behind that answers nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a vanished client', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_client_that_disappears_closes_its_window() {
    let mut server = running_server::start("vanished-client", 300);
    let gone = server.send_link("https://example.test/gone");
    server.wait_for_windows(1);
    let mut staying = server.send_link("https://example.test/staying");
    server.wait_for_windows(2);
    server.wait_for_text("https://example.test/gone");
    // What:     `drop` closes the connection now, as the kernel does for a process that ends.
    // Why:      That is how a client disappears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // gone.destroy();
    // ```
    drop(gone);
    server.wait_for_windows(1);
    server.wait_for_text("https://example.test/staying");
    assert!(!server.texts().contains("https://example.test/gone"));
    server.key("esc");
    assert_eq!(answer(&mut staying), Some(Answer::Done));
    server.wait_for_windows(0);
}

/// What:
///     A client that reports without having been asked,
///     or sends something that is no report,
///     loses its window and its connection,
///     and the server goes on.
/// Why:
///     One broken client must not leave a window behind or take the server down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a broken conversation', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_client_that_breaks_the_conversation_loses_its_window() {
    let mut server = running_server::start("broken-conversation", 300);
    let mut early = server.send_link("https://example.test/early-report");
    server.wait_for_windows(1);
    report(&mut early, &Report::Started);
    assert_eq!(answer(&mut early), None);
    server.wait_for_windows(0);
    let mut garbled = server.send_link("https://example.test/garbled");
    server.wait_for_windows(1);
    // `&[b"nonsense"]` lends a message of one field that names no report.
    write_message(&mut garbled, &[b"nonsense"]).expect("send a garbled report");
    assert_eq!(answer(&mut garbled), None);
    server.wait_for_windows(0);
    let _served = server.send_link("https://example.test/after");
    server.wait_for_windows(1);
}

/// What:
///     A home without any registered browser gets a window that says so.
/// Why:
///     A window with no rows and no words would look broken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('no browsers', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_desktop_without_browsers_says_so() {
    let mut server = running_server::start_with_prepared_home("no-browsers", 300, |home| {
        let applications = home.join(".local/share/applications");
        for entry in ["alpha-browser.desktop", "helium.desktop"] {
            std::fs::remove_file(applications.join(entry)).expect("remove a desktop entry");
        }
    });
    let _window = server.send_link("https://example.test/nobody");
    server.wait_for_windows(1);
    server.wait_for_text("No browsers are registered on this desktop.");
}

/// A request from another desktop session is refused without a window,
/// and the server still serves its own.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_request_from_another_desktop_session_is_refused() {
    let mut server = running_server::start("other-session", 300);
    let home = server.folder.home();
    let mut request = server.request(&home, &["https://example.test/elsewhere"]);
    // `.into()` converts the text into the field's type.
    request.desktop_session = "/run/elsewhere/wayland-9".into();
    let mut refused = server.send(&request);
    assert_eq!(answer(&mut refused), Some(Answer::OtherDesktopSession));
    assert_eq!(answer(&mut refused), None);
    server.wait_for_windows(0);
    let _served = server.send_link("https://example.test/here");
    server.wait_for_windows(1);
}

/// A browser registered while the server runs is offered to the next request after the list is read again.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_browser_registered_while_the_server_waits_is_offered_to_the_next_request() {
    let mut server = running_server::start("list-read-again", 300);
    let _first = server.send_link("https://example.test/before");
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    assert!(!server.texts().contains("Beta Browser"));
    register(
        &server.folder.home(),
        "beta-browser.desktop",
        "Beta Browser",
        "/usr/bin/true %U",
    );
    let log = server.folder.path.join("program.log");
    server.session.wait_until("the browser list read again", |_| {
        return std::fs::read_to_string(&log)
            .unwrap_or_default()
            .contains("browser list read again");
    });
    let _second = server.send_link("https://example.test/after");
    server.wait_for_text("Beta Browser");
}

/// What:
///     A server whose `statx` of one page waits for six seconds still shows a web link's window in three,
///     and the page's window only after its wait.
/// Why:
///     A mount that stops answering must hold up only the link whose file is on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a slow file does not hold up a web link', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_slow_file_does_not_hold_up_a_web_link() {
    let mut server = running_server::start_delaying_the_look_at_a_file(
        "slow-file-and-web-link",
        300,
        SLOW_PAGE,
        SLOW_PAGE_DELAY,
    );
    let home = server.folder.home();
    std::fs::write(home.join(SLOW_PAGE), "<title>Fixture</title>").expect("write a page");
    let file_request = server.request(&home, &[SLOW_PAGE]);
    let began = Instant::now();
    let _slow = server.send(&file_request);
    let _web = server.send_link("https://example.test/not-slow");
    server.wait_for_text_within("https://example.test/not-slow", WEB_LINK_LIMIT);
    let web_waited = began.elapsed();
    assert!(
        web_waited < SLOW_PAGE_DELAY,
        "the web link's window waited {web_waited:?} for the slow file"
    );
    server.wait_for_windows(1);
    assert!(!server.texts().contains(SLOW_PAGE));
    server.wait_for_text(SLOW_PAGE);
    let file_waited = began.elapsed();
    assert!(
        file_waited >= SLOW_PAGE_DELAY,
        "the page's window came after {file_waited:?}, before its {SLOW_PAGE_DELAY:?} wait ended"
    );
    server.wait_for_windows(2);
}

/// What:
///     A client that leaves while its page's `statx` waits leaves no window behind,
///     and the server opens none for it.
/// Why:
///     A window nobody waits for would open and answer nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('a client leaves during the look', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_client_that_leaves_during_the_look_at_its_file_leaves_no_window() {
    let mut server = running_server::start_delaying_the_look_at_a_file(
        "slow-file-client-leaves",
        300,
        SLOW_PAGE,
        SLOW_PAGE_DELAY,
    );
    let home = server.folder.home();
    std::fs::write(home.join(SLOW_PAGE), "<title>Fixture</title>").expect("write a page");
    let file_request = server.request(&home, &[SLOW_PAGE]);
    let gone = server.send(&file_request);
    // `drop` closes the connection now, as a client that ends does while the server reads its page.
    drop(gone);
    std::thread::sleep(SLOW_PAGE_DELAY + AFTER_THE_DELAY);
    server.wait_for_windows(0);
    assert!(!server.texts().contains(SLOW_PAGE));
    let log = server.server_log();
    assert!(!log.contains("window opened"), "a window was opened for a client that left:\n{log}");
}

//! The fonts of the first window of a process:
//! it does not get the system's fonts,
//! and it looks as a window that has them.
//!
//! The server's first window of a Latin link is drawn with the interface font alone,
//! and a later one with every system font,
//! so comparing their pictures compares this change with loading every system font first.

/// The running server of a test,
/// from this test program.
/// What:
///     `crate::` starts a path at this test program's top.
/// Why:
///     Every test here talks to a real program in a compositor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use crate::running_server;
/// The server and its session.
/// What:
///     `RunningServer` holds the compositor,
/// the test's folders and the program.
/// Why:
///     `picture` and the other helpers take one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunningServer } from './running_server.ts';
/// ```
use crate::running_server::RunningServer;
/// Reads one answer of the server.
/// What:
///     `answer` takes a connection and answers what the server wrote.
/// Why:
///     A closed window is answered "done".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer } from './running_server.ts';
/// ```
use crate::running_server::answer;
/// Sends a client's report.
/// What:
///     `report` writes it to the connection.
/// Why:
///     A failed start puts a message into the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { report } from './running_server.ts';
/// ```
use crate::running_server::report;
/// The server's answers.
/// What:
///     `Answer` of the library.
/// Why:
///     A test says which one it expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector-shared-by-client-and-server/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// The client's reports.
/// What:
///     `Report` of the library.
/// Why:
///     A failed start is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector-shared-by-client-and-server/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// The font library under Slint.
/// What:
///     `fontique` as Slint re-exports it.
/// Why:
///     A test counts every font family of this machine with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fontique from 'fontkit';
/// ```
use slint::fontique_012::fontique;

/// How the program begins the line that says what its first window had.
const FIRST_WINDOW: &str = "picker: the first window is made; Slint's fonts hold ";
/// The line a loading thread writes when it is done.
const LOADED: &str = "picker: every system font is loaded";
/// How the program begins the line that says every system font was put in place.
const IN_PLACE: &str = "picker: every system font is in place; Slint's fonts hold ";

/// What:
///     The number that follows `start` in the program's output.
///     `usize` is a count (not `i32`).
/// Why:
///     The lines end in how many font families Slint held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function familiesAfter(log: string, start: string): number
/// ```
fn families_after(
    log: &str,
    start: &str,
) -> usize {
    // What:     `.split_once(start)` cuts the text at the first place `start` stands; `.split_whitespace().next()`
    //           takes the first word after it, and `.parse()` reads it as a number.
    // Why:      A missing line ends the test with the whole log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Number(log.split(start)[1]?.trim().split(' ')[0]);
    // ```
    return log
        .split_once(start)
        .and_then(|(_, rest)| return rest.split_whitespace().next())
        .and_then(|word| return word.parse().ok())
        .unwrap_or_else(|| panic!("no line {start:?} in:\n{log}"));
}

/// How many font families this machine has.
fn every_family_of_this_machine() -> usize {
    // `CollectionOptions::default()` loads the system's fonts; `.family_names().count()` counts them.
    return fontique::Collection::new(fontique::CollectionOptions::default())
        .family_names()
        .count();
}

/// What:
///     A picture of the compositor's screen,
///     as the PNG file's bytes.
///     `Vec<u8>` is a list of bytes.
/// Why:
///     Equal screens make equal files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function picture(server: RunningServer): Uint8Array
/// ```
fn picture(server: &mut RunningServer) -> Vec<u8> {
    // `.join` appends the file's name to the test's folder.
    let path = server.folder.path.join("window.png");
    // `format!` builds the compositor's command; `path.display()` writes the path as text.
    let answered = server.session.ask(&format!("screenshot {}", path.display()));
    assert!(answered.starts_with("ok"), "no picture: {answered}");
    return std::fs::read(&path).expect("read the picture");
}

/// What:
///     A picture that no longer changes and differs from `empty`,
///     the screen without a window.
///     `&[u8]` lends the bytes.
/// Why:
///     A window's first frame can come after its texts are known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawnPicture(server: RunningServer, empty: Uint8Array): Uint8Array
/// ```
fn drawn_picture(
    server: &mut RunningServer,
    empty: &[u8],
) -> Vec<u8> {
    let path = server.folder.path.join("window.png");
    let mut previous: Vec<u8> = Vec::new();
    // What:     `.wait_until(what, |session| ...)` asks the closure again until it answers true.
    // Why:      Two equal pictures in a row mean the window is drawn and still.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await until(() => { const now = screenshot(); const same = equals(now, previous); previous = now; return same; });
    // ```
    server.session.wait_until("a drawn, still window", |session| {
        let answered = session.ask(&format!("screenshot {}", path.display()));
        assert!(answered.starts_with("ok"), "no picture: {answered}");
        let now = std::fs::read(&path).expect("read the picture");
        let still = now == previous && now != empty;
        previous = now;
        return still;
    });
    return previous;
}

/// What:
///     Sends `link`,
///     takes the picture of its window,
///     cancels it and waits until it is gone.
/// Why:
///     Each picture is of one window alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pictureOfTheWindowOf(server: RunningServer, link: string, empty: Uint8Array): Uint8Array
/// ```
fn picture_of_the_window_of(
    server: &mut RunningServer,
    link: &str,
    empty: &[u8],
) -> Vec<u8> {
    let mut connection = server.send_link(link);
    server.wait_for_windows(1);
    server.wait_for_text(link);
    let drawn = drawn_picture(server, empty);
    server.key("esc");
    assert_eq!(answer(&mut connection), Some(Answer::Done));
    server.wait_for_windows(0);
    return drawn;
}

/// Waits until the program wrote `line`.
fn wait_for_line(
    server: &mut RunningServer,
    line: &str,
) {
    server.session.wait_until(line, |session| return session.logs().contains(line));
}

/// The guard:
/// the first window of a Latin link does not get the system's fonts,
/// and it looks like a later one that has them.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_first_window_has_no_system_fonts_and_looks_as_one_that_has_them() {
    let mut server = running_server::start("fonts-latin", 300);
    // The compositor answers once the server's program runs.
    server.display();
    let empty = picture(&mut server);
    let link = "https://example.test/first-window?q=%C3%A4#tab";
    let first = picture_of_the_window_of(&mut server, link, &empty);
    let held_first = families_after(&server.session.logs(), FIRST_WINDOW);
    assert!(
        held_first < every_family_of_this_machine(),
        "the first window waited for the system's fonts: Slint held {held_first} families\n{}",
        server.session.logs()
    );
    wait_for_line(&mut server, LOADED);
    let later = picture_of_the_window_of(&mut server, link, &empty);
    let held_later = families_after(&server.session.logs(), IN_PLACE);
    assert!(held_first < held_later, "{held_first} families, then {held_later}");
    assert!(
        first == later,
        "the first window looks unlike a window with every system font; pictures in {}",
        server.folder.path.display()
    );
    // A picture that shows the link's text differs from the picture of another link.
    let other = picture_of_the_window_of(&mut server, "https://example.test/another", &empty);
    assert!(other != first, "the pictures do not show the link's text");
}

/// A link in several scripts makes the first window take every system font before it is shown,
/// and it looks like a later window of the same link.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_link_in_several_scripts_is_drawn_in_the_first_window_as_in_a_later_one() {
    let mut server = running_server::start("fonts-scripts", 300);
    server.display();
    let empty = picture(&mut server);
    let link = "https://example.test/Ärger-中文-かな-한글-مرحبا-नमस्ते-😀";
    let first = picture_of_the_window_of(&mut server, link, &empty);
    // The later window has every system font: they are loaded by now.
    wait_for_line(&mut server, LOADED);
    let later = picture_of_the_window_of(&mut server, link, &empty);
    assert!(
        first == later,
        "the first window looks unlike a later one; pictures in {}",
        server.folder.path.display()
    );
    let logs = server.session.logs();
    // `.find(...)` answers where a text stands, or nothing.
    let in_place = logs.find(IN_PLACE);
    assert!(
        in_place.is_some() && in_place < logs.find(FIRST_WINDOW),
        "the interface font lacks some of these scripts, so every font had to be in place first:\n{logs}"
    );
}

/// A message in another script than anything shown takes every system font before it is shown.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn a_message_in_another_script_takes_every_system_font() {
    let mut server = running_server::start("fonts-message", 300);
    let mut connection = server.send_link("https://example.test/message");
    server.wait_for_windows(1);
    server.wait_for_text("Alpha Browser");
    assert!(!server.session.logs().contains(IN_PLACE));
    server.key("enter");
    // `let Some(Answer::Start { .. }) = ... else` expects the answer that says what to start.
    let Some(Answer::Start { .. }) = answer(&mut connection) else {
        panic!("choosing a row did not answer what to start");
    };
    report(
        &mut connection,
        &Report::Failed {
            text: "起動できませんでした".to_owned(),
        },
    );
    server.wait_for_text("起動できませんでした");
    wait_for_line(&mut server, IN_PLACE);
}

/// The guard for the picker that runs on its own.
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_picker_on_its_own_shows_its_window_without_the_system_fonts() {
    let mut picker = running_server::start_the_picker_on_its_own("fonts-own", "https://example.test/own");
    picker.wait_for_windows(1);
    picker.wait_for_text("Alpha Browser");
    wait_for_line(&mut picker, FIRST_WINDOW);
    let held = families_after(&picker.session.logs(), FIRST_WINDOW);
    assert!(
        held < every_family_of_this_machine(),
        "the first window waited for the system's fonts: Slint held {held} families"
    );
}

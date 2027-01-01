//! The picker that runs on its own,
//! which the server's windows share their content and their opening with:
//! a choice opens the browser from the picker's own process,
//! which then ends.

/// A desktop for the picker that runs without a server.
/// What:
///     `Desk` is the compositor with its folders and fixture browsers.
/// Why:
///     It gives the picker a home and runtime folder with the usual socket in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Desk } from './running_client.ts';
/// ```
use crate::running_client::Desk;
/// The harness,
/// from the file beside this one.
/// What:
///     `crate::` starts a path at this test program's own top.
/// Why:
///     The picker runs in the same compositor setup as the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runningServer from './running_server.ts';
/// ```
use crate::running_server;
/// The server program.
/// What:
///     The path Cargo built it at.
/// Why:
///     The picker on its own is the server program with the mode's argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM } from './running_server.ts';
/// ```
use crate::running_server::SERVER_PROGRAM;
/// Waiting without a compositor.
/// What:
///     `wait_without_a_session` of the harness.
/// Why:
///     The browser records after the picker has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithoutASession } from './running_server.ts';
/// ```
use crate::running_server::wait_without_a_session;
/// The argument that makes the server program the picker on its own.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     The test starts the picker directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
/// The methods of a file object.
/// What:
///     `FileExt` gives `gio::File` its `uri`.
/// Why:
///     The expected address of a local file is made with GIO.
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
///     Programs are described by their path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;

/// What:
///     A web link with quotes,
///     spaces,
///     a number sign and a non-Latin character chosen on the first row opens in "Alpha Browser" unchanged,
///     and the picker ends with success.
///     `#[test]` marks a test and `#[ignore = "..."]` leaves it out of a plain test run.
/// Why:
///     This is the program the desktop runs today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('the picker opens a plain row', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_picker_on_its_own_opens_the_plain_row_and_ends() {
    let link = "https://example.test/a \"b\" 'c' #d 雪";
    let mut picker = running_server::start_the_picker_on_its_own("own-plain", link);
    picker.wait_for_windows(1);
    picker.wait_for_text("Alpha Browser");
    picker.key("enter");
    let (_folder, fixtures) = picker.wait_for_end_keeping_folders();
    // `read_link` answers the target of the link the browser made: the address it got.
    wait_without_a_session("record of the plain browser", || {
        return std::fs::read_link(&fixtures.plain_record).is_ok();
    });
    let got = std::fs::read_link(&fixtures.plain_record).expect("read the record");
    assert_eq!(got.to_str(), Some(link));
}

/// What:
///     A file named relative to the picker's folder,
///     chosen on the profile row,
///     is given to the wrapper with its fixed argument and the profile's.
/// Why:
///     The profile rows are started by the picker itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('the picker starts a profile', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_picker_on_its_own_starts_a_profile_and_ends() {
    // The picker starts in the test's home, as a desktop starts it, with the page there already.
    let file_name = "a \"b\" 'c' #d 雪.html";
    let mut picker =
        running_server::start_the_picker_on_its_own_with_a_page("own-profile", file_name);
    picker.wait_for_windows(1);
    picker.wait_for_text("Helium · Work");
    picker.key("down");
    picker.key("down");
    picker.key("enter");
    let (folder, fixtures) = picker.wait_for_end_keeping_folders();
    let record =
        std::path::PathBuf::from(format!("{}.arguments", fixtures.helium_wrapper.display()));
    wait_without_a_session("record of the wrapper", || return record.is_file());
    let written = std::fs::read_to_string(&record).expect("read the record");
    let data = std::fs::canonicalize(&fixtures.helium_data).expect("the profile data");
    let address = gio::File::for_path(folder.home().join(file_name))
        .uri()
        .to_string();
    // `format!` builds each expected argument; `vec![...]` lists them in order.
    let expected = vec![
        "fixed argument".to_owned(),
        format!("--user-data-dir={}", data.display()),
        "--profile-directory=Profile 7".to_owned(),
        address,
    ];
    // `.split_terminator('\0')` cuts the record at the zero byte after each argument.
    let got: Vec<&str> = written.split_terminator('\0').collect();
    assert_eq!(got, expected);
}

/// What:
///     The picker on its own started without `WAYLAND_DISPLAY` or `WAYLAND_SOCKET`
///     opens its window through the socket named `wayland-0`,
///     opens the chosen browser,
///     and ends with success.
/// Why:
///     When no server runs,
///     the picker on its own is the program that opens the window,
///     and it must hand the usual socket's name to the windowing system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skipIf(noCompositor)('the picker on its own without the Wayland variables', () => { });
/// ```
#[test]
#[ignore = "needs the nested-wayland-session release binary; run via the test.wayland Pants target"]
fn the_picker_on_its_own_without_the_wayland_variables_opens_the_usual_socket_s_window() {
    let mut desk = Desk::new("own-without-wayland-variables");
    desk.put_the_usual_wayland_socket_in_place();
    let link = "https://example.test/without-wayland-variable-on-its-own";
    let mut command = desk.command(Path::new(SERVER_PROGRAM));
    command
        .args([PICKER_ON_ITS_OWN_ARGUMENT, link])
        .env_remove("WAYLAND_DISPLAY");
    let mut picker = desk.start(command);
    desk.hosting.wait_for_windows(1);
    desk.hosting.wait_for_text("Alpha Browser");
    desk.hosting.key("enter");
    picker.succeeded();
    desk.hosting.wait_for_windows(0);
    assert_eq!(desk.hosting.opened_by_the_plain_browser(), link);
    assert_eq!(picker.said(), "");
}

//! The owner's budget for a link:
//! "20ms from calling it to everything showing on this machine under everything heavily loaded conditions"
//! (issue 6449;
//! section "Startup budget for issue 6449" of `doc/planning/browser-selector.md`).
//!
//! The real client and the real server run in a hidden KWin,
//! and each link is timed from the start of the client's process until KWin took the window's first frame
//! into its output.
//! A busy machine alone must not make the judged test fail,
//! so the time the programs waited for a processor is taken off.
//! Run through `pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.link-timing`,
//! which builds the release programs first;
//! `measure.link-timing` prints the same numbers and judges nothing.
//!
//! Files in this folder,
//! each using only files listed before it,
//! after `fixtures.rs` of the folder `picker_in_a_nested_wayland_session`:
//!
//! - `picker_in_the_session.rs`:
//!   the hidden KWin with the fixture browsers,
//!   the holding window and the server.
//! - `first_link_wait.rs`:
//!   the wall time a person waits for the first link of two builds.
//! - `one_link.rs`:
//!   one link,
//!   measured.
//! - `empty_slint_window.rs`:
//!   one turn of the empty Slint window the links are compared with.
//! - `link_speed.rs`:
//!   the two link cases,
//!   each in turns with that control.
//! - `files_of_links.rs`:
//!   which files a link opens and which programs run.
//! - `files_a_link_may_open.rs`:
//!   the short list of those files.
//! - `figures_of_links.rs`:
//!   the numbers as a person reads them.

/// The control window.
mod empty_slint_window;
/// The printed numbers.
mod figures_of_links;
/// The short list.
mod files_a_link_may_open;
/// Files and programs.
mod files_of_links;
/// The wall time of the first link.
mod first_link_wait;
/// The fixture browsers of the nested session's tests.
/// What:
///     `#[path = "..."]` takes the module from a file of another folder;
///     `#[allow(dead_code)]` lets parts this program does not use stand unused.
/// Why:
///     Both test programs register the same browsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixtures from '../picker_in_a_nested_wayland_session/fixtures.ts';
/// ```
#[path = "../picker_in_a_nested_wayland_session/fixtures.rs"]
#[allow(dead_code)]
mod fixtures;
/// The two judged link cases.
mod link_speed;
/// One link.
mod one_link;
/// The session.
mod picker_in_the_session;

/// The middle of many links.
/// What:
///     `median` of the printing file.
/// Why:
///     The budget is held against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { median } from './figures_of_links.ts';
/// ```
use crate::figures_of_links::median;
/// Milliseconds as text.
/// What:
///     `ms` of the printing file.
/// Why:
///     The failure messages hold numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ms } from './figures_of_links.ts';
/// ```
use crate::figures_of_links::ms;
/// Print one link.
/// What:
///     `print_a_link` of the printing file.
/// Why:
///     Every link's numbers are shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printALink } from './figures_of_links.ts';
/// ```
use crate::figures_of_links::print_a_link;
/// Print the links' middle and slowest.
/// What:
///     `print_the_summary` of the printing file.
/// Why:
///     The same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { printTheSummary } from './figures_of_links.ts';
/// ```
use crate::figures_of_links::print_the_summary;
/// The longest of many links.
/// What:
///     `slowest` of the printing file.
/// Why:
///     It is reported beside the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { slowest } from './figures_of_links.ts';
/// ```
use crate::figures_of_links::slowest;
/// One allowed file.
/// What:
///     `Allowed` of the same file.
/// Why:
///     The check takes a list of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Allowed } from './files_a_link_may_open.ts';
/// ```
use crate::files_a_link_may_open::Allowed;
/// What a link may open and run.
/// What:
///     The two lists of `files_a_link_may_open.rs`;
///     `crate::` starts a path at this test program's own top.
/// Why:
///     The judged test compares with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allowedForTheClient } from './files_a_link_may_open.ts';
/// ```
use crate::files_a_link_may_open::allowed_for_the_client;
/// The server's short list.
/// What:
///     The second of those lists.
/// Why:
///     As the client's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allowedForTheServer } from './files_a_link_may_open.ts';
/// ```
use crate::files_a_link_may_open::allowed_for_the_server;
/// Why a file may be opened.
/// What:
///     `reason_for` of the same file.
/// Why:
///     The printed list of opened files says why each is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reasonFor } from './files_a_link_may_open.ts';
/// ```
use crate::files_a_link_may_open::reason_for;
/// The record of the traced links.
/// What:
///     `Traced` of the same file.
/// Why:
///     The checks take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Traced } from './files_of_links.ts';
/// ```
use crate::files_of_links::Traced;
/// Trace links for their files.
/// What:
///     `trace_links` and its record.
/// Why:
///     The files and programs are judged from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { traceLinks, type Traced } from './files_of_links.ts';
/// ```
use crate::files_of_links::trace_links;
/// One measured link.
/// What:
///     `Link` of the file that measures one.
/// Why:
///     The lists hold them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Link } from './one_link.ts';
/// ```
use crate::one_link::Link;
/// Show and measure a link.
/// What:
///     `show_one_link` of the same file.
/// Why:
///     Both tests show their links with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showOneLink } from './one_link.ts';
/// ```
use crate::one_link::show_one_link;
/// The picker's session.
/// What:
///     `PickerSession` of its file.
/// Why:
///     Both tests start one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PickerSession } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::PickerSession;
/// How long KWin has to be idle before it draws at once.
/// What:
///     A constant of the crate that starts a program in a hidden KWin.
/// Why:
///     Timed links are this far apart,
///     so no link's time holds a wait for the next refresh of the virtual screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KWIN_DRAWS_AT_ONCE_AFTER } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::KWIN_DRAWS_AT_ONCE_AFTER;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The budget is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// The owner's budget for a link with a running server
/// ("20ms from calling it to everything showing",
/// issue 6449).
const BUDGET: Duration = Duration::from_millis(20);

/// How many links with a running server are timed;
/// an odd number,
/// so that one of them is the middle one.
/// A session of fifteen takes under a minute,
/// of which the pauses between links are most.
const LINKS: usize = 15;

/// How long after KWin would draw at once the next link waits,
/// for the closing of the last window:
/// KWin's closing animation draws for a moment after the window is gone.
pub(crate) const CLOSING: Duration = Duration::from_millis(500);

/// How many links with a running server are traced for their files.
const TRACED_LINKS: usize = 3;

/// What:
///     The links of one session:
///     the first,
///     which starts the server,
///     the timed ones,
///     and one whose client was given no permission to take the focus.
/// Why:
///     Both tests make the same ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Links = { first: Link; withAServer: Link[]; withoutPermission: Link };
/// ```
struct Links {
    /// The link that starts the server.
    first: Link,
    /// The links with a running server,
    /// each with a permission.
    with_a_server: Vec<Link>,
    /// A link whose client was given no permission.
    without_permission: Link,
}

/// What:
///     Stops a debug build,
///     whose times say nothing about the programs a user runs.
///     `cfg!(debug_assertions)` is true in a debug build;
///     `panic!` stops the test with the message.
/// Why:
///     The budget is for the release programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.NODE_ENV !== 'production') throw new Error('...');
/// ```
fn require_a_release_build() {
    if cfg!(debug_assertions) {
        panic!(
            "times of a debug build say nothing about the released programs; run the test.link-timing or \
             measure.link-timing target, which build with --release"
        );
    }
}

/// What:
///     Shows the links of one session:
///     a window that holds the keyboard,
///     the first link,
///     `LINKS` links with the server it started,
///     and one without a permission,
///     printing each.
///     `&mut PickerSession` lends the session to be changed.
/// Why:
///     Both tests read the same links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showTheLinks(session: PickerSession): Links;
/// ```
fn show_the_links(session: &mut PickerSession) -> Links {
    session.hold_the_keyboard();
    // What:     `Some(...)` is "there is one"; `activation_token()` asks KWin for a permission.
    // Why:      A desktop gives the client one with each link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = showOneLink(session, link, session.kwin.activationToken());
    // ```
    let token = Some(session.kwin.activation_token());
    // `None` says no server runs yet.
    let first = show_one_link(session, "https://example.test/first", token, None);
    print_a_link("first link, which starts the server", &first);
    // `.expect(text)` takes the number or stops the test with the text.
    let server = session
        .listening_server()
        .expect("a server listens after the first link");
    // What:     `Vec::new()` collects the links; `for number in 1..=LINKS` counts from one to `LINKS`.
    //           `std::thread::sleep` waits.
    // Why:      The pause lets KWin draw the next window at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let number = 1; number <= LINKS; number += 1) { await sleep(pause); ... }
    // ```
    let mut with_a_server = Vec::new();
    for number in 1..=LINKS {
        std::thread::sleep(KWIN_DRAWS_AT_ONCE_AFTER + CLOSING);
        // `format!` builds the link; `{number:02}` writes the number with two digits.
        let link = format!("https://example.test/link-{number:02}");
        let given = Some(session.kwin.activation_token());
        let shown = show_one_link(session, &link, given, Some(server));
        print_a_link(&format!("link {number:2}"), &shown);
        with_a_server.push(shown);
    }
    std::thread::sleep(KWIN_DRAWS_AT_ONCE_AFTER + CLOSING);
    let without_permission = show_one_link(
        session,
        "https://example.test/no-permission",
        None,
        Some(server),
    );
    print_a_link("link without a permission", &without_permission);
    print_the_summary(&with_a_server);
    return Links {
        first,
        with_a_server,
        without_permission,
    };
}

/// What:
///     What is wrong with a link's window,
///     added to `wrong`.
///     `&mut Vec<String>` lends the list to add to.
/// Why:
///     One run says every broken judgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheWindow(name: string, link: Link, wrong: string[]): void;
/// ```
fn check_the_window(
    name: &str,
    link: &Link,
    wrong: &mut Vec<String>,
) {
    // What:     `&link.window` lends the window's record.
    // Why:      Every check reads one fact of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { window } = link;
    // ```
    let window = &link.window;
    if !window.decorated_by_the_compositor {
        // `.push` appends; `format!` builds the message.
        wrong.push(format!("{name}: KWin did not say it draws the title bar"));
    }
    if window.subsurfaces != 0 {
        wrong.push(format!(
            "{name}: the server drew {} parts beside its window, as a program does for its own title bar",
            window.subsurfaces
        ));
    }
    // What:     `.first()` is the first picture's size or nothing; `.iter().any(...)` is "some other size".
    //           `{:?}` writes a value with its structure.
    // Why:      A first frame smaller than the later ones did not yet hold everything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (window.frameSizes.some((size) => !equal(size, window.frameSizes[0]))) wrong.push(...);
    // ```
    let first_size = window.frame_sizes.first();
    if window
        .frame_sizes
        .iter()
        .any(|size| return Some(size) != first_size)
    {
        wrong.push(format!(
            "{name}: the window's size changed after its first frame, so that frame did not hold everything: {:?}",
            window.frame_sizes
        ));
    }
    // What:     `match value { Some(x) => ..., None => ... }` branches on the permission given.
    // Why:      With one the window takes the keyboard and uses that permission; without one it takes neither.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (link.token) { ... } else { ... }
    // ```
    match &link.token {
        Some(token) => {
            // What:     `.starts_with` asks about the beginning of the text.
            // Why:      KWin 5 answers a refusal in the place of a permission while another window has the
            //           keyboard, and gives every new window the keyboard whatever it was given, so nothing
            //           about permissions can be judged there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!token.startsWith('kwin-')) wrong.push(...);
            // ```
            if !token.starts_with("kwin-") {
                wrong.push(format!(
                    "{name}: KWin refused a permission to take the focus (it answered {token:?}); this judgement needs \
                     KWin 6 or later"
                ));
            }
            if !window
                .activated_with
                .iter()
                .any(|used| return used == token)
            {
                wrong.push(format!(
                    "{name}: the window did not use the permission {token:?} KWin gave; it used {:?}",
                    window.activated_with
                ));
            }
            if !window.has_had_the_keyboard {
                wrong.push(format!("{name}: the window did not get the keyboard"));
            }
        }
        None => {
            if window.has_had_the_keyboard {
                wrong.push(format!(
                    "{name}: the window got the keyboard although its client was given no permission, so the \
                     session does not tell whether permissions are used"
                ));
            }
        }
    }
}

/// What:
///     Each opened file of the traced links that is in no list,
///     added to `wrong`.
/// Why:
///     A new file on the way of a link is a new cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheFiles(who: string, opened: string[], allowed: Allowed[], wrong: string[]): void;
/// ```
fn check_the_files(
    who: &str,
    opened: &[String],
    allowed: &[Allowed],
    wrong: &mut Vec<String>,
) {
    for path in opened {
        // `.any(f)` is "some entry covers it".
        if !allowed.iter().any(|entry| return entry.covers(path)) {
            wrong.push(format!(
                "{who} opened {path}, which is not in the list of files a link may open"
            ));
        }
    }
}

/// What:
///     Prints each file one side of a traced link opened,
///     with the reason it may,
///     or that the list does not have it.
/// Why:
///     A person reads the files beside their reasons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheFiles(who: string, opened: string[], allowed: Allowed[]): void;
/// ```
fn print_the_files(
    who: &str,
    opened: &[String],
    allowed: &[Allowed],
) {
    for path in opened {
        // `.unwrap_or(text)` takes the reason or, when there is none, the text.
        let reason = reason_for(allowed, path).unwrap_or("not in the list");
        println!("{who} opened {path} ({reason})");
    }
}

/// What:
///     The checks on the traced links:
///     files of the client and the server,
///     and programs.
/// Why:
///     One function for both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheTrace(session: PickerSession, traced: Traced, wrong: string[]): void;
/// ```
fn check_the_trace(
    session: &PickerSession,
    traced: &Traced,
    wrong: &mut Vec<String>,
) {
    let client_list = allowed_for_the_client();
    let server_list = allowed_for_the_server(&session.kwin.home());
    // What:     `.iter().any(...)` is "some program in the list is this one".
    // Why:      A record that holds no start of the two programs, or nothing a client opened, saw nothing,
    //           and would pass every check below as if nothing had happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!traced.programsRun.includes(CLIENT)) wrong.push('the trace saw no client');
    // ```
    for expected in [
        picker_in_the_session::CLIENT_PROGRAM,
        picker_in_the_session::SERVER_PROGRAM,
    ] {
        if !traced
            .programs_run
            .iter()
            .any(|program| return program == expected)
        {
            wrong.push(format!(
                "the record of the traced links holds no start of {expected}, so it saw too little"
            ));
        }
    }
    if traced
        .links
        .iter()
        .any(|link| return link.client.is_empty())
    {
        wrong.push(
            "the record holds no file a traced client opened, so it saw too little".to_owned(),
        );
    }
    // `.iter().enumerate()` walks the links with their numbers.
    for (number, link) in traced.links.iter().enumerate() {
        let client = format!("traced link {}: the client", number + 1);
        let server = format!("traced link {}: the server", number + 1);
        print_the_files(&client, &link.client, &client_list);
        print_the_files(&server, &link.server, &server_list);
        check_the_files(&client, &link.client, &client_list, wrong);
        check_the_files(&server, &link.server, &server_list, wrong);
        // Walks the programs the server started before this link's window was shown.
        for program in &link.programs_started_by_the_server {
            wrong.push(format!(
                "{server} started {program} before the window was shown"
            ));
        }
    }
    println!("programs run: {:?}", traced.programs_run);
    // What:     `[...].contains(&text)` asks whether the list holds the text; `.as_str()` lends a `String`'s
    //           text, because the list holds lent texts.
    // Why:      A helper such as `dbus-send`, `gsettings` or `fc-match` costs a process for each link.
    //           The picker's own helper is started between links, which the loop above checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const program of traced.programsRun) if (!ownPrograms.includes(program)) wrong.push(...);
    // ```
    let own_programs = [
        picker_in_the_session::CLIENT_PROGRAM,
        picker_in_the_session::SERVER_PROGRAM,
        picker_in_the_session::FILE_PAGES_HELPER_PROGRAM,
    ];
    for program in &traced.programs_run {
        if !own_programs.contains(&program.as_str()) {
            wrong.push(format!(
                "a program that is not the picker's was run: {program}"
            ));
        }
    }
}

/// What:
///     A link with a running server shows its window within the budget,
///     without the time waited for a processor,
///     for the middle of the timed links;
///     the window has KWin's title bar,
///     keeps its first size,
///     takes the keyboard with the permission KWin gave and not without one;
///     and the client and the server open only the listed files and run no helper before the window is shown.
/// Why:
///     This is the owner's budget,
///     held by a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a link shows its window within the budget', () => { });
/// ```
#[test]
#[ignore = "needs kwin_wayland and release programs; run via the test.link-timing Pants target"]
fn a_link_shows_its_window_within_the_budget() {
    require_a_release_build();
    // `let mut` lends the session to be changed by holding the keyboard.
    let mut session = PickerSession::start("link-within-the-budget");
    let links = show_the_links(&mut session);
    let mut wrong: Vec<String> = Vec::new();
    check_the_window("the first link", &links.first, &mut wrong);
    for (number, link) in links.with_a_server.iter().enumerate() {
        check_the_window(&format!("link {}", number + 1), link, &mut wrong);
    }
    check_the_window(
        "the link without a permission",
        &links.without_permission,
        &mut wrong,
    );
    // What:     `median(&links.with_a_server, Link::judged)` passes the method as the function that reads a span.
    // Why:      The middle link's judged time is held against the budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const middle = median(links.withAServer, (link) => link.judged());
    // ```
    let middle = median(&links.with_a_server, Link::judged);
    if middle > BUDGET {
        wrong.push(format!(
            "a link with a running server took {} ms in the middle of {LINKS} links, without the time waited for \
             a processor, over the budget of {} ms (slowest {} ms)",
            ms(middle),
            ms(BUDGET),
            ms(slowest(&links.with_a_server, Link::judged))
        ));
    }
    // The server of the timed links leaves, so that the traced one can listen.
    session.end_the_server();
    let traced = trace_links(&session, TRACED_LINKS);
    check_the_trace(&session, &traced, &mut wrong);
    // What:     `assert!` with `.join("\n")` writes each finding on its own line.
    // Why:      Every broken judgement is named at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(wrong.length === 0, wrong.join('\n'));
    // ```
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// What:
///     Prints the numbers of the same links and the files of traced links,
///     and judges none of them.
///     A window that is never shown still fails it.
/// Why:
///     A person measures a machine under its real load with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('print the times of links', () => { });
/// ```
#[test]
#[ignore = "prints numbers only; run via the measure.link-timing Pants target"]
fn print_the_times_of_links() {
    require_a_release_build();
    let mut session = PickerSession::start("link-times-printed");
    let links = show_the_links(&mut session);
    // `&[&links.first, ...]` lends the two links that are not in the summary, printed already.
    println!(
        "the first link was shown after {} ms; the link without a permission after {} ms",
        ms(links.first.elapsed),
        ms(links.without_permission.elapsed)
    );
    session.end_the_server();
    let traced = trace_links(&session, TRACED_LINKS);
    let client_list = allowed_for_the_client();
    let server_list = allowed_for_the_server(&session.kwin.home());
    for (number, link) in traced.links.iter().enumerate() {
        print_the_files(
            &format!("traced link {}: the client", number + 1),
            &link.client,
            &client_list,
        );
        print_the_files(
            &format!("traced link {}: the server", number + 1),
            &link.server,
            &server_list,
        );
    }
    println!("programs run: {:?}", traced.programs_run);
}

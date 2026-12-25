//! The requests that have a window open,
//! and everything that happens to one:
//! the user chooses or cancels,
//! the client reports or disappears.
//!
//! All of it runs on the thread of the event loop,
//! one event at a time,
//! so no lock is needed.
//! Other threads hand their events over with `slint::invoke_from_event_loop`.

/// A value changed through a shared reference,
/// checked while the program runs.
/// What:
///     `RefCell` holds a value and refuses two borrows that would collide.
///     Its sibling `Mutex` does the same between threads.
/// Why:
///     The state of one thread is reached from many functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let`.
/// ```
use std::cell::RefCell;
/// A map with no fixed order.
/// What:
///     `HashMap` is Rust's `Map`.
///     Its sibling `BTreeMap` keeps the keys in order,
///     which nothing here needs.
/// Why:
///     The open windows are found by their request's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::HashMap;
/// The operating system's text,
/// owned.
/// What:
///     `OsString` is text which need not be valid Unicode.
/// Why:
///     The program to start and its arguments are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The client's current folder is read as one.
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
///     This program's own path is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The idle limit is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const limitMs: number`.
/// ```
use std::time::Duration;

/// A row of the picker.
/// What:
///     `browser_selector::` is this package's library.
/// Why:
///     Each window keeps its rows' actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Choice } from '@monochromatic-dev/browser-selector/choices';
/// ```
use browser_selector::browser_choices::Choice;
/// What a row does.
/// What:
///     The `enum` of the two ways to open.
/// Why:
///     It decides whether the client waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opening } from '@monochromatic-dev/browser-selector/choices';
/// ```
use browser_selector::browser_choices::Opening;
/// One end of a conversation.
/// What:
///     `Connection` of the library's connection module.
/// Why:
///     The answers of a window go to its client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Connection;
/// The handle that stops the accepting.
/// What:
///     `Stop` of the connection module.
/// Why:
///     An idle server closes its socket before it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stop } from '@monochromatic-dev/browser-selector/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Stop;
/// The permissions to take the keyboard focus.
/// What:
///     The handle that gives each new window its own.
/// Why:
///     Each request brings one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FocusPermissions } from '@monochromatic-dev/browser-selector/focus-permission';
/// ```
use browser_selector::focus_permission::FocusPermissions;
/// A program's own lines.
/// What:
///     `write_line` writes to standard error.
/// Why:
///     Each event of a request is worth a line;
///     addresses and names stay out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// How a list of fields travels.
/// What:
///     `write_message` sends one.
/// Why:
///     Answers are written with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::write_message;
/// The window and its content.
/// What:
///     The library's `picker_window` module.
/// Why:
///     The same window as the picker that runs on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pickerWindow from '@monochromatic-dev/browser-selector/picker-window';
/// ```
use browser_selector::picker_window;
/// The window's type.
/// What:
///     `Picker` is the window of the markup.
/// Why:
///     A handle to each is kept while it is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Picker } from '@monochromatic-dev/browser-selector/picker-window';
/// ```
use browser_selector::picker_window::Picker;
/// The answers.
/// What:
///     `Answer` of the shared module of names and fields.
/// Why:
///     They are what the client reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// Whether the client waits for the program.
/// What:
///     `HowToStart` of the shared module.
/// Why:
///     A "start" answer says it.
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
///     A window acts on one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// A request.
/// What:
///     `Request` of the shared module.
/// Why:
///     A window is made from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The methods every Slint window has.
/// What:
///     `ComponentHandle` is Slint's trait with `as_weak`,
///     `window`,
///     `show` and `hide`.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BrowserWindow } from 'electron';
/// ```
use slint::ComponentHandle;

/// The option that opens a registered application,
/// from the program's root.
/// What:
///     `crate::` starts a path at this program's own top.
/// Why:
///     A plain row answers this program with that option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OPEN_WITH_OPTION } from './picker_server.ts';
/// ```
use crate::OPEN_WITH_OPTION;
/// The pages a window needs kept in memory.
/// What:
///     `window_pages_kept_in_memory` counts open windows and asks the keeper thread after the last
///     window closes.
/// Why:
///     Taking the pages runs after a window closed and never on the event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as windowPagesKeptInMemory from './picker_server.ts';
/// ```
use crate::window_pages_kept_in_memory;

/// What:
///     What the whole server is given at its start.
///     `pub(crate)` offers it to the other files of this program.
/// Why:
///     The windows need each of these later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Settings = { permissions: FocusPermissions; thisProgram: string; stop: Stop; idleLimit?: number };
/// ```
pub(crate) struct Settings {
    /// Gives each window its permission to take the focus.
    pub(crate) permissions: FocusPermissions,
    /// This program's own file,
    /// which a plain row's client runs.
    pub(crate) this_program: PathBuf,
    /// Stops the accepting when the server ends.
    pub(crate) stop: Stop,
    /// How long without a window before the server ends;
    /// nothing means never.
    /// What:
    ///     `Option<Duration>` is "a span of time or nothing".
    pub(crate) idle_limit: Option<Duration>,
}

/// What:
///     One open window and its conversation.
/// Why:
///     An event names a request by number and needs all of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenRequest = { picker: Picker; choices: Choice[]; address: string; connection: Connection; starting?: number };
/// ```
struct OpenRequest {
    /// The window.
    picker: Picker,
    /// Its rows' actions,
    /// by row number.
    /// What:
    ///     `Vec<Choice>` is an owned list.
    choices: Vec<Choice>,
    /// The address a browser is given.
    /// What:
    ///     `String` is owned UTF-8 text.
    address: String,
    /// Where answers go.
    connection: Connection,
    /// The row whose program the client is starting,
    /// or nothing while the user is free to choose.
    /// What:
    ///     `Option<usize>` is "a row number or nothing";
    ///     `usize` is the type lists are indexed with.
    starting: Option<usize>,
}

/// What:
///     The server's state on the event loop's thread.
/// Why:
///     Which windows are open decides when the server ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Server = { settings: Settings; open: Map<number, OpenRequest>; leaving: boolean; idleTimer: Timer };
/// ```
struct Server {
    /// What the server was given at its start.
    settings: Settings,
    /// The open windows by the number of their request.
    /// What:
    ///     `u64` is a whole number without a sign,
    /// 64 bits wide.
    open: HashMap<u64, OpenRequest>,
    /// Set when a client of another build asked the server to leave:
    /// it ends as soon as no window is open.
    leaving: bool,
    /// Ends the server when it runs out;
    /// it runs only while no window is open.
    /// What:
    ///     `slint::Timer` is a timer of the event loop.
    idle_timer: slint::Timer,
}

// What:     `thread_local!` declares a variable of which every thread has its own; the `!` marks a macro, code
//           that writes code. `static` means it lives as long as the thread. Its type is a `RefCell` holding
//           "a server or nothing"; `const { RefCell::new(None) }` is its first value.
// Why:      Windows may only be touched on the event loop's thread, so their state lives there, where no other
//           thread can reach it.
//
// In TS you'd write (pseudocode):
// ```ts
// let server: Server | undefined;
// ```
thread_local! {
    /// The state of the server,
    /// on the event loop's thread.
    static SERVER: RefCell<Option<Server>> = const { RefCell::new(None) };
}

/// What:
///     Runs `act` with the server's state.
///     `impl FnOnce(&mut Server)` is any function or closure that takes the state to change and is called once.
/// Why:
///     Every event starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withServer(act: (server: Server) => void): void;
/// ```
fn with_server(act: impl FnOnce(&mut Server)) {
    // What:     `SERVER.with_borrow_mut(|slot| ...)` lends this thread's value to be changed, for the length of
    //           the closure; `|slot| ...` is an arrow function. `if let Some(server) = slot` runs the block
    //           when the server has been started.
    // Why:      An event before the start or on another thread has nothing to act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (server !== undefined) act(server);
    // ```
    SERVER.with_borrow_mut(|slot| {
        if let Some(server) = slot {
            act(server);
        }
    });
}

/// What:
///     Creates the server's state on this thread and starts the idle time.
/// Why:
///     A server that gets no request ends too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function start(settings: Settings): void;
/// ```
pub(crate) fn start(settings: Settings) {
    let mut server = Server {
        settings,
        // `HashMap::new()` is an empty map.
        open: HashMap::new(),
        leaving: false,
        // `slint::Timer::default()` is a timer that is not running.
        idle_timer: slint::Timer::default(),
    };
    server.restart_idle_timer();
    // `SERVER.with_borrow_mut` stores the state; `*state = Some(server)` writes into the borrowed slot.
    SERVER.with_borrow_mut(|state| *state = Some(server));
}

/// What:
///     Opens a window for a request.
///     `connection` is the handle answers are written to.
/// Why:
///     The thread that read the request hands it over with this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function open(number: number, request: Request, connection: Connection): void;
/// ```
pub(crate) fn open(
    number: u64,
    request: Request,
    connection: Connection,
) {
    with_server(|server| server.open_window(number, request, connection));
}

/// The client's report after "start".
pub(crate) fn client_reported(
    number: u64,
    report: Report,
) {
    with_server(|server| server.take_report(number, report));
}

/// The client closed its end,
/// or sent something that is not a report:
/// its window goes.
pub(crate) fn client_left(number: u64) {
    with_server(|server| server.close(number));
}

/// What:
///     Ends the server once no window is open.
/// Why:
///     A newer build has taken over the requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leave(): void;
/// ```
pub(crate) fn leave() {
    with_server(|server| {
        server.leaving = true;
        // With a window open, closing the last one ends the server.
        if server.open.is_empty() {
            server.end();
        }
    });
}

/// What:
///     The events of the windows and the clients.
///     `&mut self` is `this` lent to change.
/// Why:
///     Each acts on the whole state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Server { /* methods */ }
/// ```
impl Server {
    /// What:
    ///     Makes,
    ///     connects and shows the window of one request.
    /// Why:
    ///     One request is one window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openWindow(number: number, request: Request, connection: Connection): void
    /// ```
    fn open_window(
        &mut self,
        number: u64,
        request: Request,
        connection: Connection,
    ) {
        // `Path::new(&...)` views the client's folder as a path; `&request.arguments` lends the arguments.
        let content = picker_window::content_for(&request.arguments, Path::new(&request.current_folder));
        // What:     `make_window(&permission, || ...)` runs the closure with that permission in place; `|| ...` is an
        //           arrow function without parameters. Inside it `and_then` continues with the window only when it
        //           could be made: the actions are connected and the window is shown. `?` leaves the closure with
        //           the failure.
        // Why:      The permission reaches exactly this window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const picker = permissions.makeWindow(request.focusPermission, () => { const p = newPicker(content);
        //   connect(p, number); p.show(); return p; });
        // ```
        // What:     `window_pages_kept_in_memory::window_opened()` records the window before it draws.
        // Why:      A reference clearing must not erase this window's first accesses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // windowPagesKeptInMemory.windowOpened();
        // ```
        if self.open.is_empty() {
            window_pages_kept_in_memory::clear_before_window();
        }
        window_pages_kept_in_memory::window_opened();
        let (made, permission_taken) = self
            .settings
            .permissions
            .make_window(&request.focus_permission, || {
                let picker = picker_window::new_picker(&content)?;
                connect_actions(&picker, number);
                picker.show()?;
                return Ok::<Picker, slint::PlatformError>(picker);
            });
        // What:     `match` on the `Result`: the window, or the reason there is none.
        // Why:      Without a window the client gets the end of the connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { picker = make(); } catch (error) { writeLine(...); connection.finish(); return; }
        // ```
        let picker = match made {
            Ok(picker) => picker,
            Err(error) => {
                // What:     `window_pages_kept_in_memory::window_hidden()` removes the window counted before.
                // Why:      No window opened, so the keeper must not think one is open.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // windowPagesKeptInMemory.windowHidden();
                // ```
                window_pages_kept_in_memory::window_hidden();
                write_line(&format!("picker server: request {number}: no window: {error}"));
                connection.finish();
                return;
            }
        };
        // `.stop()` stops the idle time while a window is open.
        self.idle_timer.stop();
        // What:     `if condition { a } else { b }` as a value picks one of two texts.
        // Why:      The line says whether this window took the request's focus permission.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const how = permissionTaken ? ' with its focus permission' : '';
        // ```
        let permission_note = if permission_taken {
            " with its focus permission"
        } else {
            ""
        };
        write_line(&format!(
            "picker server: request {number}: window opened{permission_note}"
        ));
        // `.insert` puts the record into the map under the request's number.
        self.open.insert(
            number,
            OpenRequest {
                picker,
                choices: content.choices,
                address: content.address,
                connection,
                starting: None,
            },
        );
    }

    /// What:
    ///     The user chose row `row` of one window.
    /// Why:
    ///     The client is told what to start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// choose(number: number, row: number): void
    /// ```
    fn choose(
        &mut self,
        number: u64,
        row: usize,
    ) {
        // What:     `.get_mut(&number)` answers the record to change, or nothing; `let Some(open) = ... else
        //           { return; };` takes it out or leaves.
        // Why:      The window can be gone already.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = this.open.get(number); if (open === undefined) return;
        // ```
        let Some(open) = self.open.get_mut(&number) else {
            return;
        };
        // `.is_some()` is true while a start is under way, during which a second choice would start twice.
        if open.starting.is_some() {
            return;
        }
        // `.get(row)` answers the row or nothing.
        let Some(choice) = open.choices.get(row) else {
            return;
        };
        // `if let Err(error) = ...` runs the block when the row's profile is gone; the window says so and stays.
        if let Err(error) = choice.check_still_available() {
            open.picker.set_message(picker_window::could_not_open(
                &choice.label,
                &error.to_string(),
            ));
            return;
        }
        // What:     `match &choice.opening` picks by case. For a profile the browser is started as it is; `.clone()`
        //           copies the list and `.push` appends the address. For a plain row the program is this program
        //           itself with the option, the application's name and the address. `OsString::from` turns text
        //           into operating system text. The pair `(how, program, arguments)` carries the three results out.
        // Why:      The browser belongs to the client either way, never to the server.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [how, program, args] = choice.opening.kind === 'start-program'
        //   ? ['leave', opening.program, [...opening.arguments, address]]
        //   : ['wait', thisProgram, [`--${OPEN_WITH_OPTION}`, opening.application.identifier, address]];
        // ```
        let (how, program, arguments) = match &choice.opening {
            Opening::StartProgram {
                program, arguments, ..
            } => {
                let mut given = arguments.clone();
                given.push(OsString::from(open.address.as_str()));
                (HowToStart::LeaveItRunning, program.clone(), given)
            }
            Opening::Application(application) => {
                let given = vec![
                    OsString::from(format!("--{OPEN_WITH_OPTION}")),
                    OsString::from(application.identifier()),
                    OsString::from(open.address.as_str()),
                ];
                (
                    HowToStart::WaitUntilItEnds,
                    self.settings.this_program.clone(),
                    given,
                )
            }
        };
        // What:     `.into_os_string()` turns the path into plain operating system text.
        // Why:      The answer's fields are text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = { name: 'start', how, program, arguments: args };
        // ```
        let answer = Answer::Start {
            how,
            program: program.into_os_string(),
            arguments,
        };
        // `&mut open.connection` lends the connection to be written; a client that cannot be told is gone.
        if let Err(error) = write_message(&mut open.connection, &answer.to_fields()) {
            write_line(&format!("picker server: request {number}: the client is gone: {error}"));
            self.close(number);
            return;
        }
        open.starting = Some(row);
        write_line(&format!("picker server: request {number}: a row was chosen"));
    }

    /// What:
    ///     The user cancelled or closed one window:
    ///     the client is told "done" and the window goes.
    /// Why:
    ///     The client ends on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cancel(number: number): void
    /// ```
    fn cancel(
        &mut self,
        number: u64,
    ) {
        if let Some(open) = self.open.get_mut(&number)
            && let Err(error) = write_message(&mut open.connection, &Answer::Done.to_fields())
        {
            write_line(&format!("picker server: request {number}: the client is gone: {error}"));
        }
        self.close(number);
    }

    /// What:
    ///     The client says whether the program started.
    /// Why:
    ///     The window closes,
    ///     or shows why not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeReport(number: number, report: Report): void
    /// ```
    fn take_report(
        &mut self,
        number: u64,
        report: Report,
    ) {
        let Some(open) = self.open.get_mut(&number) else {
            return;
        };
        // What:     `.take()` empties the `Option` and answers what it held.
        // Why:      A report ends the start it belongs to; one without a start is not a report this server asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = open.starting; open.starting = undefined;
        // ```
        let Some(row) = open.starting.take() else {
            write_line(&format!("picker server: request {number}: a report nobody asked for"));
            self.close(number);
            return;
        };
        match report {
            Report::Started => {
                write_line(&format!("picker server: request {number}: started"));
                self.close(number);
            }
            // What:     `Report::Failed { text }` takes the reason out of the case.
            // Why:      The window shows it and stays, so the user can choose again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // open.picker.message = couldNotOpen(open.choices[row].label, report.text);
            // ```
            Report::Failed { text } => {
                write_line(&format!("picker server: request {number}: the start failed"));
                if let Some(choice) = open.choices.get(row) {
                    open.picker
                        .set_message(picker_window::could_not_open(&choice.label, &text));
                }
            }
        }
    }

    /// What:
    ///     Removes one window and ends its conversation.
    ///     Once no window is left,
    ///     the server ends if it was asked to leave,
    ///     and otherwise the idle time starts again.
    /// Why:
    ///     Every way a request ends comes here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(number: number): void
    /// ```
    fn close(
        &mut self,
        number: u64,
    ) {
        // `.remove(&number)` takes the record out of the map; a request that is gone already is left alone.
        let Some(open) = self.open.remove(&number) else {
            return;
        };
        if let Err(error) = open.picker.hide() {
            write_line(&format!("picker server: request {number}: hiding failed: {error}"));
        }
        open.connection.finish();
        // What:     `window_pages_kept_in_memory::window_hidden()` counts the closed window;
        //           `let last = self.open.is_empty();` records whether it was the last before the timer runs.
        // Why:      The keeper scans after the last window, and only then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // windowPagesKeptInMemory.windowHidden(); const last = this.open.size === 0;
        // ```
        window_pages_kept_in_memory::window_hidden();
        let last = self.open.is_empty();
        // What:     `slint::Timer::single_shot(Duration::ZERO, move || { drop(open); ... })` hands the record to the
        //           event loop, to be freed after the current event; after it is dropped the keeper is asked when
        //           this was the last window. `move || ...` takes `open` and `last` over.
        // Why:      This can run inside an action of this very window, whose code must not be freed under it; the
        //           window's own memory is gone before the keeper scans.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setTimeout(() => { open.picker.destroy(); if (last) windowPagesKeptInMemory.scanAfterWindowClosed(); }, 0);
        // ```
        slint::Timer::single_shot(Duration::ZERO, move || {
            drop(open);
            if last {
                window_pages_kept_in_memory::scan_after_window_closed();
            }
        });
        write_line(&format!("picker server: request {number}: window closed"));
        if !self.open.is_empty() {
            return;
        }
        if self.leaving {
            self.end();
        } else {
            self.restart_idle_timer();
        }
    }

    /// What:
    ///     Starts the idle time from its beginning,
    ///     when there is a limit.
    /// Why:
    ///     The limit counts from the moment the last window closed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restartIdleTimer(): void
    /// ```
    fn restart_idle_timer(&mut self) {
        // `if let Some(limit) = ...` runs the block only when there is a limit.
        if let Some(limit) = self.settings.idle_limit {
            // What:     `.start(mode, span, closure)` starts or restarts the timer; `SingleShot` runs it once.
            // Why:      When it runs out the server ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // clearTimeout(this.idleTimer); this.idleTimer = setTimeout(endWhenIdle, limit);
            // ```
            self.idle_timer
                .start(slint::TimerMode::SingleShot, limit, end_when_idle);
        }
    }

    /// What:
    ///     Stops accepting and ends the event loop,
    ///     which ends the program.
    /// Why:
    ///     The name is free before the program is gone,
    ///     so a client that comes now starts a new server and is not left unanswered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): void
    /// ```
    fn end(&self) {
        self.settings.stop.stop_and_wait();
        if let Err(error) = slint::quit_event_loop() {
            write_line(&format!("picker server: the event loop could not be ended: {error}"));
        }
    }
}

/// What:
///     The idle time ran out.
/// Why:
///     A server nobody used for so long leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endWhenIdle(): void;
/// ```
fn end_when_idle() {
    write_line("picker server: idle for too long: ending");
    with_server(|server| server.end());
}

/// What:
///     Connects the actions of one window to the events of its request:
///     choosing a row,
///     Escape and the close button.
///     `&Picker` lends the window.
/// Why:
///     Each window reports with its own request's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectActions(picker: Picker, number: number): void;
/// ```
fn connect_actions(
    picker: &Picker,
    number: u64,
) {
    // What:     `on_open_choice(move |index| ...)` stores an arrow function the window calls with the row number
    //           (an `i32`); `move` copies `number` into it. `let Ok(row) = usize::try_from(index) else
    //           { return; };` converts to the type lists are indexed with, or leaves when negative.
    // Why:      The action names the request and the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onOpenChoice((index) => server.choose(number, index));
    // ```
    picker.on_open_choice(move |index| {
        let Ok(row) = usize::try_from(index) else {
            return;
        };
        with_server(|server| server.choose(number, row));
    });
    // Escape.
    picker.on_cancel(move || with_server(|server| server.cancel(number)));
    // What:     `.window().on_close_requested(...)` runs when the desktop asks the window to close; its answer
    //           `HideWindow` lets it close.
    // Why:      Closing is cancelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // picker.onCloseRequested(() => { server.cancel(number); return 'hide'; });
    // ```
    picker.window().on_close_requested(move || {
        with_server(|server| server.cancel(number));
        return slint::CloseRequestResponse::HideWindow;
    });
}

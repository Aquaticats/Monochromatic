//! One link:
//! the client started as a desktop starts it,
//! its window followed until KWin took the first frame,
//! and what the client,
//! the server and KWin's main thread did until then.

/// The client's program.
/// What:
///     The path Cargo built it at.
/// Why:
///     Each link is one start of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_PROGRAM } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::CLIENT_PROGRAM;
/// The picker's session.
/// What:
///     `PickerSession` of the file beside this one.
/// Why:
///     A link is shown in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PickerSession } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::PickerSession;
/// Where a log stands now.
/// What:
///     `length_of` answers a file's size.
/// Why:
///     Only what a link adds to a log is read for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lengthOf } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::length_of;
/// Wait until something is so.
/// What:
///     `wait_for` asks a closure until it says yes,
///     within a limit.
/// Why:
///     A window is shown a moment after its link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitFor } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::wait_for;
/// The window a log tells of.
/// What:
///     `window_in_log` follows the first window after a place in a log.
/// Why:
///     That window is this link's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowInLog } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::window_in_log;
/// What a log holds after a place.
/// What:
///     `written_since` reads the new bytes.
/// Why:
///     The server says when it closed the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenSince } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::written_since;
/// A process's waits for memory from the disk.
/// What:
///     `major_page_faults_of` reads a process's count.
/// Why:
///     This computer swaps idle programs out,
///     and a link then waits for the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { majorPageFaultsOf } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::major_page_faults::major_page_faults_of;
/// The counts of a thread.
/// What:
///     `ThreadTime` of the crate that starts a program in a hidden KWin.
/// Why:
///     A link's work and waits are sums of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ThreadTime } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::scheduler_times::ThreadTime;
/// The difference of two readings.
/// What:
///     `spent_since` subtracts the first reading from the second,
///     thread by thread.
/// Why:
///     Only the time of this link counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spentSince } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::scheduler_times::spent_since;
/// The calling thread's counts.
/// What:
///     `this_thread` reads the test's own thread.
/// Why:
///     Starting the client makes this thread wait too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thisThread } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::scheduler_times::this_thread;
/// A process's threads.
/// What:
///     `threads_of` reads every thread's counts.
/// Why:
///     Each program is read before and after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { threadsOf } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::scheduler_times::threads_of;
/// The record of a window.
/// What:
///     `NewWindow` of the same crate.
/// Why:
///     The checks read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NewWindow } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::window_seen_in_messages::NewWindow;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Every figure of a link is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` is such a moment,
///     the sibling of `SystemTime`,
///     which is the computer's date and time.
/// Why:
///     The wait for the keyboard counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;
/// A moment on the wall clock.
/// What:
///     `SystemTime` is the computer's date and time.
/// Why:
///     The messages' stamps are on that clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Date.now()`.
/// ```
use std::time::SystemTime;

/// How much later than the test saw it a message's stamp may be before the two clocks are taken to differ.
const CLOCKS_MAY_DIFFER: Duration = Duration::from_millis(2);

/// How long a window whose client was given a permission may take to have the keyboard after its first frame
/// before the test goes on and reports that it has none.
const KEYBOARD_LIMIT: Duration = Duration::from_secs(2);

/// How long a window whose client was given no permission is watched for a keyboard it should not get.
const KEYBOARD_SETTLING: Duration = Duration::from_millis(300);

/// What:
///     What threads ran and waited during a link.
///     `#[derive(Clone, Copy, Debug, Default)]` has the compiler write copying,
///     printing and a record of zeros.
/// Why:
///     Each program has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Spent = { ran: number; waited: number };
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Spent {
    /// Time on a processor.
    pub ran: Duration,
    /// Time ready to run with no processor.
    pub waited: Duration,
}

/// What:
///     One link,
///     measured.
/// Why:
///     The checks and the printed numbers are made of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Link = { elapsed: number; client: Spent; server: Spent; kwin: Spent; /* ... */ };
/// ```
#[derive(Clone, Debug)]
pub struct Link {
    /// From just before the client was started until KWin took the window's first frame.
    pub elapsed: Duration,
    /// The client's one thread,
    /// from its start.
    pub client: Spent,
    /// The server:
    /// what every thread ran,
    /// and what the threads a link passes through waited.
    pub server: Spent,
    /// KWin's main thread.
    pub kwin: Spent,
    /// How long the test's own thread waited for a processor while starting the client.
    pub starting: Duration,
    /// From the server's commit of the first frame until KWin's answer:
    /// KWin's part.
    pub drawing_by_kwin: Duration,
    /// The client's major page faults from its start until the frame;
    /// `u64` is an unsigned 64 bit number.
    /// Printed,
    /// not judged.
    pub client_major_faults: u64,
    /// The server's major page faults during the link,
    /// printed,
    /// not judged.
    pub server_major_faults: u64,
    /// The permission to take the focus the client was given,
    /// if any.
    pub token: Option<String>,
    /// The window as the server's messages tell of it,
    /// over its whole life.
    pub window: NewWindow,
}

/// The figures a link is judged and printed by.
impl Link {
    /// What:
    ///     The time waited for a processor by the client,
    ///     the threads of the server a link passes through,
    ///     KWin's main thread and the test while it started the client.
    /// Why:
    ///     That time is the machine's load,
    ///     not the program's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waited(): number
    /// ```
    pub fn waited(&self) -> Duration {
        return self.client.waited + self.server.waited + self.kwin.waited + self.starting;
    }

    /// The time the client,
    /// the server and KWin's main thread ran on a processor.
    pub fn worked(&self) -> Duration {
        return self.client.ran + self.server.ran + self.kwin.ran;
    }

    /// What:
    ///     The figure the budget is held against:
    ///     the time to the shown frame without the time waited for a processor,
    ///     and never less than the time the three programs ran,
    ///     or than the whole time where they ran longer than that in parallel.
    ///     `.saturating_sub` subtracts and stops at zero,
    ///     `.max` takes the larger and `.min` the smaller.
    /// Why:
    ///     Two threads can wait at the same moment,
    ///     and then their waits add up to more than the link lost;
    ///     the work done is a floor no such sum can go under.
    ///     The figure never exceeds the time the link took.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// judged(): number { return Math.max(this.elapsed - this.waited(), Math.min(this.worked(), this.elapsed)); }
    /// ```
    pub fn judged(&self) -> Duration {
        return self
            .elapsed
            .saturating_sub(self.waited())
            .max(self.worked().min(self.elapsed));
    }
}

/// What:
///     The sums over the threads of one program:
///     all that ran,
///     and the waits of the threads `on_the_way` says yes to.
///     `&[ThreadTime]` lends a list;
///     `impl Fn(&ThreadTime) -> bool` is a closure that answers yes or no for a thread.
/// Why:
///     A thread that a link does not pass through may wait while the link goes on,
///     and its wait must not be taken off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sum(threads: ThreadTime[], onTheWay: (thread: ThreadTime) => boolean): Spent;
/// ```
fn sum(
    threads: &[ThreadTime],
    on_the_way: impl Fn(&ThreadTime) -> bool,
) -> Spent {
    // What:     `Spent::default()` is a record of zeros; `let mut` lets it grow. `for thread in threads` walks
    //           the lent list, `+=` adds.
    // Why:      One pass over the threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = { ran: 0, waited: 0 }; for (const thread of threads) { ... }
    // ```
    let mut total = Spent::default();
    for thread in threads {
        total.ran += thread.ran;
        if on_the_way(thread) {
            total.waited += thread.waited;
        }
    }
    return total;
}

/// What:
///     The threads of the server a link passes through:
///     the main thread,
///     which draws,
///     the one that accepts connections,
///     and the one of each request.
/// Why:
///     Those are the threads whose waits make a link later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onTheServersWay = (server: number) => (thread: ThreadTime) => boolean;
/// ```
fn on_the_servers_way(
    server: u32,
    thread: &ThreadTime,
) -> bool {
    // What:     `||` is "or"; `.starts_with` asks about the beginning of the name.
    // Why:      The server names its threads `accept` and `request N`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return thread.thread === server || thread.name === 'accept' || thread.name.startsWith('request ');
    // ```
    return thread.thread == server
        || thread.name == "accept"
        || thread.name.starts_with("request ");
}

/// What:
///     Shows one link and measures it:
///     starts the client with `link`,
///     given the permission `token` when there is one,
///     waits until KWin took the window's first frame,
///     reads the threads,
///     ends the client and waits until the server closed the window.
///     `server` is the running server's process,
///     or nothing when this link starts it.
/// Why:
///     Every link of the test goes through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showOneLink(session: PickerSession, link: string, token?: string, server?: number): Link;
/// ```
pub fn show_one_link(
    session: &PickerSession,
    link: &str,
    token: Option<String>,
    server: Option<u32>,
) -> Link {
    let log = session.server_log();
    let kwin = session.kwin.process();
    // What:     `.join` appends a name and `File::create` makes the file the client's errors go to.
    // Why:      The client says on its error output when something went wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const errors = openSync(join(folder, 'client.errors'), 'w');
    // ```
    let errors = session.kwin.test_folder().join("client.errors");
    let errors_file = std::fs::File::create(&errors).expect("make the client's error file");
    let mut command = session.command(CLIENT_PROGRAM);
    command
        .arg(link)
        .stdout(std::process::Stdio::null())
        .stderr(errors_file);
    // What:     `if let Some(given) = token.as_ref()` runs when there is a permission; `.as_ref()` looks at it
    //           without taking it.
    // Why:      A desktop hands the program it starts the permission in this variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (token) env.XDG_ACTIVATION_TOKEN = token;
    // ```
    if let Some(given) = token.as_ref() {
        command.env("XDG_ACTIVATION_TOKEN", given);
    }
    let from = length_of(&log);
    // What:     `server.map(threads_of)` reads the server's threads when there is a server, and
    //           `.unwrap_or_default()` gives an empty list otherwise.
    // Why:      Everything a new server's threads count belongs to this link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const serverBefore = server ? threadsOf(server) : [];
    // ```
    let server_before = server.map(threads_of).unwrap_or_default();
    // `.and_then(f)` applies `f` when there is a server; a server that starts now had no faults before.
    let faults_before = server.and_then(major_page_faults_of).unwrap_or(0);
    let kwin_before = threads_of(kwin);
    let mine_before = this_thread();
    let started = SystemTime::now();
    let mut client = command.spawn().expect("start the client");
    let mine_after = this_thread();
    // What:     `let mut shown = None;` holds the window once the closure found it shown. `try_wait` asks whether
    //           the client ended.
    // Why:      The times are read at once when the frame is seen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shown: NewWindow | undefined; waitFor(..., () => ...);
    // ```
    let mut shown = None;
    wait_for("the link's window to be shown", &session.kwin, || {
        shown =
            window_in_log(&log, from).filter(|window| return window.first_frame_shown.is_some());
        if shown.is_some() {
            return true;
        }
        let ended = client.try_wait().expect("ask about the client");
        // What:     `assert!(condition, message)` stops the test when the condition is false.
        // Why:      A client that ended before its window was shown says why on its error output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(client.exitCode === null, `...`);
        // ```
        assert!(
            ended.is_none(),
            "the client ended ({ended:?}) before a window was shown; it said:\n{}\nthe server wrote:\n{}",
            std::fs::read_to_string(&errors).unwrap_or_default(),
            written_since(&log, from)
        );
        return false;
    });
    // `.or_else(f)` asks the server's number when the caller knew none.
    let server_now = server
        .or_else(|| return session.listening_server())
        .expect("a server listens");
    let server_after = threads_of(server_now);
    let kwin_after = threads_of(kwin);
    let client_after = threads_of(client.id());
    // `.unwrap_or(0)` gives zero for a process that is gone, which a client waiting for its choice is not.
    let client_major_faults = major_page_faults_of(client.id()).unwrap_or(0);
    let faults_after = major_page_faults_of(server_now).unwrap_or(0);
    let seen = started
        .elapsed()
        .expect("the wall clock went back during a link");
    // What:     `.and_then(|w| w.first_frame_shown)` takes the stamp out of the window, and `.and_then(|m|
    //           m.since(started))` turns it into a time after the start; `.expect` fails when there is none.
    // Why:      That is the link's time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elapsed = shown!.firstFrameShown!.since(started)!;
    // ```
    let window_at_first = shown.expect("the wait ended with a window");
    let elapsed = window_at_first
        .first_frame_shown
        .and_then(|moment| return moment.since(started))
        .expect("the frame was shown after the client started");
    let committed = window_at_first
        .first_frame_committed
        .and_then(|moment| return moment.since(started))
        .expect("the frame was committed after the client started");
    assert!(
        elapsed <= seen + CLOCKS_MAY_DIFFER,
        "a message is stamped {elapsed:?} after the client's start, but the test saw it after {seen:?}: the two \
         clocks do not agree, so no time can be read from the messages"
    );
    // What:     `let began = Instant::now();` marks a moment; the loop looks until the window has the keyboard
    //           or the wait is over. `token.is_some()` asks whether a permission was given.
    // Why:      KWin gives the keyboard when the window appears, and ending the client before the server has
    //           read that would look as if it never had it.  Without a permission the same time passes, so a
    //           keyboard that should not come has had its chance to.  The times were read before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now(); while (token && !windowInLog(log)?.hasKeyboard && !late(began)) await sleep(1);
    // ```
    let began = Instant::now();
    let wait = if token.is_some() {
        KEYBOARD_LIMIT
    } else {
        KEYBOARD_SETTLING
    };
    while began.elapsed() < wait {
        let has_it =
            window_in_log(&log, from).is_some_and(|window| return window.has_had_the_keyboard);
        if has_it && token.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    // The client waits for a choice until it is ended; its end closes its window.
    client.kill().expect("end the client");
    client.wait().expect("wait for the client's end");
    wait_for(
        "the server to close the link's window",
        &session.kwin,
        || {
            return written_since(&log, from).contains("window closed");
        },
    );
    // What:     `std::fs::read_to_string` reads the client's errors; `assert_eq!` fails unless both sides are
    //           equal, and shows both.
    // Why:      A client that fell back to the picker on its own would be timed as if it had used the server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(readFileSync(errors, 'utf8'), '');
    // ```
    let said = std::fs::read_to_string(&errors).expect("read the client's error output");
    assert_eq!(
        said, "",
        "the client reported something on its error output"
    );
    // What:     `.into_iter().filter(...)` hands the readings out one by one and keeps the main thread's, whose
    //           number is the process's; `.collect()` gathers them into the list the variable's type names.
    // Why:      KWin's main thread composes the windows; its other threads are not on a link's way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kwinMain = spentSince(before, after).filter((thread) => thread.thread === kwin);
    // ```
    let kwin_main: Vec<ThreadTime> = spent_since(&kwin_before, &kwin_after)
        .into_iter()
        .filter(|thread| return thread.thread == kwin)
        .collect();
    return Link {
        elapsed,
        client: sum(&client_after, |_| return true),
        server: sum(&spent_since(&server_before, &server_after), |thread| {
            return on_the_servers_way(server_now, thread);
        }),
        // `|_| return true` is a closure that says yes to every thread.
        kwin: sum(&kwin_main, |_| return true),
        starting: mine_after.waited.saturating_sub(mine_before.waited),
        drawing_by_kwin: elapsed.saturating_sub(committed),
        client_major_faults,
        // `.saturating_sub` subtracts and stops at zero.
        server_major_faults: faults_after.saturating_sub(faults_before),
        token,
        window: window_in_log(&log, from).expect("the window's messages are in the log"),
    };
}

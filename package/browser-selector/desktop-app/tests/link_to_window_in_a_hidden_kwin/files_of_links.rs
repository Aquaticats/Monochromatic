//! Which files the client and the server open for a link,
//! and which programs are started,
//! seen by `strace` in links that are not timed:
//! tracing slows a program.
//! The server here is started by the test itself,
//! under `strace`;
//! the client finds it running.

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
///     The links are shown in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PickerSession } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::PickerSession;
/// The server's program.
/// What:
///     The path Cargo built it at.
/// Why:
///     The test starts it itself here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::SERVER_PROGRAM;
/// Where a log stands now.
/// What:
///     `length_of` answers a file's size.
/// Why:
///     Each link's messages start there.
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
///     Windows and records appear a moment after they were asked for.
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
///     A link is over once its window was shown.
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
/// One recorded call.
/// What:
///     `Call` of the crate that starts a program in a hidden KWin.
/// Why:
///     The record is read into these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Call } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::files_and_programs_opened::Call;
/// Read a record.
/// What:
///     `calls_in` reads each line that tells of a call.
/// Why:
///     The records are text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { callsIn } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::files_and_programs_opened::calls_in;
/// The words in front of a traced program.
/// What:
///     `strace_options` of the same module.
/// Why:
///     The reader counts on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { straceOptions } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::files_and_programs_opened::strace_options;
/// Stop the test where a program is missing.
/// What:
///     `require_programs` of the hidden KWin.
/// Why:
///     Without `strace` nothing of this file could be judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requirePrograms } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::require_programs;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     Records are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The settling after a link is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on the wall clock.
/// What:
///     `SystemTime` is the computer's date and time.
/// Why:
///     The record's stamps are on that clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Date.now()`.
/// ```
use std::time::SystemTime;
/// The beginning of the wall clock's count.
/// What:
///     `UNIX_EPOCH` is midnight UTC on 1 January 1970.
/// Why:
///     The record counts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` already counts from it.
/// ```
use std::time::UNIX_EPOCH;

/// How long the test waits after a link's window is closed before it sends the next link:
/// the server frees the window a moment after it hid it,
/// and then looks at its memory,
/// which must not fall into the next link's time.
const SETTLING: Duration = Duration::from_millis(300);

/// What:
///     The files one link opened.
///     `Vec<String>` is an owned list of owned texts.
/// Why:
///     Each link is judged on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesOfALink = { client: string[]; server: string[]; programsStartedByTheServer: string[] };
/// ```
#[derive(Clone, Debug)]
pub struct FilesOfALink {
    /// What the client opened,
    /// over its whole life.
    pub client: Vec<String>,
    /// What the server opened from the client's start until the window was seen on the screen.
    /// What it does later delays no link.
    pub server: Vec<String>,
    /// The programs the server started in that time.
    pub programs_started_by_the_server: Vec<String>,
}

/// What:
///     What the traced links showed.
/// Why:
///     Two judgements read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Traced = { links: FilesOfALink[]; programsRun: string[] };
/// ```
#[derive(Clone, Debug)]
pub struct Traced {
    /// The files of each link after the first,
    /// which only warms the server up.
    pub links: Vec<FilesOfALink>,
    /// Every program that was asked to run,
    /// by the server over its whole life and by each client.
    pub programs_run: Vec<String>,
}

/// What:
///     The paths of the calls that ran a program,
///     between `from` and `to`.
///     `&[Call]` lends a list.
/// Why:
///     The program the client starts is judged from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paths(calls: Call[], runs: boolean, from: number, to: number): string[];
/// ```
fn paths(
    calls: &[Call],
    runs: bool,
    from: Duration,
    to: Duration,
) -> Vec<String> {
    return calls
        .iter()
        .filter(|call| {
            return call.runs_a_program == runs && call.moment >= from && call.moment <= to;
        })
        .map(|call| return call.path.clone())
        .collect();
}

/// What:
///     The file calls the server made between `from` and `to`:
///     every recorded call that opened,
///     listed,
///     statted,
///     checked,
///     read the link of or synced a file,
///     each as the call's name and its path.
/// Why:
///     A link must not cost a look on the disk before its window is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serverFileCalls(calls: Call[], from: number, to: number): string[];
/// ```
fn server_file_calls(
    calls: &[Call],
    from: Duration,
    to: Duration,
) -> Vec<String> {
    return calls
        .iter()
        .filter(|call| {
            return !call.runs_a_program && call.moment >= from && call.moment <= to;
        })
        .map(|call| return format!("{} {}", call.called, call.path))
        .collect();
}

/// What:
///     The files the client opened between `from` and `to`,
///     as before:
///     the loader and the Rust start-up also stat files they do not open.
/// Why:
///     The client's opened files are judged as before;
///     the server's other calls are judged too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientOpenedFiles(calls: Call[], from: number, to: number): string[];
/// ```
fn client_opened_files(
    calls: &[Call],
    from: Duration,
    to: Duration,
) -> Vec<String> {
    return calls
        .iter()
        .filter(|call| {
            return !call.runs_a_program
                && call.moment >= from
                && call.moment <= to
                && matches!(
                    call.called.as_str(),
                    "open" | "openat" | "openat2" | "creat"
                );
        })
        .map(|call| return call.path.clone())
        .collect();
}

/// What:
///     The record in `file`,
///     once it says that the process `process` ended.
/// Why:
///     The tracer writes beside the program and may still be writing when the program is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishedRecord(session: PickerSession, file: string, process: number): string;
/// ```
fn finished_record(
    session: &PickerSession,
    file: &Path,
    process: u32,
) -> String {
    // What:     `String::new()` is an empty text; `std::fs::read_to_string` reads the file and
    //           `.unwrap_or_default()` gives an empty text while there is none. `.lines().any(...)` is "some
    //           line", `.starts_with` and `.contains` look at it.
    // Why:      The last line of a process is `+++ exited` or `+++ killed`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitFor(() => (record = read(file)).split('\n').some((line) => line.startsWith(`${process} `) && line.includes('+++')));
    // ```
    let mut record = String::new();
    let of_the_process = format!("{process} ");
    wait_for(
        "the tracer's record of a program's end",
        &session.kwin,
        || {
            record = std::fs::read_to_string(file).unwrap_or_default();
            return record
                .lines()
                .any(|line| return line.starts_with(&of_the_process) && line.contains("+++"));
        },
    );
    return record;
}

/// What:
///     Starts a server under `strace`,
///     shows one link to warm it up and then `count` links,
///     each client under `strace` too,
///     ends the server and reads the records.
///     `usize` is the unsigned number for counts and places,
///     the sibling of `u32`.
/// Why:
///     The files and programs of a link with a running server are read from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function traceLinks(session: PickerSession, count: number): Traced;
/// ```
pub fn trace_links(
    session: &PickerSession,
    count: usize,
) -> Traced {
    require_programs(&["strace"]);
    let folder = session.kwin.test_folder();
    let server_record = folder.join("server.strace");
    let server_log = folder.join("traced-server.log");
    // What:     `File::create` makes the log the server's messages go to. `.args(...)` adds the tracer's options,
    //           `.arg(SERVER_PROGRAM)` the program to trace and `.args([...])` its own options.
    // Why:      `--daemonize` makes the started process the server itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = spawn('strace', [...straceOptions(record), SERVER_PROGRAM, '--idle-seconds', '600']);
    // ```
    let log_file = std::fs::File::create(&server_log).expect("make the traced server's log");
    let mut server = session
        .command("strace")
        .args(strace_options(&server_record))
        .arg(SERVER_PROGRAM)
        .args(["--idle-seconds", "600"])
        .stdout(std::process::Stdio::null())
        .stderr(log_file)
        .spawn()
        .expect("start the server under strace");
    wait_for("the traced server to listen", &session.kwin, || {
        return session.listening_server() == Some(server.id());
    });
    // What:     `Vec::new()` collects each link's span of time and client record; `for number in 0..=count` counts
    //           from zero up to and including `count`.
    // Why:      Link zero warms the server up: its first window reads fonts once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let number = 0; number <= count; number += 1) { ... }
    // ```
    let mut spans: Vec<(Duration, Duration, String)> = Vec::new();
    for number in 0..=count {
        // `format!` builds text; `{number}` is the variable of that name.
        let record = folder.join(format!("client-{number}.strace"));
        let from = length_of(&server_log);
        let token = session.kwin.activation_token();
        // What:     `SystemTime::now().duration_since(UNIX_EPOCH)` is the time since 1970; `.expect` fails only on a
        //           clock set before it.
        // Why:      The record's stamps count the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = Date.now();
        // ```
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock after 1970");
        let mut client = session
            .command("strace")
            .args(strace_options(&record))
            .arg(CLIENT_PROGRAM)
            .arg(format!("https://example.test/traced-{number}"))
            .env("XDG_ACTIVATION_TOKEN", token)
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("start the client under strace");
        wait_for(
            "the traced link's window to be shown",
            &session.kwin,
            || {
                return window_in_log(&server_log, from)
                    .is_some_and(|window| return window.first_frame_shown.is_some());
            },
        );
        // The link ends here: its window is on the screen.
        let shown = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock after 1970");
        client.kill().expect("end the client");
        client.wait().expect("wait for the client's end");
        wait_for(
            "the server to close the traced link's window",
            &session.kwin,
            || {
                return written_since(&server_log, from).contains("window closed");
            },
        );
        // `std::thread::sleep` waits.
        std::thread::sleep(SETTLING);
        // `(a, b, c)` is a triple, a tuple.
        spans.push((
            started,
            shown,
            finished_record(session, &record, client.id()),
        ));
    }
    session.end_the_server();
    let status = server.wait().expect("wait for the traced server's end");
    assert!(status.success(), "the traced server ended with {status}");
    let server_calls = calls_in(&finished_record(session, &server_record, server.id()));
    // What:     `Duration::MAX` is the longest span there is; `paths(..., true, Duration::ZERO, Duration::MAX)`
    //           is every program ever run.
    // Why:      A helper started once at the server's start counts too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programsRun = paths(serverCalls, true, 0, Infinity);
    // ```
    let mut programs_run = paths(&server_calls, true, Duration::ZERO, Duration::MAX);
    let mut links = Vec::new();
    // What:     `.iter().enumerate()` walks the spans with their numbers; `(number, (from, to, record))` takes
    //           them apart.
    // Why:      The first span only warmed the server up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spans.forEach(([from, to, record], number) => { ... });
    // ```
    for (number, (from, to, record)) in spans.iter().enumerate() {
        let client_calls = calls_in(record);
        programs_run.extend(paths(&client_calls, true, Duration::ZERO, Duration::MAX));
        if number == 0 {
            continue;
        }
        // `*from` copies the span's value out from behind the reference.
        links.push(FilesOfALink {
            client: client_opened_files(&client_calls, Duration::ZERO, Duration::MAX),
            server: server_file_calls(&server_calls, *from, *to),
            programs_started_by_the_server: paths(&server_calls, true, *from, *to),
        });
    }
    return Traced {
        links,
        programs_run,
    };
}

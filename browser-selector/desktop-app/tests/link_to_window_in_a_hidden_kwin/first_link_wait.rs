//! The wall time a person waits for the first link:
//! from just before the client is started until KWin took the window's first picture,
//! for two builds in rotating turns,
//! each build running twice in a round so each is met against itself for its spread.
//! `FIRST_LINK_WITH` and `FIRST_LINK_WITHOUT` name folders holding each build's three programs.

/// The pause after a window closed.
/// What:
///     `CLOSING` of `main.rs`.
/// Why:
///     KWin's closing animation draws for a moment after the window is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLOSING } from './main.ts';
/// ```
use crate::CLOSING;
/// The session.
/// What:
///     `PickerSession` of the file beside this one,
///     and the reads of its log.
/// Why:
///     The first link on its own is timed in one hidden KWin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PickerSession } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::{
    PickerSession,
    length_of,
    wait_for,
    window_in_log,
    written_since,
};
/// How long KWin has to be idle before it draws at once.
/// What:
///     `KWIN_DRAWS_AT_ONCE_AFTER` of the hidden KWin session's crate.
/// Why:
///     Turns are this far apart,
///     so no turn waits for the next refresh of the virtual screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KWIN_DRAWS_AT_ONCE_AFTER } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::KWIN_DRAWS_AT_ONCE_AFTER;
/// The rotating order of turns.
/// What:
///     `order_of_round` of the speed comparison's crate.
/// Why:
///     Each build goes first as often as the other,
///     and no build always runs right after the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { orderOfRound } from '@monochromatic-dev/speed-comparison-in-turns/taking-turns';
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::order_of_round;
/// How a process writes its errors.
/// What:
///     `Stdio` says where a started program's output goes.
/// Why:
///     The client says on its error output when something went wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the `stdio` option of `spawn`.
/// ```
use std::process::Stdio;
/// A span of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     Each turn answers one.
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
///     The messages' stamps are on that clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Date.now()`.
/// ```
use std::time::SystemTime;

/// What:
///     Whole rounds timed after one thrown-away round,
///     whose turns warm the server's program and the control's files into the cache.
/// Why:
///     Five rounds give each build five turns in each of its two rotators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS = 5;
/// ```
const ROUNDS: usize = 5;

/// What:
///     Shows one first link with the client `client_program`,
///     waits until KWin took the window's first picture,
///     and answers the wall time from just before the client started.
/// Why:
///     A person waits this span,
///     including the server's start and every wait for a processor or a disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeAFirstLink(session: PickerSession, clientProgram: string, label: string, turn: number): number;
/// ```
fn time_a_first_link(
    session: &PickerSession,
    client_program: &str,
    label: &str,
    turn: usize,
) -> Duration {
    // What:     `session.end_the_server()` asks any server to leave; `sleep` waits for KWin's closing.
    // Why:      Each turn of the first link starts a fresh server in the same session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // session.endTheServer(); await sleep(KWIN_DRAWS_AT_ONCE_AFTER + CLOSING);
    // ```
    session.end_the_server();
    std::thread::sleep(KWIN_DRAWS_AT_ONCE_AFTER + CLOSING);
    let log = session.server_log();
    let from = length_of(&log);
    // What:     `.join(format!(...))` makes the file the client's errors go to; `File::create` makes it.
    // Why:      Each turn has its own error file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const errors = join(session.kwin.testFolder(), `first-link-wall-time-${label}-${turn}.errors`);
    // ```
    let errors = session
        .kwin
        .test_folder()
        .join(format!("first-link-wall-time-{label}-{turn}.errors"));
    let errors_file = std::fs::File::create(&errors).expect("make the client's error file");
    // What:     `session.command(...)` describes the client in the session's environment; `.arg` adds the link,
    //           `.stdout(Stdio::null())` drops its output, `.stderr(errors_file)` writes its errors to the file,
    //           and `.env(...)` gives it KWin's permission to take the focus.
    // Why:      A desktop starts the client this way with each link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = session.command(clientProgram).arg(link).stdout('ignore').stderr(errorsFile)
    //   .env('XDG_ACTIVATION_TOKEN', session.kwin.activationToken());
    // ```
    let mut command = session.command(client_program);
    command
        .arg(format!("https://example.test/first-link-{label}-{turn}"))
        .stdout(Stdio::null())
        .stderr(errors_file)
        .env("XDG_ACTIVATION_TOKEN", session.kwin.activation_token());
    // What:     `SystemTime::now()` marks the moment before the client starts; `.spawn()` starts it.
    // Why:      The wait begins at the call that opens the link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = Date.now(); const client = spawn(command);
    // ```
    let started = SystemTime::now();
    let mut client = command.spawn().expect("start the client");
    // What:     `let mut shown = None;` holds the window once the wait found its first picture.
    // Why:      The time is read from that window's stamp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shown: NewWindow | undefined;
    // ```
    let mut shown = None;
    wait_for("the first link's window to be shown", &session.kwin, || {
        // `.filter(f)` keeps the window only when `f` says yes of it; `first_frame_shown` is the moment.
        shown =
            window_in_log(&log, from).filter(|window| return window.first_frame_shown.is_some());
        if shown.is_some() {
            return true;
        }
        // `try_wait` asks whether the client ended; `assert!` stops the test with the client's errors when it did.
        let ended = client.try_wait().expect("ask about the client");
        assert!(
            ended.is_none(),
            "the client ended ({ended:?}) before a window was shown; it said:\n{}\nthe server wrote:\n{}",
            std::fs::read_to_string(&errors).unwrap_or_default(),
            written_since(&log, from)
        );
        return false;
    });
    // `.expect(text)` takes the window out of the present case or stops the test with the text.
    let window = shown.expect("the wait ended with a window");
    // What:     `.first_frame_shown` is the moment's `Option`; `.and_then(|moment| moment.since(started))`
    //           turns it into the span since the client started; `.expect(text)` takes that span.
    // Why:      That span is the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elapsed = window.firstFrameShown!.since(started)!;
    // ```
    let elapsed = window
        .first_frame_shown
        .and_then(|moment| return moment.since(started))
        .expect("the frame was shown after the client started");
    client.kill().expect("end the client");
    client.wait().expect("wait for the client's end");
    wait_for(
        "the server to close the first link's window",
        &session.kwin,
        || return written_since(&log, from).contains("window closed"),
    );
    session.end_the_server();
    return elapsed;
}

/// What:
///     Prints the wall time of first links for two builds in five counted rounds after one warm-up round:
///     each round runs the first build twice and the second build twice in a rotating order,
///     and each turn is its own fresh server.
/// Why:
///     The numbers say how long a person waits with the mend and without it,
///     and each build's own spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('print the first link wall time of two builds', () => { });
/// ```
#[test]
#[ignore = "measurement only; needs kwin_wayland and two folders of built programs named in FIRST_LINK_WITH and FIRST_LINK_WITHOUT"]
fn print_the_wait_of_the_first_link_of_two_builds() {
    // `.expect(text)` takes the environment value or stops the test with the text.
    let with =
        std::env::var("FIRST_LINK_WITH").expect("FIRST_LINK_WITH names the mended build's folder");
    let without = std::env::var("FIRST_LINK_WITHOUT")
        .expect("FIRST_LINK_WITHOUT names the other build's folder");
    // What:     `[...]` is a list of the two folder paths repeated twice; `["..."]` names each arm's log.
    // Why:      Each build runs twice in each round so its own spread is measured beside the other's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders = [with, with, without, without];
    // const names = ['with-1', 'with-2', 'without-1', 'without-2'];
    // ```
    let folders = [with.clone(), with, without.clone(), without];
    let names = ["with-1", "with-2", "without-1", "without-2"];
    let session = PickerSession::start("first-link-wall-time");
    // What:     `0..=ROUNDS` counts from zero through `ROUNDS`; round zero warms the caches and the rest are counted.
    // Why:      The first start of a program is slower than the starts that follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let round = 0; round <= ROUNDS; round += 1) { ... }
    // ```
    for round in 0..=ROUNDS {
        for arm in order_of_round(4, round) {
            // `Path::new(&folders[arm]).join(...)` names the arm's client program.
            let client = std::path::Path::new(&folders[arm]).join("monochromatic-browser-selector");
            // `.to_str().expect(...)` views the path as UTF-8 text for the command.
            let elapsed = time_a_first_link(
                &session,
                client.to_str().expect("a UTF-8 client path"),
                names[arm],
                round,
            );
            println!(
                "round {round} arm {}: {:.2} ms",
                names[arm],
                elapsed.as_secs_f64() * 1000.0
            );
        }
    }
    drop(session);
}

//! The speed test of a link:
//! a link with a running server and the first link that starts one,
//! each timed by the picker's own processor time in turns with the smallest Slint window,
//! and held to a multiple of the control.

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
/// Whether the control draws on a graphics card.
/// What:
///     `control_draws_on_a_graphics_card` of the file beside this one.
/// Why:
///     The bound was measured where the control draws with Mesa's software renderer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { controlDrawsOnAGraphicsCard } from './empty_slint_window.ts';
/// ```
use crate::empty_slint_window::control_draws_on_a_graphics_card;
/// One turn of the control.
/// What:
///     `processor_time_of_an_empty_slint_window` of the file beside this one.
/// Why:
///     Each control turn opens the smallest Slint window in the same session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processorTimeOfAnEmptySlintWindow } from './empty_slint_window.ts';
/// ```
use crate::empty_slint_window::processor_time_of_an_empty_slint_window;
/// One link.
/// What:
///     `show_one_link` of the file beside this one.
/// Why:
///     Each timed subject turn is one real link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showOneLink } from './one_link.ts';
/// ```
use crate::one_link::show_one_link;
/// The session.
/// What:
///     `PickerSession` of the file beside this one.
/// Why:
///     The links run in one hidden KWin with the fixture browsers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PickerSession } from './picker_in_the_session.ts';
/// ```
use crate::picker_in_the_session::PickerSession;
/// The release-build guard.
/// What:
///     `require_a_release_build` of `main.rs`.
/// Why:
///     A debug build's times say nothing about the released programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireAReleaseBuild } from './main.ts';
/// ```
use crate::require_a_release_build;
/// How long KWin has to be idle before it draws at once.
/// What:
///     `KWIN_DRAWS_AT_ONCE_AFTER` of the hidden KWin session's crate.
/// Why:
///     Turns are this far apart,
/// so no turn waits for the next refresh of the virtual screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KWIN_DRAWS_AT_ONCE_AFTER } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::KWIN_DRAWS_AT_ONCE_AFTER;
/// A folder of one test.
/// What:
///     `TestFolder` of the nested session's crate.
/// Why:
///     The control's Slint file is written into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestFolder } from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test::TestFolder;
/// One program the test may time.
/// What:
///     `TimedProgram` of the nested session's crate.
/// Why:
///     The control is described as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TimedProgram } from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test::TimedProgram;
/// The smallest Slint window.
/// What:
///     `smallest_slint_window` of the nested session's crate.
/// Why:
///     The control is a window of the same library that does nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { smallestSlintWindow } from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test::smallest_slint_window;
/// Taking turns and judging them.
/// What:
///     The shared comparison's types and functions.
/// Why:
///     The turn order,
/// the control against itself and the verdict live in one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns/comparing';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// The bound and the verdict.
/// What:
///     `Bounds`,
/// `Figure` and `Judgement` of the shared comparison.
/// Why:
///     The test states the figure and the multiple,
/// and prints the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Judgement } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
    Judgement,
};
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     A turn answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     One whole round of the turns,
///     thrown away first,
///     while the programs get into the file cache.
/// Why:
///     The first start of the server and of the control must not count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
///     Counted rounds before the first verdict:
///     five turns of the subject and ten of the control.
/// Why:
///     Five turns give the fastest a stable figure while one busy moment can be retried by more rounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;

/// What:
///     Counted rounds at most,
///     when a comparison is not within its bound at first.
/// Why:
///     A busy moment then costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the control's two arms may differ before the run says nothing.
/// Why:
///     The same value the other window tests measured on a shared runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 1.25;
/// ```
const MOST_CONTROL_SPREAD: f64 = 1.25;

/// What:
///     Most times the control the first link may take:
///     1.5 times 0.341,
///     the ratio on GitHub's machine (run 51885606682),
///     where the test runs.
///     Five measurements of the same code on a rented Google Cloud n4-highcpu-4 (4 vCPUs,
///     8 GiB) in asia-east2-a gave 0.317 to 0.325 on 2026-12-26.
///     The bound speaks about machines where the control draws with Mesa's software renderer;
///     a machine with a graphics card is not judged.
/// Why:
///     Half as much again as the highest measured ratio leaves room for a shared machine,
///     and a doubled cost still fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_FIRST_LINK = 0.5115;
/// ```
const MOST_TIMES_FIRST_LINK: f64 = 0.5115;

/// What:
///     Most times the control a link with a running server may take:
///     1.5 times 0.076,
///     the ratio on GitHub's machine (run 51885606682),
///     where the test runs.
///     Five measurements of the same code on the same Google Cloud n4-highcpu-4 gave 0.044 to 0.053 on 2026-12-26.
///     The bound speaks about machines where the control draws with Mesa's software renderer;
///     a machine with a graphics card is not judged.
/// Why:
///     Half as much again as the highest measured ratio leaves room for a shared machine,
///     and a doubled cost still fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_WITH_SERVER = 0.114;
/// ```
const MOST_TIMES_WITH_SERVER: f64 = 0.114;

/// What:
///     Which link a turn shows.
/// Why:
///     The two cases differ only in whether the client starts a server or finds one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Case = { kind: 'first' } | { kind: 'running'; server: number };
/// ```
#[derive(Clone, Copy, Debug)]
enum Case {
    /// The first link of a session,
    /// whose client starts the server.
    First,
    /// A link to the server that already runs.
    WithRunningServer {
        /// The server process's number.
        server: u32,
    },
}

/// What:
///     The subject and control turns of one case,
///     borrowing the session and the control program.
/// Why:
///     The shared comparison asks for one side at a time and takes the turn order itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TimedLinks<'a> { /* session, control, case, counters */ }
/// ```
struct TimedLinks<'a> {
    /// The hidden KWin session both arms run in.
    session: &'a PickerSession,
    /// The smallest Slint window run as control.
    control: &'a TimedProgram,
    /// Which link case each subject turn shows.
    case: Case,
    /// How many subject turns have been taken,
    /// naming each link.
    subject_turns: usize,
    /// How many control turns have been taken,
    /// naming each log.
    control_turns: usize,
}

/// What:
///     `impl TimeASide for TimedLinks<'_>` lets the shared comparison time each arm.
/// Why:
///     One method takes one turn of whichever side is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TimedLinks implements TimeASide
/// ```
impl TimeASide for TimedLinks<'_> {
    /// What:
    ///     Runs one turn of `side` and answers the processor time its picker processes or control used.
    /// Why:
    ///     Processor time counts what the programs did themselves,
    ///     not a wait for a busy machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): Duration
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `match side` picks the subject or the control turn.
        // Why:      Both sides answer one span in the same unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... } else { ... }
        // ```
        std::thread::sleep(KWIN_DRAWS_AT_ONCE_AFTER + CLOSING);
        match side {
            Side::Subject => {
                // What:     Each turn gets its own link and its own fresh permission from KWin.
                //           `show_one_link` starts the client and waits until KWin took the window's first frame.
                // Why:      Every subject turn is one real link.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const number = this.subjectTurns++;
                // const link = showOneLink(this.session, `https://example.test/turn-${number}`, token, server);
                // ```
                let number = self.subject_turns;
                self.subject_turns += 1;
                let token = Some(self.session.kwin.activation_token());
                let link_name = format!("https://example.test/link-speed-{number}");
                // What:     `match self.case` picks the running server or nothing, which makes the client start one.
                // Why:      The two cases count on their own.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const server = this.case.kind === 'running' ? this.case.server : undefined;
                // ```
                let running_server = match self.case {
                    Case::First => None,
                    Case::WithRunningServer {
                        server,
                    } => Some(server),
                };
                let link = show_one_link(self.session, &link_name, token, running_server);
                // What:     `link.client.ran` is the client's processor time; `link.server.ran` is every thread of the
                //           server; `+` adds the two spans.
                // Why:      The picker's processes are the client and the server, and their time is what the test
                //           holds to the control.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const ran = link.client.ran + link.server.ran;
                // ```
                let ran = link.client.ran + link.server.ran;
                // What:     In the first-link case `.end_the_server()` asks the server this turn started to leave.
                // Why:      The next subject turn of that case must also start a fresh server.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.case.kind === 'first') this.session.endTheServer();
                // ```
                if matches!(self.case, Case::First) {
                    self.session.end_the_server();
                }
                return ran;
            }
            Side::Control => {
                // What:     `self.control_turns` numbers this turn's log; `.control_turns += 1` moves to the next.
                // Why:      Each control turn must read only its own messages.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const turn = this.controlTurns++;
                // ```
                let turn = self.control_turns;
                self.control_turns += 1;
                // What:     `processor_time_of_an_empty_slint_window` starts the control in the same session and
                //           answers the processor time of its threads until the first frame.
                // Why:      The control is the smallest window of the same library.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return processorTimeOfAnEmptySlintWindow(this.session, this.control, turn);
                // ```
                return processor_time_of_an_empty_slint_window(self.session, self.control, turn);
            }
        }
    }
}

/// What:
///     Compares one case against the control in turns and stops the test when it is over its bound.
///     `&PickerSession` lends the session to both arms;
///     `&TimedProgram` lends the control;
///     `&str` names the case in the report;
///     `f64` is the bound.
/// Why:
///     The two cases share this comparator;
///     each has its own bound and its own turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeCase(session: PickerSession, control: TimedProgram, case: Case, what: string, mostTimes: number): void;
/// ```
fn judge_case(
    session: &PickerSession,
    control: &TimedProgram,
    case: Case,
    what: &str,
    most_times: f64,
) {
    // What:     `TimedLinks { ... }` builds the adapter; `mut` lets the comparison time through it.
    // Why:      The shared comparison takes each arm's turns through this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let turns = { session, control, case, subjectTurns: 0, controlTurns: 0 };
    // ```
    let mut turns = TimedLinks {
        session,
        control,
        case,
        subject_turns: 0,
        control_turns: 0,
    };
    // What:     `compare_two_programs` takes the turns and judges them; `Rounds` and `Bounds` state the choices.
    // Why:      The same shared helper the other window speed tests use owns the order and the verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged = compareTwoPrograms(turns, { warmUp: 1, atLeast: 5, atMost: 15 },
    //   { figure: 'fastest', mostTimes, mostControlSpread: 1.25 });
    // ```
    let judged: Judgement = compare_two_programs(
        &mut turns,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    // `.expect_within(what)` prints the report line and stops the test when the subject is over its bound or the run
    // says nothing.
    judged.expect_within(what);
}

/// What:
///     The first link that starts a server and a link to a running server are both answered within their bounds,
///     each as a multiple of an empty Slint window taken in turns in the same hidden KWin.
/// Why:
///     The picker's own work on a link must not grow past what a window of the same library costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a link is answered within times of an empty window', () => { });
/// ```
#[test]
#[ignore = "needs kwin_wayland, slint-viewer and release programs; run via the test.wayland or measure.link-speed Pants target"]
fn a_link_is_answered_within_times_of_an_empty_window() {
    require_a_release_build();
    // What:     `TestFolder::new(...)` makes the folder the control's Slint source is written into;
    //           `smallest_slint_window(&control_folder)` returns the program that shows it.
    // Why:      The control is the smallest window of the same library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controlFolder = TestFolder.new(tmp, 'browser-selector-empty-window');
    // const control = smallestSlintWindow(controlFolder);
    // ```
    let control_folder =
        TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "browser-selector-empty-window");
    let control: TimedProgram = smallest_slint_window(&control_folder);
    // What:     `PickerSession::start(...)` starts one hidden KWin with the fixture browsers;
    //           `.hold_the_keyboard()` opens a holding window first.
    // Why:      Both cases and the control run in one session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mut session = PickerSession.start('link-speed');
    // session.holdTheKeyboard();
    // ```
    let mut session = PickerSession::start("a-link-answered-within-times-of-an-empty-window");
    session.hold_the_keyboard();
    // What:     `control_draws_on_a_graphics_card(&session, &control, 0)` starts one control window and reads
    //           whether it drew into a graphics buffer; when it did, the test prints why and returns unjudged.
    // Why:      The bound speaks about a control drawn in software; a graphics card makes that control much
    //           cheaper, so judging the picker against it would blame the picker for the machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (controlDrawsOnAGraphicsCard(session, control, 0)) {
    //   console.log('NOT JUDGED | ...');
    //   return;
    // }
    // ```
    if control_draws_on_a_graphics_card(&session, &control, 0) {
        println!(
            "NOT JUDGED | the empty Slint window drew with a graphics card's dmabuf buffer, not Mesa's software renderer; the bound was measured where the control window draws in software, so this machine says nothing about the picker"
        );
        return;
    }
    // The first link that starts a server, against the control.
    judge_case(
        &session,
        &control,
        Case::First,
        "FIRST LINK | the first link, whose client starts the server",
        MOST_TIMES_FIRST_LINK,
    );
    // What:     `show_one_link` starts the server for the second case with an uncounted link;
    //           `session.listening_server()` answers its process number.
    // Why:      The second case needs a server already running before its first counted turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // showOneLink(session, 'https://example.test/server-start', token, undefined);
    // const server = session.listeningServer();
    // ```
    let start_token = Some(session.kwin.activation_token());
    let _server_start = show_one_link(
        &session,
        "https://example.test/server-start",
        start_token,
        None,
    );
    let server = session
        .listening_server()
        .expect("a server listens after the link that started it");
    // A link to the running server, against the control.
    judge_case(
        &session,
        &control,
        Case::WithRunningServer {
            server,
        },
        "LINK WITH A RUNNING SERVER | a link to the server that already runs",
        MOST_TIMES_WITH_SERVER,
    );
}

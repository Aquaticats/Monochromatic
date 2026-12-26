//! Times how soon the built source navigator shows the text of the file it was asked for,
//! in turns with an empty Slint window in the same compositor,
//! both counted in processor time.
//!
//! Run through `pants --no-pantsd export-codegen //package/ide/app:test.wayland`.

// What:     `#![cfg(target_os = "linux")]` compiles this whole file only for Linux; the `!` makes the
//           attribute apply to the file it stands in.
// Why:      The compositor is a Wayland compositor, which only Linux has here.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') { /* the file is not part of the program */ }
// ```
#![cfg(target_os = "linux")]

/// The crate that starts a program in a headless compositor and knows the control window.
/// What:
///     `use ... as headless;` brings the whole crate in under a shorter name.
///     The crate is `package/nested-wayland-session/starting-a-program-in-a-test-rust`.
/// Why:
///     The source navigator,
/// the terminal and the file manager are timed in one headless compositor the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as headless from '@monochromatic-dev/nested-wayland-session-starting-a-program-in-a-test';
/// ```
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` runs a subject and a control that the shared crate
///     `package/speed-comparison-in-turns/core-rust` turns against each other,
///     and judges the ratio.
/// Why:
///     A busy computer slows both sides,
///     so the ratio says what the program costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
///     the most times allowed and how far the control may differ from itself,
///     and `Figure` picks the fastest or the middle turn.
/// Why:
///     The limits of this test are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import file creation,
/// writing,
/// reading and metadata.
/// What:
///     `fs` is the part of the standard library that makes the disposable project and reads the timed programs' log.
/// Why:
///     The project is made in a throwaway folder and the log line proving the frame drew the text is read from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import an owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     The project and log paths outlive the calls that made them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a string.
/// ```
use std::path::PathBuf;

/// Import a started process.
/// What:
///     `Child` is a running program this test started and may wait for or end.
/// Why:
///     A readiness check is called with the program of the turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time.
/// Why:
///     A processor time of a turn is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     The most the fastest first picture of the source text may take,
///     as a multiple of the fastest first picture of the empty Slint window.
///     `f64` is a 64-bit fraction,
///     as a TS `number` is.
/// Why:
///     Placeholder until the five measured ratios on a rented machine set the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = 1000.0;
/// ```
const MOST_TIMES: f64 = 1000.0;

/// What:
///     One whole round of all arms thrown away first,
///     while the programs get into the file cache.
///     `usize` is a whole number sized for counting (siblings:
///     `u32`,
///     `u64`,
///     `i32`).
/// Why:
///     A cold first start of each program must not count in the times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
///     Counted rounds each arm takes before the first verdict,
///     and the most it takes when a comparison is still not within its bound.
/// Why:
///     Five turns settle the fastest one;
///     a busy moment then costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS: usize = 5;
const COUNTED_ROUNDS_AT_MOST: usize = 15;

/// What:
///     How far the control's two arms may differ before the run says nothing.
/// Why:
///     The four window tests measured their shared control against itself within 1.03;
///     a quarter leaves a shared runner room while still catching a control arm that behaves differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 1.25;
/// ```
const MOST_CONTROL_SPREAD: f64 = 1.25;

/// What:
///     The one line of text in the fixture file the program opens.
///     `&str` is borrowed text written into the program.
/// Why:
///     The test checks that this exact text is in the line where the program records the frame it drew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PICTURE_TEXT = 'I am a big cat.';
/// ```
const PICTURE_TEXT: &str = "I am a big cat.";

/// What:
///     The sentence the program logs after a frame is drawn,
///     followed by the source text the frame drew.
/// Why:
///     The test waits for this line and quotes it,
///     so a readiness verdict names the text seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_MARKER = 'the frame drew the source text';
/// ```
const LOG_MARKER: &str = "the frame drew the source text";

/// What:
///     Prints every thread of a running program with its processor time so far,
///     to find an eager startup step.
/// Why:
///     A temporary measurement of which thread spends the subject's first-picture processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printThreadTimes(pid: number): void
/// ```
fn print_thread_times(pid: u32) {
    // The thread name and processor nanoseconds of each thread.
    let mut rows: Vec<(u64, String)> = Vec::new();
    if let Ok(tasks) = fs::read_dir(format!("/proc/{pid}/task")) {
        for task in tasks.flatten() {
            // The folder of one thread.
            let folder = task.path();
            // The thread's name from the kernel.
            let comm = fs::read_to_string(folder.join("comm"))
                .unwrap_or_default()
                .trim()
                .to_string();
            // The first field is the thread's processor nanoseconds.
            let ns = fs::read_to_string(folder.join("schedstat"))
                .ok()
                .and_then(|text| {
                    text.split_whitespace()
                        .next()
                        .and_then(|word| word.parse::<u64>().ok())
                })
                .unwrap_or(0);
            rows.push((ns, comm));
        }
    }
    rows.sort_by(|left, right| right.0.cmp(&left.0));
    for (ns, comm) in rows {
        println!("THREAD {comm} {:.1} ms", ns as f64 / 1_000_000.0);
    }
}

/// What:
///     The two timed programs behind the shared comparison's sides,
///     lent beside the compositor that starts them and the path of the log they write into.
///     `'a` names how long the borrowed compositor lives.
/// Why:
///     Every turn starts the subject or the control in the same compositor and reads its own processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class IdeAndEmptyWindow { /* borrows compositor, subject, control and log path */ }
/// ```
struct IdeAndEmptyWindow<'a> {
    /// The compositor both programs are started in.
    compositor: &'a mut headless::CompositorForTimedStarts,
    /// The source navigator opened on the fixture file.
    subject: headless::TimedProgram,
    /// The empty Slint window shown by `slint-viewer`.
    control: headless::TimedProgram,
    /// The log each timed program appends its output to.
    log_path: PathBuf,
}

/// What:
///     `impl TimeASide for IdeAndEmptyWindow<'_>` gives the adapter the one method the shared comparison calls.
/// Why:
///     One turn of the subject ends when the log names the text the frame drew;
///     one turn of the control ends when the compositor lists its window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // IdeAndEmptyWindow implements TimeASide
/// ```
impl TimeASide for IdeAndEmptyWindow<'_> {
    /// What:
    ///     Starts the program of `side` in the compositor and answers its processor time until it is ready.
    /// Why:
    ///     Both sides are timed in the same compositor on processor time,
    ///     one at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): number
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // Destructuring lends the fields separately so the compositor can be borrowed to time while the programs are read.
        let Self {
            compositor,
            subject,
            control,
            log_path,
        } = self;
        // What:     `match` picks the subject's readiness or the control's.
        // Why:      The subject is ready when its drawn frame carries the fixture text;
        //           the empty window when the compositor lists it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... } else { ... }
        // ```
        return match side {
            Side::Subject => {
                // How much of the shared log is already old output from earlier turns.
                let start = fs::metadata(&*log_path)
                    .map(|metadata| metadata.len(),)
                    .unwrap_or(0,);
                // The log line that showed the fixture text, once a check sees it.
                let mut seen = String::new();
                // What:     A closure checks the log appended after `start` for the marker line with the fixture text.
                // Why:      The program writes that line only after a frame with the source text was drawn.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const ready = (child) => {
                //   const text = readFileSync(logPath, 'utf8').slice(start);
                //   const line = text.split('\n').find(l => l.includes(LOG_MARKER) && l.includes(PICTURE_TEXT));
                //   if (line) { seen = line; return true; }
                //   return false;
                // };
                // ```
                let mut ready = |child: &mut Child| {
                    let text = fs::read_to_string(&*log_path).unwrap_or_default();
                    let offset = usize::try_from(start).unwrap_or(0);
                    if offset >= text.len() {
                        return false;
                    }
                    for line in text[offset..].lines() {
                        if line.contains(LOG_MARKER) && line.contains(PICTURE_TEXT) {
                            seen = line.to_string();
                            if std::env::var_os("IDE_SPEED_THREAD_TIMES").is_some() {
                                print_thread_times(child.id());
                            }
                            return true;
                        }
                    }
                    return false;
                };
                // The processor time of one subject turn.
                let took: Duration =
                    compositor.time_to_ready_in_processor_time(subject, &mut ready);
                // What:     The readiness line this turn saw, quoted for the test's log.
                // Why:      A passing test prints what its picture showed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.log(`FIRST PICTURE | the source navigator | ${seen}`);
                // ```
                if !seen.is_empty() {
                    println!("FIRST PICTURE | the source navigator | {seen}");
                }
                // Hand back the turn's processor time.
                took
            }
            Side::Control => {
                // The processor time of one empty Slint window turn until the compositor lists it.
                compositor.time_to_first_window_in_processor_time(control)
            }
        };
    }
}

/// What:
///     Starts the built source navigator on a one-line fixture project in a throwaway home and compositor,
///     times its first picture in processor time against an empty Slint window in turns,
///     and stops the test unless the fastest subject turn is within `MOST_TIMES` of the control's.
/// Why:
///     A slower first picture is a slower wait for the person opening a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: 'shows the source text within times of an empty window', fn: ... });
/// ```
#[test]
#[ignore = "needs the nested compositor; run through the test.wayland Pants target"]
fn the_source_navigator_shows_the_file_text_about_as_soon_as_an_empty_slint_window() {
    // The test's folders, including the throwaway home the program gets.
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "source-navigator-first-picture");
    // The project root the program is asked to open.
    let project: PathBuf = folder.path.join("project");
    fs::create_dir(&project).expect("make the fixture project folder");
    // What:     `fs::write` writes the fixture file without a trailing newline.
    // Why:      The one line is the exact text the test checks for in the frame record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(project, 'view.txt'), PICTURE_TEXT);
    // ```
    fs::write(project.join("view.txt"), PICTURE_TEXT).expect("write the fixture source file");
    // What:     `CompositorForTimedStarts::open` starts one headless compositor with a sleeping script in it.
    // Why:      Both programs are started into this one compositor, one after another,
    //           so the compositor's own start is in none of the times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compositor = headless.CompositorForTimedStarts.open(folder);
    // ```
    let mut compositor: headless::CompositorForTimedStarts =
        headless::CompositorForTimedStarts::open(&folder);
    // The path of the log both timed programs write their output into.
    let log_path: PathBuf = compositor.program_log().to_path_buf();
    // What:     `headless::TimedProgram { ... }` builds the subject's command, arguments and environment.
    // Why:      It opens the fixture project and file, with no language server needed for a `.txt` file,
    //           and logs the frame record the readiness check reads.
    //           `SLINT_WGPU_CPU=1` lets Slint's backend selector accept the CPU Vulkan adapter the test feature opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subject = { path: builtProgram, arguments: [project, '--file', 'view.txt'],
    //   environment: [['RUST_LOG', 'ide_app=debug,monochromatic_ide=debug'], ['SLINT_BACKEND', 'winit'], ['SLINT_WGPU_CPU', '1']] };
    // ```
    let subject: headless::TimedProgram = headless::TimedProgram {
        path: env!("CARGO_BIN_EXE_monochromatic-ide").into(),
        arguments: vec![
            project.into(),
            "--file".into(),
            "view.txt".into(),
        ],
        environment: vec![
            (
                "RUST_LOG".to_owned(),
                "ide_app=debug,monochromatic_ide=debug".into(),
            ),
            ("SLINT_BACKEND".to_owned(), "winit".into()),
            ("SLINT_WGPU_CPU".to_owned(), "1".into()),
        ],
    };
    // The empty Slint window shown by `slint-viewer`, which the test finds on `PATH`.
    let control: headless::TimedProgram = headless::smallest_slint_window(&folder);
    // The adapter that takes one turn of either program in the shared compositor.
    let mut programs = IdeAndEmptyWindow {
        compositor: &mut compositor,
        subject,
        control,
        log_path,
    };
    // What:     `compare_two_programs` takes the turns in changing order and judges their ratio.
    // Why:      The turn order, the spread check and the verdict belong to the shared crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const judged = compareTwoPrograms(programs, { warmUp: 1, atLeast: 5, atMost: 15 },
    //   { figure: 'fastest', mostTimes: MOST_TIMES, mostControlSpread: 1.25 });
    // ```
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::Fastest,
            most_times: MOST_TIMES,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    );
    // What:     `expect_within` prints the report line and stops the test unless the subject is within its bound.
    // Why:      A failing line shows the ratio, both figures and every counted turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // judged.expectWithin('FIRST PICTURE | the source navigator');
    // ```
    judged.expect_within("FIRST PICTURE | the source navigator");
}

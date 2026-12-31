#![cfg(target_os = "linux")]
//! What:
//! Times the prompt of each shell with the build under test and with the last release,
//! which take turns,
//! and fails when the build under test is slower.
//! Two times are taken for each prompt:
//! from Enter until the next prompt waits for typing,
//! and from Enter until every late part of it is on the screen.
//! Why:
//! `0.1.0-alpha.9` to `0.1.0-alpha.11` drew each late part half a second late on some kernels.
//! Every test passed,
//! because each only asked whether the part arrives.
//!
//! The tests are ignored in an ordinary run:
//! consistent times need a machine that does nothing else,
//! so `.github/workflows/async-prompt-speed.yml` runs them on GitHub's runners.
//! The package README's section "Speed" says how to run them by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how_fast_a_prompt_is.test.ts
//! ```

use monochromatic_empty_home as _;

/// The disposable shells,
/// terminal emulator and screen waits the screen tests share.
mod screen_reading_fixtures;

/// Import the file writing function.
/// What:
/// `fs::write` replaces a file's text.
/// Why:
/// Each round writes its number where the late parts read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the owned path type.
/// What:
/// `PathBuf` owns its text (sibling:
/// `Path`,
/// borrowed).
/// Why:
/// Each arm keeps the path of its program and of its round file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the time types.
/// What:
/// `Duration` is a span of time and `Instant` a moment of a clock that never goes back
/// (sibling:
/// `SystemTime`,
/// which a clock change moves).
/// Why:
/// Every result here is the span between two moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the painter's wait for a kernel it does not know.
/// What:
/// `BASH_WAIT_CHANNEL_FALLBACK_AFTER` is how long each late part waits when nothing says what bash waits for.
/// Why:
/// The test that forces this wait takes its length from the program instead of repeating the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BASH_WAIT_CHANNEL_FALLBACK_AFTER } from '../src/running_a_prompt_worker/painting_the_reserved_rows.ts';
/// ```
use async_prompt::running_a_prompt_worker::painting_the_reserved_rows::BASH_WAIT_CHANNEL_FALLBACK_AFTER;

/// Import the record of turns.
/// What:
/// `Turns` lets arms take turns in an order that changes every round,
/// and keeps each counted turn's times.
/// It is from the repository's own crate for comparing programs by turns,
/// `package/speed-comparison-in-turns/core-rust`.
/// Why:
/// The shells of this test are its arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Turns } from '@monochromatic-dev/speed-comparison-in-turns/taking-turns';
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::Turns;

/// Import what takes a turn.
/// What:
/// `TakeATurn` is the interface of anything with arms;
/// `impl` it for a type to let its arms take turns.
/// Why:
/// Only this file knows how to take one prompt of one shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeATurn } from '@monochromatic-dev/speed-comparison-in-turns/taking-turns';
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;

/// Import the judge.
/// What:
/// `judge` reads from counted turns whether a subject stayed within its bound,
/// or that the run says nothing because the control differs from itself.
/// Why:
/// Both times of every prompt are judged with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judge } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::judge;

/// Import what a subject is held to.
/// What:
/// `Bounds` holds the figure compared,
/// the bound and how far the control may differ from itself.
/// Why:
/// The prompt's limits are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds;

/// Import the figure of an arm.
/// What:
/// `Figure` says which turn stands for an arm:
/// the fastest or the middle one.
/// Why:
/// The prompt compares middle turns:
/// one round that something else held up does not move them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Figure } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;

/// Import the arms of each side.
/// What:
/// `WhichArms` lists the arms that run the subject and those that run the control.
/// Why:
/// The last release is the control,
/// and runs twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhichArms } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::WhichArms;

/// Import the verdicts.
/// What:
/// `Verdict` is within the bound,
/// over it,
/// or nothing to say.
/// Why:
/// The forced slow prompt must come out over its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Verdict } from '@monochromatic-dev/speed-comparison-in-turns/judging';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::Verdict;

/// Import the screen fixtures.
/// What:
/// `ScreenReadingScratch` is one disposable home,
/// `ScreenSession` a real shell on an emulated terminal,
/// `ScreenSnapshot` its screen,
/// and `ShellOnScreen` names the shell.
/// Why:
/// The time that counts is when a person sees the text,
/// which only the screen shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenReadingScratch, ScreenSession, ScreenSnapshot, ShellOnScreen } from './screen_reading_fixtures/mod.ts';
/// ```
use crate::screen_reading_fixtures::{
    ScreenReadingScratch,
    ScreenSession,
    ScreenSnapshot,
    ShellOnScreen,
    WORK_FOLDER_NAME,
    json_string,
    quote_path,
};

/// The environment variable that names the last release's program.
const BASELINE_VARIABLE: &str = "ASYNC_PROMPT_SPEED_BASELINE";

/// The environment variable that forces what the painter reads about bash's wait.
const FORCED_WAIT_CHANNEL_VARIABLE: &str = "ASYNC_PROMPT_TEST_WCHAN_READING";

/// The names of the late parts of each prompt.
/// More than one shows a wait that every part adds.
const LATE_PARTS: [&str; 4] = ["alpha", "beta", "gamma", "delta"];

/// How many timed rounds each test takes.
/// An odd count has one middle value.
const ROUNDS: usize = 25;

/// How many rounds come first without being counted,
/// while the shell and the program get into the file cache.
const WARM_UP_ROUNDS: usize = 3;

/// The limit on every wait for a screen.
const WAIT_LIMIT: Duration = Duration::from_secs(30);

/// How long the late parts of one prompt may take before they count as lost.
/// The slowest prompt known took two seconds,
/// with `0.1.0-alpha.11` in bash on GitHub's runner.
const LATE_PARTS_LIMIT: Duration = Duration::from_secs(5);

/// The pause before each timed prompt.
/// The prompt timed before it,
/// of another arm,
/// then has nothing left to do that would slow this one.
const PAUSE_BETWEEN_TURNS: Duration = Duration::from_millis(60);

/// What:
/// How many times as long as the last release the build under test may take,
/// comparing the middle values.
/// `f64` is a number with a fraction (siblings:
/// `f32`,
/// with half the digits,
/// and the whole-number types).
/// Why:
/// Two shells with one and the same program differ by less,
/// see `MOST_SPREAD_OF_ONE_PROGRAM`.
/// With one and the same source on both sides (run 51503136076),
/// the program built in the job took 3 to 8 percent longer in zsh than the downloaded release,
/// so a few percent there come from this comparison and not from a change.
/// A quarter is more than all of that,
/// and less than any slowdown a person would notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOWEST_ALLOWED_RATIO = 1.25;
/// ```
const SLOWEST_ALLOWED_RATIO: f64 = 1.25;

/// What:
/// How far two shells with one and the same program may differ before a run says nothing about a build.
/// Why:
/// In five runs on GitHub's runner on 2026-12-25 (UTC),
/// two shells with one and the same program differed by up to 6 percent in bash and zsh,
/// up to 3 percent in fish and up to 9 percent in PowerShell.
/// A run where they differ by more than 15 percent was disturbed by something else,
/// and what it says about the build could be the disturbance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_ONE_PROGRAM = 1.15;
/// ```
const MOST_SPREAD_OF_ONE_PROGRAM: f64 = 1.15;

/// Which of a turn's two times is from Enter until the next prompt waits for typing.
const UNTIL_PROMPT: usize = 0;

/// Which of a turn's two times is from Enter until every late part is on the screen.
const UNTIL_LATE_PARTS: usize = 1;

/// What:
/// The limits every comparison of this file is judged by.
/// Middle turns are compared:
/// one round that something else held up does not move them.
/// Why:
/// Both limits are the prompt's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits = (): Bounds => ({ figure: 'middle', mostTimes: SLOWEST_ALLOWED_RATIO, mostControlSpread: MOST_SPREAD_OF_ONE_PROGRAM });
/// ```
fn limits() -> Bounds {
    return Bounds {
        figure: Figure::Middle,
        most_times: SLOWEST_ALLOWED_RATIO,
        most_control_spread: MOST_SPREAD_OF_ONE_PROGRAM,
    };
}

/// What:
/// Takes as many rounds again,
/// once,
/// when the control arms of `which` differ too much in any of `measures`.
/// `&mut` borrows the shells and the record to add to them.
/// Why:
/// A moment that disturbed the machine is then a smaller part of the run,
/// which can still give a verdict instead of saying nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeRoundsAgainIfNothingCanBeSaid(running: ShellArms, turns: Turns, measures: number[], which: WhichArms): void
/// ```
fn take_rounds_again_if_nothing_can_be_said(
    running: &mut ShellArms,
    turns: &mut Turns,
    measures: &[usize],
    which: &WhichArms,
) {
    // What:     `.any(...)` is true when one item passes the check; `*measure` reads the number behind the borrow.
    // Why:      One disturbed time of the two is enough to go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nothing = measures.some((measure) => judge(turns, measure, which, limits()).verdict === 'saysNothing');
    // ```
    let nothing: bool = measures.iter().any(|measure| {
        return judge(turns, *measure, which, limits()).verdict == Verdict::SaysNothing;
    });
    if nothing {
        println!(
            "SPEED {} | two shells with one program differ too much to say anything; {ROUNDS} rounds more",
            running.shell.name()
        );
        turns.take_rounds(running, ROUNDS);
    }
}

/// What:
/// One way to run the prompt:
/// a program and what its painter is told about bash's wait.
/// Why:
/// Every arm gets a shell of its own,
/// and the arms take turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arm = { label: string; program: string; forcedWaitChannel?: string };
/// ```
struct Arm {
    /// The name the report prints.
    label: &'static str,
    /// The program's executable file.
    program: PathBuf,
    /// The forced reading,
    /// or `None` for what the kernel says.
    forced_wait_channel: Option<&'static str>,
}

/// What:
/// One arm's live shell;
/// the times of its turns are kept by `Turns`.
/// Why:
/// The shells stay open for the whole test,
/// so a round costs one prompt and not a shell's start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningArm = { label: string; session: ScreenSession; roundFile: string; turnsTaken: number; scratch: ScreenReadingScratch };
/// ```
struct RunningArm {
    /// The name the report prints.
    label: &'static str,
    /// The live shell,
    /// ended before its fixture folders go.
    session: ScreenSession,
    /// The file the late parts read their round number from.
    round_file: PathBuf,
    /// Turns this shell has taken,
    /// warm-up ones included,
    /// which name its round.
    turns_taken: usize,
    /// The disposable home,
    /// removed when this value is dropped.
    scratch: ScreenReadingScratch,
}

/// What:
/// The build under test.
/// Why:
/// Cargo gives an integration test the path of the program it just built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtProgram(): string
/// ```
fn built_program() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_async-prompt"));
}

/// What:
/// The last release's program,
/// from the environment.
/// Why:
/// A missing baseline must stop the test with the way to give one,
/// because a comparison without it would say nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastRelease(): string
/// ```
fn last_release() -> PathBuf {
    let given = std::env::var_os(BASELINE_VARIABLE).unwrap_or_else(|| {
        panic!("set {BASELINE_VARIABLE} to the last release's async-prompt program");
    });
    let program: PathBuf = PathBuf::from(given);
    assert!(
        program.is_file(),
        "{BASELINE_VARIABLE} names no file: {}",
        program.display()
    );
    return program;
}

/// What:
/// The line a round types into `shell`,
/// which does nothing and holds `mark`.
/// Why:
/// The mark tells the row the line was typed on from the next prompt's row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineThatDoesNothing(shell: ShellOnScreen, mark: string): string
/// ```
fn line_that_does_nothing(
    shell: ShellOnScreen,
    mark: &str,
) -> String {
    if shell == ShellOnScreen::Pwsh {
        return format!("[void]'{mark}'");
    }
    return format!("true {mark}");
}

/// What:
/// Says whether a new prompt waits for typing below the row that holds `mark`.
/// Why:
/// That is the moment a person can type again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptWaitsBelow(screen: ScreenSnapshot, mark: string): boolean
/// ```
fn prompt_waits_below(
    screen: &ScreenSnapshot,
    mark: &str,
) -> bool {
    // `.get(...)` gives the cursor's row, or `None` for a row outside the screen.
    let cursor_on_prompt: bool = screen
        .rows
        .get(screen.cursor_row)
        .is_some_and(|row| return row.contains('❯') && !row.contains(mark));
    // `.take(screen.cursor_row)` looks at the rows above the cursor only.
    let mark_above: bool = screen
        .rows
        .iter()
        .take(screen.cursor_row)
        .any(|row| return row.contains(mark));
    return cursor_on_prompt && mark_above;
}

/// What:
/// Starts one arm's shell and waits for its first prompt.
/// `arm` is taken whole;
/// `shell` is copied.
/// Why:
/// Each arm has its own home,
/// so no arm reads what another kept for the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(arm: Arm, shell: ShellOnScreen): RunningArm
/// ```
fn start(
    arm: Arm,
    shell: ShellOnScreen,
) -> RunningArm {
    let mut scratch: ScreenReadingScratch =
        ScreenReadingScratch::new(&format!("speed-{}-{}", shell.name(), arm.label));
    scratch.use_program(&arm.program);
    if let Some(reading) = arm.forced_wait_channel {
        scratch.set_variable(FORCED_WAIT_CHANNEL_VARIABLE, reading);
    }
    let round_file: PathBuf = scratch.root().join("round");
    fs::write(&round_file, "none\n").expect("write the first round's name");
    // What:
    // Each part is a command that prints its name and the round it ran in; `read` is built into `sh`.
    // Why:
    // A part's old value stays on the screen until the fresh one arrives, and only the round tells them apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = LATE_PARTS.map((part) => [part, { 'when-folder-has': ['late-parts'], run: ['sh', '-c', script] }]);
    // ```
    let segments: Vec<String> = LATE_PARTS
        .iter()
        .map(|part| {
            let script: String = format!(
                "read round < {}; printf '{part}-%s' \"$round\"",
                quote_path(&round_file)
            );
            return format!(
                r#""{part}": {{"when-folder-has": ["late-parts"], "run": ["sh", "-c", {}]}}"#,
                json_string(&script)
            );
        })
        .collect();
    let names: Vec<String> = LATE_PARTS
        .iter()
        .map(|part| return json_string(part))
        .collect();
    scratch.write_configuration(&format!(
        r#"{{
  "lines": [
    {{"start": ["folder", {}], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{{}}}
}}"#,
        names.join(", "),
        segments.join(", ")
    ));
    scratch.write_file(&scratch.work().join("late-parts"), "");
    let mut session: ScreenSession = scratch.start_shell(shell, 300);
    // PowerShell loads the hook from its profile; the other shells are told to.
    if shell != ShellOnScreen::Pwsh {
        let hook_file: PathBuf = scratch.hook_file(shell);
        session.wait_for_screen("the shell's own first prompt", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains(screen_reading_fixtures::INITIAL_PROMPT_MARKER));
        });
        session.send_line(&shell.source_hook_command(&hook_file));
    }
    session.wait_for_screen("the first prompt of the hook", WAIT_LIMIT, |screen| {
        let cursor_on_prompt: bool = screen
            .rows
            .get(screen.cursor_row)
            .is_some_and(|row| return row.contains('❯'));
        return cursor_on_prompt
            && screen
                .rows
                .iter()
                .any(|row| return row.contains(WORK_FOLDER_NAME));
    });
    return RunningArm {
        label: arm.label,
        session,
        round_file,
        turns_taken: 0,
        scratch,
    };
}

/// What:
/// Takes one prompt of one arm and gives the two spans it took.
/// `running` is borrowed for writing;
/// `round` names the round.
/// Why:
/// Both spans begin with the same Enter,
/// as they do for a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeOnePrompt(running: RunningArm, shell: ShellOnScreen, round: string): [number, number]
/// ```
fn time_one_prompt(
    running: &mut RunningArm,
    shell: ShellOnScreen,
    round: &str,
) -> (Duration, Duration) {
    fs::write(&running.round_file, format!("{round}\n")).expect("write the round's name");
    running.session.collect_for(PAUSE_BETWEEN_TURNS);
    let line: String = line_that_does_nothing(shell, round);
    // The line is typed before the clock starts, so only the Enter is timed.
    running.session.send(&line);
    running
        .session
        .wait_for_screen("the typed line", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .get(screen.cursor_row)
                .is_some_and(|row| return row.contains(&line));
        });
    let entered: Instant = Instant::now();
    running.session.send("\r");
    running
        .session
        .wait_for_screen("the next prompt", WAIT_LIMIT, |screen| {
            return prompt_waits_below(screen, round);
        });
    let until_prompt: Duration = entered.elapsed();
    // What:
    // The loop feeds the terminal in short steps and ends when every late part shows or the limit is over;
    // `checked_sub(1)` is the row above the cursor's, or `None` on the first row.
    // Why:
    // `0.1.0-alpha.11` now and then never showed a part in fish.
    // Its time then counts as the limit, and the comparison goes on.
    while entered.elapsed() < LATE_PARTS_LIMIT {
        let screen: ScreenSnapshot = running.session.snapshot();
        let every_part_shows: bool = prompt_waits_below(&screen, round)
            && screen
                .cursor_row
                .checked_sub(1)
                .and_then(|above| return screen.rows.get(above))
                .is_some_and(|row| {
                    return LATE_PARTS
                        .iter()
                        .all(|part| return row.contains(&format!("{part}-{round}")));
                });
        if every_part_shows {
            return (until_prompt, entered.elapsed());
        }
        running.session.collect_for(Duration::from_millis(1));
    }
    return (until_prompt, LATE_PARTS_LIMIT);
}

/// What:
/// The live shells of one test,
/// which take turns as its arms.
/// `ShellOnScreen` is copied;
/// the list of arms is owned.
/// Why:
/// A turn needs the shell's name and the arm's own state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShellArms = { shell: ShellOnScreen; arms: RunningArm[] };
/// ```
struct ShellArms {
    /// The shell every arm runs.
    shell: ShellOnScreen,
    /// One live shell for each arm,
    /// in the order the arms were given.
    arms: Vec<RunningArm>,
}

/// What:
/// `impl TakeATurn for ShellArms` gives the arms the interface the turns are taken through.
/// Why:
/// One prompt gives two times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ShellArms implements TakeATurn { takeATurn(arm: number): number[] }
/// ```
impl TakeATurn for ShellArms {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        // `&mut` borrows the arm to change it: its turn count and its screen.
        let chosen: &mut RunningArm = &mut self.arms[arm];
        // `:03` writes three digits, so no round makes the prompt wider than another and wraps its row.
        let round: String = format!("round{:03}", chosen.turns_taken);
        chosen.turns_taken += 1;
        let (until_prompt, until_late_parts) = time_one_prompt(chosen, self.shell, &round);
        // `vec![...]` is a list written out, in the order of `UNTIL_PROMPT` and `UNTIL_LATE_PARTS`.
        return vec![until_prompt, until_late_parts];
    }
}

/// What:
/// Runs every arm in turn for all rounds and gives the shells with their times.
/// `arms` is taken whole;
/// `(ShellArms, Turns)` is a pair.
/// Why:
/// The shells stay open until the test ends,
/// so that their folders can still be looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTurns(shell: ShellOnScreen, arms: Arm[]): [ShellArms, Turns]
/// ```
fn take_turns(
    shell: ShellOnScreen,
    arms: Vec<Arm>,
) -> (ShellArms, Turns) {
    let mut running: ShellArms = ShellArms {
        shell,
        arms: arms
            .into_iter()
            .map(|arm| return start(arm, shell))
            .collect(),
    };
    let arm_count: usize = running.arms.len();
    let mut turns: Turns = Turns::after_warm_up(&mut running, arm_count, WARM_UP_ROUNDS);
    turns.take_rounds(&mut running, ROUNDS);
    // `.enumerate()` pairs each arm with its place.
    for (arm, running_arm) in running.arms.iter().enumerate() {
        report(
            shell,
            running_arm.label,
            "until the prompt",
            &turns.of(arm, UNTIL_PROMPT),
        );
        report(
            shell,
            running_arm.label,
            "until the late parts",
            &turns.of(arm, UNTIL_LATE_PARTS),
        );
    }
    return (running, turns);
}

/// What:
/// Prints one arm's middle,
/// shortest and longest span.
/// Why:
/// The run's log keeps the numbers a verdict was made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(shell: ShellOnScreen, label: string, what: string, spans: number[]): void
/// ```
fn report(
    shell: ShellOnScreen,
    label: &str,
    what: &str,
    spans: &[Duration],
) {
    let shortest: f64 = spans.iter().min().expect("one timed round").as_secs_f64() * 1000.0;
    let longest: f64 = spans.iter().max().expect("one timed round").as_secs_f64() * 1000.0;
    println!(
        "SPEED {} | {label} | {what} | middle {:.1} ms | {shortest:.1} to {longest:.1} ms",
        shell.name(),
        Figure::Middle.of(spans)
    );
}

/// What:
/// Times `shell` with the build under test and the last release and fails when the build is slower.
/// Why:
/// Each program runs in two shells:
/// the last release against itself shows whether the run can tell anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theBuildIsAsFastAsTheLastRelease(shell: ShellOnScreen): void
/// ```
fn the_build_is_as_fast_as_the_last_release(shell: ShellOnScreen) {
    let arm = |label: &'static str, program: PathBuf| {
        return Arm {
            label,
            program,
            forced_wait_channel: None,
        };
    };
    let (mut running, mut turns) = take_turns(
        shell,
        vec![
            arm("last-release", last_release()),
            arm("this-build", built_program()),
            arm("last-release-again", last_release()),
            arm("this-build-again", built_program()),
        ],
    );
    // The places of the arms in the list above.
    let which: WhichArms = WhichArms {
        subject: vec![1, 3],
        control: vec![0, 2],
    };
    take_rounds_again_if_nothing_can_be_said(
        &mut running,
        &mut turns,
        &[UNTIL_PROMPT, UNTIL_LATE_PARTS],
        &which,
    );
    // What:
    // `.read_dir` lists a folder and `.count()` says how many entries it gave.
    // Why:
    // A fish that writes completions in the background takes processors from the prompts being timed,
    // and the ratios then say nothing about this build.
    // The fixture keeps fish from it; this fails when that no longer works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readdirSync(join(arm.home, 'data/fish/generated_completions'))).toHaveLength(0);
    // ```
    if shell == ShellOnScreen::Fish {
        for running_arm in &running.arms {
            let written: usize = fs::read_dir(
                running_arm
                    .scratch
                    .root()
                    .join("home/data/fish/generated_completions"),
            )
            .expect("read the completions folder")
            .count();
            assert_eq!(
                written, 0,
                "fish wrote completions while its prompts were timed, so the times say nothing"
            );
        }
    }
    for (what, measure) in [
        ("until the prompt", UNTIL_PROMPT),
        ("until the late parts", UNTIL_LATE_PARTS),
    ] {
        // Two shells with this build, for the log: only the last release against itself decides what a run says.
        println!(
            "SPEED {} | this-build-again against this-build | {what} | ratio {:.3}",
            shell.name(),
            Figure::Middle.of(&turns.of(3, measure)) / Figure::Middle.of(&turns.of(1, measure))
        );
        // What:     `.all(...)` is true when every item passes the check; `*subject_arm` and `*span` read the values behind
        //           the borrows.
        // Why:      A part that never showed counts as the limit, which no comparison may forgive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(subjectArms.every((arm) => turns.of(arm, measure).every((span) => span < LATE_PARTS_LIMIT))).toBe(true);
        // ```
        assert!(
            which.subject.iter().all(|subject_arm| return turns
                .of(*subject_arm, measure)
                .iter()
                .all(|span| return *span < LATE_PARTS_LIMIT)),
            "{} {what}: a late part of this build never showed",
            shell.name()
        );
        judge(&turns, measure, &which, limits()).expect_within(&format!(
            "SPEED {} | this build against the last release | {what}",
            shell.name()
        ));
    }
}

/// Bash is as fast as with the last release.
#[test]
#[ignore = "timing: async-prompt-speed.yml runs it on GitHub's runners"]
fn bash_is_as_fast_as_the_last_release() {
    the_build_is_as_fast_as_the_last_release(ShellOnScreen::Bash);
}

/// Zsh is as fast as with the last release.
#[test]
#[ignore = "timing: async-prompt-speed.yml runs it on GitHub's runners"]
fn zsh_is_as_fast_as_the_last_release() {
    the_build_is_as_fast_as_the_last_release(ShellOnScreen::Zsh);
}

/// Fish is as fast as with the last release.
#[test]
#[ignore = "timing: async-prompt-speed.yml runs it on GitHub's runners"]
fn fish_is_as_fast_as_the_last_release() {
    the_build_is_as_fast_as_the_last_release(ShellOnScreen::Fish);
}

/// PowerShell is as fast as with the last release.
#[test]
#[ignore = "timing: async-prompt-speed.yml runs it on GitHub's runners"]
fn powershell_is_as_fast_as_the_last_release() {
    the_build_is_as_fast_as_the_last_release(ShellOnScreen::Pwsh);
}

/// What:
/// Times bash's late parts under each name a kernel gives bash's wait for a key,
/// and under a reading that says nothing,
/// which makes every part wait on purpose.
/// Why:
/// A machine has one kernel,
/// so an ordinary run meets one of these names.
/// The reading that says nothing also proves that this test sees a slow prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('late parts in bash are as fast under every kernel name', () => { /* ... */ });
/// ```
#[test]
#[ignore = "timing: async-prompt-speed.yml runs it on GitHub's runners"]
fn late_parts_in_bash_are_as_fast_under_every_kernel_name() {
    let shell: ShellOnScreen = ShellOnScreen::Bash;
    let (mut running, mut turns) = take_turns(
        shell,
        vec![
            Arm {
                label: "do_select",
                program: built_program(),
                forced_wait_channel: Some("do_select"),
            },
            Arm {
                label: "do_select-again",
                program: built_program(),
                forced_wait_channel: Some("do_select"),
            },
            Arm {
                label: "poll_schedule_timeout.constprop.0",
                program: built_program(),
                forced_wait_channel: Some("poll_schedule_timeout.constprop.0"),
            },
            Arm {
                label: "what-this-kernel-says",
                program: built_program(),
                forced_wait_channel: None,
            },
            Arm {
                label: "nothing-known",
                program: built_program(),
                forced_wait_channel: Some("0"),
            },
        ],
    );
    // The known name runs twice, so that it runs against itself.
    let known: Vec<usize> = vec![0, 1];
    take_rounds_again_if_nothing_can_be_said(
        &mut running,
        &mut turns,
        &[UNTIL_LATE_PARTS],
        &WhichArms {
            subject: vec![2],
            // `.clone()` copies the list, so it can be used again.
            control: known.clone(),
        },
    );
    for (label, subject) in [
        ("poll_schedule_timeout.constprop.0", 2),
        ("what-this-kernel-says", 3),
    ] {
        judge(
            &turns,
            UNTIL_LATE_PARTS,
            &WhichArms {
                subject: vec![subject],
                // `.clone()` copies the list, so it can be used again for the next one.
                control: known.clone(),
            },
            limits(),
        )
        .expect_within(&format!(
            "SPEED bash | {label} against do_select | until the late parts"
        ));
    }
    let slow = judge(
        &turns,
        UNTIL_LATE_PARTS,
        &WhichArms {
            subject: vec![4],
            control: known,
        },
        limits(),
    );
    let slow_line: String =
        slow.line("SPEED bash | nothing-known against do_select | until the late parts");
    println!("{slow_line}");
    assert!(
        slow.verdict != Verdict::SaysNothing,
        "this run says nothing about a forced wait, because two shells with one program differ too much; run it again: {slow_line}"
    );
    assert_eq!(
        slow.verdict,
        Verdict::Over,
        "the forced wait must show as slow, or this test cannot see a slow prompt: {slow_line}"
    );
    // What:
    // `.as_secs_f64() * 1000.0` turns the program's own wait into milliseconds, which are added to the time without one.
    // Why:
    // The wait is once for a prompt, not once for each of its parts, and no longer than the program says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longest = (knownMiddle + FALLBACK_MS) * SLOWEST_ALLOWED_RATIO;
    // ```
    let longest: f64 = (slow.control_milliseconds
        + BASH_WAIT_CHANNEL_FALLBACK_AFTER.as_secs_f64() * 1000.0)
        * SLOWEST_ALLOWED_RATIO;
    let waited: f64 = slow.subject_milliseconds;
    assert!(
        waited <= longest,
        "without a known name the late parts took {waited:.0} ms, and one wait for the whole prompt allows {longest:.0} ms"
    );
}

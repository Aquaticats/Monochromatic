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
/// In five runs on GitHub's runner on 2026-12-23 and 2026-12-24 (UTC),
/// two shells with one and the same program differed by up to 4 percent in bash and zsh
/// and up to 15 percent in fish and PowerShell.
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
/// One arm's live shell and the times taken from it.
/// Why:
/// The shells stay open for the whole test,
/// so a round costs one prompt and not a shell's start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningArm = { arm: Arm; scratch: ScreenReadingScratch; session: ScreenSession; roundFile: string; untilPrompt: number[]; untilLateParts: number[] };
/// ```
struct RunningArm {
    /// The name the report prints.
    label: &'static str,
    /// The live shell,
    /// ended before its fixture folders go.
    session: ScreenSession,
    /// The file the late parts read their round number from.
    round_file: PathBuf,
    /// The spans from Enter until the next prompt waits for typing.
    until_prompt: Vec<Duration>,
    /// The spans from Enter until every late part is on the screen.
    until_late_parts: Vec<Duration>,
    /// The disposable home,
    /// removed when this value is dropped.
    _scratch: ScreenReadingScratch,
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
        until_prompt: Vec::new(),
        until_late_parts: Vec::new(),
        _scratch: scratch,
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
/// Runs every arm in turn for all rounds and gives their times.
/// `arms` is taken whole.
/// Why:
/// A machine that gets slower for a while slows every arm of that round alike.
/// The arm that goes first changes with the round,
/// and every other round goes backwards,
/// so no arm always follows the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTurns(shell: ShellOnScreen, arms: Arm[]): RunningArm[]
/// ```
fn take_turns(
    shell: ShellOnScreen,
    arms: Vec<Arm>,
) -> Vec<RunningArm> {
    let mut running: Vec<RunningArm> = arms
        .into_iter()
        .map(|arm| return start(arm, shell))
        .collect();
    let arm_count: usize = running.len();
    for round_number in 0..(WARM_UP_ROUNDS + ROUNDS) {
        // `:03` writes three digits, so no round makes the prompt wider than another and wraps its row.
        let round: String = format!("round{round_number:03}");
        for turn in 0..arm_count {
            // `%` wraps past the last arm back to the first; an odd round counts its turns down.
            let place: usize = if round_number % 2 == 0 {
                turn
            } else {
                arm_count - 1 - turn
            };
            let chosen: &mut RunningArm = &mut running[(round_number + place) % arm_count];
            let (until_prompt, until_late_parts) = time_one_prompt(chosen, shell, &round);
            if round_number >= WARM_UP_ROUNDS {
                chosen.until_prompt.push(until_prompt);
                chosen.until_late_parts.push(until_late_parts);
            }
        }
    }
    for arm in &running {
        report(shell, arm.label, "until the prompt", &arm.until_prompt);
        report(
            shell,
            arm.label,
            "until the late parts",
            &arm.until_late_parts,
        );
    }
    return running;
}

/// What:
/// The middle value of some spans,
/// in milliseconds.
/// Why:
/// One round that something else on the machine held up does not move the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function middle(spans: number[]): number { return spans.toSorted((a, b) => a - b)[Math.floor(spans.length / 2)]; }
/// ```
fn middle(spans: &[Duration]) -> f64 {
    // `.to_vec()` copies the borrowed list so sorting leaves the caller's order alone.
    let mut sorted: Vec<Duration> = spans.to_vec();
    sorted.sort();
    return sorted[sorted.len() / 2].as_secs_f64() * 1000.0;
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
        middle(spans)
    );
}

/// What:
/// Compares two arms' middle values,
/// prints the ratio and gives it back.
/// Why:
/// A ratio stays the same on a faster or slower machine,
/// where milliseconds do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ratio(shell: ShellOnScreen, what: string, slower: [string, number[]], base: [string, number[]]): number
/// ```
fn ratio(
    shell: ShellOnScreen,
    what: &str,
    tested: (&str, &[Duration]),
    base: (&str, &[Duration]),
) -> f64 {
    let found: f64 = middle(tested.1) / middle(base.1);
    println!(
        "SPEED {} | {} against {} | {what} | ratio {found:.3}",
        shell.name(),
        tested.0,
        base.0
    );
    return found;
}

/// What:
/// Times `shell` with the build under test and the last release and fails when the build is slower.
/// Why:
/// Each program runs in two shells,
/// so a run also shows how far two equal programs differ.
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
    let done: Vec<RunningArm> = take_turns(
        shell,
        vec![
            arm("last-release", last_release()),
            arm("this-build", built_program()),
            arm("last-release-again", last_release()),
            arm("this-build-again", built_program()),
        ],
    );
    // A slice pattern names the four arms in the order they were given.
    let [last, build, last_again, build_again] = done.as_slice() else {
        panic!("four arms were given");
    };
    // What:
    // `until_prompt` and `until_late_parts` pick one list of an arm; each entry of the array names what it picks.
    // Why:
    // Both times are judged the same way.
    let until_prompt = |of: &RunningArm| return of.until_prompt.clone();
    let until_late_parts = |of: &RunningArm| return of.until_late_parts.clone();
    let measures: [(&str, &dyn Fn(&RunningArm) -> Vec<Duration>); 2] = [
        ("until the prompt", &until_prompt),
        ("until the late parts", &until_late_parts),
    ];
    for (what, spans_of) in measures {
        // The two ratios of equal programs are the spread this run has by itself.
        for (first, second) in [(last, last_again), (build, build_again)] {
            let _spread: f64 = ratio(
                shell,
                what,
                (second.label, &spans_of(second)),
                (first.label, &spans_of(first)),
            );
        }
        // `.concat()` puts the two shells' times of one program into one list.
        let last_spans: Vec<Duration> = [spans_of(last), spans_of(last_again)].concat();
        let build_spans: Vec<Duration> = [spans_of(build), spans_of(build_again)].concat();
        assert!(
            build_spans
                .iter()
                .all(|span| return *span < LATE_PARTS_LIMIT),
            "{} {what}: a late part of this build never showed",
            shell.name()
        );
        let found: f64 = ratio(
            shell,
            what,
            ("both this-build", &build_spans),
            ("both last-release", &last_spans),
        );
        assert!(
            found <= SLOWEST_ALLOWED_RATIO,
            "{} {what}: this build takes {found:.2} times as long as the last release, and {SLOWEST_ALLOWED_RATIO} is allowed",
            shell.name()
        );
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
    let done: Vec<RunningArm> = take_turns(
        shell,
        vec![
            Arm {
                label: "do_select",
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
    let [known, other_name, this_kernel, nothing_known] = done.as_slice() else {
        panic!("four arms were given");
    };
    let what: &str = "until the late parts";
    for arm in [other_name, this_kernel] {
        let found: f64 = ratio(
            shell,
            what,
            (arm.label, &arm.until_late_parts),
            (known.label, &known.until_late_parts),
        );
        assert!(
            found <= SLOWEST_ALLOWED_RATIO,
            "{}: late parts take {found:.2} times as long as under the known name, and {SLOWEST_ALLOWED_RATIO} is allowed",
            arm.label
        );
    }
    let slow: f64 = ratio(
        shell,
        what,
        (nothing_known.label, &nothing_known.until_late_parts),
        (known.label, &known.until_late_parts),
    );
    assert!(
        slow > SLOWEST_ALLOWED_RATIO,
        "the forced wait must show as slow, or this test cannot see a slow prompt: {slow:.2}"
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
    let longest: f64 = (middle(&known.until_late_parts)
        + BASH_WAIT_CHANNEL_FALLBACK_AFTER.as_secs_f64() * 1000.0)
        * SLOWEST_ALLOWED_RATIO;
    let waited: f64 = middle(&nothing_known.until_late_parts);
    assert!(
        waited <= longest,
        "without a known name the late parts took {waited:.0} ms, and one wait for the whole prompt allows {longest:.0} ms"
    );
}

/// DIAGNOSIS,
/// not to be merged:
/// where a fish prompt's time goes.
#[test]
#[ignore = "diagnosis"]
fn diagnose_fish() {
    let shell: ShellOnScreen = ShellOnScreen::Fish;
    let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after 1970").as_secs_f64();
    let mut hooked: RunningArm = start(
        Arm { label: "hooked", program: last_release(), forced_wait_channel: None },
        shell,
    );
    let mut bare_scratch: ScreenReadingScratch = ScreenReadingScratch::new("diagnose-bare");
    bare_scratch.use_program(&last_release());
    let mut bare: ScreenSession = bare_scratch.start_shell(shell, 300);
    bare.wait_for_screen("the shell's own first prompt", WAIT_LIMIT, |screen| {
        return screen.rows.iter().any(|row| return row.contains(screen_reading_fixtures::INITIAL_PROMPT_MARKER));
    });
    bare.send_line("function fish_prompt; printf '%s\\n❯ ' (prompt_pwd); end");
    bare.wait_for_screen("the bare prompt", WAIT_LIMIT, |screen| {
        return screen.rows.get(screen.cursor_row).is_some_and(|row| return row.contains('❯'));
    });
    let mut traced_scratch: ScreenReadingScratch = ScreenReadingScratch::new("diagnose-traced");
    traced_scratch.use_program(&last_release());
    traced_scratch.write_file(&traced_scratch.root().join("strace-here"), "");
    let mut traced: ScreenSession = traced_scratch.start_shell(shell, 300);
    traced.wait_for_screen("the shell's own first prompt", WAIT_LIMIT, |screen| {
        return screen.rows.iter().any(|row| return row.contains(screen_reading_fixtures::INITIAL_PROMPT_MARKER));
    });
    traced.send_line(&shell.source_hook_command(&traced_scratch.hook_file(shell)));
    traced.wait_for_screen("the first prompt of the hook", WAIT_LIMIT, |screen| {
        return screen.rows.get(screen.cursor_row).is_some_and(|row| return row.contains('❯'));
    });
    let mut spans_of_traced: Vec<(f64, f64, f64)> = Vec::new();
    for round_number in 0..40 {
        let round: String = format!("round{round_number:03}");
        fs::write(&hooked.round_file, format!("{round}\n")).expect("write the round's name");
        for which in 0..3 {
            let session: &mut ScreenSession = match (round_number + which) % 3 {
                0 => &mut hooked.session,
                1 => &mut bare,
                _ => &mut traced,
            };
            let label: &str = match (round_number + which) % 3 {
                0 => "hooked",
                1 => "bare",
                _ => "traced",
            };
            session.collect_for(PAUSE_BETWEEN_TURNS);
            let line: String = line_that_does_nothing(shell, &round);
            let before_typing: usize = session.collected().len();
            let typed_at: Instant = Instant::now();
            session.send(&line);
            session.wait_for_screen("the typed line", WAIT_LIMIT, |screen| {
                return screen.rows.get(screen.cursor_row).is_some_and(|row| return row.contains(&line));
            });
            let typed_took: f64 = typed_at.elapsed().as_secs_f64() * 1000.0;
            let mut seen: usize = session.collected().len();
            let typed_bytes: usize = seen - before_typing;
            let entered_wall: f64 = now();
            let entered: Instant = Instant::now();
            session.send("\r");
            let mut timeline: String = String::new();
            loop {
                session.collect_for(Duration::from_micros(500));
                let all: usize = session.collected().len();
                if all > seen {
                    let new: String = String::from_utf8_lossy(&session.collected()[seen..]).chars().take(48).collect();
                    timeline.push_str(&format!(" [{:.1} +{} {:?}]", entered.elapsed().as_secs_f64() * 1000.0, all - seen, new));
                    seen = all;
                }
                let screen: ScreenSnapshot = session.snapshot();
                if prompt_waits_below(&screen, &round) {
                    break;
                }
                if entered.elapsed() > WAIT_LIMIT {
                    panic!("no prompt");
                }
            }
            let took: f64 = entered.elapsed().as_secs_f64() * 1000.0;
            println!("DIAG {label} {round} took {took:.1} ms, typing {typed_took:.1} ms {typed_bytes} B |{timeline}");
            if label == "traced" {
                spans_of_traced.push((took, entered_wall, now()));
            }
        }
    }
    traced.collect_for(Duration::from_secs(2));
    let trace: String = fs::read_to_string(traced_scratch.root().join("strace.txt")).expect("read the trace");
    spans_of_traced.sort_by(|a, b| return a.0.total_cmp(&b.0));
    let last: usize = spans_of_traced.len() - 1;
    for place in [0, last / 2, last - 1, last] {
        let (took, from, to) = spans_of_traced[place];
        println!("TRACE of a traced prompt that took {took:.1} ms, from {from:.6}");
        for entry in trace.lines() {
            let mut fields = entry.split_whitespace();
            let process: &str = fields.next().unwrap_or("");
            let at: f64 = fields.next().and_then(|text| return text.parse().ok()).unwrap_or(0.0);
            if at >= from - 0.002 && at <= to {
                let rest: String = fields.collect::<Vec<&str>>().join(" ").chars().take(220).collect();
                println!("T {process} +{:.1} {rest}", (at - from) * 1000.0);
            }
        }
    }
}

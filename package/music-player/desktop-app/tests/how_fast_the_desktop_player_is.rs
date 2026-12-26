#![cfg(target_os = "linux")]
//! What:
//! Times what a person waits for in the desktop music player,
//! with the build under test and with the last release taking turns:
//! from starting on a folder of invented songs until the first songs are on the screen,
//! from a click on a song until the player says it plays,
//! and from closing the window until the process is gone.
//! Why:
//! A slower build must not be released (D184).
//! Taking turns on one machine puts what else the machine does on both,
//! and the control runs twice so a disturbed run says nothing instead of failing.
//!
//! The test is ignored in an ordinary run:
//! consistent times need a machine that does nothing else,
//! so `music-player-release.yml` runs it in its `turns` job on GitHub's runners.
//! The desktop app README's section "Speed" says how to run it by hand.

/// The fixtures that make the songs,
/// take a turn and read the screen.
mod desktop_player_speed_fixtures;

/// The fixture's arms,
/// compositor and one-turn timing.
use crate::desktop_player_speed_fixtures::{
    Arm,
    BASELINE_VARIABLE,
    Bounds,
    Figure,
    PlayerArms,
    TakeATurn,
    Turns,
    WhichArms,
    open_player_arms,
};

/// Import the judge of counted turns.
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Verdict,
    judge,
};

/// The type of the test's disposable folders.
use monochromatic_nested_wayland_session_starting_a_program_in_a_test as headless;

/// Owned paths to the built program and the last release.
use std::path::PathBuf;

/// How long one action may take.
use std::time::Duration;

/// Spans of the three actions in the order a turn gives them.
const UNTIL_SONGS: usize = 0;
/// The click until the player says it plays.
const UNTIL_PLAYS: usize = 1;
/// The close until the process is gone.
const UNTIL_GONE: usize = 2;

/// How many uncounted rounds come first,
/// so the songs folder's kept list and the caches are made.
const WARM_UP_ROUNDS: usize = 1;

/// How many counted rounds each arm takes.
/// An odd count has one middle value.
const ROUNDS: usize = 5;

/// What:
/// How many times as long as the last release the build under test may take,
/// comparing middle turns.
/// Why:
/// The bound is the project's own from D184 and the async-prompt speed test:
/// a quarter more is beyond run-to-run noise and less than a slowdown a person notices.
const SLOWEST_ALLOWED_RATIO: f64 = 1.25;

/// What:
/// How far the control's two arms,
/// which run one and the same program,
/// may differ before a run says nothing.
/// Why:
/// The same limit the async-prompt speed test uses for its two shells with one program.
const MOST_CONTROL_SPREAD: f64 = 1.15;

/// The program under test,
/// built by Cargo for this integration test.
fn built_program() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_music-player"));
}

/// What:
/// The other player's program,
/// from the environment.
/// Why:
/// A missing baseline must stop the test with the way to give one.
fn last_release() -> PathBuf {
    let given = std::env::var_os(BASELINE_VARIABLE).unwrap_or_else(|| {
        panic!("set {BASELINE_VARIABLE} to the last release's music-player program");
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
/// The limits every comparison of this file is judged by.
/// Why:
/// The figure and both bounds belong to the player's own speed test.
fn limits() -> Bounds {
    return Bounds {
        figure: Figure::Middle,
        most_times: SLOWEST_ALLOWED_RATIO,
        most_control_spread: MOST_CONTROL_SPREAD,
    };
}

/// What:
/// Takes as many rounds again once when the control arms of `which` differ too much in any measure.
/// Why:
/// A moment that disturbed the machine then becomes a smaller part of the run,
/// which can still give a verdict.
fn take_rounds_again_if_nothing_can_be_said(
    running: &mut PlayerArms,
    turns: &mut Turns,
    measures: &[usize],
    which: &WhichArms,
) {
    let nothing: bool = measures.iter().any(|measure| {
        return judge(turns, *measure, which, limits()).verdict == Verdict::SaysNothing;
    });
    if nothing {
        println!(
            "SPEED music-player | the control differs too much to say anything; {ROUNDS} rounds more"
        );
        turns.take_rounds(running, ROUNDS);
    }
}

/// What:
/// Prints one arm's middle,
/// shortest and longest span,
/// in milliseconds.
/// Why:
/// The run's log keeps the numbers a verdict was made from.
fn report(
    label: &str,
    what: &str,
    spans: &[Duration],
) {
    let shortest: f64 = spans.iter().min().expect("one timed round").as_secs_f64() * 1000.0;
    let longest: f64 = spans.iter().max().expect("one timed round").as_secs_f64() * 1000.0;
    println!(
        "SPEED music-player | {label} | {what} | middle {:.1} ms | {shortest:.1} to {longest:.1} ms",
        Figure::Middle.of(spans)
    );
}

/// What:
/// `impl TakeATurn for PlayerArms` gives the arms the interface the shared crate takes turns through.
/// Why:
/// One turn starts the player,
/// waits for its songs,
/// clicks one,
/// closes the window and answers the three spans.
impl TakeATurn for PlayerArms {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        return self.take_turn(arm);
    }
}

/// What:
/// Times the build under test against the last release,
/// taking turns,
/// and fails when it is slower.
/// Why:
/// Both arms of each side catch a disturbed run;
/// the last release against itself decides whether the run can tell.
#[test]
#[ignore = "timing: music-player-release.yml's turns job runs it on GitHub's runners"]
fn the_desktop_player_is_as_fast_as_the_last_release() {
    let folder: headless::TestFolder =
        headless::TestFolder::new(env!("CARGO_TARGET_TMPDIR"), "music-player-speed");
    let baseline: PathBuf = last_release();
    let subject: PathBuf = built_program();
    let arms: Vec<Arm> = vec![
        Arm {
            label: "last-release",
            program: baseline.clone(),
        },
        Arm {
            label: "this-build",
            program: subject.clone(),
        },
        Arm {
            label: "last-release-again",
            program: baseline,
        },
        Arm {
            label: "this-build-again",
            program: subject,
        },
    ];
    let mut running: PlayerArms = open_player_arms(&folder, arms);
    let arm_count: usize = running.arms.len();
    let mut turns: Turns = Turns::after_warm_up(&mut running, arm_count, WARM_UP_ROUNDS);
    turns.take_rounds(&mut running, ROUNDS);
    let which: WhichArms = WhichArms {
        subject: vec![1, 3],
        control: vec![0, 2],
    };
    take_rounds_again_if_nothing_can_be_said(
        &mut running,
        &mut turns,
        &[UNTIL_SONGS, UNTIL_PLAYS, UNTIL_GONE],
        &which,
    );
    let measures: [(&str, usize); 3] = [
        ("until the first songs are on the screen", UNTIL_SONGS),
        ("from the click until the player says it plays", UNTIL_PLAYS),
        (
            "from closing the window until the process is gone",
            UNTIL_GONE,
        ),
    ];
    for (arm, running_arm) in running.arms.iter().enumerate() {
        for (what, measure) in measures {
            report(running_arm.label, what, &turns.of(arm, measure));
        }
    }
    for (what, measure) in measures {
        println!(
            "SPEED music-player | this-build-again against this-build | {what} | ratio {:.3}",
            Figure::Middle.of(&turns.of(3, measure)) / Figure::Middle.of(&turns.of(1, measure))
        );
        judge(&turns, measure, &which, limits()).expect_within(&format!(
            "SPEED music-player | this build against the last release | {what}"
        ));
    }
}

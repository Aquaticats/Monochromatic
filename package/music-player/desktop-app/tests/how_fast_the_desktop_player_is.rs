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
use monochromatic_speed_comparison_in_turns::judging_the_turns::judge;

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

/// What:
/// One frame of a 60 Hz screen,
/// in milliseconds.
/// Why:
/// A person does not notice a difference below one frame of a 60 Hz screen,
/// so a measure within one frame more than the last release is fine whatever the ratio says,
/// and a control whose own arms differ by at most one frame says something whatever the ratio says.
const ONE_FRAME_MILLISECONDS: f64 = 1000.0 / 60.0;

/// Which of the two bounds decided a measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DecidedBy {
    /// The one-frame allowance alone accepted it.
    OneFrame,
    /// The ratio bound alone accepted it.
    Ratio,
    /// Both bounds refused it.
    Both,
}

/// What the desktop player's speed test says about one measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpeedVerdict {
    /// The build is within its bounds,
    /// decided by the named bound.
    Within(DecidedBy),
    /// The build is over both bounds.
    Over(DecidedBy),
    /// The control differed by more than one frame or a time was not measurable.
    SaysNothing,
}

/// What one measure of a run came to.
#[derive(Clone, Copy, Debug)]
struct MeasureVerdict {
    /// Whether the build passed,
    /// failed or the run learned nothing.
    verdict: SpeedVerdict,
    /// The subject's figure divided by the control's.
    ratio: f64,
    /// The subject's figure in milliseconds.
    subject_milliseconds: f64,
    /// The control's figure in milliseconds.
    control_milliseconds: f64,
    /// The difference between the slowest and quickest control arm,
    /// in milliseconds.
    control_difference_milliseconds: f64,
}

impl MeasureVerdict {
    /// Prints one line saying what decided the measure and stops the test unless it is within.
    fn expect_within(
        &self,
        what: &str,
    ) {
        let decision: &str = match self.verdict {
            SpeedVerdict::Within(DecidedBy::OneFrame) => "within, the one-frame allowance decided",
            SpeedVerdict::Within(DecidedBy::Ratio) => "within, the ratio bound decided",
            SpeedVerdict::Over(DecidedBy::Both) => {
                "over, both the one-frame allowance and the ratio bound decided"
            }
            SpeedVerdict::Over(_) => "over",
            SpeedVerdict::SaysNothing => {
                "says nothing, the control differs by more than one frame or a time was not measurable"
            }
        };
        println!(
            "SPEED music-player | {what} | {decision} | ratio {:.3} | subject {:.2} ms against control {:.2} ms | one frame {:.2} ms | control arms differ {:.2} ms",
            self.ratio,
            self.subject_milliseconds,
            self.control_milliseconds,
            ONE_FRAME_MILLISECONDS,
            self.control_difference_milliseconds,
        );
        assert!(
            self.verdict != SpeedVerdict::SaysNothing,
            "{what}: this run says nothing about it; run it again"
        );
        assert!(
            matches!(self.verdict, SpeedVerdict::Within(_)),
            "{what}: it is over its speed bound"
        );
    }
}

/// What:
/// Judges one measure with the one-frame allowance beside the ratio bounds.
/// Why:
/// A difference below one frame is not something a person notices,
/// and the shared crate's bounds are ratios for programs that have no screen.
fn judge_with_one_frame(
    turns: &Turns,
    measure: usize,
    which: &WhichArms,
) -> MeasureVerdict {
    let judgement = judge(turns, measure, which, limits());
    let figure = Figure::Middle;
    let mut quickest: f64 = f64::INFINITY;
    let mut slowest: f64 = 0.0;
    for arm in &which.control {
        let milliseconds: f64 = figure.of(&turns.of(*arm, measure));
        quickest = quickest.min(milliseconds);
        slowest = slowest.max(milliseconds);
    }
    let control_difference_milliseconds: f64 = slowest - quickest;
    let measured: bool = quickest > 0.0 && judgement.subject_milliseconds > 0.0;
    let control_differs_too_much: bool = judgement.control_spread > MOST_CONTROL_SPREAD
        && control_difference_milliseconds > ONE_FRAME_MILLISECONDS;
    let within_one_frame: bool =
        judgement.subject_milliseconds - judgement.control_milliseconds <= ONE_FRAME_MILLISECONDS;
    let within_ratio: bool = judgement.ratio <= SLOWEST_ALLOWED_RATIO;
    let verdict: SpeedVerdict = if !measured || control_differs_too_much {
        SpeedVerdict::SaysNothing
    } else if within_one_frame {
        SpeedVerdict::Within(DecidedBy::OneFrame)
    } else if within_ratio {
        SpeedVerdict::Within(DecidedBy::Ratio)
    } else {
        SpeedVerdict::Over(DecidedBy::Both)
    };
    return MeasureVerdict {
        verdict,
        ratio: judgement.ratio,
        subject_milliseconds: judgement.subject_milliseconds,
        control_milliseconds: judgement.control_milliseconds,
        control_difference_milliseconds,
    };
}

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
        return judge_with_one_frame(turns, *measure, which).verdict == SpeedVerdict::SaysNothing;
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
        judge_with_one_frame(&turns, measure, &which).expect_within(&format!(
            "SPEED music-player | this build against the last release | {what}"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_FIVE_MS: f64 = 5.0;
    const TEST_SEVEN_MS: f64 = 7.0;
    const TEST_TWENTY_MS: f64 = 20.0;
    const TEST_FORTY_MS: f64 = 40.0;
    const TEST_SIX_POINT_FIVE_MS: f64 = 6.5;
    const TEST_HUNDRED_MS: f64 = 100.0;
    const TEST_HUNDRED_THIRTY_MS: f64 = 130.0;

    struct FixedTurns {
        measures: Vec<Vec<Duration>>,
    }

    impl TakeATurn for FixedTurns {
        fn take_a_turn(
            &mut self,
            arm: usize,
        ) -> Vec<Duration> {
            return self.measures[arm].clone();
        }
    }

    fn turns_of(arm_milliseconds: [f64; 4]) -> Turns {
        let mut taker: FixedTurns = FixedTurns {
            measures: arm_milliseconds
                .iter()
                .map(|milliseconds| {
                    return vec![Duration::from_secs_f64(milliseconds / 1000.0)];
                })
                .collect(),
        };
        let mut turns: Turns = Turns::after_warm_up(&mut taker, arm_milliseconds.len(), 0);
        turns.take_rounds(&mut taker, ROUNDS);
        return turns;
    }

    fn sides() -> WhichArms {
        return WhichArms {
            subject: vec![1, 3],
            control: vec![0, 2],
        };
    }

    #[test]
    fn seven_against_five_milliseconds_passes_by_one_frame() {
        let turns: Turns = turns_of([TEST_FIVE_MS, TEST_SEVEN_MS, TEST_FIVE_MS, TEST_SEVEN_MS]);
        let verdict: SpeedVerdict = judge_with_one_frame(&turns, 0, &sides()).verdict;
        assert_eq!(verdict, SpeedVerdict::Within(DecidedBy::OneFrame));
    }

    #[test]
    fn forty_against_twenty_milliseconds_is_refused() {
        let turns: Turns = turns_of([TEST_TWENTY_MS, TEST_FORTY_MS, TEST_TWENTY_MS, TEST_FORTY_MS]);
        assert_eq!(
            judge_with_one_frame(&turns, 0, &sides()).verdict,
            SpeedVerdict::Over(DecidedBy::Both)
        );
    }

    #[test]
    fn control_arms_within_one_frame_say_something() {
        let turns: Turns = turns_of([
            TEST_FIVE_MS,
            TEST_FIVE_MS,
            TEST_SIX_POINT_FIVE_MS,
            TEST_FIVE_MS,
        ]);
        assert_ne!(
            judge_with_one_frame(&turns, 0, &sides()).verdict,
            SpeedVerdict::SaysNothing
        );
    }

    #[test]
    fn control_arms_over_one_frame_apart_say_nothing() {
        let turns: Turns = turns_of([
            TEST_HUNDRED_MS,
            TEST_HUNDRED_MS,
            TEST_HUNDRED_THIRTY_MS,
            TEST_HUNDRED_MS,
        ]);
        assert_eq!(
            judge_with_one_frame(&turns, 0, &sides()).verdict,
            SpeedVerdict::SaysNothing
        );
    }
}

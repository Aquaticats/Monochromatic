//! What:
//! The order of turns and the verdicts,
//! from turns whose times the test writes down.
//! Why:
//! No verdict here depends on how fast a computer is.

use monochromatic_empty_home as _;

/// Import the span of time.
/// What:
///     `Duration` is an amount of time in Rust's standard library.
/// Why:
///     The scripted turns answer them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the whole comparison of two programs.
/// What:
///     `Rounds`,
/// `Side`,
/// `TimeASide` and `compare_two_programs`.
/// Why:
///     Most cases here go through it,
/// as most callers do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms, type Rounds, type Side, type TimeASide } from '../src/comparing_two_programs.ts';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Rounds;
/// Import which program takes a turn (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::comparing_two_programs::Side;
/// Import the interface a caller implements (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::comparing_two_programs::TimeASide;
/// Import the comparison itself (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::comparing_two_programs::compare_two_programs;
/// Import what a subject is held to (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::Bounds;
/// Import the figure that stands for an arm (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::Figure;
/// Import the three verdicts (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::Verdict;
/// Import which arms are the subject (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::WhichArms;
/// Import the judge of arms (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::judging_the_turns::judge;
/// Import the interface of anything with arms (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
/// Import the record of turns (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::taking_turns::Turns;
/// Import the order of a round (What,
/// Why and TypeScript as for `Rounds`).
use monochromatic_speed_comparison_in_turns::taking_turns::order_of_round;

/// Bound the cases hold their subject to.
const MOST_TIMES: f64 = 1.5;

/// How far the control may differ from itself in the cases.
const MOST_CONTROL_SPREAD: f64 = 1.2;

/// Rounds of the cases.
const ROUNDS: Rounds = Rounds {
    warm_up: 1,
    at_least: 3,
    at_most: 6,
};

/// What a case's programs answer,
/// in milliseconds,
/// turn after turn,
/// the last one repeating,
/// and which side took each turn.
struct Scripted {
    /// Times of the subject's turns.
    subject: Vec<u64>,
    /// Times of the control's turns.
    control: Vec<u64>,
    /// Sides in the order their turns were taken.
    taken: Vec<Side>,
}

/// The scripted programs take turns like real ones.
impl TimeASide for Scripted {
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        self.taken.push(side);
        // What:     `match` picks the list of the side; `&self.subject` borrows it.
        // Why:      Each side has its own script.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const script = side === 'subject' ? this.subject : this.control;
        // ```
        let script: &Vec<u64> = match side {
            Side::Subject => &self.subject,
            Side::Control => &self.control,
        };
        // How many turns this side has taken, this one included.
        let turn: usize = self
            .taken
            .iter()
            .filter(|taken| return **taken == side)
            .count();
        // The last time repeats once the script is used up.
        let milliseconds: u64 = script[(turn - 1).min(script.len() - 1)];
        // `Duration::from_millis` makes a span of that many milliseconds.
        return Duration::from_millis(milliseconds);
    }
}

/// Bounds of the cases with the given figure.
fn bounds(figure: Figure) -> Bounds {
    return Bounds {
        figure,
        most_times: MOST_TIMES,
        most_control_spread: MOST_CONTROL_SPREAD,
    };
}

/// Every arm goes first in turn,
/// and each round is the one before it backwards in pairs.
#[test]
fn rounds_come_in_pairs_each_starting_with_the_next_arm() {
    let orders: Vec<Vec<usize>> = (0..6)
        .map(|round| return order_of_round(3, round))
        .collect();
    // What:     `assert_eq!` fails the test when the two differ; `vec![...]` is a list written out.
    // Why:      The order is the whole point of taking turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(orders).toEqual([[0, 1, 2], [2, 1, 0], [1, 2, 0], [0, 2, 1], [2, 0, 1], [1, 0, 2]]);
    // ```
    assert_eq!(
        orders,
        vec![
            vec![0, 1, 2],
            vec![2, 1, 0],
            vec![1, 2, 0],
            vec![0, 2, 1],
            vec![2, 0, 1],
            vec![1, 0, 2],
        ]
    );
}

/// A subject within its bound passes after the fewest rounds,
/// the warm-up round not counted.
#[test]
fn a_subject_within_its_bound_passes_after_the_fewest_rounds() {
    let mut programs: Scripted = Scripted {
        subject: vec![900, 12],
        control: vec![900, 10],
        taken: Vec::new(),
    };
    // `&mut programs` lends the script so that it can write down the turns.
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::NearFastest));
    assert_eq!(
        judged.verdict,
        Verdict::Within,
        "{}",
        judged.line("scripted")
    );
    // One warm-up and three counted rounds, each with one turn of the subject and two of the control.
    assert_eq!(programs.taken.len(), 12);
}

/// A subject over its bound takes every round before it fails.
#[test]
fn a_subject_over_its_bound_takes_every_round_before_it_fails() {
    let mut programs: Scripted = Scripted {
        subject: vec![20],
        control: vec![10],
        taken: Vec::new(),
    };
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::NearFastest));
    assert_eq!(judged.verdict, Verdict::Over, "{}", judged.line("scripted"));
    // One warm-up and six counted rounds of three arms.
    assert_eq!(programs.taken.len(), 21);
}

/// A control that differs from itself leaves open only a subject whose bound lies between what its arms say.
#[test]
fn a_control_that_differs_from_itself_says_nothing_near_the_bound() {
    // One arm of the control takes 10 and the other 15, so a subject of 10 is within 1.5 times each of them,
    // one of 100 over it, and one of 18 over it against the first and within it against the second.
    for (subject, expected) in [
        (10, Verdict::Within),
        (18, Verdict::SaysNothing),
        (100, Verdict::Over),
    ] {
        // The control's turns come in the order of its two arms, which alternate in pairs of rounds:
        // one arm gets 10 and the other 15.
        let mut programs: Scripted = Scripted {
            subject: vec![subject],
            control: vec![10, 15, 15, 10],
            taken: Vec::new(),
        };
        let judged = compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: 0,
                at_least: 2,
                at_most: 2,
            },
            bounds(Figure::Middle),
        );
        assert_eq!(judged.verdict, expected, "{}", judged.line("scripted"));
        assert!(judged.control_spread > MOST_CONTROL_SPREAD);
    }
}

/// A turn that took no measurable time says nothing:
/// a ratio of nothing would pass every bound.
#[test]
fn a_time_of_nothing_says_nothing() {
    let mut programs: Scripted = Scripted {
        subject: vec![0],
        control: vec![0],
        taken: Vec::new(),
    };
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::NearFastest));
    assert_eq!(
        judged.verdict,
        Verdict::SaysNothing,
        "{}",
        judged.line("scripted")
    );
}

/// One turn that a clock read as far too short stands for no arm once there are ten turns,
/// so the comparison still speaks.
#[test]
fn one_turn_read_as_far_too_short_moves_neither_figure() {
    for figure in [Figure::NearFastest, Figure::Middle] {
        // Ten rounds give each arm of the control ten turns; the fourth of them all reads a fortieth of the others.
        let mut programs: Scripted = Scripted {
            subject: vec![48],
            control: vec![40, 40, 40, 1, 40],
            taken: Vec::new(),
        };
        let judged = compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: 0,
                at_least: 10,
                at_most: 10,
            },
            bounds(figure),
        );
        assert_eq!(
            judged.verdict,
            Verdict::Within,
            "{}",
            judged.line("scripted")
        );
    }
}

/// One held-up turn moves the near-fastest figure not at all and the middle one hardly.
#[test]
fn one_slow_turn_moves_neither_figure_over_the_bound() {
    for figure in [Figure::NearFastest, Figure::Middle] {
        let mut programs: Scripted = Scripted {
            subject: vec![10, 500, 10],
            control: vec![10],
            taken: Vec::new(),
        };
        let judged = compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: 0,
                at_least: 3,
                at_most: 3,
            },
            bounds(figure),
        );
        assert_eq!(
            judged.verdict,
            Verdict::Within,
            "{}",
            judged.line("scripted")
        );
    }
}

/// The report names the verdict,
/// both figures,
/// the spread and every counted turn.
#[test]
fn the_report_holds_every_number_the_verdict_was_made_from() {
    let mut programs: Scripted = Scripted {
        subject: vec![11],
        control: vec![10],
        taken: Vec::new(),
    };
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::NearFastest));
    assert_eq!(
        judged.line("scripted"),
        "scripted | Within | ratio 1.100, at most 1.5 allowed | control against itself 1.000, at most 1.2 allowed \
         | NearFastest turn 11.00 ms against 10.00 ms | ms of the subject, arm 0: 11.00 11.00 11.00 \
         | ms of the control, arm 1: 10.00 10.00 10.00; arm 2: 10.00 10.00 10.00"
    );
}

/// Arms whose turns give two measures each:
/// the arm's own number of milliseconds,
/// and twice that.
struct TwoMeasures {
    /// Milliseconds of each arm's first measure.
    arms: Vec<u64>,
}

/// Each arm's turns are the same every time.
impl TakeATurn for TwoMeasures {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        return vec![
            Duration::from_millis(self.arms[arm]),
            Duration::from_millis(2 * self.arms[arm]),
        ];
    }
}

/// Several arms a side and several measures a turn are judged one measure at a time.
#[test]
fn every_measure_of_several_arms_is_judged_on_its_own() {
    let mut taker: TwoMeasures = TwoMeasures {
        arms: vec![10, 30, 10, 30],
    };
    let mut turns: Turns = Turns::after_warm_up(&mut taker, 4, 1);
    turns.take_rounds(&mut taker, 4);
    assert_eq!(turns.counted_rounds(), 4);
    let which: WhichArms = WhichArms {
        subject: vec![1, 3],
        control: vec![0, 2],
    };
    for measure in [0, 1] {
        let judged = judge(&turns, measure, &which, bounds(Figure::Middle));
        assert_eq!(judged.verdict, Verdict::Over, "{}", judged.line("scripted"));
        // Three times the control in both measures, and the second measure is twice the first.
        let first: f64 = 30.0;
        assert_eq!(judged.subject_milliseconds, first * (measure as f64 + 1.0));
        assert_eq!(judged.ratio, 3.0);
    }
}

/// A verdict of one comparison whose control gives `control` and whose subject gives `subject` milliseconds.
fn judged_scripted(
    subject: u64,
    control: Vec<u64>,
) -> monochromatic_speed_comparison_in_turns::judging_the_turns::Judgement {
    let mut programs: Scripted = Scripted {
        subject: vec![subject],
        control,
        taken: Vec::new(),
    };
    return compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 0,
            at_least: 2,
            at_most: 2,
        },
        bounds(Figure::Middle),
    );
}

/// A subject within its bound stops no test.
#[test]
fn expecting_within_lets_a_subject_within_its_bound_pass() {
    judged_scripted(10, vec![10]).expect_within("scripted");
}

/// A subject over its bound stops the test,
/// saying how many times it took.
#[test]
#[should_panic(expected = "it takes 2.00 times what the control takes, which is over its bound")]
fn expecting_within_stops_on_a_subject_over_its_bound() {
    judged_scripted(20, vec![10]).expect_within("scripted");
}

/// A run that says nothing stops the test too,
/// in words that do not call the program slow.
#[test]
#[should_panic(expected = "this run says nothing about it")]
fn expecting_within_stops_on_a_run_that_says_nothing() {
    // Twice the one arm of the control and as long as the other, with the bound between the two.
    judged_scripted(20, vec![10, 20, 20, 10]).expect_within("scripted");
}

/// Without a counted round there is no verdict to give.
#[test]
#[should_panic(expected = "take at least one counted round")]
fn a_comparison_of_no_counted_round_is_refused() {
    compare_two_programs(
        &mut Scripted {
            subject: vec![10],
            control: vec![10],
            taken: Vec::new(),
        },
        Rounds {
            warm_up: 1,
            at_least: 0,
            at_most: 0,
        },
        bounds(Figure::NearFastest),
    );
}

/// Turns without an arm are refused.
#[test]
#[should_panic(expected = "a comparison needs at least one arm")]
fn turns_of_no_arm_are_refused() {
    Turns::after_warm_up(
        &mut TwoMeasures {
            arms: Vec::new(),
        },
        0,
        0,
    );
}

/// A control that runs only once has nothing to be compared with itself.
#[test]
#[should_panic(expected = "name at least two arms")]
fn a_control_of_one_arm_is_refused() {
    let mut taker: TwoMeasures = TwoMeasures {
        arms: vec![10, 10],
    };
    let mut turns: Turns = Turns::after_warm_up(&mut taker, 2, 0);
    turns.take_rounds(&mut taker, 1);
    let which: WhichArms = WhichArms {
        subject: vec![1],
        control: vec![0],
    };
    judge(&turns, 0, &which, bounds(Figure::NearFastest));
}

/// A verdict about no subject would be one that cannot fail.
#[test]
#[should_panic(expected = "name at least one arm of the subject")]
fn a_comparison_without_a_subject_is_refused() {
    let mut taker: TwoMeasures = TwoMeasures {
        arms: vec![10, 10],
    };
    let mut turns: Turns = Turns::after_warm_up(&mut taker, 2, 0);
    turns.take_rounds(&mut taker, 1);
    let which: WhichArms = WhichArms {
        subject: Vec::new(),
        control: vec![0, 1],
    };
    judge(&turns, 0, &which, bounds(Figure::NearFastest));
}

/// Turns that were warmed up and never counted give no verdict.
#[test]
#[should_panic(expected = "take at least one counted round")]
fn turns_without_a_counted_round_are_not_judged() {
    let mut taker: TwoMeasures = TwoMeasures {
        arms: vec![10, 10],
    };
    let turns: Turns = Turns::after_warm_up(&mut taker, 2, 1);
    judge(
        &turns,
        0,
        &WhichArms {
            subject: vec![0],
            control: vec![0, 1],
        },
        bounds(Figure::NearFastest),
    );
}

/// A warm-up round is taken before the counted turns and its times are not counted:
/// a fast warm-up leaves the slow counted turns as the figures.
#[test]
fn a_warm_up_round_is_taken_and_its_times_are_not_counted() {
    // The subject's warm-up turn is fast and its one counted turn slow;
    // the control's two warm-up turns are fast and its two counted turns slow.
    let mut programs: Scripted = Scripted {
        subject: vec![1, 20],
        control: vec![1, 1, 10, 10],
        taken: Vec::new(),
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 1,
            at_least: 1,
            at_most: 1,
        },
        bounds(Figure::NearFastest),
    );
    // Slow counted turns over slow counted turns are twice the control, not the ratio of the warm-up turns.
    assert_eq!(judged.verdict, Verdict::Over, "{}", judged.line("scripted"));
    assert_eq!(judged.ratio, 2.0);
    // One warm-up round and one counted round, three arms each.
    assert_eq!(programs.taken.len(), 6);
}

/// A comparison over its bound goes on until a later faster turn brings it within the bound,
/// and stops then.
#[test]
fn a_later_faster_turn_brings_a_comparison_within_its_bound() {
    // The subject takes five times the control for two counted rounds, then matches it.
    let mut programs: Scripted = Scripted {
        subject: vec![50, 50, 10],
        control: vec![10],
        taken: Vec::new(),
    };
    let judged = compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 0,
            at_least: 2,
            at_most: 5,
        },
        bounds(Figure::NearFastest),
    );
    assert_eq!(
        judged.verdict,
        Verdict::Within,
        "{}",
        judged.line("scripted")
    );
    assert_eq!(judged.ratio, 1.0);
    // Three counted rounds, three arms each, before the comparison stopped.
    assert_eq!(programs.taken.len(), 9);
}

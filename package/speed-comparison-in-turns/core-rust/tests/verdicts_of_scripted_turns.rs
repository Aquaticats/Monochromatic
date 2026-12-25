//! What:
//! The order of turns and the verdicts,
//! from turns whose times the test writes down.
//! Why:
//! No verdict here depends on how fast a computer is.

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
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::Fastest));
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
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::Fastest));
    assert_eq!(judged.verdict, Verdict::Over, "{}", judged.line("scripted"));
    // One warm-up and six counted rounds of three arms.
    assert_eq!(programs.taken.len(), 21);
}

/// A control that differs from itself says nothing,
/// whatever the subject took.
#[test]
fn a_control_that_differs_from_itself_says_nothing() {
    for subject in [10, 100] {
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
        assert_eq!(
            judged.verdict,
            Verdict::SaysNothing,
            "{}",
            judged.line("scripted")
        );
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
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::Fastest));
    assert_eq!(
        judged.verdict,
        Verdict::SaysNothing,
        "{}",
        judged.line("scripted")
    );
}

/// One held-up turn moves the fastest figure not at all and the middle one hardly.
#[test]
fn one_slow_turn_moves_neither_figure_over_the_bound() {
    for figure in [Figure::Fastest, Figure::Middle] {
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
    let judged = compare_two_programs(&mut programs, ROUNDS, bounds(Figure::Fastest));
    assert_eq!(
        judged.line("scripted"),
        "scripted | Within | ratio 1.100, at most 1.5 allowed | control against itself 1.000, at most 1.2 allowed \
         | Fastest turn 11.00 ms against 10.00 ms | ms of the subject, arm 0: 11.00 11.00 11.00 \
         | ms of the control, arm 1: 10.00 10.00 10.00; arm 2: 10.00 10.00 10.00"
    );
}

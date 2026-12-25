//! The whole comparison of two programs:
//! the subject takes one turn in each round and the control two,
//! and a comparison that is not within its bound takes more rounds before it is judged for good.

/// Import the span of time.
/// What:
///     `Duration` is an amount of time in Rust's standard library.
/// Why:
///     The caller answers one for each turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the parts of a judgement.
/// What:
///     `Bounds` is what the subject is held to.
/// Why:
///     The caller states it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds } from './judging_the_turns.ts';
/// ```
use crate::judging_the_turns::Bounds;

/// Import the result of a judgement.
/// What:
///     `Judgement` holds the verdict and its numbers.
/// Why:
///     The comparison answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Judgement } from './judging_the_turns.ts';
/// ```
use crate::judging_the_turns::Judgement;

/// Import which arms are which.
/// What:
///     `WhichArms` lists the arms of the subject and of the control.
/// Why:
///     The judgement is told them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhichArms } from './judging_the_turns.ts';
/// ```
use crate::judging_the_turns::WhichArms;

/// Import the verdicts.
/// What:
///     `Verdict` is within,
/// over,
/// or nothing to say.
/// Why:
///     Rounds go on while it is not within.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Verdict } from './judging_the_turns.ts';
/// ```
use crate::judging_the_turns::Verdict;

/// Import the judge.
/// What:
///     `judge` reads the verdict from counted turns.
/// Why:
///     This file only decides which turns are taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judge } from './judging_the_turns.ts';
/// ```
use crate::judging_the_turns::judge;

/// Import what takes a turn.
/// What:
///     `TakeATurn` is the interface of anything with arms.
/// Why:
///     Two programs are three arms of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeATurn } from './taking_turns.ts';
/// ```
use crate::taking_turns::TakeATurn;

/// Import the record of turns.
/// What:
///     `Turns` takes rounds and keeps their times.
/// Why:
///     More rounds are added to it while the comparison is not within its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Turns } from './taking_turns.ts';
/// ```
use crate::taking_turns::Turns;

/// Which of two programs takes a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The program under test.
    Subject,
    /// What it is compared with.
    Control,
}

/// What:
///     An interface with one method.
/// Why:
///     The caller alone knows how to run each program and what to time:
///     time on the clock,
///     or processor time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TimeASide { time(side: Side): number }
/// ```
pub trait TimeASide {
    /// Runs the program of `side` once and answers how long it took.
    /// A program that fails to do its work should stop the test here:
    /// a turn that did nothing would look fast.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration;
}

/// The subject's one arm.
const SUBJECT_ARM: usize = 0;

/// The control's first arm.
const CONTROL_ARM: usize = 1;

/// The control's second arm,
/// the control against itself.
const CONTROL_AGAIN_ARM: usize = 2;

/// Arms of a comparison of two programs.
const ARM_COUNT: usize = 3;

/// What:
///     `impl<Programs: TimeASide> TakeATurn for Programs` gives every `TimeASide` the methods of `TakeATurn`;
///     `<...>` names the type this works for.
/// Why:
///     The rounds are taken by arms,
///     and a comparison of two programs has three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const armsOf = (sides: TimeASide): TakeATurn => ({ takeATurn: (arm) => [sides.time(arm === 0 ? 'subject' : 'control')] });
/// ```
impl<Programs: TimeASide> TakeATurn for Programs {
    /// Runs the program whose arm this is:
    /// the subject's arm the subject,
    /// both control arms the control.
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let side: Side = if arm == SUBJECT_ARM {
            Side::Subject
        } else {
            Side::Control
        };
        // One measure for a turn.
        return vec![self.time(side)];
    }
}

/// How many rounds a comparison takes.
#[derive(Clone, Copy, Debug)]
pub struct Rounds {
    /// Rounds thrown away first,
    /// while the programs get into the file cache.
    pub warm_up: usize,
    /// Counted rounds before the first verdict.
    pub at_least: usize,
    /// Counted rounds at most:
    /// a comparison not within its bound goes on to here.
    pub at_most: usize,
}

/// Takes turns of the subject and the control and judges them.
///
/// # Panics
///
/// Panics when `rounds.at_least` is nothing or more than `rounds.at_most`.
pub fn compare_two_programs(
    programs: &mut impl TimeASide,
    rounds: Rounds,
    bounds: Bounds,
) -> Judgement {
    assert!(
        rounds.at_least > 0 && rounds.at_least <= rounds.at_most,
        "take at least one counted round, and no more at first than at most: {rounds:?}"
    );
    let arms: WhichArms = WhichArms {
        subject: vec![SUBJECT_ARM],
        control: vec![CONTROL_ARM, CONTROL_AGAIN_ARM],
    };
    let mut turns: Turns = Turns::after_warm_up(programs, ARM_COUNT, rounds.warm_up);
    turns.take_rounds(programs, rounds.at_least);
    // `0` is the only measure of these turns.
    let mut judgement: Judgement = judge(&turns, 0, &arms, bounds);
    // One busy moment costs rounds here, and not a false verdict.
    while judgement.verdict != Verdict::Within && turns.counted_rounds() < rounds.at_least {
        turns.take_rounds(programs, 1);
        judgement = judge(&turns, 0, &arms, bounds);
    }
    return judgement;
}

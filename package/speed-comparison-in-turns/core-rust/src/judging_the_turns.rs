//! The verdict on counted turns:
//! the subject within its bound,
//! over it,
//! or nothing to say because the control differs from itself too much.

/// Import the span of time.
/// What:
///     `Duration` is an amount of time in Rust's standard library.
/// Why:
///     The figures are taken from the times of turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the record of turns.
/// What:
///     `Turns` holds every counted turn of every arm.
/// Why:
///     A verdict is read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Turns } from './taking_turns.ts';
/// ```
use crate::taking_turns::Turns;

/// Of how many turns the figure near the fastest leaves out one.
/// On 2026-12-26 one of 90 turns of a program that does nothing read 0.01 ms where the others read 0.31 to 0.76,
/// and one of 30 first windows took 47 ms where the others took 63 to 80
/// (push-checks run 51989568214):
/// by the very fastest turn each made a comparison say nothing.
const TURNS_FOR_EACH_ONE_LEFT_OUT: usize = 10;

/// What:
///     An `enum` is one of a fixed set of values;
///     `#[derive(...)]` writes the copying and printing code for it.
/// Why:
///     Which turn stands for an arm depends on what is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Figure = 'nearFastest' | 'middle';
/// ```
#[derive(Clone, Copy, Debug)]
pub enum Figure {
    /// The turn a tenth of the way in from the fastest,
    /// which is the fastest itself of fewer than ten turns:
    /// what a busy computer adds to a turn is only ever time,
    /// so the fast turns are nearest to what the program itself takes,
    /// and one turn that a clock read as far too short does not stand for all.
    NearFastest,
    /// The middle turn:
    /// one turn that something held up does not move it.
    Middle,
}

/// The methods of a figure.
impl Figure {
    /// The figure of some turns,
    /// in milliseconds.
    /// `f64` is a number with a fraction,
    /// as a TS `number` is.
    pub fn of(
        self,
        turns: &[Duration],
    ) -> f64 {
        // What:     `.to_vec()` copies the borrowed list, so that sorting leaves the caller's order alone.
        // Why:      Both figures are places in the sorted list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sorted = turns.toSorted((a, b) => a - b);
        // ```
        let mut sorted: Vec<Duration> = turns.to_vec();
        sorted.sort();
        // What:     `match` picks the branch of the value's case.
        // Why:      Each figure reads another place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = sorted[Math.floor(sorted.length / (figure === 'nearFastest' ? 10 : 2))];
        // ```
        let chosen: Duration = match self {
            Figure::NearFastest => sorted[sorted.len() / TURNS_FOR_EACH_ONE_LEFT_OUT],
            Figure::Middle => sorted[sorted.len() / 2],
        };
        // What:     `.as_secs_f64()` is the time in seconds as a fraction.
        // Why:      Reports and ratios use milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return chosen;
        // ```
        return chosen.as_secs_f64() * 1000.0;
    }
}

/// What a subject is held to.
/// Both numbers are the caller's own,
/// each set from what it measured.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    /// Which turn stands for an arm.
    pub figure: Figure,
    /// The subject may take at most this many times what the control takes.
    pub most_times: f64,
    /// The control's arms run one and the same program,
    /// and may differ by at most this factor;
    /// when they differ by more,
    /// the run speaks only if the subject is within its bound against each of them,
    /// or over it against each.
    pub most_control_spread: f64,
}

/// What a run says about the subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The subject stayed within its bound.
    Within,
    /// The subject took more than its bound allows.
    Over,
    /// The control differed from itself by more than it may and the bound lies between what its arms say,
    /// or a turn took no measurable time:
    /// the run says nothing about the subject,
    /// and a test must neither pass nor fail it on that.
    SaysNothing,
}

/// Which arms run the subject and which the control.
#[derive(Clone, Debug)]
pub struct WhichArms {
    /// Arms that run the program under test.
    pub subject: Vec<usize>,
    /// Arms that run the control,
    /// at least two,
    /// so that it runs against itself.
    pub control: Vec<usize>,
}

/// What one measure of one run came to.
#[derive(Debug)]
pub struct Judgement {
    /// Whether the subject is within its bound.
    pub verdict: Verdict,
    /// The subject's figure divided by the control's.
    pub ratio: f64,
    /// The slowest control arm's figure divided by the quickest one's.
    pub control_spread: f64,
    /// The subject's figure in milliseconds.
    pub subject_milliseconds: f64,
    /// The control's figure in milliseconds.
    pub control_milliseconds: f64,
    /// The numbers the verdict was made from,
    /// every counted turn included,
    /// in one line.
    report: String,
}

/// The methods of a judgement.
impl Judgement {
    /// The report line,
    /// begun with the caller's words for what was compared.
    pub fn line(
        &self,
        what: &str,
    ) -> String {
        // What:     `format!` builds text from a pattern, as a TS template literal does; `&str` is borrowed
        //           text (sibling: `String`, owned).
        // Why:      A test prints the line and puts it into its failure message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${what} | ${this.report}`;
        // ```
        return format!("{what} | {}", self.report);
    }

    /// Prints the report line and stops the test unless the subject is within its bound.
    ///
    /// A run that says nothing stops it too,
    /// in words of its own:
    /// a Rust test can only pass or fail,
    /// and a run that learned nothing must not be read as either verdict about the program.
    ///
    /// # Panics
    ///
    /// Panics on a subject over its bound,
    /// and on a run that says nothing.
    pub fn expect_within(
        &self,
        what: &str,
    ) {
        let line: String = self.line(what);
        // What:     `println!` writes a line, which the test runner shows for a failed test and with `--no-capture`.
        // Why:      A passing run leaves its numbers in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(line);
        // ```
        println!("{line}");
        // What:     `assert!` stops the test with the message when the condition is false; `!=` compares.
        // Why:      The words for nothing learned come first, so that nobody reads them as a slow program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.verdict === 'saysNothing') throw new Error(...);
        // ```
        assert!(
            self.verdict != Verdict::SaysNothing,
            "{what}: this run says nothing about it, because the bound lies between what the control's arms say or a turn took no time; run it again\n{line}"
        );
        assert!(
            self.verdict == Verdict::Within,
            "{what}: it takes {:.2} times what the control takes, which is over its bound\n{line}",
            self.ratio
        );
    }
}

/// Every counted turn of the arms named,
/// one after another.
fn pooled(
    turns: &Turns,
    measure: usize,
    arms: &[usize],
) -> Vec<Duration> {
    let mut all: Vec<Duration> = Vec::new();
    for arm in arms {
        // What:     `*arm` reads the number behind the borrow; `.extend(...)` appends a whole list.
        // Why:      The figure of a side is taken over all of its turns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // all.push(...turns.of(arm, measure));
        // ```
        all.extend(turns.of(*arm, measure));
    }
    return all;
}

/// Each arm's turns in milliseconds,
/// for the report.
fn every_turn(
    turns: &Turns,
    measure: usize,
    arms: &[usize],
) -> String {
    let mut written: Vec<String> = Vec::new();
    for arm in arms {
        let milliseconds: Vec<String> = turns
            .of(*arm, measure)
            .iter()
            // `{:.2}` writes a number with two decimals: processor time of a small program is under a millisecond.
            .map(|turn| return format!("{:.2}", turn.as_secs_f64() * 1000.0))
            .collect();
        // `.join(" ")` puts the words together with blanks between them.
        written.push(format!("arm {arm}: {}", milliseconds.join(" ")));
    }
    return written.join("; ");
}

/// Judges measure `measure` of the counted turns.
///
/// # Panics
///
/// Panics when no subject arm is named,
/// when fewer than two control arms are named,
/// or when no round was counted:
/// each of these would make a verdict that could not be wrong.
pub fn judge(
    turns: &Turns,
    measure: usize,
    sides: &WhichArms,
    bounds: Bounds,
) -> Judgement {
    assert!(
        !sides.subject.is_empty(),
        "name at least one arm of the subject"
    );
    assert!(
        sides.control.len() >= 2,
        "the control has to run against itself: name at least two arms that run it"
    );
    assert!(
        turns.counted_rounds() > 0,
        "take at least one counted round"
    );
    let subject_milliseconds: f64 = bounds.figure.of(&pooled(turns, measure, &sides.subject));
    let control_milliseconds: f64 = bounds.figure.of(&pooled(turns, measure, &sides.control));
    // What:     `f64::INFINITY` is larger than every number; `.max` and `.min` pick the larger and smaller.
    // Why:      The spread is the slowest control arm against the quickest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let slowest = 0; let quickest = Infinity;
    // ```
    let mut slowest: f64 = 0.0;
    let mut quickest: f64 = f64::INFINITY;
    for arm in &sides.control {
        let figure: f64 = bounds.figure.of(&turns.of(*arm, measure));
        slowest = slowest.max(figure);
        quickest = quickest.min(figure);
    }
    let ratio: f64 = subject_milliseconds / control_milliseconds;
    let control_spread: f64 = slowest / quickest;
    // A time of nothing would make the ratios infinite or not numbers, and "not a number" is over no bound.
    let measured: bool = quickest > 0.0 && subject_milliseconds > 0.0;
    // The subject against the quickest arm of the control and against the slowest: the truth lies between the two.
    let largest_ratio: f64 = subject_milliseconds / quickest;
    let smallest_ratio: f64 = subject_milliseconds / slowest;
    let control_is_steady: bool = control_spread <= bounds.most_control_spread;
    // What:     An `if` chain that gives a value; the last line of a branch without `;` is its value.
    // Why:      A control that differs from itself leaves the verdict open only when the bound lies between the two
    //           ratios: a subject within its bound against the quickest arm is within it against every arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = !measured ? 'says nothing' : steady ? (ratio > most ? 'over' : 'within')
    //   : largest <= most ? 'within' : smallest > most ? 'over' : 'says nothing';
    // ```
    let verdict: Verdict = if !measured {
        Verdict::SaysNothing
    } else if control_is_steady {
        if ratio > bounds.most_times {
            Verdict::Over
        } else {
            Verdict::Within
        }
    } else if largest_ratio <= bounds.most_times {
        Verdict::Within
    } else if smallest_ratio > bounds.most_times {
        Verdict::Over
    } else {
        Verdict::SaysNothing
    };
    // What:     `{:?}` writes the inner form of a value, here the case of an `enum`.
    // Why:      A passing run leaves its numbers in the log, so a bound can be set again from them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = `${verdict} | ratio ${ratio.toFixed(3)} ...`;
    // ```
    let report: String = format!(
        "{verdict:?} | ratio {ratio:.3}, at most {} allowed | control against itself {control_spread:.3}, at most {} allowed | {:?} turn {subject_milliseconds:.2} ms against {control_milliseconds:.2} ms | ms of the subject, {} | ms of the control, {}",
        bounds.most_times,
        bounds.most_control_spread,
        bounds.figure,
        every_turn(turns, measure, &sides.subject),
        every_turn(turns, measure, &sides.control),
    );
    return Judgement {
        verdict,
        ratio,
        control_spread,
        subject_milliseconds,
        control_milliseconds,
        report,
    };
}

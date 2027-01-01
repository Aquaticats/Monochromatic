//! What:
//!     The offer screen for taking the place of an older wfwc:
//!     what is kept,
//!     what stays,
//!     how long it takes,
//!     the other setup steps and the one question.
//! Why:
//!     Every command met by an older wfwc shows these words and one question before changing anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverOfferScreen(plan: SetupPlan, elevated: boolean): Screen
//! export function takeoverDurationPhrase(rules: number): string
//! ```

/// What:
///     `crate::screen::left_alone::left_alone_counted_phrase` writes folder and rule counts apart.
/// Why:
///     The offer names the same left-alone folders and rules as the end screen and `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftAloneCountedPhrase } from './left_alone.ts';
/// ```
use super::left_alone::left_alone_counted_phrase;
/// What:
///     `crate::screen::takeover_outcomes::takeover_no_older_screen` is the fallback when no offer step exists.
/// Why:
///     A plan without the takeover step asks no question and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeoverNoOlderScreen } from './takeover_outcomes.ts';
/// ```
use super::takeover_outcomes::takeover_no_older_screen;
/// What:
///     `crate::screen::Screen` is the screen value this builder returns:
///     its lines and the yes-or-Enter offer question.
/// Why:
///     `takeover_offer_screen` hands the whole offer to the command loop
///     as one `Screen` without printing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::command_values::{ OlderTakeover, SetupPlan, SetupStep }` are the offer values.
/// Why:
///     The offer reads the kept counts and lists the remaining setup steps from these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, SetupPlan, SetupStep } from './command_values.ts';
/// ```
use crate::screen::command_values::{
    OlderTakeover,
    SetupPlan,
    SetupStep,
};
/// What:
///     `crate::screen::layout::Line` is one logical screen line built from text runs.
/// Why:
///     Every keep,
///     stay and duration sentence in the offer is a `Line`
///     so it wraps and sanitizes like the rest of the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::question::takeover_question` builds the one yes-or-Enter question.
/// Why:
///     The offer uses the shared answer meanings and wording for its one question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeoverQuestion } from './question.ts';
/// ```
use crate::screen::question::takeover_question;
/// What:
///     `crate::screen::setup_screens::setup_step_label` writes one other setup step beside takeover.
/// Why:
///     The same step words appear in the offer and in setup failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setupStepLabel } from './setup_screens.ts';
/// ```
use crate::screen::setup_screens::setup_step_label;
/// What:
///     `crate::screen::text::format_plural` writes counts with the right singular or plural noun.
/// Why:
///     The offer says `46 folders and 6 programs` and `153 rules` in speech.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural } from './text.ts';
/// ```
use crate::screen::text::format_plural;

/// What:
///     `OFFER_KEEP_LABEL` and `OFFER_LEAVE_LABEL` are the offer's two fixed label columns.
/// Why:
///     Their equal width starts both kept and left-alone values at the same column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OFFER_KEEP_LABEL = "  It keeps what you decided:  ";
/// const OFFER_LEAVE_LABEL = "  It leaves alone:            ";
/// ```
const OFFER_KEEP_LABEL: &str = "  It keeps what you decided:  ";
/// The second offer label,
/// padded to the same value column as `OFFER_KEEP_LABEL`.
const OFFER_LEAVE_LABEL: &str = "  It leaves alone:            ";
/// What:
///     `OFFER_VALUE_COLUMN` is the column where every offer value begins.
/// Why:
///     A wrapped offer value continues under its own value instead of under the label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OFFER_VALUE_COLUMN = OFFER_KEEP_LABEL.length;
/// ```
const OFFER_VALUE_COLUMN: usize = OFFER_KEEP_LABEL.len();

/// What:
///     `MEASURED_RULES` is the rule count the owner measured a take-over at,
///     about two thousand rules.
/// Why:
///     The duration phrase scales its range from this count,
///     the one number the measurement covered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_RULES = 2000;
/// ```
const MEASURED_RULES: usize = 2000;
/// What:
///     `MEASURED_SECONDS_LOW` is the shortest measured take-over time for `MEASURED_RULES` rules,
///     in seconds.
/// Why:
///     The offer speaks a range and never claims a shorter time than measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_SECONDS_LOW = 80;
/// ```
const MEASURED_SECONDS_LOW: usize = 80;
/// What:
///     `MEASURED_SECONDS_HIGH` is the longest measured take-over time for `MEASURED_RULES` rules,
///     in seconds.
/// Why:
///     The offer's upper bound is the slowest measured run,
///     not a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_SECONDS_HIGH = 160;
/// ```
const MEASURED_SECONDS_HIGH: usize = 160;
/// What:
///     `SECONDS_PER_MINUTE` is the number of seconds in one minute.
/// Why:
///     The duration phrase divides seconds by it to speak whole minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_MINUTE = 60;
/// ```
const SECONDS_PER_MINUTE: usize = 60;
/// What:
///     `NINETY_SECONDS` is the one-and-a-half-minute mark in seconds.
/// Why:
///     The offer rounds a minute and a half up to two minutes,
///     so the display never shows a half minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NINETY_SECONDS = 90;
/// ```
const NINETY_SECONDS: usize = 90;

/// What:
///     `minute_word` speaks small whole minute counts as English words.
/// Why:
///     The offer reads `about two minutes` instead of a bare numeral.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function minuteWord(minutes: number): string
/// ```
fn minute_word(minutes: usize) -> String {
    // `match` names each small minute count and falls back to numerals above twelve.
    return match minutes {
        1 => "one".to_string(),
        2 => "two".to_string(),
        3 => "three".to_string(),
        4 => "four".to_string(),
        5 => "five".to_string(),
        6 => "six".to_string(),
        7 => "seven".to_string(),
        8 => "eight".to_string(),
        9 => "nine".to_string(),
        10 => "ten".to_string(),
        11 => "eleven".to_string(),
        12 => "twelve".to_string(),
        _ => minutes.to_string(),
    };
}

/// What:
///     `takeover_duration_phrase` gives the time for the number of rules at hand.
/// Why:
///     The measurement covered about 2000 rules and the person sees a phrase scaled to this PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverDurationPhrase(rules: number): string {
///   const seconds = Math.round(rules * 120 / 2000);
///   if (seconds < 60) return `about ${seconds} seconds for the ${rules} rules on this PC`;
///   const minutes = Math.round(seconds / 60);
///   return `about ${minuteWord(minutes)} minutes for the ${rules} rules on this PC`;
/// }
/// ```
pub fn takeover_duration_phrase(rules: usize) -> String {
    if rules == 0 {
        return "only a moment for no older rules".to_string();
    }
    let midpoint: usize = MEASURED_SECONDS_LOW + MEASURED_SECONDS_HIGH;
    let measured: usize = MEASURED_RULES.saturating_mul(2);
    let seconds: usize = rules
        .saturating_mul(midpoint)
        .saturating_add(MEASURED_RULES / 2)
        .checked_div(measured)
        .unwrap_or(0)
        .max(1);
    if seconds < SECONDS_PER_MINUTE {
        // `format!` joins the scaled seconds and the rule count into one phrase.
        return format!("about {seconds} seconds for the {rules} rules on this PC");
    }
    if seconds < NINETY_SECONDS {
        // `format!` joins the rounded one-minute phrase and the rule count.
        return format!("about one minute for the {rules} rules on this PC");
    }
    let minutes: usize = seconds
        .saturating_add(SECONDS_PER_MINUTE / 2)
        .checked_div(SECONDS_PER_MINUTE)
        .unwrap_or(1);
    let word: String = minute_word(minutes);
    // `format!` joins the spoken minutes and the rule count into the final phrase.
    return format!("about {word} minutes for the {rules} rules on this PC");
}

/// What:
///     `takeover_step_plan` finds the older-version plan carried by the setup steps.
/// Why:
///     The offer reads the plan's counts and other steps from the one step that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverStepPlan(steps: SetupStep[]): OlderTakeover | undefined
/// ```
fn takeover_step_plan(steps: &[SetupStep]) -> Option<&OlderTakeover> {
    for step in steps {
        // `if let` returns the older plan carried by its one step kind.
        if let SetupStep::TakeOverOlder {
            plan,
            ..
        } = step
        {
            // `Some(plan)` wraps the found plan reference.
            return Some(plan);
        }
    }
    // `None` says no takeover step is in the plan.
    return None;
}

/// What:
///     `other_setup_steps` collects every setup step that is not the takeover itself.
/// Why:
///     The offer lists what setup does besides taking over in the same screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherSetupSteps(steps: SetupStep[]): SetupStep[] {
///   return steps.filter((step) => step.kind !== 'take_over_older');
/// }
/// ```
fn other_setup_steps(steps: &[SetupStep]) -> Vec<&SetupStep> {
    // `Vec::new()` starts the list of other steps empty.
    let mut others: Vec<&SetupStep> = Vec::new();
    for step in steps {
        // `matches!` keeps every step except the takeover step itself.
        if !matches!(step, SetupStep::TakeOverOlder { .. }) {
            others.push(step);
        }
    }
    return others;
}

/// What:
///     `takeover_offer_screen` shows what taking the older version's place keeps,
///     leaves alone,
///     costs,
///     and asks once.
/// Why:
///     Any command met by an older wfwc shows this one screen with one question before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverOfferScreen(plan: SetupPlan, elevated: boolean): Screen
/// ```
pub fn takeover_offer_screen(
    plan: &SetupPlan,
    elevated: bool,
) -> Screen {
    // `match` turns a missing takeover step into the no-older screen without a question.
    let offer: &OlderTakeover = match takeover_step_plan(plan.steps.as_slice()) {
        Some(found) => found,
        None => return takeover_no_older_screen(),
    };
    // `Vec::new()` starts the lines before the heading and the counts.
    let mut lines: Vec<Line> = Vec::new();
    if offer.half_done {
        lines.push(Line::plain(
            "  An older version of wfwc is on this PC. Taking its place was begun and is half done.",
        ));
    } else {
        lines.push(Line::plain(
            "  An older version of wfwc is on this PC. This one can take its place.",
        ));
    }
    if !offer.plan_unknown {
        lines.push(Line::empty());
        let kept: String = format_plural(offer.folder_answers, "folder", "folders");
        let programs: String = format_plural(offer.single_programs, "program", "programs");
        lines.push(
            Line::plain(&format!("{OFFER_KEEP_LABEL}{kept} and {programs}."))
                .with_continuation(OFFER_VALUE_COLUMN),
        );
        let left_alone: String = left_alone_counted_phrase(offer.folders_kept, offer.rules_kept);
        lines.push(
            Line::plain(&format!(
                "{OFFER_LEAVE_LABEL}{left_alone} it cannot take over. They stay in Windows as they are."
            ))
            .with_continuation(OFFER_VALUE_COLUMN),
        );
        lines.push(Line::empty());
        let duration: String = takeover_duration_phrase(offer.old_rules);
        lines.push(Line::plain(&format!(
            "  This takes {duration}. Your programs stay connected meanwhile."
        )));
        lines.push(Line::plain(
            "  If something goes wrong, the older version comes back.",
        ));
    } else {
        lines.push(Line::empty());
    }
    if offer.half_done {
        lines.push(Line::plain("  Going on finishes what was started."));
    }
    let others: Vec<&SetupStep> = other_setup_steps(plan.steps.as_slice());
    if !others.is_empty() {
        lines.push(Line::empty());
        lines.push(Line::plain("  wfwc will also:"));
        for (position, step) in others.iter().enumerate() {
            let label: String = setup_step_label(step);
            lines.push(Line::plain(&format!("    {}  {label}", position + 1)));
        }
    }
    if !elevated {
        lines.push(Line::empty());
        lines.push(Line::plain(
            "  An administrator is needed to take its place. Windows asks for permission next.",
        ));
    }
    lines.push(Line::empty());
    // `Screen::new` wraps the lines and the one question as the finished screen.
    return Screen::new(lines, Some(takeover_question(offer.half_done)));
}

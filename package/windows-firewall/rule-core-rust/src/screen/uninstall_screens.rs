//! What:
//!     The screens that removing wfwc shows:
//!     how many decisions exist,
//!     the one question about where they go,
//!     the confirmation when a script or option already chose,
//!     and what is left at the end.
//! Why:
//!     Every word a person reads lives in the one screen place,
//!     also the words of `wfwc uninstall` and the entry in Installed apps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function uninstallQuestionScreen(counts: UninstallDecisions): Screen
//! export function uninstallDoneScreen(summary: UninstallSummary): Screen
//! ```

/// What:
///     `super::uninstall_effects::{ DecisionKinds, deleting_effect_lines, ending_effect_lines, lasting_kinds, removed_effect_lines }`
///     count decisions by kind and state each kind's true consequence.
/// Why:
///     The removal screens name only effects that hold for the kinds present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionKinds, deletingEffectLines, endingEffectLines, lastingKinds, removedEffectLines } from './uninstall_effects.ts';
/// ```
use super::uninstall_effects::{
    DecisionKinds,
    deleting_effect_lines,
    ending_effect_lines,
    lasting_kinds,
    removed_effect_lines,
};
/// What:
///     `super::uninstall_wording::{ ending_removed_sentence, ending_sentence, more_ending_sentence,
///     only_ending_sentence, push_effect_lines }` build shared ending sentences and indent effects.
/// Why:
///     The question,
///     confirmation and done screen reuse the same ending wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endingRemovedSentence, endingSentence, moreEndingSentence, onlyEndingSentence, pushEffectLines } from './uninstall_wording.ts';
/// ```
use super::uninstall_wording::{
    ending_removed_sentence,
    ending_sentence,
    more_ending_sentence,
    only_ending_sentence,
    push_effect_lines,
};
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and at most one question.
/// Why:
///     `wfwc uninstall` shows each removal screen through this one value,
///     with the `k` or `d` question only on the screens that ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }` build screen lines and emphasis.
/// Why:
///     The done line and warnings need weight beside their words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Emphasis,
    Line,
    Span,
};
/// What:
///     `crate::screen::question::{ AnswerMeaning, AnswerOption, Question, confirmation_question }`
///     build the answer list of each question.
/// Why:
///     Enter alone must leave everything as it is,
///     and `k` and `d` pick where the decisions go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, AnswerOption, Question, confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::{
    AnswerMeaning,
    AnswerOption,
    Question,
    confirmation_question,
};
/// What:
///     `crate::screen::text::{ format_plural, sanitize_external }` speak counts and clean external text.
/// Why:
///     Counts of decisions read as speech and messages from Windows stay on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_plural,
    sanitize_external,
};
/// What:
///     `serde::{ Deserialize, Serialize }` let the removal summary cross to the raised copy as data.
/// Why:
///     The raised copy reports what it removed in the same value the done screen takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `UninstallDecisions` is what the removal shows before asking:
///     how many answers exist,
///     how many end by themselves,
///     which kinds exist,
///     and whether Windows blocks outgoing traffic when no rule allows it.
/// Why:
///     One plain value carries every fact the question and its consequences need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UninstallDecisions = { total: number; ending: number; outbound_blocked: boolean; kinds: DecisionKinds; ending_kinds: DecisionKinds };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UninstallDecisions {
    /// How many stored answers exist.
    pub total: usize,
    /// How many of them end by themselves.
    pub ending: usize,
    /// Whether Windows blocks outgoing traffic when no rule speaks for it.
    pub outbound_blocked: bool,
    /// How many answers of each kind exist.
    #[serde(default)]
    pub kinds: DecisionKinds,
    /// How many answers of each kind end by themselves.
    #[serde(default)]
    pub ending_kinds: DecisionKinds,
}

/// What:
///     `UninstallSummary` is what removing reported for the last screen:
///     what stayed,
///     what went,
///     which kinds went,
///     where a copy waits for the next start,
///     and what could not be removed.
/// Why:
///     The last screen states only what removal proved,
///     including what an older or half set-up wfwc leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UninstallSummary = {
///   kept: number; kept_folders: number; deleted: number; ending_removed: number;
///   had_decisions: boolean; restart_copy: string | null; deleted_kinds: DecisionKinds;
///   ending_kinds: DecisionKinds; leftovers: string[];
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UninstallSummary {
    /// How many lasting answers stay in Windows Firewall.
    pub kept: usize,
    /// How many of the kept answers cover a folder.
    #[serde(default)]
    pub kept_folders: usize,
    /// How many answers were deleted from Windows Firewall.
    pub deleted: usize,
    /// How many answers that end by themselves were removed.
    pub ending_removed: usize,
    /// Whether any answer existed before removal.
    pub had_decisions: bool,
    /// Where a copy of the program waits for the next start of the PC,
    /// when one does.
    #[serde(default)]
    pub restart_copy: Option<String>,
    /// Which kinds of answers were deleted from Windows Firewall.
    #[serde(default)]
    pub deleted_kinds: DecisionKinds,
    /// Which kinds of ending answers were removed.
    #[serde(default)]
    pub ending_kinds: DecisionKinds,
    /// Whether Windows blocks outgoing traffic when no rule speaks for it.
    #[serde(default)]
    pub outbound_blocked: bool,
    /// Things that stay and why,
    /// one plain sentence each.
    pub leftovers: Vec<String>,
}

/// What:
///     `ending_kinds_of` returns the ending counts,
///     falling back to all counts when every decision ends and only the total kinds are filled.
/// Why:
///     Older saved counts name only all kinds,
///     and an all-ending screen still states the effect true for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingKindsOf(counts: UninstallDecisions): DecisionKinds
/// ```
fn ending_kinds_of(counts: &UninstallDecisions) -> DecisionKinds {
    if counts.ending_kinds.total() == 0 && counts.ending == counts.total {
        return counts.kinds;
    }
    return counts.ending_kinds;
}

/// What:
///     `uninstall_question_screen` asks where the person's decisions go and says what deleting them means.
/// Why:
///     Removing shows how many decisions there are and asks once,
///     with Enter leaving wfwc installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallQuestionScreen(counts: UninstallDecisions): Screen
/// ```
pub fn uninstall_question_screen(counts: &UninstallDecisions) -> Screen {
    // `Vec::new()` starts the lines of the question empty.
    let mut lines: Vec<Line> = Vec::new();
    let total_word: String = format_plural(counts.total, "decision", "decisions");
    lines.push(Line::plain(&format!(
        "  You have {total_word} in Windows Firewall."
    )));
    if counts.ending > 0 {
        lines.push(Line::plain(&ending_sentence(counts.ending)));
        let ending_effects: Vec<String> =
            ending_effect_lines(&ending_kinds_of(counts), counts.outbound_blocked);
        push_effect_lines(&mut lines, &ending_effects);
    }
    let lasting: DecisionKinds = lasting_kinds(&counts.kinds, &ending_kinds_of(counts));
    let deleting_effects: Vec<String> = deleting_effect_lines(&lasting, counts.outbound_blocked);
    push_effect_lines(&mut lines, &deleting_effects);
    lines.push(Line::empty());
    // `Some(...)` wraps the question that takes k, d or Enter alone.
    let question: Option<Question> = Some(uninstall_decisions_question(counts.total));
    return Screen::new(lines, question);
}

/// What:
///     `uninstall_ending_only_question_screen` asks whether to remove wfwc when every decision ends by itself.
/// Why:
///     None of them can be kept,
///     so offering to keep them would be a choice without an effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallEndingOnlyQuestionScreen(counts: UninstallDecisions): Screen
/// ```
pub fn uninstall_ending_only_question_screen(counts: &UninstallDecisions) -> Screen {
    let mut lines: Vec<Line> = Vec::from([
        Line::plain("  wfwc and everything it set up will be removed from this PC."),
        Line::plain(&only_ending_sentence(counts.total)),
    ]);
    let ending_effects: Vec<String> =
        ending_effect_lines(&ending_kinds_of(counts), counts.outbound_blocked);
    push_effect_lines(&mut lines, &ending_effects);
    lines.push(Line::empty());
    // `Some(...)` wraps the shared yes-or-Enter confirmation.
    let question: Option<Question> = Some(confirmation_question());
    return Screen::new(lines, question);
}

/// What:
///     `uninstall_decisions_question` builds the one question with `k`,
///     `d` and Enter.
/// Why:
///     Keeping and deleting each need their own word so Enter can leave without a change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallDecisionsQuestion(total: number): Question
/// ```
pub(crate) fn uninstall_decisions_question(total: usize) -> Question {
    let pronoun: &str = if total == 1 { "it" } else { "them" };
    // `to_string()` copies each typed answer spelling into an owned field.
    let keep: AnswerOption = AnswerOption {
        input: "k".to_string(),
        meaning: AnswerMeaning::Confirm,
    };
    let delete: AnswerOption = AnswerOption {
        input: "d".to_string(),
        meaning: AnswerMeaning::Delete,
    };
    let leave: AnswerOption = AnswerOption {
        input: String::new(),
        meaning: AnswerMeaning::Leave,
    };
    let answers: Vec<AnswerOption> = Vec::from([keep, delete, leave]);
    let prompt: Line = Line::new(Vec::from([Span::styled(
        &format!(
            "  Type k to keep {pronoun}, d to delete {pronoun} too, or press Enter to leave wfwc installed: "
        ),
        Emphasis::Heading,
    )]));
    return Question::new(prompt, answers);
}

/// What:
///     `uninstall_zero_question_screen` asks whether to remove wfwc when there is no decision to place.
/// Why:
///     With nothing decided the removal still needs one confirmation and Enter leaves wfwc installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallZeroQuestionScreen(): Screen
/// ```
pub fn uninstall_zero_question_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  You have no decisions in Windows Firewall."),
        Line::plain("  Removing wfwc takes its service, programs and settings off this PC."),
        Line::empty(),
    ]);
    // `Some(...)` wraps the shared yes-or-Enter confirmation.
    let question: Option<Question> = Some(confirmation_question());
    return Screen::new(lines, question);
}

/// What:
///     `uninstall_choice_confirmation_screen` states what a chosen option will do and asks once.
/// Why:
///     When an option already chose where the decisions go,
///     the person still sees the full effect before Windows asks for permission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallChoiceConfirmationScreen(counts: UninstallDecisions, keep: boolean): Screen
/// ```
pub fn uninstall_choice_confirmation_screen(
    counts: &UninstallDecisions,
    keep: bool,
) -> Screen {
    // `Vec::new()` starts the lines of the confirmation empty.
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::plain(
        "  wfwc and everything it set up will be removed from this PC.",
    ));
    let only_ending: bool = counts.total > 0 && counts.ending == counts.total;
    if counts.total == 0 {
        lines.push(Line::plain("  You have no decisions in Windows Firewall."));
    } else if only_ending {
        lines.push(Line::plain(&only_ending_sentence(counts.total)));
        let ending_effects: Vec<String> =
            ending_effect_lines(&ending_kinds_of(counts), counts.outbound_blocked);
        push_effect_lines(&mut lines, &ending_effects);
    } else if keep {
        // What is left without the ones that end is what stays; `saturating_sub` never goes below zero.
        let staying: usize = counts.total.saturating_sub(counts.ending);
        let stay_word: String = format_plural(staying, "decision stays", "decisions stay");
        lines.push(Line::plain(&format!(
            "  Your {stay_word} in Windows Firewall."
        )));
        if counts.ending > 0 {
            lines.push(Line::plain(&more_ending_sentence(counts.ending)));
            let ending_effects: Vec<String> =
                ending_effect_lines(&ending_kinds_of(counts), counts.outbound_blocked);
            push_effect_lines(&mut lines, &ending_effects);
        }
    } else {
        let total_word: String = format_plural(counts.total, "decision", "decisions");
        lines.push(Line::plain(&format!(
            "  Your {total_word} will be deleted from Windows Firewall too."
        )));
        let deleting_effects: Vec<String> =
            deleting_effect_lines(&counts.kinds, counts.outbound_blocked);
        push_effect_lines(&mut lines, &deleting_effects);
    }
    lines.push(Line::empty());
    // `Some(...)` wraps the shared yes-or-Enter confirmation.
    let question: Option<Question> = Some(confirmation_question());
    return Screen::new(lines, question);
}

/// What:
///     `uninstall_nonterminal_screen` says nothing was removed without a terminal and names the two options to give.
/// Why:
///     A script without a terminal must say both that removal is wanted and where the decisions go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallNonterminalScreen(): Screen
/// ```
pub fn uninstall_nonterminal_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing was removed because this is not a terminal."),
        Line::plain(
            "  Run wfwc uninstall --yes --decisions keep or wfwc uninstall --yes --decisions delete.",
        ),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `uninstall_nothing_screen` says there is nothing to remove.
/// Why:
///     Removing when wfwc is not set up opens no permission window and still says what it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallNothingScreen(): Screen
/// ```
pub fn uninstall_nothing_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Nothing to remove."),
        Line::plain("  wfwc is not set up on this PC."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `uninstall_done_screen` says what removal took and what stayed.
/// Why:
///     The last screen of `wfwc uninstall` and of the Installed apps window states the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallDoneScreen(summary: UninstallSummary): Screen
/// ```
pub fn uninstall_done_screen(summary: &UninstallSummary) -> Screen {
    // `Vec::new()` starts the outcome lines empty.
    let mut lines: Vec<Line> = Vec::new();
    let done_spans: Vec<Span> = Vec::from([
        Span::plain("  "),
        Span::styled("Done.", Emphasis::Done),
        Span::plain(" wfwc is removed."),
    ]);
    lines.push(Line::new(done_spans));
    if summary.kept > 0 {
        let kept_word: String = format_plural(summary.kept, "decision stays", "decisions stay");
        let work_word: &str = if summary.kept == 1 { "works" } else { "work" };
        if summary.kept_folders > 0 {
            lines.push(Line::plain(&format!(
                "  Your {kept_word} in Windows Firewall and {work_word} on without wfwc, but nobody covers new programs in a folder any more."
            )));
        } else {
            lines.push(Line::plain(&format!(
                "  Your {kept_word} in Windows Firewall and {work_word} on without wfwc."
            )));
        }
        lines.push(Line::plain(
            "  Your kept decisions are stored for a later setup in the Windows registry under HKEY_LOCAL_MACHINE\\SOFTWARE\\wfwc.",
        ));
    } else if summary.deleted > 0 {
        let deleted_word: String = format_plural(
            summary.deleted,
            "decision was deleted",
            "decisions were deleted",
        );
        lines.push(Line::plain(&format!(
            "  Your {deleted_word} from Windows Firewall."
        )));
    } else if summary.ending_removed > 0 {
        lines.push(Line::plain(&ending_removed_sentence(
            summary.ending_removed,
            false,
        )));
    }
    if summary.kept > 0 && summary.ending_removed > 0 {
        lines.push(Line::plain(&ending_removed_sentence(
            summary.ending_removed,
            true,
        )));
    }
    if summary.ending_removed > 0 {
        let ending_effects: Vec<String> =
            removed_effect_lines(&summary.ending_kinds, summary.outbound_blocked, true);
        push_effect_lines(&mut lines, &ending_effects);
    }
    if summary.deleted > 0 {
        let removed_effects: Vec<String> =
            removed_effect_lines(&summary.deleted_kinds, summary.outbound_blocked, false);
        push_effect_lines(&mut lines, &removed_effects);
    }
    for leftover in &summary.leftovers {
        let safe: String = sanitize_external(leftover);
        lines.push(Line::plain(&format!("  {safe}")));
    }
    if let Some(copy) = &summary.restart_copy {
        let safe: String = sanitize_external(copy);
        lines.push(Line::plain(
            "  A copy of the wfwc program stays until the PC next starts, then Windows deletes it:",
        ));
        lines.push(Line::new(Vec::from([
            Span::plain("  "),
            Span::unbreakable(&safe),
        ])));
    }
    return Screen::new(lines, None);
}

/// What:
///     `uninstall_pending_screen` tells a person that an earlier removal did not finish.
/// Why:
///     Every other command stops while an unfinished removal is marked,
///     so nothing says wfwc is whole before it finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallPendingScreen(): Screen
/// ```
pub fn uninstall_pending_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([
        Line::plain("  Removing wfwc did not finish."),
        Line::plain("  Run wfwc uninstall to finish it."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `uninstall_failed_screen` says removal failed and gives the reason and the next step.
/// Why:
///     A failure leaves the marker in place so the person can run the same command again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallFailedScreen(detail: string): Screen
/// ```
pub fn uninstall_failed_screen(detail: &str) -> Screen {
    let safe: String = sanitize_external(detail);
    let lines: Vec<Line> = Vec::from([
        Line::new(Vec::from([
            Span::plain("  "),
            Span::styled("Removing wfwc did not finish.", Emphasis::Warning),
        ])),
        Line::plain(&format!("  {safe}")),
        Line::plain("  Run wfwc uninstall again to finish it."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `uninstall_extra_lines` adds the reading of a plain confirmation screen without its question.
/// Why:
///     Output that is not a terminal prints the same words and asks nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstallExtraLines(screen: Screen): Screen
/// ```
pub fn uninstall_lines_only(screen: &Screen) -> Screen {
    return Screen::new(screen.lines.clone(), None);
}

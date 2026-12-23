//! What:
//!     The shared sentences about ending decisions and the helper that indents effect lines.
//! Why:
//!     The question,
//!     confirmation and done screen say how many ending decisions go and how they are counted,
//!     in one place within the file budget.

/// What:
///     `crate::screen::layout::Line` is one screen line the effect helper indents and adds.
/// Why:
///     Effect sentences arrive as text and become the same indented lines as every other reminder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::text::format_plural` speaks a count as one or many.
/// Why:
///     Ending sentences must say "decision" or "decisions" for the count they name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural } from './text.ts';
/// ```
use crate::screen::text::format_plural;

/// What:
///     `ending_sentence` states that answers which end by themselves always go,
///     in the right number.
/// Why:
///     The question has just said how many decisions there are,
///     and a person must not think that all of them can be kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingSentence(count: number): string
/// ```
pub(super) fn ending_sentence(count: usize) -> String {
    if count == 1 {
        return "  1 of them ends by itself. It goes in any case, because without wfwc nothing ends it."
            .to_string();
    }
    return format!(
        "  {count} of them end by themselves. They go in any case, because without wfwc nothing ends them."
    );
}

/// What:
///     `more_ending_sentence` names the decisions that go although the person keeps the others.
/// Why:
///     The confirmation has just said how many stay,
///     so these are counted apart from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moreEndingSentence(count: number): string
/// ```
pub(super) fn more_ending_sentence(count: usize) -> String {
    if count == 1 {
        return "  1 more ends by itself and goes in any case, because without wfwc nothing ends it."
            .to_string();
    }
    return format!(
        "  {count} more end by themselves and go in any case, because without wfwc nothing ends them."
    );
}

/// What:
///     `only_ending_sentence` says that every decision goes together with wfwc,
///     in the right number.
/// Why:
///     The question and the confirmation both say it when no decision can be kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyEndingSentence(count: number): string
/// ```
pub(super) fn only_ending_sentence(count: usize) -> String {
    if count == 1 {
        return "  Your 1 decision in Windows Firewall ends by itself and goes together with wfwc, because without wfwc nothing ends it."
            .to_string();
    }
    return format!(
        "  Your {count} decisions in Windows Firewall end by themselves and go together with wfwc, because without wfwc nothing ends them."
    );
}

/// What:
///     `ending_removed_sentence` states how many ending answers removal deleted in the right number.
/// Why:
///     The done screen names them as removed before they ended,
///     singular or plural.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingRemovedSentence(count: number, too: boolean): string
/// ```
pub(super) fn ending_removed_sentence(
    count: usize,
    too: bool,
) -> String {
    let noun: String = if count == 1 {
        "1 decision that would have ended by itself".to_string()
    } else {
        format_plural(
            count,
            "decision that would have ended by itself",
            "decisions that would have ended by themselves",
        )
    };
    let verb: &str = if count == 1 {
        "was removed"
    } else {
        "were removed"
    };
    let pronoun: &str = if count == 1 { "it" } else { "them" };
    let too_word: &str = if too { " too" } else { "" };
    return format!("  Your {noun} {verb}{too_word}, because without wfwc nothing ends {pronoun}.");
}

/// What:
///     `push_effect_lines` adds each effect sentence as an indented screen line.
/// Why:
///     Every removal screen shows effect sentences the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushEffectLines(lines: Line[], effects: string[]): void
/// ```
pub(super) fn push_effect_lines(
    lines: &mut Vec<Line>,
    effects: &[String],
) {
    for effect in effects {
        // `format!` adds the two spaces that align every reminder line.
        lines.push(Line::plain(&format!("  {effect}")));
    }
}

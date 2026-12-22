//! What:
//!     The question at the end of a screen:
//!     its prompt line,
//!     every answer it takes,
//!     and what each answer means.
//! Why:
//!     The later command loop reads a typed answer and acts on its meaning,
//!     so it needs no prompt words or answer spelling of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type AnswerMeaning =
//!   | 'leave' | 'confirm' | 'delete' | 'change' | { kind: 'choose'; index: number };
//! export class Question { prompt: Line; answers: AnswerOption[]; }
//! ```

/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }` build the prompt line
///     with its heading weight before colour is applied.
/// Why:
///     A question prompt is the last line of a screen and keeps the same span layout as every other line.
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
///     `AnswerMeaning` is what one typed answer does.
///     Its sibling is the typed text itself,
///     which the command loop would have to interpret in every command.
/// Why:
///     `confirm` changes,
///     `leave` never changes anything,
///     `choose` picks a list line,
///     and `delete` or `change` picks what to do with one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerMeaning =
///   | { kind: 'leave' }
///   | { kind: 'confirm' }
///   | { kind: 'choose'; index: number }
///   | { kind: 'delete' }
///   | { kind: 'change' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnswerMeaning {
    /// Leave without changing anything;
    /// Enter alone always means this.
    Leave,
    /// Do the change the screen asked about,
    /// typed as `y`.
    Confirm,
    /// Pick one numbered line from a list.
    Choose {
        /// The one-based line number the person chose.
        index: usize,
    },
    /// Delete the chosen rule.
    Delete,
    /// Change the chosen rule.
    Change,
}

/// What:
///     `AnswerOption` pairs one typed answer with the meaning it has.
/// Why:
///     A question owns both its accepted spelling and its result,
///     so the command loop only matches meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerOption = { input: string; meaning: AnswerMeaning };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnswerOption {
    /// The typed text that selects this meaning;
    /// empty text is Enter alone.
    pub input: String,
    /// What the typed text means.
    pub meaning: AnswerMeaning,
}

/// What:
///     `Question` is the prompt at the end of a screen and every answer it takes.
/// Why:
///     Enter alone is listed as `Leave` in every question,
///     and the command loop asks `interpret` rather than spelling `y`,
///     `d`,
///     `c` or numbers itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Question {
///   constructor(readonly prompt: Line, readonly answers: AnswerOption[]) {}
///   interpret(typed: string): AnswerMeaning | undefined;
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Question {
    /// The line printed last,
    /// ending with a space where the person types.
    pub prompt: Line,
    /// Every accepted answer and its meaning,
    /// including the empty answer for Enter.
    pub answers: Vec<AnswerOption>,
}

/// Building and interpreting screen questions.
impl Question {
    /// What:
    ///     `Question::new` builds a question from its prompt line and answer list.
    /// Why:
    ///     The named question constructors below share one record and one interpretation rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(prompt: Line, answers: AnswerOption[]): Question
    /// ```
    pub(crate) fn new(
        prompt: Line,
        answers: Vec<AnswerOption>,
    ) -> Self {
        return Self {
            prompt,
            answers,
        };
    }

    /// What:
    ///     `Question::interpret` turns the typed text into the meaning this question gives it.
    ///     `Option<AnswerMeaning>` is either a meaning or `None` for text this question does not take.
    ///     Its sibling is a panic or a guessed meaning,
    ///     which would hide a typo or change something by mistake.
    /// Why:
    ///     The command loop only reads meanings,
    ///     and Enter alone always resolves to `Leave`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// interpret(typed: string): AnswerMeaning | undefined
    /// ```
    pub fn interpret(
        &self,
        typed: &str,
    ) -> Option<AnswerMeaning> {
        // `trim()` ignores spaces around an answer, so an empty answer means Enter alone.
        let trimmed: &str = typed.trim();
        for option in &self.answers {
            if option.input.is_empty() {
                if trimmed.is_empty() {
                    // `Some(...)` wraps the meaning when the empty answer leaves.
                    return Some(option.meaning);
                }
                continue;
            }
            if option.input == trimmed || option.input.eq_ignore_ascii_case(trimmed) {
                return Some(option.meaning);
            }
        }
        return None;
    }
}

/// What:
///     `prompt_span` builds the bold prompt line with its leading spaces and trailing space intact.
/// Why:
///     Every question prompt uses the same weight,
///     and plain rendering keeps the exact words and spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptSpan(text: string): Line
/// ```
fn prompt_line(text: &str) -> Line {
    let span: Span = Span::styled(text, Emphasis::Heading);
    let spans: Vec<Span> = Vec::from([span]);
    return Line::new(spans);
}

/// What:
///     `answer_option` builds one answer and its meaning without repeating the record shape.
/// Why:
///     Every question lists one typed spelling beside its meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOption(input: string, meaning: AnswerMeaning): AnswerOption
/// ```
fn answer_option(
    input: &str,
    meaning: AnswerMeaning,
) -> AnswerOption {
    // `input.to_string()` copies the borrowed spelling into the owned field, which outlives this call.
    return AnswerOption {
        input: input.to_string(),
        meaning,
    };
}

/// What:
///     `confirmation_question` asks `Type y` to change something and says Enter leaves it.
/// Why:
///     Every change confirmation uses this exact wording,
///     which the accepted screens show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmationQuestion(): Question
/// ```
pub(crate) fn confirmation_question() -> Question {
    let answers: Vec<AnswerOption> = Vec::from([
        answer_option("y", AnswerMeaning::Confirm),
        answer_option("", AnswerMeaning::Leave),
    ]);
    return Question::new(
        prompt_line("  Type y to do it, or press Enter to leave it: "),
        answers,
    );
}

/// What:
///     `confirmation_anyway_question` asks `Type y to do it anyway` for a risky change such as allowing `svchost.exe`.
/// Why:
///     The extra word `anyway` warns that the change covers more than one service,
///     while the answers stay the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmationAnywayQuestion(): Question
/// ```
pub(crate) fn confirmation_anyway_question() -> Question {
    let answers: Vec<AnswerOption> = Vec::from([
        answer_option("y", AnswerMeaning::Confirm),
        answer_option("", AnswerMeaning::Leave),
    ]);
    return Question::new(
        prompt_line("  Type y to do it anyway, or press Enter to leave it: "),
        answers,
    );
}

/// What:
///     `program_choice_question` asks for a line number from a program choice list.
/// Why:
///     Several matching programs are picked by number,
///     and Enter leaves without picking one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programChoiceQuestion(count: number): Question
/// ```
pub(crate) fn program_choice_question(count: usize) -> Question {
    let mut answers: Vec<AnswerOption> = Vec::new();
    for line_number in 1..=count {
        // `line_number.to_string()` owns the number spelling the person types.
        let input: String = line_number.to_string();
        answers.push(answer_option(
            &input,
            AnswerMeaning::Choose {
                index: line_number,
            },
        ));
    }
    answers.push(answer_option("", AnswerMeaning::Leave));
    return Question::new(
        prompt_line("  Type a number, or press Enter to leave: "),
        answers,
    );
}

/// What:
///     `rule_choice_question` asks for a line number from the person's rule list to change or delete one.
/// Why:
///     `wfwc rules` lists the person's rules by number and Enter leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceQuestion(count: number): Question
/// ```
pub(crate) fn rule_choice_question(count: usize) -> Question {
    let mut answers: Vec<AnswerOption> = Vec::new();
    for line_number in 1..=count {
        let input: String = line_number.to_string();
        answers.push(answer_option(
            &input,
            AnswerMeaning::Choose {
                index: line_number,
            },
        ));
    }
    answers.push(answer_option("", AnswerMeaning::Leave));
    return Question::new(
        prompt_line("  Type a number to change or delete one, or press Enter to leave: "),
        answers,
    );
}

/// What:
///     `rule_action_question` asks whether to delete or change the chosen rule.
/// Why:
///     After a rule is picked,
///     `d` means delete and `c` means change,
///     the same in every rule situation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleActionQuestion(): Question
/// ```
pub(crate) fn rule_action_question() -> Question {
    let answers: Vec<AnswerOption> = Vec::from([
        answer_option("d", AnswerMeaning::Delete),
        answer_option("c", AnswerMeaning::Change),
        answer_option("", AnswerMeaning::Leave),
    ]);
    return Question::new(
        prompt_line("  Type d to delete it, c to change it, or press Enter to leave: "),
        answers,
    );
}

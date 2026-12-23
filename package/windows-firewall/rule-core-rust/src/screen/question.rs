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
//!   | 'leave' | 'confirm' | 'delete' | 'change' | { kind: 'choose'; index: number }
//!   | { kind: 'new_port'; port: number };
//! export class Question { prompt: Line; answers: AnswerOption[]; freeAnswer?: 'port'; }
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
///     `crate::screen::text::{ HIGHEST_PORT, LOWEST_PORT }` are the ends of the Windows port range.
/// Why:
///     A typed port answer is accepted only inside the same range the not-a-port screen names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HIGHEST_PORT, LOWEST_PORT } from './text.ts';
/// ```
use crate::screen::text::{
    HIGHEST_PORT,
    LOWEST_PORT,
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
///   | { kind: 'change' }
///   | { kind: 'new_port'; port: number };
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
    /// Use the typed port number for the change.
    NewPort {
        /// The valid port number the person typed.
        port: u16,
    },
}

/// What:
///     `FreeAnswer` says which typed value a question accepts besides its listed answers.
///     Its sibling is a numbered choice,
///     which can list every answer as one string.
/// Why:
///     A new port is any number in a range,
///     so the question records the range kind and parses the typed value into its meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FreeAnswer = 'port';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FreeAnswer {
    /// Any port number from `LOWEST_PORT` through `HIGHEST_PORT`.
    Port,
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
///   constructor(readonly prompt: Line, readonly answers: AnswerOption[],
///     readonly freeAnswer?: FreeAnswer) {}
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
    /// A typed value kind accepted besides the listed answers,
    /// such as a new port number.
    pub free_answer: Option<FreeAnswer>,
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
            free_answer: None,
        };
    }

    /// What:
    ///     `Question::new_with_free_answer` builds a question that also accepts one typed value kind.
    /// Why:
    ///     The new-port question accepts any valid port rather than a listed string.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static newWithFreeAnswer(prompt: Line, answers: AnswerOption[], free: FreeAnswer): Question
    /// ```
    pub(crate) fn new_with_free_answer(
        prompt: Line,
        answers: Vec<AnswerOption>,
        free_answer: FreeAnswer,
    ) -> Self {
        return Self {
            prompt,
            answers,
            free_answer: Some(free_answer),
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
        // `Option<FreeAnswer>` is either one free typed kind or nothing.
        let free: Option<FreeAnswer> = self.free_answer;
        if let Some(kind) = free {
            // `match` handles each free answer kind exhaustively.
            match kind {
                FreeAnswer::Port => {
                    if trimmed.is_empty() {
                        return None;
                    }
                    // What: `trimmed.parse::<u16>()` returns a `Result`:
                    // the parsed port on success or a parse error on failure.
                    // Its sibling `Option` has no error value to report,
                    // and `u16` is the width of a Windows port.
                    // Why: only a typed whole number in the port range means a port.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const port = Number(trimmed);
                    // if (!Number.isInteger(port) || port < 1 || port > 65535) return undefined;
                    // return { kind: 'new_port', port };
                    // ```
                    let parsed: Result<u16, _> = trimmed.parse::<u16>();
                    let port_number: u16 = match parsed {
                        Ok(value) => value,
                        Err(_) => return None,
                    };
                    if !(LOWEST_PORT..=HIGHEST_PORT).contains(&port_number) {
                        return None;
                    }
                    return Some(AnswerMeaning::NewPort {
                        port: port_number,
                    });
                }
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
    return number_choice_question(count);
}

/// What:
///     `numbered_question` builds a numbered choice question with the given prompt.
/// Why:
///     Program choices and change options share one answer list and only differ in their prompt words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberedQuestion(prompt: string, count: number): Question
/// ```
fn numbered_question(
    prompt: &str,
    count: usize,
) -> Question {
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
    return Question::new(prompt_line(prompt), answers);
}

/// What:
///     `number_choice_question` asks for a number from any numbered list of choices.
/// Why:
///     Program choices and the change-rule screens pick a list line the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberChoiceQuestion(count: number): Question
/// ```
pub(crate) fn number_choice_question(count: usize) -> Question {
    return numbered_question("  Type a number, or press Enter to leave: ", count);
}

/// What:
///     `takeover_question` asks once whether to take the older version's place or go on with it.
/// Why:
///     The older-version offer uses the same yes or Enter answers with words that say what is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverQuestion(halfDone: boolean): Question
/// ```
pub(crate) fn takeover_question(half_done: bool) -> Question {
    let prompt: &str = if half_done {
        "  Type y to go on now, or press Enter for no: "
    } else {
        "  Type y to take its place now, or press Enter for no: "
    };
    let answers: Vec<AnswerOption> = Vec::from([
        answer_option("y", AnswerMeaning::Confirm),
        answer_option("", AnswerMeaning::Leave),
    ]);
    // `Question::new` wraps the prompt line and answers into one question value.
    return Question::new(prompt_line(prompt), answers);
}

/// What:
///     `takeover_put_back_question` asks once whether to finish putting the older version back.
/// Why:
///     The put-back screen uses the same yes or Enter answers with words that say what is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverPutBackQuestion(): Question
/// ```
pub(crate) fn takeover_put_back_question() -> Question {
    let answers: Vec<AnswerOption> = Vec::from([
        answer_option("y", AnswerMeaning::Confirm),
        answer_option("", AnswerMeaning::Leave),
    ]);
    // `Question::new` wraps the prompt line and answers into one question value.
    return Question::new(
        prompt_line("  Type y to finish putting the older version back, or press Enter for no: "),
        answers,
    );
}

/// What:
///     `port_question` asks for a new port number or Enter to leave.
/// Why:
///     Changing a rule's port takes any port number in the Windows range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portQuestion(): Question
/// ```
pub(crate) fn port_question() -> Question {
    let answers: Vec<AnswerOption> = Vec::from([answer_option("", AnswerMeaning::Leave)]);
    return Question::new_with_free_answer(
        prompt_line("  Type the new port, or press Enter to leave: "),
        answers,
        FreeAnswer::Port,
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
    return numbered_question(
        "  Type a number to change or delete one, or press Enter to leave: ",
        count,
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

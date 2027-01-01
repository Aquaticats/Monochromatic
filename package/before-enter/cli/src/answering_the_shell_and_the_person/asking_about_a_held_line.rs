//! What:
//! Asks the person about a line that a rule holds and words the decision for the hook.
//! Why:
//! The question shows only what was typed just now,
//! and the hook gets the whole command again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function askAbout(line: string, offers: Offer[], messages: string[], floor: number, cursor: number | undefined, shell: Shell): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// What the terminal has to be told depends on the shell that uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// One line that a person can choose to run,
/// with the rules behind it.
/// Why:
/// Each line the rules lead to is one the person can choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Offer } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Offer;

/// What:
/// What the shell should do:
/// run,
/// edit or drop.
/// Why:
/// Each decision of the person is one of these for the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerWord } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::AnswerWord;

/// What:
/// Builds the whole answer for the hook.
/// Why:
/// What the person decided has to reach the hook in its layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerText } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::answer_text;

/// What:
/// Writes the answer to standard output.
/// Why:
/// The hook has to know that a question is open,
/// even if no answer ever follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { print_answer } from './answer_for_the_hook.ts';
/// ```
use crate::answering_the_shell_and_the_person::answer_for_the_hook::print_answer;

/// What:
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// fish tells where its cursor is,
/// and the question is drawn below the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CursorInText } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::{
    ClearedLine,
    CursorInText,
};

/// What:
/// Everything the question shows:
/// the messages and the lines to choose from.
/// Why:
/// The answer is a place among its lines,
/// so it is needed again after asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::Question;

/// What:
/// Makes the question from the changed lines and the typed one.
/// Why:
/// The lines the rules lead to become choices with numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionAbout } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::question_about;

/// What:
/// What the person wants:
/// run a line,
/// edit it or drop it.
/// Why:
/// Running,
/// editing and dropping are told apart for the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision } from './asking_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_on_the_terminal::Decision;

/// What:
/// The terminal while a question is on it.
/// Why:
/// It has to be put back before the hook goes on,
/// which happens at the end of this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Terminal } from './asking_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_on_the_terminal::Terminal;

/// What:
/// Asks on the terminal and waits for the answer.
/// Why:
/// A held line runs only when the person says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ask } from './asking_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_on_the_terminal::ask;

/// What:
/// Opens the terminal and makes it hand over each key at once.
/// Why:
/// Without a terminal nobody can be asked,
/// and that has to be known before the hook hears of a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openTerminal } from './asking_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_on_the_terminal::open_terminal;

/// What:
/// Asks which line to run and gives the answer for the hook.
/// Why:
/// The earlier lines of an unfinished command are with the shell already,
/// so the question leaves them out and the answer has them again.
/// It fails only when there is no terminal to ask on.
pub fn ask_about(
    line: &str,
    offers: &[Offer],
    messages: &[String],
    floor: usize,
    cursor: Option<usize>,
    prompt: Option<&str>,
    shell: Shell,
) -> Result<String, String> {
    // What:
    // `split_at` gives the text before and after a byte.
    // Why:
    // Only what is behind that place was typed just now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [earlier, typed] = [line.slice(0, floor), line.slice(floor)];
    // ```
    let (earlier, typed): (&str, &str) = line.split_at(floor);
    let changed: Vec<(String, Vec<String>)> = offers
        .iter()
        .map(|offer| {
            let names: Vec<String> = offer
                .rules
                .iter()
                .map(|rule| return rule.name.clone())
                .collect();
            return (offer.line[floor..].to_string(), names);
        })
        .collect();
    let question: Question = question_about(messages.to_vec(), changed, typed);
    let text_at_prompt: Option<CursorInText> = cursor.map(|place| {
        return CursorInText {
            text: typed.to_string(),
            cursor: place,
        };
    });
    let cleared: Option<ClearedLine> = prompt.map(|text| {
        return ClearedLine {
            prompt: text.to_string(),
            text: typed.to_string(),
        };
    });
    let mut terminal: Terminal = open_terminal()?;
    // The hook reads this only when no answer follows:
    // then the program was ended while it asked,
    // and nobody has agreed to anything.
    print_answer("ask\n")?;
    // Only a line that runs leaves something to say:
    // an edited one is checked again,
    // and a dropped one did nothing.
    let (word, text, told): (AnswerWord, &str, Vec<String>) =
        match ask(&mut terminal, &question, text_at_prompt.as_ref(), cleared.as_ref(), shell) {
            Ok(Decision::Run(place)) => (
                AnswerWord::Run,
                &question.choices[place].line,
                told_afterwards(offers, place),
            ),
            Ok(Decision::Edit(place)) => {
                (AnswerWord::Edit, &question.choices[place].line, Vec::new())
            }
            Ok(Decision::Drop) => (AnswerWord::Drop, "", Vec::new()),
            // The question was open and has no answer,
            // so the line goes back to the prompt and does not run.
            Err(problem) => {
                let failure: String = format!("before-enter: {problem}");
                return Ok(answer_text(AnswerWord::Edit, &[failure], line));
            }
        };
    return Ok(answer_text(word, &told, &format!("{earlier}{text}")));
}

/// What:
/// The messages that the rules behind a chosen line have for when the question is gone.
/// `place` counts the choices of the question.
/// Why:
/// The question takes its messages with it,
/// and what a person needs after the command has run has to stay on the screen.
fn told_afterwards(
    offers: &[Offer],
    place: usize,
) -> Vec<String> {
    // What:
    // `get` gives `None` instead of ending the program when the place is behind the list,
    // and `into_iter` makes a list of one or none out of that.
    // `filter_map` keeps the texts and drops every `None`.
    // Why:
    // The line as it was typed is the last choice and no offer,
    // and no rule has anything to say about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (offers[place]?.rules ?? []).flatMap((rule) => rule.afterwards ?? []);
    // ```
    return offers
        .get(place)
        .into_iter()
        .flat_map(|offer| return &offer.rules)
        .filter_map(|rule| return rule.afterwards.clone())
        .collect();
}

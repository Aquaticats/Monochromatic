//! What:
//!     Printing screens and asking their questions through the environment.
//! Why:
//!     Rendering,
//!     asking and the non-terminal `--yes` rule live in one place so no command repeats them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function showScreen(env: Environment, screen: Screen): void
//! export function askQuestion(env: Environment, screen: Screen): AnswerMeaning
//! export function confirmScreen(env: Environment, screen: Screen, yes: boolean): boolean
//! ```

/// What:
///     `crate::environment::Environment` is the terminal and machine every command works through.
/// Why:
///     These helpers write text and read answers only through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, RenderOptions, Screen, nothing_changed_screen, yes_required_screen }`
///     are the screen values and answer meanings every command uses.
/// Why:
///     Commands print these screens and read their answers without spilling words of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, RenderOptions, Screen, nothingChangedScreen, yesRequiredScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    RenderOptions,
    Screen,
    nothing_changed_screen,
    yes_required_screen,
};

/// What:
///     `render_options` reads the terminal width and colour from the environment.
/// Why:
///     Every screen is laid out for the person's actual window and terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderOptions(env: Environment): RenderOptions { return RenderOptions.new(env.width(), env.color()); }
/// ```
fn render_options(env: &dyn Environment) -> RenderOptions {
    let color: bool = env.color() && env.is_terminal();
    return RenderOptions::new(env.width(), color).with_path_breaks(env.is_terminal());
}

/// What:
///     `show_screen` renders one screen and writes it to the person's output.
/// Why:
///     Every command answer goes through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showScreen(env: Environment, screen: Screen): void { env.writeText(screen.render(renderOptions(env))); }
/// ```
pub fn show_screen(
    env: &mut dyn Environment,
    screen: &Screen,
) {
    let options: RenderOptions = render_options(env);
    let mut text: String = screen.render(options);
    if screen.question.is_some() && env.is_terminal() && text.ends_with('\n') {
        text.pop();
    }
    env.write_text(text.as_str());
}

/// What:
///     `show_question_prompt` writes only a screen's question line again after an answer was not understood.
/// Why:
///     The person sees what answers the question accepts without repeating the whole list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showQuestionPrompt(env: Environment, screen: Screen): void
/// ```
fn show_question_prompt(
    env: &mut dyn Environment,
    screen: &Screen,
) {
    let question = match screen.question.as_ref() {
        Some(value) => value,
        None => return,
    };
    let mut prompt_only: Screen = Screen::new(Vec::new(), None);
    prompt_only.question = Some(question.clone());
    show_screen(env, &prompt_only);
}

/// What:
///     `ask_question` shows a screen and reads answers until the question understands one.
/// Why:
///     Enter alone is always `Leave`,
///     a mistyped answer asks again,
///     and end of input leaves without changing anything.
///     Without a terminal nothing is asked:
///     with `wfwc rules > list.txt` the question would go into the file
///     while the program waits for an answer nobody knows it wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askQuestion(env: Environment, screen: Screen): AnswerMeaning {
///   if (!env.isTerminal()) { showScreen(env, new Screen(screen.lines)); return 'leave'; }
///   showScreen(env, screen);
///   while (true) { const typed = env.readAnswer(); if (typed === undefined) return 'leave';
///     const meaning = screen.question?.interpret(typed); if (meaning) return meaning;
///     showQuestionPrompt(env, screen); }
/// }
/// ```
pub fn ask_question(
    env: &mut dyn Environment,
    screen: &Screen,
) -> AnswerMeaning {
    if !env.is_terminal() {
        let lines_only: Screen = Screen::new(screen.lines.clone(), None);
        show_screen(env, &lines_only);
        return AnswerMeaning::Leave;
    }
    show_screen(env, screen);
    let question = match screen.question.as_ref() {
        Some(value) => value,
        None => return AnswerMeaning::Leave,
    };
    loop {
        let typed: Option<String> = env.read_answer();
        let Some(answer) = typed else {
            return AnswerMeaning::Leave;
        };
        let meaning: Option<AnswerMeaning> = question.interpret(answer.as_str());
        if let Some(found) = meaning {
            return found;
        }
        show_question_prompt(env, screen);
    }
}

/// What:
///     `confirm_screen` handles the one confirmation rule:
///     `y` confirms,
///     Enter leaves,
///     and without a terminal `--yes` is required.
/// Why:
///     Enter alone never changes anything,
///     and scripts never answer a question they cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmScreen(env: Environment, screen: Screen, yes: boolean): boolean {
///   if (!env.isTerminal()) {
///     if (!yes) { showScreen(env, yesRequiredScreen()); return false; }
///     showScreen(env, { lines: screen.lines, question: undefined });
///     return true;
///   }
///   const meaning = askQuestion(env, screen);
///   if (meaning === 'confirm') return true;
///   showScreen(env, nothingChangedScreen());
///   return false;
/// }
/// ```
pub fn confirm_screen(
    env: &mut dyn Environment,
    screen: &Screen,
    yes: bool,
) -> bool {
    if !env.is_terminal() {
        if !yes {
            let required: Screen = yes_required_screen();
            show_screen(env, &required);
            return false;
        }
        let lines_only: Screen = Screen::new(screen.lines.clone(), None);
        show_screen(env, &lines_only);
        return true;
    }
    let meaning: AnswerMeaning = ask_question(env, screen);
    if meaning == AnswerMeaning::Confirm {
        return true;
    }
    let left: Screen = nothing_changed_screen();
    show_screen(env, &left);
    return false;
}

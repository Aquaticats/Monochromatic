//! Controls for questions and their answer meanings.

/// What:
///     `super::fixture_support::program_match` builds one matched program value
///     for the question controls.
/// Why:
///     The program-choices question control needs a listed program to ask about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programMatch } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `Question`,
///     `AnswerMeaning`,
///     `Screen`,
///     `OpenPortRequest` and `WaitingProgram` values and the question builders under control.
/// Why:
///     The controls call `open_port_confirmation_screen`,
///     `program_choices_screen` and `rule_action_screen` through the same module a command uses,
///     then read each question's answer meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Each question lists its answers and gives Enter alone the leave meaning.
#[test]
fn questions_carry_answers_and_enter_never_changes() {
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Nothing,
        blocking_rule: None,
        blocked_program_rule: None,
        other_rule_letting_visitors_in: None,
        this_network: crate::screen::ThisNetwork::Home,
    };
    let confirmation: Screen = open_port_confirmation_screen(&request);
    let question: &Question = confirmation.question.as_ref().expect("confirmation asks");
    assert_eq!(question.interpret("y"), Some(AnswerMeaning::Confirm));
    assert_eq!(question.interpret("Y"), Some(AnswerMeaning::Confirm));
    assert_eq!(question.interpret(""), Some(AnswerMeaning::Leave));
    assert_eq!(question.interpret("n"), None);

    let rule_action: Screen = rule_action_screen();
    let action_question: &Question = rule_action.question.as_ref().expect("action asks");
    assert_eq!(action_question.interpret("d"), Some(AnswerMeaning::Delete));
    assert_eq!(action_question.interpret("c"), Some(AnswerMeaning::Change));
    assert_eq!(action_question.interpret(""), Some(AnswerMeaning::Leave));

    let cargo: ProgramMatch = program_match(r"C:\Games\cargo.exe", None, None, 1, false);
    let choices: Vec<ProgramMatch> = vec![cargo];
    let choice_screen: Screen = program_choices_screen("cargo", &choices);
    let choice_question: &Question = choice_screen.question.as_ref().expect("choices ask");
    assert_eq!(
        choice_question.interpret("1"),
        Some(AnswerMeaning::Choose {
            index: 1,
        })
    );
    assert_eq!(choice_question.interpret(""), Some(AnswerMeaning::Leave));
}

/// The new-port question accepts only whole ports in the Windows range and Enter leaves.
#[test]
fn port_question_takes_valid_ports_and_enter_never_changes() {
    let port_screen: Screen = change_port_screen();
    let question: &Question = port_screen
        .question
        .as_ref()
        .expect("the port question asks");
    assert_eq!(
        question.interpret("445"),
        Some(AnswerMeaning::NewPort {
            port: 445,
        })
    );
    assert_eq!(
        question.interpret(" 65535 "),
        Some(AnswerMeaning::NewPort {
            port: 65535,
        })
    );
    assert_eq!(question.interpret("0"), None);
    assert_eq!(question.interpret("65536"), None);
    assert_eq!(question.interpret("abc"), None);
    assert_eq!(question.interpret(""), Some(AnswerMeaning::Leave));
}

/// The change-duration and change-audience questions take their listed line numbers.
#[test]
fn change_choice_questions_take_their_listed_numbers() {
    let expiry: Screen = change_expiry_screen();
    let expiry_question: &Question = expiry.question.as_ref().expect("duration choice asks");
    assert_eq!(
        expiry_question.interpret("5"),
        Some(AnswerMeaning::Choose {
            index: 5,
        })
    );
    assert_eq!(expiry_question.interpret("6"), None);
    assert_eq!(expiry_question.interpret(""), Some(AnswerMeaning::Leave));
    let audience: Screen = change_audience_screen();
    let audience_question: &Question = audience.question.as_ref().expect("audience choice asks");
    assert_eq!(
        audience_question.interpret("3"),
        Some(AnswerMeaning::Choose {
            index: 3,
        })
    );
    assert_eq!(audience_question.interpret("4"), None);
    assert_eq!(audience_question.interpret(""), Some(AnswerMeaning::Leave));
}

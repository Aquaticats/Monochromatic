//! Controls for the hidden permission-confirmation entry.

/// Import what `confirm_question.rs` defines.
/// What:
///     `super::*` brings `hidden_confirm_question_number` and the word it looks for.
/// Why:
///     The tests give it the words the service starts `wfwc.exe` with,
///     and words it has to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as confirmQuestion from './confirm_question';
/// ```
use super::*;

/// The hidden word takes one whole number and refuses anything else.
#[test]
fn hidden_confirm_question_takes_exactly_one_whole_number() {
    let good: Vec<String> = Vec::from([
        "wfwc".to_string(),
        CONFIRM_POPUP_QUESTION_FLAG.to_string(),
        "7".to_string(),
    ]);
    assert_eq!(hidden_confirm_question_number(good.as_slice()), Some(Ok(7)));
    let ordinary: Vec<String> = Vec::from(["wfwc".to_string(), "doctor".to_string()]);
    assert_eq!(hidden_confirm_question_number(ordinary.as_slice()), None);
    let missing: Vec<String> =
        Vec::from(["wfwc".to_string(), CONFIRM_POPUP_QUESTION_FLAG.to_string()]);
    assert_eq!(
        hidden_confirm_question_number(missing.as_slice()),
        Some(Err(()))
    );
    let bad: Vec<String> = Vec::from([
        "wfwc".to_string(),
        CONFIRM_POPUP_QUESTION_FLAG.to_string(),
        "seven".to_string(),
    ]);
    assert_eq!(
        hidden_confirm_question_number(bad.as_slice()),
        Some(Err(()))
    );
    let extra: Vec<String> = Vec::from([
        "wfwc".to_string(),
        CONFIRM_POPUP_QUESTION_FLAG.to_string(),
        "7".to_string(),
        "more".to_string(),
    ]);
    assert_eq!(
        hidden_confirm_question_number(extra.as_slice()),
        Some(Err(()))
    );
}

/// Only an applied answer exits zero and every other service answer exits three.
#[test]
fn confirm_question_exit_codes_follow_the_service_answer() {
    let applied: ChangeAnswer = ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    };
    assert_eq!(
        confirm_question_reply_exit(&applied),
        PERMISSION_EXIT_ANSWERED as i32
    );
    let refused: ChangeAnswer = ChangeAnswer::Refused {
        reason: "ended".to_string(),
    };
    assert_eq!(
        confirm_question_reply_exit(&refused),
        PERMISSION_EXIT_FAILED as i32
    );
    assert_eq!(
        confirm_question_child_exit(PERMISSION_EXIT_ANSWERED),
        PERMISSION_EXIT_ANSWERED as i32
    );
    assert_eq!(
        confirm_question_child_exit(PERMISSION_EXIT_DECLINED),
        PERMISSION_EXIT_DECLINED as i32
    );
    assert_eq!(
        confirm_question_child_exit(9),
        PERMISSION_EXIT_FAILED as i32
    );
}

/// The hidden word appears in no help page.
#[test]
fn hidden_confirm_question_stays_out_of_help() {
    // What:     `crate::cli::{ ParsedLine, parse_words }` parse a word list without clap's
    //           process exit, returning the parsed line so the test can read its text.
    // Why:      The test checks that neither the top-level help nor a subcommand help
    //           mentions the hidden confirmation word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import { ParsedLine, parseWords } from './cli.ts';
    // ```
    use crate::cli::{
        ParsedLine,
        parse_words,
    };
    let words: Vec<String> = Vec::from(["--help".to_string()]);
    let parsed: ParsedLine = parse_words(words.as_slice(), false);
    let text: String = match parsed {
        ParsedLine::Text {
            text,
            ..
        } => text,
        _ => panic!("help must print text"),
    };
    assert!(!text.contains(CONFIRM_POPUP_QUESTION_FLAG));
    let sub_words: Vec<String> = Vec::from(["undo".to_string(), "--help".to_string()]);
    let sub_parsed: ParsedLine = parse_words(sub_words.as_slice(), false);
    let sub_text: String = match sub_parsed {
        ParsedLine::Text {
            text: sub_output,
            ..
        } => sub_output,
        _ => panic!("subcommand help must print text"),
    };
    assert!(!sub_text.contains(CONFIRM_POPUP_QUESTION_FLAG));
}

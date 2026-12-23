//! What:
//!     Tests of asking a question,
//!     in a terminal and where the output goes to a file or to another program.
//! Why:
//!     `wfwc rules > list.txt` once waited for an answer to a question that stood in the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // `output.test.ts` beside `output.ts`.
//! ```

/// What:
///     `crate::environment::ReadAnswer` is what the service says to a question about its state.
/// Why:
///     The service of the test knows two programs of one name and some decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer } from './environment.ts';
/// ```
use crate::environment::ReadAnswer;
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are a PC that only exists in the test
///     and the call of `wfwc` with some words.
/// Why:
///     The answers waiting in it show whether anything was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, ResolvedWord, Rule, Target, WindowsPath }`
///     are a decision with its parts,
///     and what a typed name was found to mean.
/// Why:
///     The lists that end with a question need something to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, ResolvedWord, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    ResolvedWord,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, DecidedBy, Remaining }` are the decisions
///     as the service sends them.
/// Why:
///     `wfwc rules` lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, DecidedBy, Remaining } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    DecidedBy,
    Remaining,
};

/// A PC with one decision and two programs called `cargo`,
/// where somebody has typed `1` and `y` ahead.
fn environment_with_something_to_choose() -> FakeEnvironment {
    let mut env: FakeEnvironment = FakeEnvironment::new().with_inputs(&["1", "y"]);
    env.service_answers_answer = ReadAnswer::Value(AnswersView {
        answers: vec![AnswerView {
            rule: Rule::new(
                "answer",
                Action::Allow,
                Target::Program {
                    path: WindowsPath::new(r"C:\Games\chess.exe"),
                    signer: None,
                    limit: None,
                },
                Expiry::Forever,
            ),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: DecidedBy::Person,
        }],
        now_unix_seconds: 0,
        current_boot_id: 1,
    });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Choices {
        choices: vec![
            FakeEnvironment::program(r"C:\One\cargo.exe", None, None, 3),
            FakeEnvironment::program(r"C:\Two\cargo.exe", None, None, 0),
        ],
    });
    return env;
}

/// Without a terminal the list is written,
/// no question stands in it and nothing is read.
#[test]
fn without_a_terminal_nothing_is_asked() {
    for (words, shown) in [
        (vec!["rules"], "chess.exe"),
        (vec!["rules", "chess"], "chess.exe"),
        (vec!["allow", "cargo"], "2 programs are called cargo:"),
    ] {
        let mut env: FakeEnvironment = environment_with_something_to_choose();
        env.terminal = false;
        let (_, output) = run_words(&mut env, words.as_slice());
        assert!(output.contains(shown), "{words:?}: {output}");
        assert!(!output.contains("Type a number"), "{words:?}: {output}");
        assert!(!output.contains("press Enter"), "{words:?}: {output}");
        assert_eq!(env.inputs.len(), 2, "{words:?} read an answer");
        assert_eq!(env.change_calls, 0, "{words:?} changed something");
    }
}

/// In a terminal the same words end with a question and read the answer.
#[test]
fn in_a_terminal_the_same_words_ask() {
    for words in [vec!["rules"], vec!["allow", "cargo"]] {
        let mut env: FakeEnvironment = environment_with_something_to_choose();
        let (_, output) = run_words(&mut env, words.as_slice());
        assert!(output.contains("Type a number"), "{words:?}: {output}");
        assert!(env.inputs.len() < 2, "{words:?} read nothing");
    }
}

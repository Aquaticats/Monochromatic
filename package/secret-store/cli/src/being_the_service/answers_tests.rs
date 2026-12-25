//! What:
//! Who gets which answer.
//! Why:
//! A wrong one here gives a real value to a thief.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('answers', () => {});
//! ```

/// What:
/// The types and the function under test.
/// Why:
/// Every test asks one question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerTo, Caller } from './answers.ts';
/// ```
use super::{
    Caller,
    answer_to,
};

/// What:
/// A service with rules and secrets.
/// Why:
/// Every test asks it something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { around, command, PERSON, service } from './a_service_for_tests.ts';
/// ```
use crate::being_the_service::a_service_for_tests::{
    PERSON,
    around,
    command,
    service,
};

/// What:
/// Whether a stand-in counts.
/// Why:
/// One test looks at the stand-ins that a shell gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worth } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::making_stand_ins::stand_ins::Worth;

/// What:
/// Everything that the service holds.
/// Why:
/// The questions go to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// Questions and answers.
/// Why:
/// The tests compare whole answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question, Variable } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
    Variable,
};

/// What:
/// Rules with every kind of secret in them.
/// Why:
/// The questions differ,
/// and the rules can stay the same.
const RULES: &str = r#"{ "secrets": {
    "SENT": { "goesTo": ["a[.]example"], "sentIn": ["authorization"], "alsoCalled": ["OTHER_NAME"] },
    "LIMITED": { "goesTo": ["a[.]example", "b[.]example"], "realValueFor": ["/usr/bin/limited", "/usr/bin/both"], "alsoCalled": ["LIMITED_TOO"] },
    "UNLIMITED": { "realValueWithoutLimitsFor": ["/usr/bin/unlimited", "/usr/bin/both"] },
    "MISSING": { "realValueWithoutLimitsFor": ["/usr/bin/missing"] },
    "ZERO": { "realValueWithoutLimitsFor": ["/usr/bin/zero"] }
} }"#;

/// What:
/// The answer about a program.
/// Why:
/// Most tests ask for one.
fn about(
    held: &Held,
    caller: Caller,
    path: &str,
) -> Answer {
    return answer_to(
        held,
        &around(),
        caller,
        &Question::ForAProgram {
            path: path.to_owned(),
        },
    );
}

/// What:
/// The reason of a refusal.
/// Why:
/// Any other answer ends the test.
fn why(answer: Answer) -> String {
    let Answer::Refused {
        why,
    } = answer
    else {
        panic!("was not refused: {answer:?}");
    };
    return why;
}

/// What:
/// A variable with its value.
/// Why:
/// Expected answers are made of them.
fn variable(
    name: &str,
    value: &str,
) -> Variable {
    return Variable {
        name: name.to_owned(),
        value: value.to_owned(),
    };
}

/// A shell gets a stand-in under every name of a secret that is sent somewhere,
/// and nothing for a secret that only certain programs get.
/// The stand-ins count,
/// and none of them is the real value.
#[test]
fn a_shell_gets_stand_ins_only() {
    let held = service(RULES);
    let Answer::Shell {
        variables,
        go_between,
        for_ssh,
    } = answer_to(&held, &around(), command(), &Question::ForThisShell {})
    else {
        panic!("is not for a shell");
    };
    assert_eq!(go_between, "127.0.0.1:1");
    assert_eq!(for_ssh, None);
    let names: Vec<&str> = variables
        .iter()
        .map(|one| return one.name.as_str())
        .collect();
    assert_eq!(names, ["SENT", "OTHER_NAME"]);
    for one in &variables {
        let found = held.stand_ins.find(&one.value).expect("can look");
        assert_eq!(
            (found[0].name.as_text(), found[0].worth),
            ("SENT", Worth::Counts)
        );
    }
}

/// Any program of the person may ask for stand-ins,
/// because they are worth nothing elsewhere.
#[test]
fn stand_ins_need_no_proof() {
    let caller = Caller {
        group: PERSON,
        ..command()
    };
    assert!(matches!(
        answer_to(
            &service(RULES),
            &around(),
            caller,
            &Question::ForThisShell {}
        ),
        Answer::Shell { .. }
    ));
}

/// Another person on the same computer gets nothing at all.
#[test]
fn another_person_gets_nothing() {
    let held = service(RULES);
    let caller = Caller {
        person: PERSON + 1,
        ..command()
    };
    for question in [
        Question::ForThisShell {},
        Question::Status {},
        Question::ForAProgram {
            path: String::from("/usr/bin/unlimited"),
        },
    ] {
        assert!(why(answer_to(&held, &around(), caller, &question)).contains("somebody else"));
    }
}

/// A program with limits gets its values and the list of its sites.
#[test]
fn a_program_with_limits() {
    assert_eq!(
        about(&service(RULES), command(), "/usr/bin/limited"),
        Answer::RealValuesWithLimits {
            variables: vec![
                variable("LIMITED", "real-limited"),
                variable("LIMITED_TOO", "real-limited")
            ],
            only_to: vec![String::from("a[.]example"), String::from("b[.]example")],
        }
    );
}

/// A program without limits gets its value.
#[test]
fn a_program_without_limits() {
    assert_eq!(
        about(&service(RULES), command(), "/usr/bin/unlimited"),
        Answer::RealValuesWithoutLimits {
            variables: vec![variable("UNLIMITED", "real-unlimited")],
        }
    );
}

/// A program that no rule names keeps its stand-ins.
/// The whole path has to fit.
#[test]
fn other_programs_get_nothing_real() {
    let held = service(RULES);
    for path in [
        "/usr/bin/other",
        "/usr/bin/unlimited2",
        "/tmp/usr/bin/unlimited",
        "unlimited",
        "",
    ] {
        let nothing = Answer::Nothing {
            go_between: String::from("127.0.0.1:1"),
            for_http3: String::from("127.0.0.1:2"),
        };
        assert_eq!(about(&held, command(), path), nothing, "{path}");
    }
}

/// Whoever is not the installed command gets no real value,
/// whatever program it names.
#[test]
fn only_the_command_gets_real_values() {
    let held = service(RULES);
    for path in ["/usr/bin/limited", "/usr/bin/unlimited"] {
        let caller = Caller {
            group: PERSON,
            ..command()
        };
        assert!(
            why(about(&held, caller, path)).contains("only given to the installed secret command")
        );
    }
}

/// A program cannot be limited for one secret and not for another,
/// and the message names both.
#[test]
fn limited_and_not_is_refused() {
    let words = why(about(&service(RULES), command(), "/usr/bin/both"));
    assert!(
        words.contains("LIMITED") && words.contains("UNLIMITED"),
        "{words}"
    );
}

/// A secret that is missing or cannot be a variable stops the program from starting.
#[test]
fn an_unusable_secret_is_told() {
    let held = service(RULES);
    assert_eq!(
        why(about(&held, command(), "/usr/bin/missing")),
        "there is no secret MISSING"
    );
    let words = why(about(&held, command(), "/usr/bin/zero"));
    assert!(
        words.contains("zero byte") && !words.contains("a\0b"),
        "{words}"
    );
}

/// With mistakes in the rules every question is answered with all of them.
#[test]
fn mistakes_are_told_to_everyone_who_asks() {
    let held = service(r#"{ "secrets": { "9": {}, "A": { "sentIn": ["a"] } } }"#);
    for question in [
        Question::ForThisShell {},
        Question::Status {},
        Question::ForAProgram {
            path: String::from("/usr/bin/a"),
        },
    ] {
        let words = why(answer_to(&held, &around(), command(), &question));
        assert!(
            words.contains("secrets.9") && words.contains("secrets.A"),
            "{words}"
        );
    }
}

/// The state names the version and the secrets with stand-ins.
#[test]
fn the_state_is_told() {
    assert_eq!(
        answer_to(&service(RULES), &around(), command(), &Question::Status {}),
        Answer::Status {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            stand_ins: vec![String::from("SENT")],
        }
    );
}

/// A shell learns where SSH programs can ask as soon as one secret is a key for SSH,
/// and gets no variable for it.
#[test]
fn a_shell_learns_where_ssh_can_ask() {
    let answer = answer_to(
        &service(r#"{ "secrets": { "SENT": { "sshKey": true } } }"#),
        &around(),
        command(),
        &Question::ForThisShell {},
    );
    assert_eq!(
        answer,
        Answer::Shell {
            variables: vec![],
            for_ssh: Some(String::from("/ssh")),
            go_between: String::from("127.0.0.1:1")
        }
    );
}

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
/// The standard library's files.
/// Why:
/// The rules are read from a real file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// A value that several owners share.
/// Why:
/// The service counts its work in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The types and the function under test.
/// Why:
/// Every test asks one question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerTo, Around, Caller } from './answers.ts';
/// ```
use super::{
    Around,
    Caller,
    answer_to,
};

/// What:
/// The parts that the service holds.
/// Why:
/// The tests put it together with a new key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Held /* ... */ } from '../passing_requests_on/index.ts';
/// ```
use crate::{
    certificates_for_sites::the_authority::{
        SiteCertificates,
        new_authority,
    },
    keeping_secrets_in_files::{
        names_of_secrets::SecretName,
        one_file_for_each_secret::FolderOfSecrets,
        the_key::TheKey,
    },
    making_stand_ins::stand_ins::{
        StandIns,
        Worth,
    },
    passing_requests_on::{
        how_busy_it_is::Work,
        the_outside::Outside,
        what_the_service_holds::Held,
    },
    reading_the_rules::rules_on_disk::RulesOnDisk,
};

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

/// The person whose secrets these are.
const PERSON: u32 = 1000;

/// The group of the installed command.
const COMMAND: u32 = 777;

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
/// A service with these rules and a value for each secret but `MISSING`.
/// Why:
/// Nothing in it goes to the network.
fn service(rules: &str) -> Held {
    let folder = fixture("answers");
    fs::write(folder.join("rules.jsonc"), rules).expect("writes");
    let key: TheKey = TheKey::new_random();
    let secrets: FolderOfSecrets = FolderOfSecrets::at(folder.clone());
    for (name, value) in [
        ("SENT", "real-sent"),
        ("LIMITED", "real-limited"),
        ("UNLIMITED", "real-unlimited"),
        ("ZERO", "a\0b"),
    ] {
        let checked: SecretName = SecretName::from_text(name).expect("is a name");
        secrets
            .set(&checked, value.as_bytes(), &key.for_writing())
            .expect("sets");
    }
    let authority = new_authority().expect("can be made");
    return Held {
        rules: RulesOnDisk::new(folder.join("rules.jsonc"), String::from("/home/you")),
        stand_ins: StandIns::new(&key, "today"),
        secrets,
        key,
        certificates: SiteCertificates::from_text(&authority.certificate, &authority.key)
            .expect("can be read"),
        outside: Outside::trusting(rustls::RootCertStore::empty()).expect("can be used"),
        work: Arc::new(Work::default()),
    };
}

/// What:
/// What the installation and systemd say.
/// Why:
/// It is the same in every test.
fn around() -> Around {
    return Around {
        person: PERSON,
        group_of_the_command: COMMAND,
        go_between: String::from("127.0.0.1:1"),
        for_http3: String::from("127.0.0.1:2"),
    };
}

/// What:
/// The installed command,
/// started by the right person.
/// Why:
/// Tests change one part of it.
fn command() -> Caller {
    return Caller {
        process: std::process::id(),
        person: PERSON,
        group: COMMAND,
    };
}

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
    } = answer_to(&held, &around(), command(), &Question::ForThisShell {})
    else {
        panic!("is not for a shell");
    };
    assert_eq!(go_between, "127.0.0.1:1");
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

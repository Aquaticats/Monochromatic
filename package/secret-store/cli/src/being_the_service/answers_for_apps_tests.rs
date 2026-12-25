//! What:
//! Which apps get a secret for their app password.
//! Why:
//! Someone who copied an app password must not get anything with another program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('answers for apps', () => {});
//! ```

/// What:
/// A service with rules and secrets.
/// Why:
/// Every test asks it for a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { around, command, PERSON, service } from './a_service_for_tests.ts';
/// ```
use crate::being_the_service::{
    a_service_for_tests::{
        PERSON,
        around,
        command,
        service,
    },
    answers::answer_to,
    who_asks::Caller,
};

/// What:
/// The checked name.
/// Why:
/// The app password in the tests has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// Everything that the service holds.
/// Why:
/// The app password is made in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// What an app asks and what it gets.
/// Why:
/// The tests change one part of a good request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, AppRequest, Hidden, Question } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    AppRequest,
    Hidden,
    Question,
};

/// What:
/// One app password for two programs and one secret,
/// and one that also asks for a label.
/// Why:
/// The second one is for scripts,
/// which all run in the same program.
const RULES: &str = r#"{ "appPasswords": {
    "database": { "apps": ["/opt/app", "/opt/other-app"], "read": ["SENT"] },
    "script": { "apps": ["/usr/bin/python3"], "read": ["SENT"], "labels": ["my-script"] }
} }"#;

/// What:
/// Makes an app password in a service and gives back a request that is right.
/// Why:
/// Every other test spoils one part of it.
fn good_request(
    held: &Held,
    name: &str,
    program: &str,
) -> AppRequest {
    let checked: SecretName = SecretName::from_text(name).expect("is a name");
    let password = held.app_passwords.make_new(&checked).expect("is made");
    return AppRequest {
        secret: String::from("SENT"),
        app_password: name.to_owned(),
        password: Hidden(password.to_string()),
        program: program.to_owned(),
        label: None,
    };
}

/// What:
/// The answer to a request from the installed command.
/// Why:
/// Most tests ask like this.
fn answer(
    held: &Held,
    request: AppRequest,
) -> Answer {
    return answer_to(held, &around(), command(), &Question::ForAnApp(request));
}

/// What:
/// Checks that a request is refused with these words in the reason.
/// Why:
/// The words say which of the checks it was.
fn is_refused(
    held: &Held,
    request: AppRequest,
    words: &str,
) {
    let Answer::Refused {
        why,
    } = answer(held, request)
    else {
        panic!("was not refused");
    };
    assert!(why.contains(words), "{why}");
}

/// An app with the right password gets the one secret.
#[test]
fn the_right_app_gets_its_secret() {
    let held = service(RULES);
    for program in ["/opt/app", "/opt/other-app"] {
        let request = good_request(&held, "database", program);
        assert_eq!(
            answer(&held, request),
            Answer::OneValue {
                value: Hidden(String::from("real-sent"))
            }
        );
    }
}

/// A copied password is of no use to another program,
/// and no other password is of use to the right one.
#[test]
fn a_copied_password_is_worthless() {
    let held = service(RULES);
    let good = good_request(&held, "database", "/opt/app");
    is_refused(
        &held,
        AppRequest {
            program: String::from("/opt/thief"),
            ..good.clone()
        },
        "/opt/thief may not use",
    );
    is_refused(
        &held,
        AppRequest {
            password: Hidden(String::from("app-0")),
            ..good.clone()
        },
        "not the app password",
    );
    is_refused(
        &held,
        AppRequest {
            app_password: String::from("script"),
            ..good.clone()
        },
        "not the app password",
    );
    is_refused(
        &held,
        AppRequest {
            secret: String::from("UNLIMITED"),
            ..good
        },
        "not good for UNLIMITED",
    );
}

/// Where the rules name a label,
/// the right program with another label or none is refused.
#[test]
fn a_label_tells_scripts_apart() {
    let held = service(RULES);
    let request = good_request(&held, "script", "/usr/bin/python3");
    is_refused(&held, request.clone(), "the label of nobody");
    is_refused(
        &held,
        AppRequest {
            label: Some(String::from("other-script")),
            ..request.clone()
        },
        "other-script",
    );
    let labelled = AppRequest {
        label: Some(String::from("my-script")),
        ..request
    };
    assert!(matches!(answer(&held, labelled), Answer::OneValue { .. }));
}

/// Whoever is not the installed command could say anything about itself,
/// so it gets nothing.
#[test]
fn only_the_command_may_ask() {
    let held = service(RULES);
    let request = good_request(&held, "database", "/opt/app");
    let caller = Caller {
        group: PERSON,
        ..command()
    };
    let Answer::Refused {
        why,
    } = answer_to(&held, &around(), caller, &Question::ForAnApp(request))
    else {
        panic!("was not refused");
    };
    assert!(why.contains("installed secret command"), "{why}");
}

/// An app password that the rules do not name any more stops counting,
/// also when its hash is still there.
#[test]
fn the_rules_have_the_last_word() {
    let held = service("{}");
    let request = good_request(&held, "database", "/opt/app");
    is_refused(&held, request, "rules do not name");
}

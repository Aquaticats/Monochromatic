//! What:
//! When a second shell inside the first would be of no use.
//! Why:
//! Whoever types `secret shell` out of habit should not have to leave two shells.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a shell that has everything already', () => {});
//! ```

/// What:
/// Text of the system.
/// Why:
/// Variables come in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The parts under test.
/// Why:
/// One decides and the other says what there is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasThemAlready, whatThereIs } from './starting_a_shell.ts';
/// ```
use super::{
    Variable,
    Variables,
    has_them_already,
    what_there_is,
};

/// What:
/// Making stand-ins,
/// the key for them and the names of secrets.
/// Why:
/// Real stand-ins are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StandIns } from '../making_stand_ins/stand_ins.ts';
/// ```
use crate::{
    keeping_secrets_in_files::{
        names_of_secrets::SecretName,
        the_key::TheKey,
    },
    making_stand_ins::{
        programs_that_are_running::RunningProgram,
        stand_ins::StandIns,
    },
};

/// A stand-in under this name for this secret and this program.
fn stand_in(
    name: &str,
    secret: &str,
    program: RunningProgram,
) -> Variable {
    let of: SecretName = SecretName::from_text(secret).expect("is a name");
    return Variable {
        name: name.to_owned(),
        value: StandIns::new(&TheKey::new_random(), "today").make(&of, &program),
    };
}

/// The variables of a shell with these in them.
fn shell_with(variables: &[&Variable]) -> Variables {
    let mut all: Variables = vec![(OsString::from("HOME"), OsString::from("/home/you"))];
    for one in variables {
        all.push((OsString::from(&one.name), OsString::from(&one.value)));
    }
    return all;
}

/// Everything has to be there and still count.
/// A stand-in of another start of the service is as good as a new one.
#[test]
fn only_a_whole_set_is_enough() {
    let own = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("runs");
    let ended = RunningProgram {
        started: own.started - 1,
        ..own
    };
    let setting = Variable {
        name: String::from("HTTPS_PROXY"),
        value: String::from("http://127.0.0.1:1"),
    };
    let other_setting = Variable {
        value: String::from("http://127.0.0.1:2"),
        ..setting.clone()
    };
    let real = Variable {
        name: String::from("KEY"),
        value: String::from("a real value"),
    };
    let new = [stand_in("KEY", "A", own)];
    let present = stand_in("KEY", "A", own);
    for (has, expected) in [
        (vec![&setting, &present], true),
        (vec![&present], false),
        (vec![&setting], false),
        (vec![&other_setting, &present], false),
        (vec![&setting, &real], false),
        (vec![&setting, &stand_in("KEY", "B", own)], false),
        (vec![&setting, &stand_in("KEY", "A", ended)], false),
    ] {
        assert_eq!(
            has_them_already(&shell_with(&has), std::slice::from_ref(&setting), &new),
            expected,
            "{has:?}"
        );
    }
}

/// The words name every variable.
#[test]
fn the_words_fit() {
    assert_eq!(what_there_is(&[]), "your keys for SSH");
    let own = RunningProgram {
        process: 1,
        started: 1,
    };
    assert_eq!(
        what_there_is(&[stand_in("A", "A", own), stand_in("B", "A", own)]),
        "stand-ins for A, B"
    );
}

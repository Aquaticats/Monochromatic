//! What:
//! Making stand-ins and recognising them.
//! Why:
//! A forged one that counted would hand out a secret.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('stand-ins', () => {});
//! ```

/// What:
/// The types under test.
/// Why:
/// Each test makes a stand-in and looks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Found, StandIns, Worth } from './stand_ins.ts';
/// ```
use super::{
    Found,
    StandIns,
    Worth,
    a_stand_in_that_counts,
};

/// What:
/// The checked name of a secret.
/// Why:
/// Every stand-in is for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The key of the store.
/// Why:
/// Proofs are made with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// What:
/// A program and when it started.
/// Why:
/// Every stand-in belongs to one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from './programs_that_are_running.ts';
/// ```
use crate::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// This program,
/// which runs for as long as the test does.
/// Why:
/// Stand-ins made for it count.
fn this_program() -> RunningProgram {
    return RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("is there");
}

/// What:
/// A name that is known to be good.
/// Why:
/// It keeps the tests short.
fn name(text: &str) -> SecretName {
    return SecretName::from_text(text).expect("this is a name");
}

/// What:
/// What the finder says about the only stand-in in a text.
/// Why:
/// Most tests have exactly one.
fn the_only_one(
    stand_ins: &StandIns,
    text: &str,
) -> Found {
    let mut found: Vec<Found> = stand_ins.find(text).expect("can look");
    assert_eq!(found.len(), 1, "{found:?}");
    return found.remove(0);
}

/// One in the middle of other text is found at its place and counts.
#[test]
fn a_stand_in_is_found_in_a_text() {
    let stand_ins = StandIns::new(&TheKey::new_random(), "today");
    let made: String = stand_ins.make(&name("GH_TOKEN"), &this_program());
    let text: String = format!("Bearer é {made}, and more");
    let found = the_only_one(&stand_ins, &text);
    assert_eq!(found.worth, Worth::Counts);
    assert_eq!(found.name, name("GH_TOKEN"));
    assert_eq!(&text[found.place], made);
}

/// Two of them right behind each other are told apart,
/// and each keeps its own name.
/// `A_1_2` looks like the numbers in a stand-in on purpose.
#[test]
fn two_in_a_row_are_told_apart() {
    let stand_ins = StandIns::new(&TheKey::new_random(), "today");
    let first: String = stand_ins.make(&name("A_1_2"), &this_program());
    let second: String = stand_ins.make(&name("B"), &this_program());
    let found = stand_ins
        .find(&format!("{first}{second}"))
        .expect("can look");
    assert_eq!(found.len(), 2);
    assert_eq!(
        (&found[0].name, found[0].worth),
        (&name("A_1_2"), Worth::Counts)
    );
    assert_eq!(
        (&found[1].name, found[1].worth),
        (&name("B"), Worth::Counts)
    );
    assert_eq!(found[1].place, first.len()..first.len() + second.len());
}

/// Any change makes the proof wrong:
/// another secret,
/// another program,
/// another start or another proof.
#[test]
fn a_changed_stand_in_is_not_ours() {
    let stand_ins = StandIns::new(&TheKey::new_random(), "today");
    let program = this_program();
    let made: String = stand_ins.make(&name("CHEAP"), &program);
    let last: &str = if made.ends_with('0') { "1" } else { "0" };
    let changed: [String; 4] = [
        made.replace("CHEAP", "DEAR"),
        made.replace(&format!("-{}-", program.process), "-1-"),
        made.replace(&format!("-{}-", program.started), "-1-"),
        format!("{}{last}", &made[..made.len() - 1]),
    ];
    for text in changed {
        assert_eq!(
            the_only_one(&stand_ins, &text).worth,
            Worth::NotOurs,
            "{text}"
        );
    }
}

/// One from another store does not count,
/// and neither does one from before the computer was started again.
#[test]
fn another_key_or_start_is_not_ours() {
    let key = TheKey::new_random();
    let made: String = StandIns::new(&key, "today").make(&name("A"), &this_program());
    let same = StandIns::new(&key, "today");
    let next_start = StandIns::new(&key, "tomorrow");
    let other_store = StandIns::new(&TheKey::new_random(), "today");
    assert_eq!(the_only_one(&same, &made).worth, Worth::Counts);
    assert_eq!(the_only_one(&next_start, &made).worth, Worth::NotOurs);
    assert_eq!(the_only_one(&other_store, &made).worth, Worth::NotOurs);
}

/// A real one whose program is gone is told apart from a forged one.
#[test]
fn an_ended_program_is_told_apart() {
    let stand_ins = StandIns::new(&TheKey::new_random(), "today");
    let running = this_program();
    let gone = RunningProgram {
        process: running.process,
        started: running.started - 1,
    };
    let made: String = stand_ins.make(&name("A"), &gone);
    assert_eq!(the_only_one(&stand_ins, &made).worth, Worth::ProgramEnded);
}

/// Text is recognised as a stand-in only when its program runs for the person,
/// which is what a container's settings are checked with.
#[test]
fn a_stand_in_counts_only_for_a_running_program_of_the_person() {
    let stand_ins = StandIns::new(&TheKey::new_random(), "today");
    let running = this_program();
    let made: String = stand_ins.make(&name("A"), &running);
    let person: u32 = rustix::process::getuid().as_raw();
    assert!(a_stand_in_that_counts(&made, person));
    assert!(a_stand_in_that_counts(&format!("Bearer {made}"), person));
    let ended = RunningProgram {
        started: running.started - 1,
        ..running
    };
    let ended_text: String = format!(
        "standin-A-{}-{}-{}",
        ended.process,
        ended.started,
        "0".repeat(32)
    );
    assert!(!a_stand_in_that_counts(&ended_text, person));
    let other = RunningProgram::look_up(1).expect("can look");
    if let Some(first) = other {
        let other_text: String = format!(
            "standin-A-{}-{}-{}",
            first.process,
            first.started,
            "0".repeat(32)
        );
        assert!(!a_stand_in_that_counts(&other_text, person));
    }
    assert!(!a_stand_in_that_counts("a real value", person));
    assert!(!a_stand_in_that_counts("standin-A-1-2-nothex", person));
}

/// A stand-in has only signs that need no encoding in an address,
/// a header or JSON.
#[test]
fn a_stand_in_needs_no_encoding() {
    let made: String =
        StandIns::new(&TheKey::new_random(), "today").make(&name("A_b9"), &this_program());
    for character in made.chars() {
        assert!(
            character.is_ascii_alphanumeric() || character == '-' || character == '_',
            "{made}"
        );
    }
}

/// Text that only looks similar is left alone,
/// also with numbers that are too long for Linux.
#[test]
fn similar_text_is_left_alone() {
    let stand_ins = StandIns::new(&TheKey::new_random(), "today");
    let proof: String = "0".repeat(super::PROOF_BYTES * 2);
    let too_long: String = "9".repeat(30);
    for text in [
        String::new(),
        String::from("standin-"),
        format!("standin-A-1-2-{}", &proof[1..]),
        format!("standin-9A-1-2-{proof}"),
        format!("standin-A-{too_long}-2-{proof}"),
        format!("standin-A-1-{too_long}-{proof}"),
    ] {
        assert_eq!(stand_ins.find(&text).expect("can look"), [], "{text}");
    }
}

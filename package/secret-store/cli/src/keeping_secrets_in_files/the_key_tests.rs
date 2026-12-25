//! What:
//! Reading and writing the key,
//! and what each half of it can do.
//! Why:
//! Without the key every secret is lost.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the key', () => {});
//! ```

/// What:
/// The types under test.
/// Why:
/// Each test makes a key or reads one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeyProblem, OpeningProblem, TheKey } from './the_key.ts';
/// ```
use super::{
    KeyProblem,
    OpeningProblem,
    TheKey,
};

/// What the public half locks,
/// the key opens after it was written down and read again.
#[test]
fn a_key_that_was_written_down_still_opens() {
    let key = TheKey::new_random();
    let locked: Vec<u8> = key.for_writing().lock("é\n".as_bytes()).expect("locks");
    let same_key = TheKey::from_text(&key.to_text()).expect("reads its own text");
    let opened = same_key.open(&locked).expect("opens");
    assert_eq!(opened.as_slice(), "é\n".as_bytes());
}

/// Two new keys differ,
/// and one cannot open what the other locked.
#[test]
fn another_key_does_not_open() {
    let locked: Vec<u8> = TheKey::new_random()
        .for_writing()
        .lock(b"value")
        .expect("locks");
    let problem = TheKey::new_random()
        .open(&locked)
        .expect_err("stays closed");
    assert_eq!(problem, OpeningProblem::OtherKey);
}

/// A changed byte is noticed,
/// also when it is the last one.
#[test]
fn a_changed_file_is_damaged() {
    let key = TheKey::new_random();
    let mut locked: Vec<u8> = key.for_writing().lock(b"value").expect("locks");
    let last: &mut u8 = locked.last_mut().expect("is not empty");
    *last ^= 1;
    let problem = key.open(&locked).expect_err("stays closed");
    assert!(matches!(problem, OpeningProblem::Damaged(_)), "{problem:?}");
    assert!(matches!(key.open(b""), Err(OpeningProblem::Damaged(_))));
}

/// Comments,
/// empty lines and line ends from Windows are passed over.
#[test]
fn a_key_file_may_have_comments() {
    let text: String = TheKey::new_random().to_text().replace('\n', "\r\n");
    let commented: String = format!("# created: some day\r\n\r\n{text}\r\n");
    assert!(TheKey::from_text(&commented).is_ok());
}

/// Each kind of unusable key file is told apart,
/// and the message never repeats the text.
#[test]
fn unusable_key_files_are_told_apart() {
    let one: String = TheKey::new_random().to_text().to_string();
    let two: String = format!("{one}{}", *TheKey::new_random().to_text());
    let whole_line: &str = one.lines().last().expect("has a key line");
    let cut_off: &str = &whole_line[..whole_line.len() - 1];
    let cases: [(&str, KeyProblem); 4] = [
        ("# only a comment\n", KeyProblem::NothingInIt),
        (&two, KeyProblem::MoreThanOneKey),
        (cut_off, KeyProblem::NotAKey),
        ("hello", KeyProblem::NotAKey),
    ];
    for (text, expected) in cases {
        let Err(problem) = TheKey::from_text(text) else {
            panic!("{expected:?} was accepted");
        };
        assert_eq!(problem, expected);
        assert!(!problem.to_string().contains(cut_off));
    }
}

/// A key for another purpose is always the same for that purpose,
/// and differs for every other purpose and every other key.
#[test]
fn keys_for_other_purposes_differ() {
    let key = TheKey::new_random();
    let first = key.make_another("a");
    assert_eq!(*first, *key.make_another("a"));
    assert_ne!(*first, *key.make_another("b"));
    assert_ne!(*first, *TheKey::new_random().make_another("a"));
}

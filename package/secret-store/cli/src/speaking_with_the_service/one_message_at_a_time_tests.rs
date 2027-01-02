//! What:
//! Sending and receiving one message.
//! Why:
//! Every command begins with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('one message at a time', () => {});
//! ```

/// What:
/// Reading and writing.
/// Why:
/// The other side of a connection is played by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { once } from 'node:events';
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
/// An open folder and its number.
/// Why:
/// The number makes a short path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::{
    fs::File,
    os::fd::AsRawFd,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// Waiting for connections within this computer.
/// Why:
/// The tests stand in for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};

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
/// The functions under test.
/// Why:
/// Every test calls one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asLine, ask, readQuestion } from './one_message_at_a_time.ts';
/// ```
use super::{
    LONGEST_QUESTION,
    as_line,
    ask,
    ask_on,
    from_line,
    read_question,
};

/// What:
/// What can be asked and answered.
/// Why:
/// The messages in the tests are real ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question, Variable } from './questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
    Variable,
};

/// What:
/// A path for a connection inside of a folder,
/// by way of the number of the open folder.
/// The first part only has to stay alive.
/// Why:
/// Linux takes no path for a connection that is longer than about 100 bytes,
/// and folders for tests are deeper than that.
fn short_path(folder: &Path) -> (File, PathBuf) {
    let open: File = File::open(folder).expect("can be opened");
    let path: PathBuf = PathBuf::from(format!("/proc/self/fd/{}/socket", open.as_raw_fd()));
    return (open, path);
}

/// Every question and answer comes out as it went in,
/// also with line breaks and quotes in a value.
#[test]
fn a_message_comes_out_as_it_went_in() {
    let question = Question::ForAProgram {
        path: String::from("/opt/é \"x\"\n"),
        folder: String::from("/"),
    };
    let line = as_line(&question).expect("can be written");
    assert_eq!(line.iter().filter(|byte| return **byte == b'\n').count(), 1);
    assert_eq!(
        read_question(line.as_slice()).expect("can be read"),
        question
    );
    let answer = Answer::Shell {
        variables: vec![Variable {
            name: String::from("A"),
            value: String::from("1\n2"),
        }],
        go_between: String::from("127.0.0.1:1"),
        for_ssh: None,
        by_folder: true,
        programs: vec![String::from("/usr/bin/restic")],
    };
    assert_eq!(
        from_line::<Answer>(&as_line(&answer).expect("can be written")).expect("can be read"),
        answer
    );
}

/// A question goes to the other side,
/// and its answer comes back.
#[test]
fn a_question_is_answered() {
    let (_folder, at) = short_path(&fixture("asking"));
    let listener = UnixListener::bind(&at).expect("can listen");
    let service = std::thread::spawn(move || {
        let (mut connection, _) = listener.accept().expect("someone connects");
        let question = read_question(&connection).expect("a question comes");
        let answer = Answer::Refused {
            why: format!("{question:?}"),
        };
        connection
            .write_all(&as_line(&answer).expect("can be written"))
            .expect("can be sent");
    });
    let answer = ask(&at, &Question::Status {}).expect("an answer comes");
    service.join().expect("the service ends");
    assert_eq!(
        answer,
        Answer::Refused {
            why: String::from("Status")
        }
    );
}

/// A service that ends without an answer is told,
/// and so is one that is not there.
#[test]
fn a_missing_answer_is_told() {
    let (_folder, at) = short_path(&fixture("no-answer"));
    let listener = UnixListener::bind(&at).expect("can listen");
    let service = std::thread::spawn(move || {
        let (mut connection, _) = listener.accept().expect("someone connects");
        let mut first: [u8; 1] = [0];
        connection.read_exact(&mut first).expect("something comes");
    });
    ask(&at, &Question::Status {}).expect_err("no answer comes");
    service.join().expect("the service ends");
    let missing =
        ask(&at.with_file_name("other"), &Question::Status {}).expect_err("nobody is there");
    assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
}

/// A question without an end is cut off instead of filling the memory.
#[test]
fn an_endless_question_is_cut_off() {
    let mut endless = std::io::repeat(b'x');
    read_question(&mut endless).expect_err("is no question");
    let too_long: Vec<u8> = vec![b' '; usize::try_from(LONGEST_QUESTION).expect("fits") + 1];
    read_question(
        [too_long.as_slice(), br#"{"ask":"status"}"#]
            .concat()
            .as_slice(),
    )
    .expect_err("came too late");
}

/// A message that cannot be read is not repeated,
/// because it could hold a real value.
#[test]
fn an_unreadable_message_is_not_repeated() {
    let problem = from_line::<Answer>(br#"{"answer":"real-value"}"#).expect_err("is not known");
    assert!(!problem.to_string().contains("real-value"), "{problem}");
    assert!(
        problem.to_string().contains("sudo secret install"),
        "{problem}"
    );
}

/// An answer that already arrived is read although the question can no longer be sent.
#[test]
fn an_answer_already_there_is_read_when_the_question_cannot_be_sent() {
    let (mut service, client): (UnixStream, UnixStream) =
        UnixStream::pair().expect("a pair can be made");
    let answer = Answer::Refused {
        why: String::from("the service has no open file left"),
    };
    service
        .write_all(&as_line(&answer).expect("the answer can be written"))
        .expect("the answer can be sent");
    drop(service);
    let received: Answer =
        ask_on(client, &Question::Status {}).expect("the answer already there is read");
    assert_eq!(received, answer);
}

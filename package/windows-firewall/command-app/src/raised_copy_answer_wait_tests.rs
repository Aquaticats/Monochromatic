//! Controls for the raised copy's answer wait:
//! a stalled reader ends as silence,
//! a closed or malformed frame stays no answer,
//! and the silent screen names what may have changed and where to look.

use std::io::{
    ErrorKind,
    Read,
};

use crate::confirmed_check::{
    ElevatedResult,
    encode_elevated_result,
};
use crate::environment::{
    ChangeAnswer,
    ReadAnswer,
};
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};
use crate::raised_copy_answer_wait::{
    ANSWER_WAIT_LIMIT_SECONDS,
    RaisedError,
    change_answer_from_raised_error,
    read_message,
};
use wfwc_rule_core::ResolvedWord;
use wfwc_service_messages::{
    MAX_MESSAGE_BYTES,
    write_frame,
};

/// A reader that returns no bytes and reports the pipe deadline passing.
struct StalledReader {
    header: Option<[u8; 4]>,
    header_sent: bool,
}

impl Read for StalledReader {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        if let Some(header) = self.header
            && !self.header_sent
            && buffer.len() >= header.len()
        {
            buffer[..header.len()].copy_from_slice(&header);
            self.header_sent = true;
            return Ok(header.len());
        }
        return Err(std::io::Error::new(ErrorKind::TimedOut, "timed out"));
    }
}

/// Header bytes of one frame carrying the given body length.
fn header_of_length(length: u32) -> [u8; 4] {
    return length.to_be_bytes();
}

#[test]
fn a_stalled_or_closed_answer_ends_at_its_kind_and_a_good_frame_still_reads() {
    let mut before_header = StalledReader {
        header: None,
        header_sent: false,
    };
    assert_eq!(
        read_message(&mut before_header),
        Err(RaisedError::Silent),
        "a read that stalls before the prefix is silence"
    );

    let mut after_header = StalledReader {
        header: Some(header_of_length(2)),
        header_sent: false,
    };
    assert_eq!(
        read_message(&mut after_header),
        Err(RaisedError::Silent),
        "a read that stalls in the body is silence"
    );

    let mut closed = std::io::Cursor::new(Vec::new());
    assert_eq!(
        read_message(&mut closed),
        Err(RaisedError::NoAnswer),
        "an empty stream is no answer"
    );

    let mut zero_length = std::io::Cursor::new(header_of_length(0).to_vec());
    assert_eq!(
        read_message(&mut zero_length),
        Err(RaisedError::NoAnswer),
        "a zero-length frame is no answer"
    );

    let oversized_length = u32::try_from(MAX_MESSAGE_BYTES + 1).expect("limit fits a u32");
    let mut oversized = std::io::Cursor::new(header_of_length(oversized_length).to_vec());
    assert_eq!(
        read_message(&mut oversized),
        Err(RaisedError::NoAnswer),
        "an oversized frame is no answer"
    );

    let mut good_bytes = Vec::new();
    let good_text = encode_elevated_result(&ElevatedResult::Heartbeat).expect("encode heartbeat");
    write_frame(&mut good_bytes, good_text.as_bytes()).expect("write heartbeat frame");
    let mut good = std::io::Cursor::new(good_bytes);
    assert_eq!(
        read_message(&mut good),
        Ok(ElevatedResult::Heartbeat),
        "a complete frame still decodes"
    );

    let mut bad_utf8_bytes = Vec::new();
    write_frame(&mut bad_utf8_bytes, &[0xff]).expect("write bad utf8 frame");
    let mut bad_utf8 = std::io::Cursor::new(bad_utf8_bytes);
    assert!(
        matches!(read_message(&mut bad_utf8), Err(RaisedError::Failed(_))),
        "invalid utf8 is a failed answer"
    );

    let mut bad_json_bytes = Vec::new();
    write_frame(&mut bad_json_bytes, b"not json").expect("write bad json frame");
    let mut bad_json = std::io::Cursor::new(bad_json_bytes);
    assert!(
        matches!(read_message(&mut bad_json), Err(RaisedError::Failed(_))),
        "invalid json is a failed answer"
    );
}

#[test]
fn a_silent_raised_copy_ends_the_command_with_what_may_have_changed_and_where_to_look() {
    assert_eq!(
        ANSWER_WAIT_LIMIT_SECONDS,
        wfwc_service_messages::MESSAGE_TIME_LIMIT_SECONDS,
        "the answer bound is the package's service message bound"
    );

    assert_eq!(
        change_answer_from_raised_error(RaisedError::NoAnswer),
        ChangeAnswer::NoAnswer
    );
    assert_eq!(
        change_answer_from_raised_error(RaisedError::Cancelled),
        ChangeAnswer::PermissionDenied
    );
    assert_eq!(
        change_answer_from_raised_error(RaisedError::Failed("plain failure".to_string())),
        ChangeAnswer::Refused {
            reason: "plain failure".to_string(),
        }
    );

    let answer: ChangeAnswer = change_answer_from_raised_error(RaisedError::Silent);
    let mut env = FakeEnvironment::new().with_input("y").with_change(answer);
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(r"C:\Games\cargo.exe", None, None, 0),
    });
    let (code, output) = run_words(&mut env, &["allow", "cargo"]);
    let flat: String = output.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(code, 1, "output: {output}");
    assert!(
        flat.contains(&format!(
            "did not answer within {ANSWER_WAIT_LIMIT_SECONDS} seconds"
        )),
        "output: {output}"
    );
    assert!(
        flat.contains("may have changed something before it stopped answering"),
        "output: {output}"
    );
    assert!(flat.contains("wfwc rules and wfwc"), "output: {output}");
    assert!(!flat.contains("Nothing was changed"), "output: {output}");
}

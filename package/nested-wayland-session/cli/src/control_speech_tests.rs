//! Unit tests for speech answer formatting and the no-session refusal.

/// Imports the speech record types and the formatter under test.
use super::{
    format_speech_records,
    no_screen_reader_message,
};
use crate::speech_capture::{
    SpeechOutcome,
    SpeechRecord,
};

/// Records of every outcome format as the documented count-and-list line.
#[test]
fn speech_records_format_with_count_outcome_and_encoded_text() {
    let records = [
        SpeechRecord {
            sequence: 2,
            text: "Question dialogue".to_string(),
            outcome: SpeechOutcome::Spoken,
        },
        SpeechRecord {
            sequence: 3,
            text: "Yes; 100 %".to_string(),
            outcome: SpeechOutcome::Interrupted,
        },
        SpeechRecord {
            sequence: 4,
            text: "No button".to_string(),
            outcome: SpeechOutcome::Cancelled,
        },
    ];
    assert_eq!(
        format_speech_records(&records),
        "3 sequence=2 outcome=spoken text=Question%20dialogue; \
         sequence=3 outcome=interrupted text=Yes%3B%20100%20%25; \
         sequence=4 outcome=cancelled text=No%20button",
    );
    assert_eq!(format_speech_records(&[]), "0");
}

/// The no-session refusal names the option that starts a screen reader.
#[test]
fn the_no_screen_reader_message_names_the_option() {
    let message = no_screen_reader_message();
    assert!(message.contains("--screen-reader orca"), "{message}");
}

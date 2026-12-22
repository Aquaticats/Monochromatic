//! Unit tests for the recording module's configuration and hold timing.

/// Imports the module items under test from the parent module.
use super::{
    HOLD_MILLISECONDS_PER_CHARACTER,
    MAXIMUM_HOLD_MILLISECONDS,
    MINIMUM_HOLD_MILLISECONDS,
    RecordingModuleConfiguration,
    command_word,
    hold_duration,
    parse_configuration,
    recording_module_configuration_text,
};

/// Imports the standard path type for the round-trip fixture.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the standard duration type for the hold assertions.
use std::time::Duration;

/// Writes and parses the configuration text,
///  keeping every setting,
///  the optional service address,
///  and the path unchanged.
#[test]
fn configuration_text_round_trips() {
    let path = Path::new("/run/user/1000/session/records.log");
    let text = recording_module_configuration_text(
        path,
        111,
        222,
        333,
        Some("unix_socket:/run/user/1000/user/speechd.sock"),
    );
    let parsed = parse_configuration(&text).expect("valid configuration parses");
    assert_eq!(parsed.record_file, PathBuf::from(path));
    assert_eq!(parsed.minimum_hold_ms, 111);
    assert_eq!(parsed.hold_ms_per_character, 222);
    assert_eq!(parsed.maximum_hold_ms, 333);
    assert_eq!(
        parsed.audible_service.as_deref(),
        Some("unix_socket:/run/user/1000/user/speechd.sock"),
    );
    let silent = recording_module_configuration_text(path, 111, 222, 333, None);
    let parsed_silent = parse_configuration(&silent).expect("silent configuration parses");
    assert_eq!(parsed_silent.audible_service, None);
}

/// Blank lines are ignored and an unknown key,
///  a missing key,
///  a bad number,
///  or inverted bounds is refused.
#[test]
fn malformed_configurations_are_refused() {
    let valid = recording_module_configuration_text(
        Path::new("/run/user/1000/records"),
        10,
        20,
        30,
        None,
    );
    let with_blank = format!("\n{valid}\n");
    assert!(parse_configuration(&with_blank).is_ok());
    let bad_texts = [
        valid.replace("record-file=", "wrong-file="),
        valid.replace("minimum-hold-ms=10\n", ""),
        valid.replace("record-file=/run/user/1000/records", "record-file="),
        valid.replace("minimum-hold-ms=10", "minimum-hold-ms=abc"),
        valid.replace("minimum-hold-ms=10", "minimum-hold-ms=0"),
        valid.replace("maximum-hold-ms=30", "maximum-hold-ms=5"),
        format!("{valid}no-equals-line\n"),
    ];
    for text in bad_texts {
        assert!(
            parse_configuration(&text).is_err(),
            "configuration should be refused: {text:?}",
        );
    }
}

/// Hold time grows with text length between the minimum and maximum.
#[test]
fn hold_duration_scales_between_minimum_and_maximum() {
    let configuration = RecordingModuleConfiguration {
        record_file: PathBuf::from("/unused"),
        minimum_hold_ms: MINIMUM_HOLD_MILLISECONDS,
        hold_ms_per_character: HOLD_MILLISECONDS_PER_CHARACTER,
        maximum_hold_ms: MAXIMUM_HOLD_MILLISECONDS,
        audible_service: None,
    };
    assert_eq!(
        hold_duration(&configuration, ""),
        Duration::from_millis(MINIMUM_HOLD_MILLISECONDS),
    );
    assert_eq!(
        hold_duration(&configuration, "abcd"),
        Duration::from_millis(MINIMUM_HOLD_MILLISECONDS + 4 * HOLD_MILLISECONDS_PER_CHARACTER,),
    );
    assert_eq!(
        hold_duration(&configuration, &"a".repeat(200)),
        Duration::from_millis(MAXIMUM_HOLD_MILLISECONDS),
    );
}

/// Command words drop their trailing CR and LF only.
#[test]
fn command_words_drop_only_line_endings() {
    assert_eq!(command_word("STOP\n"), "STOP");
    assert_eq!(command_word("SET\r\n"), "SET");
    assert_eq!(command_word("LIST VOICES en-US\n"), "LIST VOICES en-US");
}

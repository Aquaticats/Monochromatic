//! Unit tests for the `--screen-reader` value parser.

/// The parser under test.
use super::ScreenReaderChoice;

/// `orca` parses to the one supported choice and every other spelling fails.
#[test]
fn orca_is_the_only_accepted_screen_reader() {
    assert_eq!(
        ScreenReaderChoice::parse("orca"),
        Ok(ScreenReaderChoice::Orca)
    );
    for bad in ["", "Orca", "orca2", "speech", "none"] {
        let error = ScreenReaderChoice::parse(bad).expect_err("unknown screen reader");
        let message = format!("{error}");
        assert!(message.contains("orca"), "{bad:?}: {message}");
    }
}

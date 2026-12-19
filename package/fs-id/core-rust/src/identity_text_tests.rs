//! Controls for the identity text,
//! ported from `parsers.unit.test.ts` of the TypeScript package.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// What a mechanism prints is trimmed and lowercased before it becomes an identity.
#[test]
fn output_is_trimmed_and_lowercased() {
    // `map` changes the value inside a success and leaves an error as it is.
    assert_eq!(
        FsId::from_output(FsIdSource::VolumeSerial, " 1A2B-3C4D\r\n").map(|id: FsId| {
            return id.to_string();
        }),
        Ok(String::from("volume-serial_1a2b-3c4d"))
    );
}

/// Text that could not stand in a key or a file name is refused,
/// and so is the hyphen that means "none".
#[test]
fn unsafe_output_is_refused() {
    let too_long: String = "a".repeat(MAX_VALUE_LENGTH + 1);
    for output in [
        "", "\n", "-", "a:b", "a/b", "a\\b", "a b", "a_b", "\u{e9}", &too_long,
    ] {
        assert!(
            FsId::from_output(FsIdSource::FsUuid, output).is_err(),
            "{output:?}"
        );
    }
    let longest: String = "a".repeat(MAX_VALUE_LENGTH);
    assert!(FsId::from_output(FsIdSource::FsUuid, &longest).is_ok());
}

/// The same characters count as space here as in TypeScript's `trim`:
/// a byte order mark does,
/// and the control character U+0085 does not.
#[test]
fn space_is_what_typescript_trims() {
    let id: FsId = FsId::from_output(FsIdSource::VolumeSerial, "\u{feff}\u{a0}1A2B\r\n")
        .expect("only space around it");
    assert_eq!(id.as_str(), "volume-serial_1a2b");
    assert!(FsId::from_output(FsIdSource::VolumeSerial, "\u{85}1A2B").is_err());
}

/// Every identity this package makes can be read back unchanged.
#[test]
fn every_source_reads_back() {
    for source in FsIdSource::ALL {
        let id: FsId = FsId::from_output(source, "ab-1.2").expect("a safe value");
        assert_eq!(id.as_str(), format!("{}_ab-1.2", source.name()));
        assert_eq!(id.as_str().parse::<FsId>(), Ok(id));
    }
}

/// Stored text with an unknown mechanism or an unsafe value is refused,
/// and nothing is repaired on the way in.
#[test]
fn other_text_does_not_read_back() {
    for text in [
        "",
        "abcd",
        "unknown_abcd",
        "fs-uuid_",
        "fs-uuid_a:b",
        "fs-uuid_ABCD",
        "fs-uuid_abcd\n",
        "fs-uuid_a_b",
    ] {
        assert!(text.parse::<FsId>().is_err(), "{text:?}");
    }
}

/// The message shows empty and multi-line text in quotes.
#[test]
fn the_error_shows_the_refused_text() {
    let error: InvalidFsId = FsId::from_output(FsIdSource::FsUuid, "a\nb").expect_err("two lines");
    assert_eq!(error.to_string(), "\"a\\nb\" cannot name a filesystem");
}

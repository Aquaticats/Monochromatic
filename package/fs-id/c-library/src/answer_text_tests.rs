//! Controls for the text of an answer.

/// Everything in the file under test.
use super::*;
/// What an answer is made of.
use monochromatic_fs_id::FsIdSource;

/// An answer for `fs-uuid_abcd` with a reason or without.
fn resolved(
    source: FsIdSource,
    value: &str,
    reason: Option<&str>,
) -> Result<FsIdResolution, FsIdError> {
    return Ok(FsIdResolution {
        value: value.parse().expect("an identity"),
        source,
        // `map` changes the text inside and leaves `None` alone.
        reason: reason.map(String::from),
    });
}

/// A stable answer ends with an empty line.
// `#[test]` hands the function to the test runner, and a failing `assert_eq!` fails it.
#[test]
fn a_stable_answer_has_no_reason() {
    assert_eq!(
        answer_text(&resolved(FsIdSource::FsUuid, "fs-uuid_abcd", None)),
        "stable\nfs-uuid\nfs-uuid_abcd\n"
    );
}

/// A reason may hold line breaks,
/// because it runs to the end.
#[test]
fn a_reason_comes_last_and_whole() {
    assert_eq!(
        answer_text(&resolved(
            FsIdSource::FFsid,
            "f-fsid_12",
            Some("first\nsecond")
        )),
        "runtime\nf-fsid\nf-fsid_12\nfirst\nsecond"
    );
}

/// An unknown system is told apart from every other failure.
#[test]
fn failures_say_their_kind_first() {
    assert_eq!(
        answer_text(&Err(FsIdError::UnsupportedOperatingSystem("freebsd"))),
        "unsupported\nfreebsd"
    );
    let missing: FsIdError = FsIdError::Path {
        path: "/missing".into(),
        source: std::io::Error::from(std::io::ErrorKind::NotFound),
    };
    assert!(answer_text(&Err(missing)).starts_with("failed\ncannot read the path /missing: "));
}

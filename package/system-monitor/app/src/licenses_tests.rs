//! What:
//!     The controls of `licenses.rs`:
//!     the embedded text and the printer's three outcomes.
//! Why:
//!     `--licenses` is how a person gets the notices from the program itself,
//!     so its output and its end status are part of the promise.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('licenses', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './licenses.ts';
/// ```
use super::*;

/// A sink that fails every write with one fixed error kind.
struct FailingSink {
    /// The class of error every attempt returns.
    kind: ErrorKind,
}

impl Write for FailingSink {
    fn write(
        &mut self,
        _buffer: &[u8],
    ) -> std::io::Result<usize> {
        return Err(std::io::Error::from(self.kind));
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// The embedded text is either the notices or the note that says how to get them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('embedded text is the notices or the development note', () => ...);
/// ```
#[test]
fn embedded_text_is_the_notices_or_the_note_about_them() {
    // What: A development build's note names the variable a release build sets.
    // Why: Distinguishes the placeholder from a real notice file without assuming its contents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const development = NOTICES.includes("SYSTEM_MONITOR_THIRD_PARTY_LICENSES");
    // ```
    let development: bool = NOTICES.contains("SYSTEM_MONITOR_THIRD_PARTY_LICENSES");
    if development {
        assert!(
            NOTICES
                .contains("pants --no-pantsd export-codegen //package/system-monitor/app:notices")
        );
        assert!(NOTICES.contains("THIRD-PARTY-LICENSES.txt"));
    } else {
        assert!(!NOTICES.is_empty());
    }
}

/// The printer writes exactly the embedded text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('write_notices writes the whole text', () => ...);
/// ```
#[test]
fn write_notices_writes_the_whole_text() {
    let mut buffer: Vec<u8> = Vec::new();
    write_notices(&mut buffer).expect("writing to a buffer succeeds");
    assert_eq!(buffer, NOTICES.as_bytes());
}

/// A closed pipe ends the listing without an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('write_notices treats a closed pipe as done', () => ...);
/// ```
#[test]
fn write_notices_treats_a_closed_pipe_as_done() {
    let mut sink = FailingSink {
        kind: ErrorKind::BrokenPipe,
    };
    assert!(write_notices(&mut sink).is_ok());
}

/// Any other write failure is returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('write_notices returns other errors', () => ...);
/// ```
#[test]
fn write_notices_returns_other_errors() {
    let mut sink = FailingSink {
        kind: ErrorKind::PermissionDenied,
    };
    let error = write_notices(&mut sink).expect_err("a denied write is an error");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

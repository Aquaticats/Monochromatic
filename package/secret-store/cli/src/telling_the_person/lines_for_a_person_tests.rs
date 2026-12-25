//! What:
//! Writing a line to somebody who is there,
//! to somebody who has gone,
//! and to a full disk.
//! Why:
//! Only the last one is a problem.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('writing a line', () => {});
//! ```

/// What:
/// Writing and its problems.
/// Why:
/// The tests need something that cannot be written to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Writable } from 'node:stream';
/// ```
use std::io::{
    self,
    ErrorKind,
    Write,
};

/// What:
/// The function under test.
/// Why:
/// Every test writes a line with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeALine } from './lines_for_a_person.ts';
/// ```
use super::write_a_line;

/// Something that refuses every byte with the same problem.
struct Refuses(ErrorKind);

/// Being written to is all it can do.
impl Write for Refuses {
    /// Refuses.
    fn write(
        &mut self,
        _bytes: &[u8],
    ) -> io::Result<usize> {
        return Err(self.0.into());
    }

    /// There is never anything to pass on.
    fn flush(&mut self) -> io::Result<()> {
        return Ok(());
    }
}

/// The line arrives with its line break.
#[test]
fn a_line_arrives() {
    let mut out: Vec<u8> = Vec::new();
    write_a_line(&mut out, "é is there").expect("can be written");
    assert_eq!(out, "é is there\n".as_bytes());
}

/// A reader that has gone is no problem,
/// and a full disk is one.
#[test]
fn only_a_gone_reader_is_no_problem() {
    assert!(write_a_line(&mut Refuses(ErrorKind::BrokenPipe), "x").is_ok());
    let full = write_a_line(&mut Refuses(ErrorKind::StorageFull), "x");
    assert_eq!(full.expect_err("is told").kind(), ErrorKind::StorageFull);
}

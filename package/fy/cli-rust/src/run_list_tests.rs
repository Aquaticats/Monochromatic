//! What:
//!     Controls for writing the function list to a stream.
//! Why:
//!     A closed pipe must end quietly,
//!     while another write failure must report a plain error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-list.test.ts: pass failing writers to the list writer
//! ```

/// What:
///     Every item in `run_list.rs`.
/// Why:
///     The controls call `write_function_paths` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runList from './run_list.ts';
/// ```
use super::*;
/// What:
///     `io` supplies `ErrorKind` and `Error` for the test writers.
/// Why:
///     The writer distinguishes `BrokenPipe` from another stream failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error` with a `code`.
/// ```
use std::io;

/// What:
///     A writer that records how many write and flush calls it receives.
/// Why:
///     The listing must write once with the complete text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingWriter {
///   writes = 0;
///   flushes = 0;
///   text = '';
///   write(chunk: string) { this.writes++; this.text += chunk; }
///   flush() { this.flushes++; }
/// }
/// ```
struct RecordingWriter {
    /// Number of `write` calls received.
    writes: usize,
    /// Number of `flush` calls received.
    flushes: usize,
    /// Bytes received so far.
    bytes: Vec<u8>,
}

/// What:
///     `impl Write for RecordingWriter` stores bytes and counts calls.
/// Why:
///     The success control checks both the output and the single write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Class methods in RecordingWriter.
/// ```
impl Write for RecordingWriter {
    /// What:
    ///     Appends the incoming bytes and counts this write.
    /// Why:
    ///     The control counts writes to prove the list is written once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(chunk: Uint8Array): number { this.writes++; this.bytes.push(...chunk); return chunk.length; }
    /// ```
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        self.writes += 1;
        self.bytes.extend_from_slice(buffer);
        return Ok(buffer.len());
    }

    /// What:
    ///     Counts one flush call and succeeds.
    /// Why:
    ///     The control checks that the writer is flushed after its single write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void { this.flushes++; }
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        return Ok(());
    }
}

/// What:
///     A writer that fails on `write` or `flush` with a chosen error kind.
/// Why:
///     The broken-pipe and other-error cases must take different paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FailingWriter {
///   constructor(private kind: string, private failOnFlush: boolean) {}
///   write() { if (!this.failOnFlush) throw new Error(this.kind); return 0; }
///   flush() { if (this.failOnFlush) throw new Error(this.kind); }
/// }
/// ```
struct FailingWriter {
    /// Error kind returned by the failing stream operation.
    kind: io::ErrorKind,
    /// True to fail in `flush`,
    /// false to fail in `write`.
    fail_on_flush: bool,
}

/// What:
///     `impl Write for FailingWriter` returns the configured failure.
/// Why:
///     The controls exercise each error branch of the list writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Class methods in FailingWriter.
/// ```
impl Write for FailingWriter {
    /// What:
    ///     Fails in `write` unless the failure is configured for `flush`.
    /// Why:
    ///     This covers a stream that rejects the bytes immediately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(): number { if (!this.failOnFlush) throw new Error(this.kind); return 1; }
    /// ```
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        if self.fail_on_flush {
            return Ok(buffer.len());
        }
        return Err(io::Error::new(self.kind, "write failed"));
    }

    /// What:
    ///     Fails in `flush` when configured for it.
    /// Why:
    ///     This covers a stream that accepts bytes but rejects the final flush.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void { if (this.failOnFlush) throw new Error(this.kind); }
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        if self.fail_on_flush {
            return Err(io::Error::new(self.kind, "flush failed"));
        }
        return Ok(());
    }
}

/// What:
///     Checks that paths are joined into one write and flushed.
/// Why:
///     Writing once is what lets a closed pipe fail on a single call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writer = new RecordingWriter();
/// writeFunctionPaths(writer, ['alpha', 'beta']);
/// expect(writer.text).toBe('alpha\nbeta\n');
/// expect(writer.writes).toBe(1);
/// expect(writer.flushes).toBe(1);
/// ```
#[test]
fn the_list_is_written_once_and_flushed() {
    // `RecordingWriter` starts with zero writes and empty bytes.
    let mut writer = RecordingWriter {
        writes: 0,
        flushes: 0,
        bytes: Vec::new(),
    };
    // `vec!` supplies two paths in sorted order.
    let paths: Vec<String> = vec![String::from("alpha"), String::from("beta")];
    // `expect` unwraps the successful write.
    write_function_paths(&mut writer, &paths).expect("the recording writer accepts the list");
    assert_eq!(
        String::from_utf8(writer.bytes).expect("the output is UTF-8"),
        "alpha\nbeta\n"
    );
    assert_eq!(writer.writes, 1);
    assert_eq!(writer.flushes, 1);
}

/// What:
///     Checks that `BrokenPipe` is quiet and other write errors are reported.
/// Why:
///     A closed pipe ends the listing successfully,
///     while a real output failure must not be hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => writeFunctionPaths(brokenPipeWriter, ['a'])).not.toThrow();
/// expect(() => writeFunctionPaths(otherErrorWriter, ['a'])).toThrow('cannot write the function list');
/// ```
#[test]
fn broken_pipe_ends_quietly_and_other_write_errors_are_reported() {
    // `vec!` supplies one path for each failing writer.
    let paths: Vec<String> = vec![String::from("alpha")];
    // The loop covers failures in both write and flush for both error kinds.
    for fail_on_flush in [false, true] {
        // A broken pipe is a clean stop in either write or flush.
        let mut broken_pipe = FailingWriter {
            kind: io::ErrorKind::BrokenPipe,
            fail_on_flush,
        };
        write_function_paths(&mut broken_pipe, &paths)
            .expect("a broken pipe ends the listing quietly");
        // Another error kind is returned as a plain tool failure.
        let mut other_error = FailingWriter {
            kind: io::ErrorKind::PermissionDenied,
            fail_on_flush,
        };
        let error = write_function_paths(&mut other_error, &paths)
            .expect_err("another write error is reported");
        assert!(
            error
                .to_string()
                .contains("cannot write the function list to standard output"),
            "the error names the failed output: {error}"
        );
    }
}

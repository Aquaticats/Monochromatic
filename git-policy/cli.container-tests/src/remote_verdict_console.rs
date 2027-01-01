//! The terminal and clock a rented gate call writes to,
//! injected so tests record exact output and step lengths without touching process state.

/// Import the wall clock pieces:
/// the process console reads the current time as a duration since the Unix epoch.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Exact terminal lines and wall-clock reading one gate program uses.
pub trait RemoteGateConsole {
    /// Print one line on standard output.
    fn stdout_line(
        &mut self,
        line: &str,
    );
    /// Print one line on standard error.
    fn stderr_line(
        &mut self,
        line: &str,
    );
    /// Everything one stage wrote,
    /// standard output first,
    /// handed over after the stage ended.
    /// A console that keeps lines takes it line by line;
    /// the process console overrides this to pass the bytes through unchanged.
    fn stage_output(
        &mut self,
        stdout: &[u8],
        stderr: &[u8],
    ) {
        for line in String::from_utf8_lossy(stdout).lines() {
            self.stdout_line(line);
        }
        for line in String::from_utf8_lossy(stderr).lines() {
            self.stderr_line(line);
        }
    }
    /// Read the wall clock in milliseconds since the Unix epoch.
    fn now_milliseconds(&mut self) -> i64;
}

/// Read the wall clock in milliseconds since the Unix epoch.
pub fn system_now_milliseconds() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => return i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
        Err(_error) => return 0,
    }
}

/// The process's own stdout and stderr with the system clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessConsole;

/// Prints lines to the process's standard output and error and reads its system clock.
impl RemoteGateConsole for ProcessConsole {
    /// What:
    ///  `fn stdout_line` prints one line on standard output.
    /// Why:
    ///  a production gate program reports its stage lines there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(line);
    /// ```
    fn stdout_line(
        &mut self,
        line: &str,
    ) {
        println!("{line}");
    }

    /// What:
    ///  `fn stderr_line` prints one line on standard error.
    /// Why:
    ///  a production gate program reports its refusals there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(line);
    /// ```
    fn stderr_line(
        &mut self,
        line: &str,
    ) {
        eprintln!("{line}");
    }

    /// Pass both streams of a stage through as the bytes they are,
    /// each flushed and ended with a line end.
    fn stage_output(
        &mut self,
        stdout: &[u8],
        stderr: &[u8],
    ) {
        /// The trait carrying `write_all` and `flush`.
        use std::io::Write;
        // Each stream is flushed before the next is written, because the gate's script reads both through one pipe.
        for (bytes, stream) in [
            (stdout, &mut std::io::stdout() as &mut dyn Write),
            (stderr, &mut std::io::stderr() as &mut dyn Write),
        ] {
            let _written = stream.write_all(bytes);
            // A last line without an end would otherwise be glued to the line printed after it.
            if !bytes.is_empty() && !bytes.ends_with(b"\n") {
                let _ended = stream.write_all(b"\n");
            }
            let _flushed = stream.flush();
        }
    }

    /// What:
    ///  `fn now_milliseconds` reads the system clock in milliseconds since the Unix epoch.
    /// Why:
    ///  a step's length is measured between two readings of this clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Date.now();
    /// ```
    fn now_milliseconds(&mut self) -> i64 {
        return system_now_milliseconds();
    }
}

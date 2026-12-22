//! Printing that survives a closed pipe.
//!
//! `println!` panics if the write fails, and one write failure is entirely
//! routine: `wfwc rule list | head`, or PowerShell's `| Select-Object -First 5`,
//! closes the read end as soon as it has what it wants. The remaining writes then
//! fail with `ERROR_NO_DATA` ("The pipe is being closed") and the process dies
//! with a Rust panic message stapled to otherwise correct output.
//!
//! Unix programs handle this by restoring the default `SIGPIPE` disposition so
//! the process is killed silently. Windows has no `SIGPIPE`, so the equivalent is
//! to write through `writeln!` and drop the error: if stdout cannot be written to,
//! there is by definition nowhere to report that.

/// `println!` that ignores write failures.
macro_rules! outln {
    () => {{
        use std::io::Write;
        let _ = writeln!(std::io::stdout());
    }};
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

/// `print!` that ignores write failures. Used where a trailing newline would be
/// wrong, such as a prompt.
macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = write!(std::io::stdout(), $($arg)*);
    }};
}

//! Unit tests for what a supervised helper inherits.

/// Imports process construction and standard streams for starting the supervisor.
use std::process::{
    Command,
    Stdio,
};

/// Imports the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the supervisor entry points under test.
use super::{
    HELPER_IGNORE_BROKEN_PIPE_VARIABLE,
    HELPER_STDERR_FILE_VARIABLE,
    SUPERVISOR_ARGUMENT,
    supervisor_program,
};

/// The bit of the `SigIgn` mask in `/proc/<pid>/status` that stands for `SIGPIPE`.
const BROKEN_PIPE_MASK: u64 = 1 << (libc::SIGPIPE - 1);

/// Runs one supervised shell that reports its ignored signals and returns that mask.
fn ignored_signals_of_a_helper(ignore_broken_pipe: bool) -> Result<u64> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is set")?;
    let report = std::path::PathBuf::from(runtime).join(format!(
        "nws-helper-signals-{}-{ignore_broken_pipe}",
        std::process::id(),
    ));
    let _ = std::fs::remove_file(&report);
    let mut command = Command::new(supervisor_program()?);
    command
        .arg(SUPERVISOR_ARGUMENT)
        .arg("/bin/sh")
        .arg("-c")
        // The absolute path reads the real grep, not a PATH wrapper that spawns it again.
        .arg("/usr/bin/grep SigIgn /proc/self/status >&2")
        .env(HELPER_STDERR_FILE_VARIABLE, &report)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if ignore_broken_pipe {
        command.env(HELPER_IGNORE_BROKEN_PIPE_VARIABLE, "1");
    }
    let mut supervisor = command.spawn().context("starting the supervisor")?;
    // Keeping the pipe open until the helper exits stops the supervisor from killing it early.
    let pipe = supervisor.stdin.take();
    supervisor.wait().context("waiting for the supervisor")?;
    drop(pipe);
    let text = std::fs::read_to_string(&report).context("reading the helper's report")?;
    let _ = std::fs::remove_file(&report);
    let mask = text.split_whitespace().nth(1).context("a SigIgn value")?;
    return u64::from_str_radix(mask, 16).context("parsing the SigIgn mask");
}

/// A helper asked to ignore broken pipes starts that way,
///  and any other helper keeps the default.
#[test]
fn a_helper_ignores_broken_pipes_only_when_asked() -> Result<()> {
    assert_eq!(
        ignored_signals_of_a_helper(true)? & BROKEN_PIPE_MASK,
        BROKEN_PIPE_MASK
    );
    assert_eq!(ignored_signals_of_a_helper(false)? & BROKEN_PIPE_MASK, 0);
    return Ok(());
}

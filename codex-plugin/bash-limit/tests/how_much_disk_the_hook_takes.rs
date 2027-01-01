//! What:
//! What one call of the hook does to the drive,
//! and whether it starts a program.
//! Why:
//! Codex runs the hook before every shell command,
//! and the person waits for it.
//! A fast drive hides the disk work it does,
//! so the work is counted and never timed:
//! each limit file and the user's unit file may be opened once,
//! looked at once and read whole once,
//! and nothing may be written or started.
//!
//! The counting is the repository's own,
//! in `package/test-harness/core`,
//! run here as a program because a Rust test cannot import it.
//! It needs Linux and `strace`.

// What:     `#![cfg(...)]` with a leading `!` keeps this whole file out of every other system's tests.
// Why:      `strace` is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

// What:     `#[allow(...)]` turns one warning off for what follows it, and `reason` says why.
// Why:      The support module also runs the hook by itself, which this test leaves to the counter.
//
// In TS you'd write (pseudocode):
// ```ts
// // eslint-disable-next-line no-unused-vars -- reason
// import * as support from './support';
// ```
#[allow(
    dead_code,
    reason = "the counter runs the hook, so the direct runners are not used here"
)]
mod support;

use std::{
    fs,
    io,
    io::Write,
    process::{
        Command,
        Stdio,
    },
};

/// The program that counts,
/// by its source.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// The files of the slice folder the hook cannot answer without:
/// one for each limit.
const LIMIT_FILES: [&str; 4] = ["memory.max", "memory.swap.max", "pids.max", "cpu.max"];

#[test]
fn the_hook_reads_each_limit_file_once_and_starts_nothing() -> io::Result<()> {
    // What:     `?` gives the value of a success and returns a failure to the caller at once.
    //           `canonicalize` follows every link in a path.
    // Why:      The counter names files as the system does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = realpathSync(process.env.CARGO_TARGET_TMPDIR);
    // ```
    let home = fs::canonicalize(env!("CARGO_TARGET_TMPDIR"))?;
    let slice = support::fixture_in(&home)?;
    let slice_name = slice.to_str().ok_or_else(|| {
        return io::Error::other("fixture path encoding");
    })?;
    let mut counter = Command::new("node");
    // What:     `.arg` adds one argument and `.args` a list of them.
    // Why:      The counter takes the folder to count,
    //           the files the hook cannot do without, and then the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [COUNTER, '--what', 'one call of the hook', '--folder', slice];
    // ```
    counter
        .arg(COUNTER)
        .args(["--what", "one call of the hook", "--folder"])
        .arg(&slice);
    for name in LIMIT_FILES {
        counter.arg("--must-open").arg(slice.join(name));
    }
    counter
        .arg("--must-open")
        .arg(support::unit_path(&slice)?)
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_codex-bash-limit"))
        .args(["--hook", slice_name])
        .env("HOME", &slice)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("XDG_RUNTIME_DIR")
        .current_dir(&slice)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = counter.spawn()?;
    // What:     `take` moves the pipe out of the child, so it is closed when `pipe` goes out of use
    //           at the end of the block.
    // Why:      The hook reads its event until the input ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin.end(event);
    // ```
    {
        let mut pipe = child.stdin.take().ok_or_else(|| {
            return io::Error::other("counter stdin pipe missing");
        })?;
        pipe.write_all(support::event("true")?.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // What:     `from_utf8_lossy` reads bytes as text.
    // Why:      A hook that refused early would read little and prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(stdout.includes('"permissionDecision":"allow"'));
    // ```
    let answer = String::from_utf8_lossy(&output.stdout);
    assert!(
        answer.contains("\"permissionDecision\":\"allow\""),
        "the counted call did not allow its command: {answer}"
    );
    return fs::remove_dir_all(&slice);
}

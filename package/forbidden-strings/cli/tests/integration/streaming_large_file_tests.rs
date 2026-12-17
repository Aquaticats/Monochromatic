//! What:
//!  The large-text-file half of the binary boundary:
//!  a NUL-free file far larger than one worker's address-space allowance is streamed
//!  to the last line instead of being held whole in memory.
//! Why:
//!  The scan used to read every NUL-free file into one `Vec` per rayon worker,
//!  so a multi-gigabyte tracked text file could exhaust host memory during `--all`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // streaming-large-file.test.ts: one child under an address-space cap finds the tail secret
//! ```

use std::fs;
use std::io::Write;
use std::process::Command as ProcessCommand;

use crate::{
    BIN,
    Command,
    unique_tmp,
};

/// One repeated fixture line's byte length.
///
/// One kibibyte keeps the fixture's line count small while still crossing many read chunks.
const FIXTURE_LINE_BYTES: usize = 1024;

/// The fixture file's size in bytes.
///
/// Eight mebibytes exceeds the process's address-space cap below,
/// so a whole-file read fails before the tail secret is scanned.
const FIXTURE_FILE_BYTES: usize = 8 * 1024 * 1024;

/// The address-space limit,
/// in bytes,
/// placed on the spawned scanner.
///
/// Measured on this host:
/// the old whole-file scan of an eight-mebibyte text file fails under this 24 MiB cap with `read error: out of memory`,
/// while the streaming scan finishes below it.
const ADDRESS_SPACE_LIMIT_BYTES: u64 = 24 * 1024 * 1024;

/// The one-byte fill of every repeated fixture line.
const FIXTURE_FILL_BYTE: u8 = b'b';

/// The deny-listed literal placed on the final line.
const TAIL_SECRET: &str = "SECRET_NEEDLE_XYZ_LONG_ENOUGH";

/// How many physical lines a fixture of the stated size holds.
///
/// Derived from the file size and line width so the tail secret's expected one-based line number follows the fixture constants.
const FIXTURE_LINE_COUNT: usize = FIXTURE_FILE_BYTES / FIXTURE_LINE_BYTES;

/// What:
///  Writes a NUL-free text fixture of repeated full lines followed by one secret line.
/// Why:
///  The scanner's streaming path must find a match after many chunk boundaries without keeping the whole file resident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLargeTextFixture(path: string): void { ... }
/// ```
fn write_large_text_fixture(path: &std::path::Path) {
    let file = fs::File::create(path).expect("create large text fixture");
    let mut writer = std::io::BufWriter::new(file);
    let mut line: Vec<u8> = vec![FIXTURE_FILL_BYTE; FIXTURE_LINE_BYTES - 1];
    line.push(b'\n');
    for _ in 0..FIXTURE_LINE_COUNT {
        writer.write_all(&line).expect("write fixture line");
    }
    writer.write_all(TAIL_SECRET.as_bytes()).expect("write tail secret");
    writer.write_all(b"\n").expect("write tail newline");
    writer.flush().expect("flush large text fixture");
}

/// What:
///  Limits the spawned scanner's address space before exec.
/// Why:
///  A whole-file read needs more address space than the cap,
///  so the test fails against the old read loop and passes when the file is streamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// command.preExec(() => setrlimit(RLIMIT_AS, ADDRESS_SPACE_LIMIT_BYTES));
/// ```
#[cfg(unix)]
fn limit_address_space(command: &mut ProcessCommand) {
    use std::os::unix::process::CommandExt;

    // SAFETY: `pre_exec` registers a hook that runs only in the forked child before exec, and `setrlimit` is async-signal-safe and writes only the child's own limit.
    unsafe {
        command.pre_exec(|| {
            let requested = libc::rlimit {
                rlim_cur: ADDRESS_SPACE_LIMIT_BYTES,
                rlim_max: ADDRESS_SPACE_LIMIT_BYTES,
            };
            if libc::setrlimit(libc::RLIMIT_AS, &requested) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            return Ok(());
        });
    }
}

// What:     `#[test] #[cfg(unix)] fn large_text_file_is_scanned_under_a_bounded_address_space()`
//           runs the scanner over an eight-mebibyte text file under a 24 MiB address-space cap.
// Why:      Inputs a very large file with its secret at the end; the whole-file read failed under the cap with a read error, while the streaming scan reports the exact last line and exits non-zero as a finding.
//
// In TS you'd write (pseudocode):
// ```ts
// test("large text file is scanned under a bounded address space", () => { ... });
// ```
#[test]
#[cfg(unix)]
fn large_text_file_is_scanned_under_a_bounded_address_space() {
    let dir = unique_tmp("stream-large-file",);
    let rules = dir.join("rules.txt",);
    fs::write(&rules, "SECRET_NEEDLE_XYZ_LONG_ENOUGH\n",).expect("write rules");
    let target = dir.join("large_streaming.txt",);
    write_large_text_fixture(&target,);

    let mut command = Command::configured(BIN,);
    // One scan thread: each thread's stack counts against the address space too, and a computer with 32 processors
    // starts 32 of them, which do not fit under the cap. The cap is for the file, not for the threads.
    command.env("RAYON_NUM_THREADS", "1",);
    limit_address_space(&mut command,);
    let output = command
        .args(["--rules"])
        .arg(&rules)
        .arg(&target)
        .output()
        .expect("spawn binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let expected_hit = format!("large_streaming.txt:{} rule=0", FIXTURE_LINE_COUNT + 1);
    assert_eq!(
        output.status.code(),
        Some(1,),
        "the tail secret is a finding (exit 1), not a read error.\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        stderr,
    );
    assert!(
        stderr.contains(&expected_hit),
        "the final line must be reported with its file-wide line number {expected_hit}; got: {stderr}",
    );
    assert!(
        !stderr.contains("read error"),
        "the large file must be streamed rather than fail its read; got: {stderr}",
    );

    let _ = fs::remove_dir_all(&dir,);
}

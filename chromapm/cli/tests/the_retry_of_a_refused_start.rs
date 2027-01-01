//! What:
//! The one test of the retry of a refused start that needs the kernel's own "Text file busy" refusal,
//! made on this test's own process and in its own scratch folder:
//! a start refused that way is tried again and starts when the holder lets the file go.
//! Why:
//! Every other test of the retry injects an error of the busy-file kind,
//! which shows what the loop does with an error and not that the kernel's own answer takes that path.
//! The holder has to be a child process:
//! a write descriptor this test process opened would be inherited by every child another test thread
//! forks and would refuse their starts too (issue 6527,
//! `doc/troubleshooting/shadow-tests-that-write-a-program-and-start-it-are-refused-with-etxtbsy.md`).
//! The file is written by a child process for the same reason.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/the-retry-of-a-refused-start.test.ts
//! test('a busy refusal is tried again and the program starts', () => { ... });
//! ```

use monochromatic_empty_home as _;

use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    ExitStatus,
};
use std::time::Duration;

use chromapm::start_retry::{
    BUSY_FILE_TERMS,
    ONLY_BUSY_FILE_RETRIED,
    RetryReport,
    retry_refused_start_with,
};

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// The holder of a program file a test starts while it is being written,
/// shared with the crate's other test binaries.
#[path = "held_programs/through_a_child_process.rs"]
mod held_programs;

use held_programs::{
    hold_open_for_writing,
    hold_open_until,
};
use through_a_child_process::write_program;

/// What:
/// How long the control's holder keeps the program open for writing.
/// Why:
/// The control states from this hold that the refusal came while the file was still being written:
/// a retry that swallowed the refusal would still be inside the hold,
/// and the holder is still running when the call answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_FOR_THE_CONTROL = 1_000;
/// ```
const HELD_FOR_THE_CONTROL: Duration = Duration::from_secs(1);

/// What:
/// One empty directory in the build output,
/// removed when the returned guard drops,
/// however the test ends.
/// Why:
/// The program this test writes and holds belongs to this test alone,
/// and `CARGO_TARGET_TMPDIR` is the build's own directory rather than the system temporary one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = fs.mkdtempSync(path.join(TARGET_TMPDIR, 'busy-start-'));
/// ```
fn fixture_root() -> tempfile::TempDir {
    return tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
}

/// What:
/// A script the kernel can refuse to start:
/// a file it starts by its own name,
/// whose first line names an interpreter that is there.
/// Why:
/// `execve` refuses this file itself while it is open for writing,
/// so the test needs no interpreter to be held and names nothing of this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeProgram(path.join(root, 'program'), '#!/bin/sh\nexit 0\n');
/// ```
fn a_startable_program(root: &Path) -> PathBuf {
    let program: PathBuf = root.join("program");
    // What:     `write_program` writes the bytes through a child process, so this test holds no write descriptor
    //           on the file it is about to start.
    // Why:      A descriptor here would be inherited by a child another test thread forks (issue 6527).
    write_program(&program, b"#!/bin/sh\nexit 0\n");
    return program;
}

/// What:
/// One attempt to start `program`,
/// which the retry repeats while the kernel refuses it.
/// Why:
/// `Command::status` waits for the program,
/// so an attempt answers a finished program and leaves no child behind;
/// the retry asks only whether the start happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = () => spawnSync(program);   // throws when the start is refused
/// ```
fn start_once(program: &Path) -> std::io::Result<ExitStatus> {
    return Command::new(program).status();
}

/// What:
/// The control arm:
/// the same file,
/// held for the whole call,
/// is refused as busy,
/// which is what proves the arm below was refused for that reason and not for another.
/// Why:
/// A test whose first attempt was never refused would pass on a retry that carried nothing.
#[test]
fn the_same_file_held_for_the_whole_call_is_refused_as_busy() {
    let root: tempfile::TempDir = fixture_root();
    let program: PathBuf = a_startable_program(root.path());

    let mut holder = hold_open_until(&program, HELD_FOR_THE_CONTROL);
    let refused: std::io::Result<ExitStatus> = retry_refused_start_with(
        ONLY_BUSY_FILE_RETRIED,
        &mut |_delay: Duration| {},
        &mut || return start_once(&program),
    )
    .0;

    let error: std::io::Error = refused.expect_err("the file is being written for every try");
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::ExecutableFileBusy,
        "{error}"
    );
    assert!(
        holder.still_holding(),
        "the retry gave up while the file was still being written instead of waiting for the holder"
    );
}

/// What:
/// A start the kernel refuses as busy is tried again,
/// and the program starts on the first try after the holder lets the file go.
/// Why:
/// This is the failure the retry exists for:
/// the file is free a millisecond later,
/// and the released tool reported it as a permanent failure with advice to run the command again.
#[test]
fn a_start_the_kernel_refuses_as_busy_starts_on_a_later_try_once_the_file_is_free() {
    let root: tempfile::TempDir = fixture_root();
    let program: PathBuf = a_startable_program(root.path());

    let mut releasing: Option<held_programs::HeldOpenForWriting> =
        Some(hold_open_for_writing(&program));
    let mut pauses: Vec<Duration> = Vec::new();
    let (outcome, report): (std::io::Result<ExitStatus>, RetryReport) = retry_refused_start_with(
        ONLY_BUSY_FILE_RETRIED,
        // What:     The first pause drops the holder, which lets the file go before the next try.
        // Why:      The refusal is the kernel's own, and the release has to land between two tries for the test
        //           to be about the retry instead of a race.
        &mut |delay: Duration| {
            pauses.push(delay);
            drop(releasing.take());
        },
        &mut || return start_once(&program),
    );

    let started: ExitStatus = outcome.expect("the second try starts the program");
    assert!(started.success(), "{started}");
    assert_eq!(
        report.file_busy.refusals, 1,
        "the first try is refused as busy and the second starts it"
    );
    assert_eq!(pauses, vec![BUSY_FILE_TERMS.first_pause]);
    assert_eq!(report.file_busy.paused, BUSY_FILE_TERMS.first_pause);
    assert_eq!(
        report.process_limit,
        chromapm::start_retry::RetryTally::default(),
        "the busy file's retry is what carried this start"
    );
}

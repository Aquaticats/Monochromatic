//! A disposable cargo metadata or tree command for the sidecar integration tests.
//! Reads the prerecorded outcome beside its temporary link and records the exact arguments and directory there.
//! Never reads a real workspace or runs Cargo.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the process calls that end the stand-in by a signal.
///
/// What:
///     `getpid` answers this process's number,
///     `kill_process` sends one signal to one process,
///     and `Signal` names one Unix signal;
///     their sibling `rustix::process::kill_current_process_group` would signal a whole group.
/// Why:
///     a recorded `SIGTERM` outcome makes the stand-in end by that signal,
///     so the test sees a signaled child rather than a nonzero exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGTERM');
/// ```
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// Import serde's reading and writing traits.
///
/// What:
///     `Deserialize` rebuilds `Outcome` from the recorded `outcome.json`,
///     and `Serialize` writes `Invocation` out;
///     their sibling a hand-built parser would drift from the recorded file shape.
/// Why:
///     the test prepares one response and reads back one invocation per case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('outcome.json', 'utf8')); JSON.stringify(invocation);
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the file handle type.
///
/// What:
///     `File` is an open file handle that reads or writes one file;
///     its sibling `std::fs::read_to_string` reads text only and cannot create a file exclusively.
/// Why:
///     `File::open` reads the recorded response,
///     and `File::create_new` makes `invocation.json` once so a second call fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::File;
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     the stand-in writes the recorded stdout and stderr bytes with no added newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(response.stdout);
/// ```
use std::io::Write;
/// Import the owned path type.
///
/// What:
///     `PathBuf` is an owned growable filesystem path;
///     its sibling `Path` is a borrowed view that cannot be stored alone in a record.
/// Why:
///     the invocation record keeps the working folder as a `PathBuf` past the call that read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathBuf } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` returns the recorded exit status as the process status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = response.status;
/// ```
use std::process::ExitCode;

/// What:
///     `Outcome` is the prerecorded answer one case expects from cargo:
///     the text of both streams,
///     the exit status and an optional signal that ends the call.
/// Why:
///     the integration test writes one answer beside the stand-in's link
///     and then compares the parent's observation with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { stdout: string; stderr: string; status: number; signal?: string };
/// ```
#[derive(Deserialize)]
struct Outcome {
    /// The text the stand-in writes to standard output before it ends.
    stdout: String,
    /// The text the stand-in writes to standard error before it ends.
    stderr: String,
    /// The normal exit status the stand-in answers,
    /// which a recorded signal overrides.
    status: u8,
    /// The signal name that ends the call instead of an exit,
    /// or nothing for a normal exit.
    signal: Option<String>,
}

/// What:
///     `Invocation` is the one request this stand-in wrote down:
///     the folder it ran in and the arguments after the program name.
/// Why:
///     the test checks that the wrapper asked cargo the exact words and directory it was meant to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { cwd: string; args: string[] };
/// ```
#[derive(Serialize)]
struct Invocation {
    /// The working folder the caller started the stand-in in.
    cwd: PathBuf,
    /// The arguments after the program name,
    /// in the order given.
    args: Vec<String>,
}

/// What:
///     read the recorded answer beside the stand-in's link,
///     write the invocation once to `invocation.json`,
///     print the recorded streams and end by the recorded signal or status.
/// Why:
///     this executable answers as cargo for one sidecar fixture case without reading a workspace or running Cargo,
///     and its invocation file proves what the wrapper asked for.
/// A second call in the same case folder panics at `create_new`,
/// since one invocation per case is expected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = JSON.parse(readFileSync(join(fixture, 'outcome.json'), 'utf8'));
/// writeFileSync(join(fixture, 'invocation.json'), JSON.stringify({ cwd, args }));
/// process.stdout.write(outcome.stdout); process.stderr.write(outcome.stderr);
/// process.exitCode = outcome.status;
/// ```
fn main() -> ExitCode {
    let mut words = std::env::args();
    let link = PathBuf::from(words.next().expect("test program path"));
    let fixture = link.parent().expect("the case directory");
    let input = File::open(fixture.join("outcome.json")).expect("the test prepared a response");
    let response: Outcome = serde_json::from_reader(input).expect("recorded cargo output");
    let request = Invocation {
        cwd: std::env::current_dir().expect("test directory"),
        args: words.collect(),
    };
    let destination =
        File::create_new(fixture.join("invocation.json")).expect("one request per case");
    serde_json::to_writer(destination, &request).expect("record the cargo invocation");
    std::io::stdout()
        .write_all(response.stdout.as_bytes())
        .expect("recorded stdout");
    std::io::stderr()
        .write_all(response.stderr.as_bytes())
        .expect("recorded stderr");
    if let Some(signal) = response.signal {
        assert_eq!(signal, "SIGTERM");
        kill_process(getpid(), Signal::TERM).expect("terminate only the disposable process");
        return ExitCode::FAILURE;
    }
    return ExitCode::from(response.status);
}

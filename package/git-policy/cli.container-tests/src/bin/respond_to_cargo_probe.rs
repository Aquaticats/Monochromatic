//! A disposable cargo metadata or tree command for the sidecar integration tests.
//! Reads the prerecorded outcome beside its temporary link and records the exact arguments and directory there.
//! Never reads a real workspace or runs Cargo.

use rustix::process::{getpid, kill_process, Signal};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Deserialize)]
struct Outcome {
    stdout: String,
    stderr: String,
    status: u8,
    signal: Option<String>,
}

#[derive(Serialize)]
struct Invocation {
    cwd: PathBuf,
    args: Vec<String>,
}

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
    let destination = File::create_new(fixture.join("invocation.json")).expect("one request per case");
    serde_json::to_writer(destination, &request).expect("record the cargo invocation");
    std::io::stdout().write_all(response.stdout.as_bytes()).expect("recorded stdout");
    std::io::stderr().write_all(response.stderr.as_bytes()).expect("recorded stderr");
    if let Some(signal) = response.signal {
        assert_eq!(signal, "SIGTERM");
        kill_process(getpid(), Signal::TERM).expect("terminate only the disposable process");
        return ExitCode::FAILURE;
    }
    return ExitCode::from(response.status);
}

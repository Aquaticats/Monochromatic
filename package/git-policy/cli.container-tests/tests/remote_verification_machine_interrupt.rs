//! The production interrupt notice watch in a disposable child probe.

#[path = "remote_verification_machine_support/scratch.rs"]
mod scratch;
#[path = "remote_verification_machine_support/case_paths.rs"]
mod case_paths;
#[path = "remote_verification_machine_support/json_object.rs"]
mod json_object;

use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::io::{
    BufRead,
    BufReader,
    Read,
};
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rustix::process::{
    Pid,
    Signal,
    kill_process,
};

use git_policy_cli_container_tests::remote_machine_interrupt_notice::interrupt_notice_line;

use case_paths::CasePaths;
use json_object::object_value;

fn probe_command(
    paths: &CasePaths,
    backend: &str,
    records: &PathBuf,
) -> Child {
    let runtime: PathBuf = paths.root.path().join("runtime");
    let temporary: PathBuf = paths.root.path().join("tmp");
    for directory in [&runtime, &temporary, records] {
        fs::create_dir_all(directory.as_path()).expect("probe folder is made");
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_remote_verification_machine_probe"));
    command.args([
        "interrupt",
        "--name",
        "zh-r1",
        "--backend",
        backend,
        "--log-dir",
        paths.logs.to_string_lossy().as_ref(),
    ]);
    command.env_clear();
    command.env("PATH", paths.bin.to_string_lossy().as_ref());
    command.env("HOME", paths.root.path().join("home").to_string_lossy().as_ref());
    command.env("XDG_RUNTIME_DIR", runtime.to_string_lossy().as_ref());
    command.env("TMPDIR", temporary.to_string_lossy().as_ref());
    command.env("MVM_PROVIDER_RECORDS_DIR", records.to_string_lossy().as_ref());
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn().expect("probe starts");
}

fn wait_for_ready(mut child: Child) -> (Child, Pid) {
    let pid_value: i32 = i32::try_from(child.id()).expect("child pid fits");
    let pid: Pid = Pid::from_raw(pid_value).expect("child pid is positive");
    let stdout = child.stdout.take().expect("probe stdout pipe");
    let (ready_tx, ready_rx) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let _read = reader.read_line(&mut line);
        let _sent = ready_tx.send(line);
    });
    let line = match ready_rx.recv_timeout(Duration::from_secs(10)) {
        Ok(line) => line,
        Err(_error) => {
            let _killed = kill_process(pid, Signal::KILL);
            let _waited = child.wait();
            let _joined = reader.join();
            panic!("probe did not announce readiness");
        }
    };
    let _joined = reader.join();
    assert_eq!(line.trim(), "ready");
    return (child, pid);
}

fn run_signal_case(
    prefix: &str,
    backend: &str,
    provider_record: Option<&str>,
) -> (ExitStatus, String) {
    let paths: CasePaths = CasePaths::new(prefix, &object_value(Vec::new()));
    let records: PathBuf = paths.root.path().join("provider-records");
    let spawned: Child = probe_command(&paths, backend, &records);
    let (mut child, pid) = wait_for_ready(spawned);
    if let Some(content) = provider_record {
        fs::write(records.join("zh-r1.json"), content).expect("provider record is written");
    }
    kill_process(pid, Signal::TERM).expect("signal reaches the probe");
    let stderr = child.stderr.take().expect("probe stderr pipe");
    let (done_tx, done_rx) = mpsc::channel();
    let waiter = thread::spawn(move || {
        let status = child.wait();
        let mut text = String::new();
        let mut pipe = stderr;
        let _read = pipe.read_to_string(&mut text);
        let _sent = done_tx.send((status, text));
    });
    let (status, stderr_text) = match done_rx.recv_timeout(Duration::from_secs(10)) {
        Ok(result) => result,
        Err(_error) => {
            let _killed = kill_process(pid, Signal::KILL);
            let _joined = waiter.join();
            panic!("probe did not end after SIGTERM");
        }
    };
    let _joined = waiter.join();
    return (status.expect("probe ended"), stderr_text);
}

#[test]
fn remote_verification_machine_interrupt_watch_announces_provider_and_ends_by_signal() {
    let (status, stderr) = run_signal_case("interrupt-libvirt", "libvirt", None);
    assert_eq!(status.signal(), Some(Signal::TERM.as_raw()));
    let remove_words = vec![String::from("--backend"), String::from("libvirt")];
    let expected: String = interrupt_notice_line(
        "SIGTERM",
        "zh-r1",
        "libvirt",
        remove_words.as_slice(),
    );
    assert_eq!(stderr, format!("{expected}\n"));

    let (virtual_status, virtual_stderr) = run_signal_case(
        "interrupt-virtual",
        "local-beam-gcloud",
        Some("{\"provider\":\"beam\"}\n"),
    );
    assert_eq!(virtual_status.signal(), Some(Signal::TERM.as_raw()));
    let virtual_words = vec![
        String::from("--backend"),
        String::from("local-beam-gcloud"),
    ];
    let expected_virtual: String = interrupt_notice_line(
        "SIGTERM",
        "zh-r1",
        "beam",
        virtual_words.as_slice(),
    );
    assert_eq!(virtual_stderr, format!("{expected_virtual}\n"));
}

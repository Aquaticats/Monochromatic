//! What:
//!     Ctrl-C and SIGKILL at each create step.
//! Why:
//!     A stopped create leaves no machine nobody knows of.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman-create.test.ts: interrupt cases.
//! ```

/// Import the process-group helpers.
/// What:
///     `signal_group` signals a started program's process group,
///     `spawn_held` starts it and waits for the hold file,
///     and `wait_for_signal` answers the signal that ended it.
///     Their siblings are the sandbox builders in `support`.
/// Why:
///     These cases signal the exact process group they started.
use crate::support::signals::{
    signal_group,
    spawn_held,
    wait_for_signal,
};
/// Import the sandbox and process helpers the stop cases use.
/// What:
///     `BIN` is the built binary,
///     `make_sandbox` builds one case's folders,
///     and the signal helpers start and end a child.
///     Their siblings are the comparison helpers in the same module.
/// Why:
///     Each stop case runs the Rust program over its own stand-in world.
use crate::support::{
    BIN,
    Sandbox,
    cli_path,
    container_count,
    make_sandbox,
    node_on_path,
    program_command,
    records_snapshot,
};
/// Import the path names the cases use.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The cases name the built binary,
///     Node and the checkout path.
use std::path::{
    Path,
    PathBuf,
};
/// Import the running child type.
/// What:
///     `Child` is a running process.
///     Its siblings `Command` and `Output` build and read one.
/// Why:
///     The stop cases spawn a held child and wait for the signal that ended it.
use std::process::Child;

/// Ctrl-C at the ps,
/// create and start steps leaves no container and no record in the Rust world.
#[test]
fn ctrl_c_at_each_step_leaves_no_machine_behind() {
    let cases: [(&str, &str); 4] = [
        ("hold-ps", "holding-ps"),
        ("hold-create", "holding-create"),
        ("hold-start", "holding-start"),
        ("hold-start-after", "holding-start"),
    ];
    for (mode, hold_file) in cases {
        let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-ctrl-c-", mode);
        let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-ctrl-c-ts-", mode);
        let node: PathBuf = node_on_path();
        let cli_text: String = cli_path()
            .to_str()
            .expect("the checkout path must be UTF-8")
            .to_owned();
        let rust_command = program_command(
            Path::new(BIN),
            &[],
            &["create", "pc-test"],
            &rust_sandbox,
            mode,
            &[],
        );
        let mut rust_child: Child = spawn_held(rust_command, &rust_sandbox, hold_file);
        let pid = rust_child.id();
        signal_group(pid, libc::SIGINT);
        let rust_signal: i32 = wait_for_signal(&mut rust_child);
        assert_eq!(
            rust_signal,
            libc::SIGINT,
            "Rust must end with SIGINT at {mode}"
        );
        let ts_command = program_command(
            node.as_path(),
            &[cli_text.as_str()],
            &["create", "pc-test"],
            &ts_sandbox,
            mode,
            &[],
        );
        let mut ts_child: Child = spawn_held(ts_command, &ts_sandbox, hold_file);
        let ts_pid = ts_child.id();
        signal_group(ts_pid, libc::SIGINT);
        let _ts_signal: i32 = wait_for_signal(&mut ts_child);
        assert_eq!(
            container_count(rust_sandbox.state.as_path()),
            0,
            "Rust must leave no container after Ctrl-C at {mode}"
        );
        assert!(
            container_count(rust_sandbox.state.as_path())
                <= container_count(ts_sandbox.state.as_path()),
            "Rust must leave no more than today's program at {mode}"
        );
        assert!(
            records_snapshot(rust_sandbox.records.as_path()).is_empty(),
            "Rust must leave no record after Ctrl-C at {mode}"
        );
    }
}

/// A killed program leaves no more than today's program and no record.
#[test]
fn a_killed_program_leaves_no_more_than_todays_program() {
    let mode: &str = "hold-start-after";
    let hold_file: &str = "holding-start";
    let rust_sandbox: Sandbox = make_sandbox("mvm-podman-create-killed-", mode);
    let ts_sandbox: Sandbox = make_sandbox("mvm-podman-create-killed-ts-", mode);
    let node: PathBuf = node_on_path();
    let cli_text: String = cli_path()
        .to_str()
        .expect("the checkout path must be UTF-8")
        .to_owned();
    let rust_command = program_command(
        Path::new(BIN),
        &[],
        &["create", "pc-test"],
        &rust_sandbox,
        mode,
        &[],
    );
    let mut rust_child: Child = spawn_held(rust_command, &rust_sandbox, hold_file);
    let pid = rust_child.id();
    signal_group(pid, libc::SIGKILL);
    let rust_signal: i32 = wait_for_signal(&mut rust_child);
    assert_eq!(rust_signal, libc::SIGKILL);
    let ts_command = program_command(
        node.as_path(),
        &[cli_text.as_str()],
        &["create", "pc-test"],
        &ts_sandbox,
        mode,
        &[],
    );
    let mut ts_child: Child = spawn_held(ts_command, &ts_sandbox, hold_file);
    let ts_pid = ts_child.id();
    signal_group(ts_pid, libc::SIGKILL);
    let _ts_signal: i32 = wait_for_signal(&mut ts_child);
    assert!(
        container_count(rust_sandbox.state.as_path())
            <= container_count(ts_sandbox.state.as_path()),
        "Rust must leave no more than today's program after SIGKILL"
    );
    assert!(records_snapshot(rust_sandbox.records.as_path()).is_empty());
}

//! The runnable rented gate binary:
//! clap flags and the negative paths decided
//! before any provider,
//! machine folder or Git query is reached.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::process::Output;

use crate::remote_verdict_support::scratch_dir;

fn run_binary(
    scratch: &Path,
    args: &[&str],
) -> Output {
    let home: std::path::PathBuf = scratch.join("home");
    let runtime: std::path::PathBuf = scratch.join("runtime");
    let temporary: std::path::PathBuf = scratch.join("tmp");
    for directory in [&home, &runtime, &temporary] {
        fs::create_dir_all(directory).expect("fixture directory is made");
    }
    return Command::new(env!("CARGO_BIN_EXE_run_remote_gate"))
        .args(args)
        .current_dir(scratch)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime)
        .env("TMPDIR", temporary)
        .env("PATH", "/usr/bin:/bin")
        .env_remove("MVM_BACKEND")
        .env_remove("MVM_OVH_FLAVOR")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .output()
        .expect("binary starts");
}

#[test]
fn binary_help_lists_every_gate_flag() {
    let scratch = scratch_dir("binary-help");
    let output: Output = run_binary(scratch.path(), &["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    for flag in [
        "--backend",
        "--prefix",
        "--flavor",
        "--checks-deadline-seconds",
        "--keep-machine",
    ] {
        assert!(stdout.contains(flag), "help names {flag}");
    }
}

#[test]
fn binary_refuses_every_bad_line_before_a_machine_is_reached() {
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["gate", "zb-r1"], "--prefix"),
        (
            vec!["--prefix", "sample", "gate", "sample-r1"],
            "'sample' is not two lowercase Latin letters",
        ),
        (
            vec!["--prefix", "zb-r", "destroy", "zb-r1"],
            "'zb-r' is not two lowercase Latin letters",
        ),
        (
            vec!["--prefix", "zb-", "gate", "zc-r1"],
            "does not begin with this round's prefix",
        ),
        (
            vec!["--prefix", "zb-", "gate", "zb-r1"],
            "no backend named",
        ),
        (
            vec!["--prefix", "zb-", "--backend", "kvm", "gate", "zb-r1"],
            "unknown backend 'kvm'",
        ),
        (
            vec![
                "gate",
                "--backend",
                "beam",
                "--prefix",
                "zb-",
                "--flavor",
                "c3-16-flex",
                "zb-r1",
            ],
            "--flavor names a size in a provider's catalogue",
        ),
        (
            vec![
                "gate",
                "--backend",
                "gcloud",
                "--prefix",
                "zb-",
                "--flavor",
                "c3-16-flex",
                "zb-r1",
            ],
            "--flavor names a size in a provider's catalogue",
        ),
        (
            vec![
                "gate",
                "--backend",
                "local-beam-gcloud",
                "--prefix",
                "zb-",
                "--flavor",
                "c3-16-flex",
                "zb-r1",
            ],
            "--flavor names a size in a provider's catalogue",
        ),
        (
            vec!["--prefix", "zb-", "checks", "zb-r1"],
            "no backend named",
        ),
        (
            vec!["--prefix", "zb-", "destroy", "zb-r1"],
            "no backend named",
        ),
        (
            vec![
                "--prefix",
                "zb-",
                "--backend",
                "beam",
                "--checks-deadline-seconds",
                "0",
                "gate",
                "zb-r1",
            ],
            "--checks-deadline-seconds takes a whole number of seconds",
        ),
        (
            vec![
                "--prefix",
                "zb-",
                "--backend",
                "beam",
                "gate",
                "zb-r1",
                "extra",
            ],
            "gate takes one machine and no words after it",
        ),
    ];
    let scratch = scratch_dir("binary-refusals");
    for (args, needle) in cases {
        let output: Output = run_binary(scratch.path(), args.as_slice());
        assert_eq!(
            output.status.code(),
            Some(1),
            "case {args:?} ends one"
        );
        let stderr: String =
            String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            stderr.contains(needle),
            "case {args:?} said {stderr:?}, expected {needle:?}"
        );
    }
}

#[test]
fn binary_refuses_an_unknown_flag_through_clap() {
    let scratch = scratch_dir("binary-unknown");
    let output: Output = run_binary(
        scratch.path(),
        &["--unknown-flag", "--prefix", "zb-", "gate", "zb-r1"],
    );
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("unexpected argument"));
}

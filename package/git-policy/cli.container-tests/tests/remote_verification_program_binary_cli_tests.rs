//! Command-line handling of the runnable remote verification program entry point.

use monochromatic_empty_home as _;

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// Make one disposable folder under the crate target folder.
fn scratch_dir(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/remote-verification-program-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}

/// Run the binary in a disposable isolated folder.
fn run_binary(
    scratch: &Path,
    args: &[&str],
) -> Output {
    let home: PathBuf = scratch.join("home");
    let runtime: PathBuf = scratch.join("runtime");
    let temporary: PathBuf = scratch.join("tmp");
    for directory in [&home, &runtime, &temporary] {
        fs::create_dir_all(directory).expect("fixture directory is made");
    }
    return Command::new(env!("CARGO_BIN_EXE_run_remote_verification_program"))
        .args(args)
        .current_dir(scratch)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime)
        .env("TMPDIR", temporary)
        .env("PATH", "/usr/bin:/bin")
        .env_remove("GIT_POLICY_NATIVE_IMAGE_TAG")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .output()
        .expect("binary starts");
}

/// `--help` prints clap's help and exits zero.
#[test]
fn remote_verification_program_binary_help_names_the_program_and_exits_zero() {
    let scratch = scratch_dir("binary-help");
    let output: Output = run_binary(scratch.path(), &["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(stdout.contains("run_remote_verification_program"));
    assert!(stdout.contains("Usage:"));
}

/// An unknown option is refused through clap with status one.
#[test]
fn remote_verification_program_binary_refuses_an_unknown_flag_through_clap() {
    let scratch = scratch_dir("binary-unknown");
    let output: Output = run_binary(scratch.path(), &["--unknown-flag"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("unexpected argument"));
}

/// A stray positional word is refused through clap before any machine path is touched.
#[test]
fn remote_verification_program_binary_refuses_a_stray_word_through_clap() {
    let scratch = scratch_dir("binary-word");
    let output: Output = run_binary(scratch.path(), &["gate"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("unexpected argument"));
}

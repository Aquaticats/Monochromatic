#![allow(dead_code)]
//! What:
//!     Builds the command that starts a Podman stand-in test program with its environment.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::Sandbox;
/// Import a type the helpers in this module use.
use crate::file_sink_off;
/// Import a type the helpers in this module use.
use std::path::Path;
/// Import a type the helpers in this module use.
use std::process::Command;

/// Build the command that runs one of the two programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programCommand = (program, words, args, sandbox, extraEnv) => spawn(program, [...words, '--backend', 'podman', ...args], { env });
/// ```
pub(crate) fn program_command(
    program: &Path,
    words: &[&str],
    args: &[&str],
    sandbox: &Sandbox,
    extra_env: &[(&str, &str)],
) -> Command {
    let mut command = Command::new(program);
    command.args(words);
    command.args(["--backend", "podman"]);
    command.args(args);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("PATH", sandbox.bin.as_os_str());
    command.env("MVM_PODMAN_COMMAND", sandbox.podman_command.as_str());
    command.env("MVM_FAKE_PODMAN_DIR", sandbox.state.as_os_str());
    command.env("MVM_PROVIDER_RECORDS_DIR", sandbox.records.as_os_str());
    for (name, value) in extra_env {
        command.env(name, value);
    }
    return file_sink_off::with_file_sink_off(command);
}

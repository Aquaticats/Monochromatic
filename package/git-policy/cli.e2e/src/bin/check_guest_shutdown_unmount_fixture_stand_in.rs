//! What:
//!  The inert local stand-in for `mvm`,
//!  `node` and `tar` used by the shutdown-unmount driver fixture controls.
//! Why:
//!  The Rust tests replay the committed reference corpus without Node or shell fixture programs,
//!  and without any real guest,
//!  VM,
//!  container service,
//!  network,
//!  provider or ZFS command.
//!  One executable is symlinked under the three program names in a fixed `PATH`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inert stand-in programs answering from a fixture's answers file and recording each call
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Include the shared stand-in answer reader and call recorder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordCall } from './records.ts';
/// ```
#[path = "../../tests/check_guest_shutdown_unmount_stand_in/records.rs"]
mod records;

/// Include the inert `mvm` verbs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerMvm } from './mvm.ts';
/// ```
#[path = "../../tests/check_guest_shutdown_unmount_stand_in/mvm.rs"]
mod mvm;

/// Include the inert recipe-child `node` and host `tar` stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerNode, answerTar } from './node-and-tar.ts';
/// ```
#[path = "../../tests/check_guest_shutdown_unmount_stand_in/node_and_tar.rs"]
mod node_and_tar;

/// Import the path type.
/// What:
///     `Path` takes the file name of the symlink the supervisor invoked.
/// Why:
///     One helper executable serves `mvm`,
///     `node` and `tar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use std::path::Path;

/// Import the process exit status type.
/// What:
///     `ExitCode` reports the status each verb answers.
/// Why:
///     The shared supervisor reads the stand-in's exit status as the command answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Import standard I/O writing and exit status formatting.
/// What:
///     `io` and `Write` report a malformed stand-in invocation on standard error.
/// Why:
///     A stand-in failure must not look like a successful command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(message);
/// ```
use std::io::{
    self,
    Write,
};

/// What:
///  Dispatch by the symlinked program name to the matching stand-in verb.
/// Why:
///  One executable serves `mvm`,
///  `node` and `tar` through three fixed-`PATH` symlinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = basename(process.argv[1]);
/// if (program === 'mvm') ... else if (program === 'node') ... else if (program === 'tar') ...
/// ```
fn run() -> Result<i32, String> {
    let mut all_arguments = std::env::args_os();
    let program_path = all_arguments.next().unwrap_or_default();
    let program_name: String = Path::new(program_path.as_os_str())
        .file_name()
        .and_then(|name| return name.to_str())
        .map(str::to_owned)
        .unwrap_or_default();
    let args: Vec<String> = all_arguments
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    return match program_name.as_str() {
        "mvm" => mvm::answer_mvm(args.as_slice()),
        "node" => node_and_tar::answer_node(args.as_slice()),
        "tar" => node_and_tar::answer_tar(args.as_slice()),
        _other => Err(format!("unknown stand-in program name {program_name}")),
    };
}

/// What:
///  Run the selected stand-in verb and report its status or a helper refusal.
/// Why:
///  The shared supervisor reads the exit code as the command answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
fn main() -> ExitCode {
    return match run() {
        Ok(status) => ExitCode::from(u8::try_from(status).unwrap_or(1)),
        Err(message) => {
            let _ = writeln!(io::stderr(), "{message}");
            ExitCode::from(1)
        }
    };
}

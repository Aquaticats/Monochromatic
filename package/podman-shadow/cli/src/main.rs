//! What:
//! The program entry point.
//! It looks at the name it was started under:
//! `podman` means shadow mode;
//! anything else (`podman-shadow`) means the command-line tool.
//! Why:
//! One binary serves both roles,
//! so the link that puts it in front of podman needs no second program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const invokedAs = path.basename(process.argv[1]);
//! process.exit(invokedAs === 'podman' ? runShim(process.argv.slice(2)) : runCli(process.argv));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command-line entry point of this crate.
use podman_shadow::cli::run_cli;
/// Import the name the shadow answers to.
use podman_shadow::constants::SHADOWED_NAME;
/// Import the shadow-mode entry point.
use podman_shadow::shim::run_shim;

/// Import the process-environment module.
use std::env;
/// Import the owned operating-system text type,
/// which arguments may hold even when not valid UTF-8.
use std::ffi::OsString;
/// Import the borrowed path type to take the file name off `argv[0]`.
use std::path::Path;

/// What:
/// `fn main()` is the entry point the operating system calls.
/// Why:
/// Every run starts here and ends with either podman's status or this program's own.
fn main() {
    let all_arguments: Vec<OsString> = env::args_os().collect();
    let mut invoked_as: String = String::new();
    if let Some(file_name) = Path::new(&all_arguments[0]).file_name() {
        invoked_as = file_name.to_string_lossy().to_string();
    }
    if invoked_as == SHADOWED_NAME {
        let exit_code: i32 = run_shim(all_arguments[1..].to_vec());
        std::process::exit(exit_code);
    }
    let mut text_arguments: Vec<String> = Vec::new();
    for argument in all_arguments {
        text_arguments.push(argument.to_string_lossy().to_string());
    }
    let exit_code: i32 = run_cli(text_arguments);
    std::process::exit(exit_code);
}

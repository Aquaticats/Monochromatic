//! chromapm manages pinned tools and launches the programs installed for a checkout.
//! An adjacent launch record selects a tool.
//! Every other invocation uses the package manager command grammar.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Parse native package commands.
use chromapm::cli::run_cli;
/// An installed launcher must preserve the invoked tool's original arguments.
use chromapm::toolchain::launcher::{
    launch_record_of_current_exe,
    run_launcher,
};
/// Arguments can include paths outside Unicode.
use std::ffi::OsString;

/// What:
/// Choose a recorded launch or a chromapm command.
/// Why:
/// The basename of a symlink must never hand unknown arguments to a different package manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (record) launch(record, argv);
/// else runCli(['chromapm', ...argv.slice(1)]);
/// ```
fn main() {
    let arguments: Vec<OsString> = std::env::args_os().collect();
    if let Some(record) = launch_record_of_current_exe() {
        std::process::exit(run_launcher(&record, &arguments));
    }

    std::process::exit(run_cli(arguments));
}

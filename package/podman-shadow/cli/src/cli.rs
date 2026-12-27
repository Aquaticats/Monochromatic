//! What:
//! The command-line grammar of the binary when it is started under its own name,
//! `podman-shadow`:
//! only `--help` and `--version`.
//! Why:
//! Shadow mode passes podman's arguments through untouched,
//! so clap owns only the two words a person uses to ask what this program is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! program.name('podman-shadow').version(pkg.version).description('...');
//! ```

/// Import the trait that turns the declared options into a parser.
use clap::Parser;

/// What:
/// The options of `podman-shadow`:
/// none besides help and version.
/// Why:
/// A shadow with no commands of its own still answers by its own name,
/// so a person can tell which program is in front of podman.
#[derive(Parser)]
#[command(
    name = "podman-shadow",
    version,
    about = "Shadows podman. Started under the name `podman` it deals with five Podman quirks and then replaces itself with the real podman, keeping standard output and the exit status podman's own. Started under its own name it only answers --help and --version.",
    long_about = None,
    arg_required_else_help = true
)]
pub struct Cli {}

/// What:
/// `pub fn run_cli(arguments: Vec<String>) -> i32` parses the arguments and answers the exit code.
/// Why:
/// clap prints help and version text itself;
/// this function only maps the parsed outcome to the process's exit number.
pub fn run_cli(arguments: Vec<String>) -> i32 {
    match Cli::try_parse_from(arguments) {
        Ok(_) => return 0,
        Err(error) => {
            let code: i32 = error.exit_code();
            let _ = error.print();
            return code;
        }
    }
}

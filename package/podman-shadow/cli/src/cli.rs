//! What:
//! The command-line grammar of the binary when it is started under its own name,
//! `podman-shadow`:
//! `--help`,
//! `--version`,
//! and the `lean` subcommand that removes what Podman leaves behind.
//! Why:
//! Shadow mode passes podman's arguments through untouched,
//! so clap owns only what a person uses to ask what this program is or to run its cleanup pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! program.name('podman-shadow').version(pkg.version).description('...').command('lean');
//! ```

/// What:
/// `use clap::{Parser, Subcommand};` imports the two derive macros that read the command line from types.
/// Why:
/// `clap` is the command line library most used in Rust;
/// it writes `--help`,
/// `--version` and the refusal of a mistyped word from one description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from '@optique/run';
/// ```
use clap::{
    Parser,
    Subcommand,
};

/// What:
/// `use crate::lean::command::{LeanArguments, run_lean};` imports the `lean` subcommand's arguments and runner.
/// Why:
/// `podman-shadow lean` keeps the options and actions that were the whole program `podman-lean`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLean, type LeanArguments } from './lean/command.ts';
/// ```
use crate::lean::command::{
    LeanArguments,
    run_lean,
};

/// What:
/// The options of `podman-shadow` under its own name:
/// help and version at the top level,
/// and one subcommand.
/// Why:
/// Started as `podman` the binary is the shadow and never reaches this parser;
/// started under its own name a person runs `lean` or asks what this program is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const program = new Command().name('podman-shadow').version(version).description(about);
/// ```
#[derive(Parser)]
#[command(
    name = "podman-shadow",
    version,
    propagate_version = true,
    about = "Shadows podman. Started under the name `podman` it deals with five Podman quirks and then replaces itself with the real podman, keeping standard output and the exit status podman's own. Started under its own name it runs the `lean` subcommand, which removes what Podman leaves behind after its age.",
    long_about = None,
    arg_required_else_help = true
)]
pub struct Cli {
    /// The command to answer.
    #[command(subcommand)]
    command: Command,
}

/// What:
/// The commands `podman-shadow` knows under its own name.
/// Why:
/// `lean` carries the former `podman-lean` program's pass and its two other actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { kind: 'lean'; arguments: LeanArguments };
/// ```
#[derive(Subcommand)]
enum Command {
    /// Removes what Podman leaves behind after its age:
    /// stopped containers,
    /// working containers of ended builds,
    /// images and volumes nothing uses,
    /// and pause processes nobody needs.
    #[command(
        long_about = "Removes what Podman leaves behind after its age: stopped containers, working containers of ended builds, images and volumes nothing uses, and pause processes nobody needs. It works as the account that starts it, never as root. An image with no name and the working container of an ended build go after a day; a named image, a volume and a stopped container (counted from its end) after seven days; an image or volume that the current sources of any remembered checkout, or of --repository when given, name stays. Without a remembered checkout nothing with a name goes, and a checkout that cannot be read keeps every named image and volume in that pass.",
        after_help = "Exit status: 0 the pass ran, also when it kept everything or another pass was running; 1 Podman could not be used, no repository was found, the clock record could not be read, or a listing or removal failed; 2 the arguments were refused. service-install: 0 the units are written and, without --no-enable, the timer is enabled; 1 they are not, or the user manager kept an older copy."
    )]
    Lean(
        /// How this one pass runs,
        /// or the other action that a person named after `lean`.
        LeanArguments,
    ),
}

/// What:
/// `pub fn run_cli(arguments: Vec<String>) -> i32` parses the arguments and answers the exit code.
/// Why:
/// clap prints help and version text itself;
/// this function only maps the parsed outcome to the process's exit number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runCli(args: string[]): number
/// ```
pub fn run_cli(arguments: Vec<String>) -> i32 {
    match Cli::try_parse_from(arguments) {
        Ok(parsed) => {
            return match parsed.command {
                Command::Lean(lean_arguments) => run_lean(lean_arguments),
            };
        }
        Err(error) => {
            let code: i32 = error.exit_code();
            let _ = error.print();
            return code;
        }
    }
}

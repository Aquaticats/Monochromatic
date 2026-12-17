//! What:
//! The `search-shadow` command itself (the non-shadow mode):
//! `--help`,
//! `--version` and the `link` subcommand,
//! with the grammar owned by `clap`.
//! Why:
//! Users need a way to create the shadow links and to read what the tool does.
//! The builder API is used instead of derive macros so every line is an ordinary method call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cli.ts, with a library such as commander:
//! program.name('search-shadow').command('link').argument('<directory>');
//! ```

/// What:
/// `use clap::{Arg, Command};` imports two types from the `clap` crate
/// (a third-party library,
/// like an npm package).
/// `Command` describes a command line and `Arg` describes one argument.
/// Why:
/// We describe the grammar with them below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Argument, Command } from 'commander';
/// ```
use clap::{
    Arg,
    Command,
};

/// Imports the process-environment module (to find this executable and to read PATH).
use std::env;

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text type,
/// the one that can hold a directory name whose bytes are not valid UTF-8
/// (its sibling `String` can only hold valid UTF-8).
/// Why:
/// The command line arrives as those,
/// and `link` must act on the bytes it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv values are strings; a Buffer is the closest sibling.
/// ```
use std::ffi::OsString;

/// Imports `Path` (a borrowed read-only path) and `PathBuf` (the owned one).
use std::path::{
    Path,
    PathBuf,
};

/// Imports the shadowed tool names,
/// the cap its help names,
/// and the exit code for a bad command line.
use crate::constants::{
    MAX_OUTPUT_BYTES,
    SHADOWED_NAMES,
    USAGE_EXIT_CODE,
};

/// Imports the function that creates the shadow links and the one that answers which path of this program a link
/// should name.
use crate::link::{
    LinkReport,
    link_shadows,
    surviving_target,
};

/// Imports the writer of a path that keeps a byte which is not valid text.
use crate::readable_path::readable_path;

/// What:
/// `pub fn build_command() -> Command` declares a public function returning a `Command` description.
/// Why:
/// Both the real run and the tests need the grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildCommand(): Command { ... }
/// ```
pub fn build_command() -> Command {
    // What:     `Command::new("search-shadow")` starts the description; each `.about(...)`, `.subcommand(...)` call
    // returns the updated description (method chaining, like a TS builder). `env!("CARGO_PKG_VERSION")` is a
    // compile-time macro (the `!`) that pastes in the version from `Cargo.toml`.
    // Why:      `--help` and `--version` come for free from this description.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Command('search-shadow').description('...').version(pkg.version).addCommand(link);
    // ```
    let shadowed: String = SHADOWED_NAMES.join(", ");

    // What:     `Box::leak(text.into_boxed_str())` gives the text up to the program for good and returns a `&'static str`.
    // Why:      clap's `version` wants text that lives for the whole program (an owned `String` needs clap's `string`
    // feature, which this crate does not enable). The command is built once per process, so the leak is one
    // short string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionText = `${pkg.version}, a shadow of ${shadowed}`;
    // ```
    let version_text: &'static str = Box::leak(
        format!("{}, a shadow of {shadowed}", env!("CARGO_PKG_VERSION")).into_boxed_str(),
    );
    let link_command: Command = Command::new("link")
        .about("Create a shadow link for every shadowed tool whose real binary is on PATH in DIRECTORY; put DIRECTORY first on PATH to activate them")
        .arg(
            Arg::new("directory")
                .required(true)
                // What:     `.value_parser(clap::value_parser!(PathBuf))` makes clap hand the argument over as an
                // owned path built from the very bytes the operating system passed, instead of as text.
                // Why:      clap's default parser refuses an argument that is not valid UTF-8 with exit code 2, which
                // would refuse a directory the file system can hold and the person really named.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // .argument('<directory>', { valueParser: (raw: Buffer) => raw });
                // ```
                .value_parser(clap::value_parser!(PathBuf))
                .help("Directory that will hold the links, for example .cache/search-shadow-bin"),
        );

    // What:     The `about` text is what `search-shadow --help` prints first; the cap's figure is filled from the
    // shipped constant, and `{}` is where it goes.
    // Why:      A person who reads the shadow's own help learns that an output nothing is watching is capped, before a
    // script of theirs is cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Command('search-shadow').description(`... caps the tool's output at ${MAX_OUTPUT_BYTES} bytes ...`);
    // ```
    return Command::new("search-shadow")
        .about(format!(
            "search-shadow is a shadow: it stands in for other tools, it is not a tool of its own. It shadows {shadowed}. Started under one of those names it runs the real tool at the lowest best-effort disk priority, refuses wide rg, grep and find walks, caps the tool's standard output and standard error at {MAX_OUTPUT_BYTES} bytes each when that stream is not a terminal (one line says which stream passed), and prints one extra line on standard error after the tool's --version and one extra section on standard error after its --help. Started as search-shadow it offers the link command."
        ))
        .version(version_text)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(link_command);
}

/// What:
/// `pub fn run_cli(arguments: Vec<OsString>) -> i32` declares a public function that takes the owned list of
/// command-line arguments as operating-system text and returns the exit code.
/// `Vec<OsString>` is an owned growable list of that type;
/// its sibling `Vec<String>` can only hold valid UTF-8.
/// Why:
/// `main.rs` calls it for every invocation that is not under a shadowed name,
/// and a directory argument's bytes must reach the file system unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runCli(args: Buffer[]): number { ... }
/// ```
pub fn run_cli(arguments: Vec<OsString>) -> i32 {
    // `get_matches_from` parses the arguments; on `--help`, `--version` or a bad command line, clap prints and exits.
    let matches = build_command().get_matches_from(arguments);

    // What:     `if let Some(("link", link_matches)) = matches.subcommand()` runs the block only when the user typed the
    // `link` subcommand; `subcommand()` returns an `Option` of a (name, matches) pair, and the pattern
    // requires the name to be exactly `"link"`.
    // Why:      `link` is the only subcommand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (matches.subcommand?.name === 'link') { ... }
    // ```
    // (The second condition after `&&` reads the argument as a `PathBuf`, the type the argument's own value parser
    // above stored; `::<PathBuf>` names the type to read.)
    if let Some(("link", link_matches)) = matches.subcommand()
        && let Some(directory) = link_matches.get_one::<PathBuf>("directory")
    {
        return link_into(directory);
    }
    return USAGE_EXIT_CODE;
}

/// What:
/// `fn link_into(directory: &Path) -> i32` declares a private function taking a borrowed path and returning
/// the exit code.
/// Why:
/// It holds the `link` subcommand's work,
/// so `run_cli` stays flat,
/// and a path carries the directory's own bytes rather than text that may have lost them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkInto(directory: Buffer): number { ... }
/// ```
fn link_into(directory: &Path) -> i32 {
    // What:     `env::current_exe()` returns the path of the running binary as a `Result`; `.is_err()` asks whether it
    // failed and `.unwrap_or_default()` takes the path out (an empty path only in the failure case, which
    // the check above already returned from).
    // Why:      The links must point at this very binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = process.execPath;
    // ```
    let executable_result = env::current_exe();
    if executable_result.is_err() {
        eprintln!("search-shadow: could not find its own executable path");
        return 1;
    }
    let executable: PathBuf = executable_result.unwrap_or_default();

    // What:     `surviving_target(&executable)` answers the path a link should name: the toolchain's `current` path of
    // this installation, or the running program's own path for a standalone copy.
    // Why:      The program sits in a folder named for its version, and every install removes the folders that came
    // before it, so a link naming this path dangles at the next upgrade in every other checkout (issue 6772).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = survivingTarget(executable);
    // ```
    let target: PathBuf = surviving_target(&executable);

    // What:     `env::var_os("PATH")` reads PATH as operating-system text and answers `Option`: `Some(value)` when
    // the variable is there, whatever its bytes, and `None` when it is not there at all.
    // Why:      `env::var` refuses a value that is not valid UTF-8, and such a value still names the folders holding
    // the real tools, so `link` read an empty list and linked nothing (issue 6775).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathVariable: Buffer | undefined = process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH);
    // ```
    let path_variable: Option<OsString> = env::var_os("PATH");

    // What:     `let Some(value) = &path_variable else { ... };` names the present case `value` and runs the block
    // for the absent one, which says what is missing, prints the names it could not look for, and ends the run.
    // Why:      With no PATH there is no list of folders to look on, and a report that names every shadowed tool as
    // missing reads as "none of them is installed" unless the line says the list itself is missing (issue 6775).
    // The shadow keeps no default path of its own: searching one would find tools this run was not asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pathVariable === undefined) {
    //   console.error('PATH is not set, so no link could be looked for ...');
    //   console.log(`skipped, no real tool looked for: ${SHADOWED_NAMES.join(', ')}`);
    //   return 0;
    // }
    // ```
    let Some(value) = &path_variable else {
        eprintln!(
            "search-shadow: PATH is not set, so no link could be looked for (the shadow links themselves are skipped). The shadow keeps no default path of its own; set PATH and run `search-shadow link {}` again.",
            readable_path(directory)
        );
        println!(
            "skipped, no real tool looked for: {}",
            SHADOWED_NAMES.join(", ")
        );
        return 0;
    };

    // What:     `match link_shadows(...) { Ok(created) => ..., Err(error) => ... }` picks the branch for the
    // success or the failure case of a `Result` and names the value inside each; `value.as_os_str()` lends the owned
    // value in the borrowed form the link work reads, and `directory` is the borrowed path clap built from the
    // argument's own bytes.
    // Why:      Print what the run did on success, or explain the failure and stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let report: LinkReport;
    // try { report = linkShadows(directory, target, pathVariable); } catch (error) { console.error(...); return 1; }
    // ```
    let report: LinkReport = match link_shadows(directory, &target, value.as_os_str()) {
        Ok(created) => created,
        Err(error) => {
            eprintln!(
                "search-shadow: could not link into {}: {error}",
                readable_path(directory)
            );
            return 1;
        }
    };

    for link in &report.linked {
        println!(
            "linked {} -> {}",
            readable_path(link),
            readable_path(&target)
        );
    }
    // What:     `for repaired in &report.repaired` walks the links this run found dangling and rewrote; each
    // record names the link, the path it used to name, and the path it names now.
    // Why:      A link whose program an upgrade removed ran the next tool on PATH while it dangled, so the run
    // that mends it has to say so rather than report a link it refreshed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const repaired of report.repaired) {
    //   console.log(`repaired ${repaired.path}: the program it named (${repaired.targetItNamed}) is gone, so a search through it ran the next tool on PATH; it now names ${target}`);
    // }
    // ```
    for repaired in &report.repaired {
        println!(
            "repaired {}: the program it named ({}) is gone, so a search through it ran the next tool on PATH; it now names {}",
            readable_path(&repaired.path),
            readable_path(&repaired.target_it_named),
            readable_path(&target)
        );
    }
    for link in &report.removed {
        println!(
            "removed stale {} (its real tool is gone)",
            readable_path(link)
        );
    }
    // What:     `for link in &report.left_alone` walks the entries that stay where they are; `eprintln!`
    // prints a line to standard error (a macro, hence `!`).
    // Why:      A name this command cannot take over is the user's own file, directory or link, so it is said
    // out loud on the error stream and never deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const left of leftAlone) console.error(`left ${left} alone: not a search-shadow link`);
    // ```
    for link in &report.left_alone {
        eprintln!(
            "search-shadow: left {} alone, it is not a search-shadow link",
            readable_path(link)
        );
    }
    // What:     `if !report.skipped.is_empty()` runs only when some shadowed name got no link.
    // Why:      The list is what a person acts on, so it is printed only when it holds something.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (report.skipped.length > 0) console.log(`skipped, no real tool on PATH: ${report.skipped.join(', ')}`);
    // ```
    if !report.skipped.is_empty() {
        println!(
            "skipped, no real tool on PATH: {}",
            report.skipped.join(", ")
        );
    }
    return 0;
}

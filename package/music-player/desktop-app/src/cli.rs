//! Command-line argument parsing for the binary's launch path.
//!  The parser (which file/folder paths to enqueue,
//!  and whether to auto-play) is declared here in the library,
//!  not in `main.rs`,
//!  so it can be unit-tested with `clap`'s
//! `try_parse_from` without building the Slint window or starting an audio backend.

#![cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "clap's derive generates the missing-argument closures in its FromArgMatches implementation with the field type as their span, so no author-written closure exists to refactor; same cause as package/file-enforcer/cli/src/args.rs records"
    )
)]

/// What:
///      `use std::path::PathBuf;`.
///  The OWNED filesystem path type:
///  a heap- allocated,
///  growable path buffer.
///  Sibling:
///  `&Path`,
///  a BORROWED view
///           that does not own its bytes (the `String` vs `&str` distinction,
///  but
///           for paths).
/// Why:
///       Each positional argument is parsed straight into an owned `PathBuf`
///           that the caller can hand to the engine,
///  outliving this scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import needed; a path is just a string
/// ```
use std::path::PathBuf;

/// What:
///      `use clap::Parser;`.
///  Brings TWO things into scope under one name:
///  the `Parser` TRAIT (whose `parse()` / `try_parse_from()` methods read the
///           arguments) and the `#[derive(Parser)]` MACRO that generates that trait's implementation for our struct.
/// Why:
///       The derive macro reads the struct below and writes the whole argv scanner for us,
///  and the trait gives `Cli::parse()` to the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from "some-cli-parser";
/// ```
use clap::Parser;

/// What:
///      `#[derive(Parser, Debug, PartialEq)]` asks the compiler to auto-generate
///           three trait implementations for the struct on the next line:
///           - `Parser`:
///  the clap-generated argv -> `Cli` parser (this is the macro
///             that replaces a hand-written argument loop).
///           - `Debug`:
///  lets `{:?}` format a `Cli` (used by test failure messages).
///           - `PartialEq`:
///  lets `==` / `assert_eq!` compare two `Cli` values.
///           `#[command(...)]` configures the program-level metadata clap prints in `--help`:
///  the program `name`,
///  `version` (pulled from `CARGO_PKG_VERSION` at build time),
///  and the one-line `about`.
/// Why:
///       Declaring the CLI as data on a struct,
///  then deriving the parser,
///  is the whole point of adopting clap:
///  it replaces hand-rolled argv scanning with a single source of truth that also generates `--help` / `--version`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // @cli({ name: "music-player", version, about: "..." })
/// // class Cli { ... }  // decorator generates the parser from the fields
/// ```
#[derive(Parser, Debug, PartialEq)]
#[command(
    name = "music-player",
    version,
    about = "Minimal native music player. Opens the folder you chose, or the songs and folders named here, which a file manager does when you open songs with it. Whether a named song plays follows Auto-play on select in Settings; --start-playing plays in any case."
)]
pub struct Cli {
    /// What:
    ///      `#[arg(long = "start-playing")] pub start_playing: bool`.
    ///  The `#[arg(long = "...")]` attribute tells clap this field is an OPTIONAL
    ///           `--start-playing` flag (a `bool` field with no value becomes a presence flag:
    ///  absent -> `false`,
    ///  present -> `true`).
    ///  `pub` exposes the field to the binary and the tests.
    /// Why:
    ///       This flag is the ONLY way to ask a command-line launch to begin playing immediately;
    ///  without it,
    ///  opened paths load paused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @option("--start-playing") start_playing: boolean = false;
    /// ```
    #[arg(
        long = "start-playing",
        help = "Begin playback immediately on launch instead of loading the queue paused"
    )]
    pub start_playing: bool,

    /// What:
    ///      `#[arg(long = "licenses")] pub licenses: bool`.
    ///  A presence flag like `--start-playing`.
    /// Why:
    ///       Prints the license notices the binary carries (`src/licenses.rs`) and exits without opening a window;
    ///  the single Windows executable has no other place for them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @option("--licenses") licenses: boolean = false;
    /// ```
    #[arg(
        long = "licenses",
        help = "Print the license notices of the program and of every component built into it, then exit"
    )]
    pub licenses: bool,

    /// What:
    ///      `pub paths: Vec<PathBuf>`.
    ///  A field with NO `#[arg(...)]` flag attribute is a POSITIONAL argument;
    ///  typed as `Vec<PathBuf>` (a growable list,
    ///      the sibling of `Option<PathBuf>`,
    ///      which takes at most one),
    ///  clap takes any number of them,
    ///  including none,
    ///  and names that are not UTF-8 as they are.
    /// Why:
    ///       A file manager names every selected song in one start (D171).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @positional() paths: string[] = [];
    /// ```
    #[arg(
        help = "Songs and folders to open. One folder is opened as it is; several, or songs, open the deepest folder that holds them all, with the first song selected. This is a visit: the next start without them shows the folder you chose"
    )]
    pub paths: Vec<PathBuf>,
}

/// What:
///      `pub fn command_with_color(color: clap::ColorChoice) -> clap::Command`.
///  The clap command `Cli` derives,
/// with its color setting replaced by `color`.
/// Why:
///       clap reads the setting when it prints help and errors,
/// so the parser below builds from this command.
pub fn command_with_color(color: clap::ColorChoice) -> clap::Command {
    return <Cli as clap::CommandFactory>::command().color(color);
}

/// What:
///      `pub fn try_parse_from_with_color<I, T>(arguments: I, color: clap::ColorChoice) -> Result<Cli, clap::Error>`.
///  Parses `arguments` (program name first) with clap's color setting replaced by `color`.
/// Why:
///       The Windows build turns clap's colors off when a console refused ANSI escape sequences
///           (`console_color::cli_color`);
/// the setting has to reach the help and error text clap prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryParseWithColor(argv: string[], color: "auto" | "never"): Cli { ... } // throws on bad input
/// ```
pub fn try_parse_from_with_color<I, T>(
    arguments: I,
    color: clap::ColorChoice,
) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let matches = command_with_color(color).try_get_matches_from(arguments)?;
    return <Cli as clap::FromArgMatches>::from_arg_matches(&matches);
}

/// What:
///      `pub fn parse_with_color(color: clap::ColorChoice) -> Cli`.
///  `Cli::parse()` with clap's color setting replaced by `color`:
/// reads the process arguments,
/// and on `--help`,
///  `--version` or a bad argument prints and exits the process as `Cli::parse()` does.
/// Why:
///       Same contract as `Cli::parse()`,
/// so `main` swaps one call for the other on Windows only.
pub fn parse_with_color(color: clap::ColorChoice) -> Cli {
    return match try_parse_from_with_color(std::env::args_os(), color) {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };
}

/// What:
///      `#[cfg(test)] #[path = "cli_tests.rs"] mod tests;`.
///  Pull the unit tests in from the flat sibling file `cli_tests.rs` as a child module named `tests`.
///  `#[cfg(test)]` compiles it ONLY under `cargo test` / `cargo nextest run`;
///  `#[path = "..."]` overrides the default `cli/tests.rs` lookup so the file can sit beside this one.
/// Why:
///       Keep the tests next to the code without inflating this file or its
///           max-lines budget (sibling `*_tests.rs` files are linter-exempt),
///  and let them reach private items via `use super::*`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./cli_tests"; // test runner picks it up automatically
/// ```
#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;

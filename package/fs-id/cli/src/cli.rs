//! What:
//!     The command line of `fs-id`,
//!     as one struct whose fields are its options.
//! Why:
//!     `clap` reads this declaration to parse arguments,
//!     write `--help` and refuse a call with no path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Cli = { noFollow: boolean; paths: string[] };
//! ```

#![cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "clap's derive generates the missing-argument closures in its FromArgMatches implementation with the field type as their span, so no author-written closure exists to refactor; see doc/closure-lint-suppressions.md"
    )
)]

/// What:
///     `Parser` is the trait behind `Cli::parse()`,
///     and its derive macro writes the argument parser from the struct's fields.
///     The sibling shape is clap's builder API,
///     which spells the same options in function calls.
/// Why:
///     The fields of one struct are the options,
///     so the help text and the code that reads them cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// What:
///     `PathBuf` is a path that owns its text,
///     where its sibling `&Path` only borrows one.
/// Why:
///     The paths come from the arguments and live for the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::PathBuf;

/// What:
///     The parsed command line:
///     how to ask,
///     and one or more paths to ask about.
/// Why:
///     Each field becomes one option or positional argument of `fs-id`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { noFollow: boolean; paths: string[] };
/// ```
#[derive(Debug, Parser, PartialEq)]
#[command(
    name = "fs-id",
    version,
    about = "Print the filesystem identity of each path, and whether it survives a reboot."
)]
pub struct Cli {
    /// What:
    ///     `pub no_follow: bool` is true when `--no-follow` is given.
    ///     `bool` is either true or false;
    ///     its sibling `Option<bool>` would also model a flag nobody gave.
    /// Why:
    ///     It tells the library to ask about the path as it is,
    ///     without following links.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @option("--no-follow")
    /// noFollow: boolean;
    /// ```
    #[arg(
        long = "no-follow",
        help = "Ask about each path as it is, without following links"
    )]
    pub no_follow: bool,
    /// What:
    ///     `pub paths: Vec<PathBuf>` is the list of positional paths,
    ///     each an owned path.
    ///     Its sibling `&[PathBuf]` would only borrow a list.
    /// Why:
    ///     `required = true` makes the command refuse a call with no path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @positional({ many: true, required: true })
    /// paths: string[];
    /// ```
    #[arg(
        value_name = "PATH",
        required = true,
        help = "Path whose filesystem identity is printed"
    )]
    pub paths: Vec<PathBuf>,
}

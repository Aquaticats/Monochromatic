//! What:
//!     The command line of `rust-cli-fy`,
//!     as one struct whose fields are its options.
//! Why:
//!     `clap` reads this declaration to parse arguments,
//!     write `--help` and refuse a call with missing arguments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Cli = {
//!   crateArgument: string;
//!   list: boolean;
//!   function: string | null;
//!   words: string[];
//!   expression: string | null;
//!   release: boolean;
//! };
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
///     The crate argument comes from the process arguments and lives for the whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::PathBuf;

/// What:
///     The parsed command line:
///     the crate to call or list,
///     whether to list its public functions,
///     the function path or Rust expression,
///     the argument words,
///     and whether to build release.
/// Why:
///     Each field becomes one positional argument or option of `rust-cli-fy`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = {
///   crateArgument: string;
///   list: boolean;
///   function: string | null;
///   words: string[];
///   expression: string | null;
///   release: boolean;
/// };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "rust-cli-fy",
    version,
    about = "Calls a function or evaluates an expression in a local Rust library crate, or lists its public functions, from the command line.",
    override_usage = "rust-cli-fy [--release] <CRATE> <FUNCTION> [WORD]...\n       rust-cli-fy [--release] <CRATE> --expr '<EXPRESSION>'\n       rust-cli-fy <CRATE> --list",
    long_about = None
)]
pub struct Cli {
    /// What:
    ///     `pub crate_argument: PathBuf` is the manifest path,
    ///     crate folder,
    ///     or package name in the current Cargo workspace or this repository.
    ///     Its sibling `String` would also hold a name but would lose path handling.
    /// Why:
    ///     The lookup accepts either a path on disk or a package name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @positional()
    /// crateArgument: string;
    /// ```
    #[arg(
        value_name = "CRATE",
        help = "Path to a Cargo.toml or crate folder, or a package name in the current Cargo workspace or this repository",
        long_help = None
    )]
    pub crate_argument: PathBuf,
    /// What:
    ///     `pub list: bool` is true when `--list` is given.
    ///     `bool` is either true or false;
    ///     its sibling `Option<bool>` would also model a flag nobody gave.
    /// Why:
    ///     Listing the crate's public functions needs only the crate,
    ///     with no function name or argument words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @option("--list")
    /// list: boolean;
    /// ```
    #[arg(
        long = "list",
        conflicts_with_all = ["function", "release", "expression"],
        help = "List the crate's public free functions instead of calling one",
        long_help = None
    )]
    pub list: bool,
    /// What:
    ///     `pub function: Option<String>` is the function path inside the crate's library,
    ///     such as `resolve_fs_id` or `module::function`,
    ///     or None with `--list` or `--expr`.
    ///     `Option<String>` lets `--expr` or `--list` replace the function;
    ///     its sibling `String` would make a function mandatory in those modes,
    ///     and `&str` would borrow from the process arguments.
    /// Why:
    ///     The generated program calls the library path named here in the plain-word form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @positional()
    /// function: string | null;
    /// ```
    #[arg(
        value_name = "FUNCTION",
        required_unless_present_any = ["list", "expression"],
        conflicts_with_all = ["list", "expression"],
        help = "Function path inside the crate's library, for example resolve_fs_id or module::function; omit only with --list or --expr",
        long_help = None
    )]
    pub function: Option<String>,
    /// What:
    ///     `pub words: Vec<String>` is the list of positional argument words,
    ///     each an owned string.
    ///     Its sibling `&[String]` would only borrow a list.
    /// Why:
    ///     The compiler infers each word's target type from the called function's signature.
    ///     A word may begin with `-`,
    ///     so negative numbers need no `--` separator.
    ///     A listing takes no words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @positional({ many: true })
    /// words: string[];
    /// ```
    #[arg(
        value_name = "WORD",
        allow_hyphen_values = true,
        help = "Argument word converted to the function's parameter type by the compiler",
        long_help = None
    )]
    pub words: Vec<String>,
    /// What:
    ///     `pub expression: Option<String>` is the Rust expression given with `--expr`.
    ///     `Option<String>` means the plain-word form has no expression;
    ///     its sibling `String` would make `--expr` mandatory.
    /// Why:
    ///     The expression becomes Rust source in the generated program,
    ///     so it can name structs,
    ///     generics,
    ///     methods and closures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @option("--expr")
    /// expression: string | null;
    /// ```
    #[arg(
        long = "expr",
        value_name = "EXPRESSION",
        allow_hyphen_values = true,
        conflicts_with_all = ["function", "list"],
        help = "Rust expression compiled in the generated program and run",
        long_help = None
    )]
    pub expression: Option<String>,
    /// What:
    ///     `pub release: bool` is true when `--release` is given.
    ///     `bool` is either true or false;
    ///     its sibling `Option<bool>` would also model a flag nobody gave.
    /// Why:
    ///     The default is Cargo's debug profile;
    ///     `--release` opts into optimized code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // @option("--release")
    /// release: boolean;
    /// ```
    #[arg(
        long = "release",
        conflicts_with = "list",
        help = "Build the generated call with Cargo's release profile",
        long_help = None
    )]
    pub release: bool,
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;

//! What:
//!  The shared command-line option and package-directory resolution of the two sidecar check commands.
//! Why:
//!  Both commands read the package directory the caller names,
//!  or the caller's own working directory when it names none,
//!  and keep Cargo selected from the caller's environment.
//!  The TypeScript scripts derived their package directory from the script's own folder;
//!  a Rust binary in this sidecar crate stands outside the checked package,
//!  so the caller's working directory is the default package directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const packageDirectory = resolve(import.meta.dirname, '..');
//! ```

/// Import `Args` so a command can flatten the shared option into its own clap parser.
/// What:
///     `Args` is clap's derive trait for an option group that one command embeds in another,
///     beside `Parser` for a whole command and `Subcommand` for one named subcommand.
/// Why:
///     Both sidecar check binaries accept the same `--package-directory` option,
///     so one type describes it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Args;
/// Import the input and output type of resolving the caller's directory.
/// What:
///     `io::Result` is `Result<T, std::io::Error>`;
/// its siblings are `Option<T>` and a custom error result.
/// Why:
///     `std::env::current_dir()` reports an operating-system error,
///     and the binary prints that error as its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.cwd() throws a SystemError when the directory is gone
/// ```
use std::io;
/// Import path types for the optional explicit package directory.
/// What:
///     `PathBuf` is an owned filesystem path;
/// its siblings are `&Path` (borrowed) and `String` (text).
/// Why:
///     clap stores an option value as an owned path before the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageDirectoryOption = { packageDirectory?: string };
/// ```
use std::path::PathBuf;

/// What:
///  The shared command-line option naming the package directory to check.
/// Why:
///  Pants runs each task in the package directory,
///  so an omitted option checks the caller's working directory,
///  and an explicit path lets a disposable fixture be checked from anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarCheckArguments = { readonly packageDirectory?: string };
/// ```
#[derive(Debug, Args)]
pub struct SidecarCheckArguments {
    /// What:
    ///  The optional path of the package directory to check.
    ///  Its siblings are a required `PathBuf` and a `bool` switch.
    /// Why:
    ///  The option is absent for the existing Pants call,
    ///  which keeps the caller's working directory as the package directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // --package-directory <path>
    /// ```
    #[arg(long = "package-directory", value_name = "path")]
    pub package_directory: Option<PathBuf>,
}

/// What:
///  Resolve the package directory from an explicit option or the caller's working directory.
/// Why:
///  Both binaries check the same target and preserve the caller's working directory role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageDirectoryOf(option: string | undefined): string {
///   return option ?? process.cwd();
/// }
/// ```
pub fn package_directory_or_current(package_directory: Option<PathBuf>) -> io::Result<PathBuf> {
    match package_directory {
        Some(path) => {
            return Ok(path);
        }
        None => {
            return std::env::current_dir();
        }
    }
}

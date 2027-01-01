//! What:
//!     The options the program accepts before it opens its window.
//! Why:
//!     A person needs the version and the license notices without a desktop,
//!     and a mistyped option must be answered in plain words that say what to type.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Request = 'openWindow' | 'printVersion' | 'printLicenses' | 'printHelp';
//! export function parseArguments(args: string[]): Request;
//! ```

/// What:
///     `use std::ffi::OsString;`.
///     `OsString` is an owned piece of the command line as the operating system gave it,
///     bytes that need not be UTF-8.
///     Its siblings are `String`,
///     which must be UTF-8,
///     and `&OsStr`,
///     a borrowed view.
/// Why:
///     `std::env::args_os` yields `OsString`s,
///     so an argument that is not UTF-8 can still be named in a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.argv` entries are strings.
/// ```
use std::ffi::OsString;

/// The name the program prints and the name its messages use.
const PROGRAM_NAME: &str = "monochromatic-system-monitor";

/// The options the program accepts,
/// as the refusal message names them.
const ACCEPTED_OPTIONS: &str = "--version, --licenses and --help";

/// What:
///     `pub const VERSION_LINE` is the text `--version` prints,
///     without its final newline.
/// Why:
///     The release workflow compares this line with the version of `Cargo.toml`,
///     and `env!("CARGO_PKG_VERSION")` reads that file when the program is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERSION_LINE = `monochromatic-system-monitor ${packageVersion}`;
/// ```
pub const VERSION_LINE: &str = concat!("monochromatic-system-monitor ", env!("CARGO_PKG_VERSION"));

/// What:
///     `pub const HELP_TEXT` is what `--help` prints.
/// Why:
///     It names every option the program accepts and what happens without one,
///     so a person can learn the command line without reading the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELP_TEXT = "Monochromatic System Monitor ...\n";
/// ```
pub const HELP_TEXT: &str = "\
Monochromatic System Monitor shows what a Linux computer reports about itself as line graphs on one page.

Usage: monochromatic-system-monitor [--version | --licenses | --help]

Options:
  --version   Print the version of the program and exit
  --licenses  Print the license notices the program carries and exit
  --help      Print this help and exit

Without an option, the program opens its window.
";

/// What:
///     `pub enum Request` is exactly one of the four things the command line can ask for.
///     `enum` is a type whose value is one of a fixed list of variants,
///     like a TS discriminated union.
/// Why:
///     Reading the arguments produces one value the program then matches on,
///     so no later step has to read the raw arguments again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = 'openWindow' | 'printVersion' | 'printLicenses' | 'printHelp';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Open the window and read the computer.
    OpenWindow,
    /// Print the version line and end.
    PrintVersion,
    /// Print the embedded license notices and end.
    PrintLicenses,
    /// Print the help text and end.
    PrintHelp,
}

/// What:
///     `pub fn parse_arguments(arguments: &[OsString]) -> Result<Request, String>`
///     reads the arguments after the program's name.
///     `&[OsString]` is a borrowed slice of arguments,
///     and `Result<Request, String>` is a request or a refusal message.
/// Why:
///     `main` answers a refusal before any window or log setup,
///     and tests can pass an argument list without starting a process.
///
/// # Errors
///
/// Returns a plain message naming the refused argument and the accepted options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseArguments(arguments: string[]): Request {
///   for (const argument of arguments) {
///     if (!["--version", "--licenses", "--help"].includes(argument)) throw new Error(...);
///   }
///   return ...;
/// }
/// ```
pub fn parse_arguments(arguments: &[OsString]) -> Result<Request, String> {
    // What: `chosen` holds the one request already read, or `None` before any argument.
    // Why: A second option is refused rather than one of them silently winning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let chosen: Request | undefined = undefined;
    // ```
    let mut chosen: Option<Request> = None;
    // What: `for argument in arguments` walks the arguments from left to right.
    // Why: The first argument that cannot be accepted is the one the refusal names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const argument of arguments) { ... }
    // ```
    for argument in arguments {
        // What: `argument.to_str()` lends the argument as text only when it is valid UTF-8.
        // Why: A known option must match exactly, while an unknown argument is shown lossily below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = argument; // every TS string is UTF-8
        // ```
        let request: Request = match argument.to_str() {
            Some("--version") => Request::PrintVersion,
            Some("--licenses") => Request::PrintLicenses,
            Some("--help") => Request::PrintHelp,
            _ => {
                // What: `to_string_lossy` turns any argument into printable text, replacing invalid bytes.
                // Why: The refusal has to name even an argument that is not valid UTF-8.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const shown = argument.toString();
                // ```
                let shown: String = argument.to_string_lossy().into_owned();
                return Err(format!(
                    "{PROGRAM_NAME} does not accept the argument `{shown}`. It accepts \
                     {ACCEPTED_OPTIONS}, or no argument to open its window."
                ));
            }
        };
        // What: `chosen.is_some()` checks whether an option was already read.
        // Why: Only one information option makes sense in one start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (chosen !== undefined) throw new Error(...);
        // ```
        if chosen.is_some() {
            let shown: String = argument.to_string_lossy().into_owned();
            return Err(format!(
                "{PROGRAM_NAME} accepts only one of {ACCEPTED_OPTIONS}. It got `{shown}` as well."
            ));
        }
        chosen = Some(request);
    }
    // What: `match chosen` returns the one request, or opening the window when there was none.
    // Why: Starting the program without arguments is the ordinary desktop start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chosen ?? 'openWindow';
    // ```
    return match chosen {
        Some(request) => Ok(request),
        None => Ok(Request::OpenWindow),
    };
}

/// What:
///     `#[cfg(test)] #[path = "command_line_tests.rs"] mod tests;`
///     pulls the unit tests in from the sibling file `command_line_tests.rs`.
/// Why:
///     The tests sit beside the code without making this file longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./command_line_tests";
/// ```
#[cfg(test)]
#[path = "command_line_tests.rs"]
mod tests;

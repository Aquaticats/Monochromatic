//! What:
//! The fixed values the other modules share:
//! the name the shadow answers to,
//! the crate-name prefix that marks
//!           this repository's own crates,
//! and the exit codes.
//! Why:
//! One place to read and change them,
//! so no module repeats a bare text or number.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // constants.ts
//! export const SHADOWED_NAME = 'mpm';
//! ```

/// What:
/// `pub const SHADOWED_NAME: &str = "mpm";` declares a public constant.
/// `&str` is a borrowed read-only text
///           slice that lives for the whole program (siblings:
/// `String`,
/// the owned growable text).
/// Why:
/// Started under this name (a link named `mpm`),
/// the binary acts as the shadow;
/// `&str` and not `String`
///           because a literal baked into the program needs no allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHADOWED_NAME = 'mpm';
/// ```
pub const SHADOWED_NAME: &str = "mpm";

/// Name prefix every crate this repository publishes carries (`monochromatic-lint`,
/// `monochromatic-git-policy-cli`).
/// Only entries with this prefix are ever deleted from the registry.
pub const OWN_CRATE_PREFIX: &str = "monochromatic-";

/// The `github:` source a plan writes for this repository's own releases.
/// A release archive counts as published by this repository only when its request names this source,
/// whatever tag prefix it carries;
/// the owner and repository names are compared without regard to case,
/// because GitHub treats them that way and `github:aquaticats/monochromatic` is the same repository.
pub const OWN_REPOSITORY_SOURCE: &str = "github:Aquaticats/Monochromatic";

/// Suffix of a crate archive in the registry's `cache` directory.
pub const CRATE_ARCHIVE_SUFFIX: &str = ".crate";

/// What:
/// `pub const USAGE_EXIT_CODE: i32 = 2;` declares a constant 32-bit signed integer (siblings:
/// `u32`,
/// `i64`).
/// Why:
/// The exit code for a bad `mpm-shadow` command line,
/// matching the convention clap and the other shadow use;
///           `i32` and not `u8` because `std::process::exit` takes an `i32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const USAGE_EXIT_CODE = 2;
/// ```
pub const USAGE_EXIT_CODE: i32 = 2;

/// The real `mpm` was found but could not be started (the shell convention for "found but not runnable").
pub const EXEC_FAILED_EXIT_CODE: i32 = 126;

/// No real `mpm` is on PATH, or `PATH` is not set at all (the shell convention for "command not found").
pub const NOT_FOUND_EXIT_CODE: i32 = 127;

/// The offset a shell adds to a signal number to report death by that signal (`128 + 15` for SIGTERM).
pub const SIGNAL_EXIT_CODE_OFFSET: i32 = 128;

/// What:
/// The status a verb ends with when the only product it had,
/// the report on standard output,
/// did not reach that stream whole.
/// Why:
/// A verb whose whole result is the text it prints has nothing else to give a caller,
/// so a lost report is a failed command,
/// which is what a file tool answers to a write error;
/// 1 is the status this program already uses for a failure,
/// and the line the writer puts on standard error names the loss,
/// so a script can tell it from a drift answer by reading that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_REPORT_WAS_LOST_EXIT_CODE = 1;
/// ```
pub const THE_REPORT_WAS_LOST_EXIT_CODE: i32 = 1;

/// What:
/// The status `update` ends with when it wrote the lock and held tools whose lookups failed.
/// Why:
/// 1 already means "nothing was written" for this command (a lookup failed, or the plan and lock
/// disagree), and 2 is a bad command line or a file that cannot be read, so neither tells a caller that
/// the lock moved.
/// 3 is the smallest number no other meaning of this program takes,
/// and a caller reads it as "the lock holds what could be resolved; the lines that start with `held`
/// name the tools left behind".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UPDATE_HELD_TOOLS_EXIT_CODE = 3;
/// ```
pub const THE_UPDATE_HELD_TOOLS_EXIT_CODE: i32 = 3;

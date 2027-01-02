//! What:
//!     Holds the answer one command line gets:
//!     help,
//!     a refusal,
//!     an answer of this program,
//!     or a hand-over to today's program.
//! Why:
//!     The dispatcher and the commands that answer themselves name one answer type.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Answer = { kind: 'help'; error: ClapError } | { kind: 'refusal'; error: ClapError } | { kind: 'answered'; stdout: string; stderr: string; status: number } | { kind: 'backend'; sentence: string } | { kind: 'handOver' };
//! ```

/// Import clap's error type.
/// What:
///     `Error` carries clap's rendered help page or refusal message.
///     Its sibling is `ErrorKind`,
/// which says which one it is.
/// Why:
///     `main` prints the text and exits with the status the answer asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ClapError } from 'clap';
/// ```
use clap::error::Error;

/// What one command line asks this program to do.
/// What:
///     `Help` carries clap's help error,
///     `Refusal` carries clap's parse error,
///     `Backend` carries our backend sentence,
///     and `HandOver` asks `main` to start Node.
///     Their siblings are the printed statuses `main` gives each answer.
/// Why:
///     `main` decides only the stream and exit status;
///     this module decides which answer applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { kind: 'help'; error: ClapError } | { kind: 'refusal'; error: ClapError } | { kind: 'backend'; sentence: string } | { kind: 'handOver' };
/// ```
pub(crate) enum Answer {
    /// A help call clap rendered for standard output.
    Help {
        /// What:
        ///     `error` is clap's rendered help page.
        /// Why:
        ///     `main` prints it with clap's own colour choice.
        error: Error,
    },
    /// A wrong call clap refused for standard error.
    Refusal {
        /// What:
        ///     `error` is clap's rendered refusal.
        /// Why:
        ///     `main` prints it and exits one without starting Node.
        error: Error,
    },
    /// A command this program answered itself.
    Answered {
        /// What:
        ///     `stdout` owns every line the command prints on standard output.
        ///     Its sibling is the lines on the error stream.
        /// Why:
        ///     `main` writes it on standard output.
        stdout: String,
        /// What:
        ///     `stderr` owns every line the command prints on standard error.
        ///     Its sibling is the lines on standard output.
        /// Why:
        ///     `main` writes it on standard error.
        stderr: String,
        /// What:
        ///     `status` is the command's exit status.
        ///     Its sibling is each refusal status of the other commands.
        /// Why:
        ///     `main` ends the process with it.
        status: i32,
    },
    /// A wrong call refused because its backend word is missing or unknown.
    Backend {
        /// What:
        ///     `sentence` is today's backend refusal without the `mvm: ` prefix.
        /// Why:
        ///     `main` prints one line naming the backend word and the known backends.
        sentence: String,
    },
    /// A call this program does not answer itself.
    HandOver,
}

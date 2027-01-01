//! What:
//!     Defines the command-line surface of `duplicate-prose`.
//! Why:
//!     This version has `places` to print the listed places and `embed` to store a Voyage vector for each.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // duplicate-prose places
//! // duplicate-prose embed [--estimate]
//! ```

/// Import the argument parser and its derive macros.
/// What:
///     `clap::Parser` parses `std::env::args` into a struct,
///     `Subcommand` marks an enum as a subcommand list,
///     and `command` sets the program name,
/// version and help text.
///     Its sibling `Arg` describes a single option instead of a whole command.
/// Why:
///     The binary needs `places`,
/// `embed` and `score` as named subcommands and a help screen that explains them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::{
    Parser,
    Subcommand,
};
/// Import the default thread and concurrency settings for the score subcommand.
/// What:
///     `DEFAULT_SEARCH_THREADS` is four and `DEFAULT_REQUESTS_AT_ONCE` is twelve;
///     their siblings are the plan's threshold and neighbour count.
/// Why:
///     The option defaults come from the named settings instead of repeated literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_REQUESTS_AT_ONCE, DEFAULT_SEARCH_THREADS } from './scoring_settings.ts';
/// ```
use monochromatic_duplicate_prose::{
    CHECK_DEFAULT_BASE,
    DEFAULT_REPORT_FROM,
    DEFAULT_REQUESTS_AT_ONCE,
    DEFAULT_SEARCH_THREADS,
};

/// What:
///     The parsed command line of `duplicate-prose`.
/// Why:
///     `main` parses these arguments once and dispatches on the chosen subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { command: 'places' };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "duplicate-prose",
    version,
    about = "Find prose that says the same thing twice",
    long_about = None
)]
pub(crate) struct Cli {
    /// The subcommand selected on the command line.
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// What:
///     The subcommands accepted by this version of `duplicate-prose`.
/// Why:
///     `places` prints the listed places and `embed` stores their Voyage vectors;
///     later steps add comparison commands beside these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { name: 'places' } | { name: 'embed'; estimate: boolean };
/// ```
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Print every place as JSON lines with path,
    /// headingLine,
    /// titles,
    /// number,
    /// words,
    /// paragraphFirstLines and text.
    Places,
    /// Store a Voyage vector for every place text that has none in `.duplicate-prose.local.dir/index.sqlite`.
    Embed {
        /// Print the missing-text count,
        /// estimated tokens and estimated dollars,
        /// then stop without reading a key or sending a request.
        #[arg(long)]
        estimate: bool,
    },
    /// Score the nearest place pairs with Voyage's rerankers and store every answer in `.duplicate-prose.local.dir/index.sqlite`.
    Score {
        /// Print the pair counts and estimated tokens and dollars,
        /// then stop without reading a key or sending a request.
        #[arg(long)]
        estimate: bool,
        /// How many worker threads the nearest neighbour search uses.
        #[arg(long, default_value_t = DEFAULT_SEARCH_THREADS)]
        threads: usize,
        /// How many rerank requests may run at once.
        #[arg(long, default_value_t = DEFAULT_REQUESTS_AT_ONCE)]
        requests_at_once: usize,
    },
    /// Check the places a change touches against the rest of the repository.
    Check {
        /// Base revision whose merge base with HEAD starts the change.
        #[arg(long, default_value = CHECK_DEFAULT_BASE)]
        base: String,
        /// Print each pair as one JSON line with whole place texts instead of plain text.
        #[arg(long)]
        json: bool,
        /// Print the touched place count and estimated counts and cost,
        /// then stop without reading a key,
        /// writing or sending a request.
        #[arg(long)]
        estimate: bool,
        /// How many worker threads the nearest neighbour search uses.
        #[arg(long, default_value_t = DEFAULT_SEARCH_THREADS)]
        threads: usize,
        /// How many rerank requests may run at once.
        #[arg(long, default_value_t = DEFAULT_REQUESTS_AT_ONCE)]
        requests_at_once: usize,
    },
    /// Print the groups of places that say the same thing,
    /// leaving out groups dismissed in `duplicate-prose.ignore.txt`.
    Report {
        /// Print each group as one JSON line with its places' chosen statements and whole texts instead of plain text.
        #[arg(long)]
        json: bool,
        /// The score between 0 and 1 that the report prints a pair from at or above,
        /// defaulting to the shared place-rule cut-off's people-facing score.
        #[arg(long, default_value_t = DEFAULT_REPORT_FROM)]
        from: f64,
        /// Print every matching group instead of the first twenty.
        #[arg(long)]
        all: bool,
        /// Print at most this many highest groups instead of twenty.
        #[arg(long, conflicts_with = "all")]
        limit: Option<usize>,
        /// Files or folders whose places must be in a reported group.
        paths: Vec<String>,
    },
}

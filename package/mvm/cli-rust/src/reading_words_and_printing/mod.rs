//! What:
//!     Reads command words,
//!     masks provider text and prints listing rows,
//!     warnings and the answer shape of a command.
//! Why:
//!     Every provider masks and prints its listing rows and answers the same way.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `answer_of_a_command.rs`:
//!   Holds the two answers every command shares:
//!   hand over,
//!   or the streams and status.
//! - `command_argument_flags.rs`:
//!   Reads the verbose and host flags before a call's double-dash boundary.
//!   Every backend hands over a...
//! - `encoding_a_url_path_segment.rs`:
//!   Percent-encodes one URL path segment as JavaScript's encodeURIComponent does.
//! - `machine_listing_record.rs`:
//!   Holds one machine listing row and the prefix mvm gives every machine name.
//! - `masking_addresses_and_identifiers.rs`:
//!   Masks provider addresses,
//!   identifiers,
//!   links and account names in Beam command output,
//! - `positive_milliseconds_from_the_environment.rs`:
//!   Reads one limit in milliseconds from an environment variable,
//!   or answers the limit the caller names.
//! - `rental_options.rs`:
//!   Reads the --no-spot and --rental words a parsed command asked for,
//!   and refuses the two words that...
//! - `shell_line_from_exec_words.rs`:
//!   Builds the one line a Linux guest's POSIX shell reads from the words a caller gave after --,
//! - `warning_line_of_logger.rs`:
//!   Formats one warning line the way today's logger prints it on standard error.
//! - `masking_cloud_output.rs`:
//!   Masks Google Cloud provider output by cutting a long text to its ends,
//!   masking links,
//! - `printing_machine_listing_rows.rs`:
//!   Prints Beam's listing rows and side lines in today's columns and words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_words_and_printing/index.ts: one export per file in this folder.
//! ```

/// Holds the two answers every command shares:
/// hand over,
/// or the streams and status.
pub(crate) mod answer_of_a_command;
/// Reads the verbose and host flags before a call's double-dash boundary.
/// Every backend hands over a...
pub(crate) mod command_argument_flags;
/// Percent-encodes one URL path segment as JavaScript's encodeURIComponent does.
pub(crate) mod encoding_a_url_path_segment;
/// Holds one machine listing row and the prefix mvm gives every machine name.
pub(crate) mod machine_listing_record;
/// Masks provider addresses,
/// identifiers,
/// links and account names in Beam command output,
pub(crate) mod masking_addresses_and_identifiers;
/// Masks Google Cloud provider output by cutting a long text to its ends,
/// masking links,
pub(crate) mod masking_cloud_output;
/// Prints Beam's listing rows and side lines in today's columns and words.
pub(crate) mod printing_machine_listing_rows;
/// Reads one limit in milliseconds from an environment variable,
/// or answers the limit the caller names.
pub(crate) mod positive_milliseconds_from_the_environment;
/// Reads the --no-spot and --rental words a parsed command asked for,
/// and refuses the two words that...
pub(crate) mod rental_options;
/// Builds the one line a Linux guest's POSIX shell reads from the words a caller gave after --,
pub(crate) mod shell_line_from_exec_words;
/// Formats one warning line the way today's logger prints it on standard error.
pub(crate) mod warning_line_of_logger;

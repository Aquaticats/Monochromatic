//! What:
//!  The public surface of the split remaining-rounds command group:
//!  the thirteen-round reading,
//!  its line printer,
//!  its option parser and its command runner.
//! Why:
//!  Follow-up bindings import one path for the command the split's hold waits
//!  on,
//!  while the implementation stays in small flat sibling modules.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-predicates.ts` and
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readEveryRound } from './the-crate-split-rounds-left-predicates.ts';
//! // import { lineOf } from './the-crate-split-rounds-left-read-from-the-tree.ts';
//! ```

/// Re-export the command option record,
/// constants and refusals.
pub use crate::split_remaining_command_arguments::{
    REPOSITORY_OPTION,
    SplitRemainingCommandOptions,
    USAGE,
    parse_options,
    refuse_positional_words,
};
/// Re-export the line printer and summary helpers.
pub use crate::split_remaining_command_line::{
    line_of,
    rounds_done,
    summary_line,
};
/// Re-export the thirteen-round reading and its constant.
pub use crate::split_remaining_command_reading::{
    ROUNDS_IN_THE_ORDER,
    read_every_round,
    read_every_round_with_runner,
};
/// Re-export the command runner and its outcome record.
pub use crate::split_remaining_command_run::{
    SplitRemainingCommandOutcome,
    default_repository_root,
    run_command,
    run_command_with_runner,
};
/// Re-export the shared reading records the command consumes.
pub use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    ReadingContext,
    RoundReading,
};
/// Re-export the round two runner seam the reading accepts.
pub use crate::split_scan_and_linter_rounds::LinterRunner;

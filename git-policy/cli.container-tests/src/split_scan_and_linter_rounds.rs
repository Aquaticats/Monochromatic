//! What:
//!  The public surface of the split scan and linter round readings.
//! Why:
//!  Follow-up modules bind to one import path for round four,
//!  round two,
//!  the linter finding parser,
//!  the folders handed to the linter and the linter runner seam.
//!  The shared reading context,
//!  source record and reading shapes are re-exported from
//!  `split_placement_inputs` so callers share the exact merged types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // imports from the-crate-split-rounds-left-call-and-byte-readings.ts,
//! // linter-reading.ts and reading.ts
//! ```

/// Re-export the typed read and command refusals.
pub use crate::split_scan_and_linter_rounds_error::SplitScanAndLinterRoundsError;

/// Re-export the shared reading context,
/// source record and reading shapes used by `split_placement_inputs`.
pub use crate::split_placement_inputs::{
    CrateSources,
    LINT_CONFIGURATION,
    ReadReading,
    ReadingContext,
    RoundReading,
};

/// Re-export the folders handed to the linter and their reader.
pub use crate::split_scan_and_linter_rounds_linter_folders::{
    FoldersHanded,
    folders_handed_to_the_linter,
};

/// Re-export the linter finding record,
/// output reading and parser.
pub use crate::split_scan_and_linter_rounds_linter_findings::{
    FindingsReading,
    LinterFinding,
    findings_in,
};

/// Re-export the linter runner seam and the shared supervisor default.
pub use crate::split_scan_and_linter_rounds_linter_runner::{
    LinterRunner,
    SharedLinterRunner,
};

/// Re-export round four's call-shape reading.
pub use crate::split_scan_and_linter_rounds_round_four::round_four;

/// Re-export round two,
/// its injected-runner entry and its named program and rule constants.
pub use crate::split_scan_and_linter_rounds_round_two::{
    DEFAULT_LINT_PROGRAM,
    MAX_LINES_RULE,
    round_two,
    round_two_with_runner,
};

//! What:
//!  Public facade of the split library source rounds group.
//! Why:
//!  One import reaches the lifted-library reader,
//!  the re-export line counter and rounds one,
//!  six and twelve for follow-up bindings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-{sources-of-the-lifted-libraries,code-readings,round-twelve}.ts
//! ```

/// Re-export the lifted library source reader and record.
pub use crate::split_library_source_rounds_lifted_sources::{
    LiftedLibraryFile,
    LiftedLibrarySources,
    lifted_library_files_of,
    read_lifted_library_sources,
};

/// Re-export the single-file re-export line count round six stands on.
pub use crate::split_library_source_rounds_re_export_lines::re_export_lines_of;

/// Re-export round one and its reading.
pub use crate::split_library_source_rounds_round_one::round_one;

/// Re-export round six and its unread sentence.
pub use crate::split_library_source_rounds_round_six::{
    UNREAD_RE_EXPORTS,
    round_six,
};

/// Re-export round twelve of the crate split.
pub use crate::split_library_source_rounds_round_twelve::round_twelve;

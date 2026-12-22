//! What:
//!  The public surface of the program dependency lines and round thirteen
//!  group.
//! Why:
//!  Follow-up bindings import one module for the crate path helpers,
//!  the file and line records,
//!  the dependency lines reading and round thirteen,
//!  while each implementation stays in a small flat sibling file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import ... from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';
//! // import ... from './the-crate-split-rounds-left-dependency-lines-the-program-keeps.ts';
//! // import ... from './the-crate-split-rounds-left-round-thirteen.ts';
//! ```

/// Re-export the crate path writers and the lifted crate map reader.
pub use crate::split_program_dependencies_crate_paths::{
    library_crates_of,
    written_crate_path_of,
    written_crate_path_of_a_library,
    writes_crate_path,
};
/// Re-export the combined refusal type.
pub use crate::split_program_dependencies_error::SplitProgramDependenciesError;
/// Re-export the taken crate and lost line readers.
pub use crate::split_program_dependencies_line_lists::{
    lines_to_lose,
    took_crates_of,
};
/// Re-export the program dependency lines reading.
pub use crate::split_program_dependencies_program_keeps::dependency_lines_the_program_keeps;
/// Re-export round thirteen.
pub use crate::split_program_dependencies_round_thirteen::round_thirteen;
/// Re-export the two sides reader.
pub use crate::split_program_dependencies_two_sides::files_of_the_two_sides;
/// Re-export the public records.
pub use crate::split_program_dependencies_types::{
    DependencyLineOwed,
    DependencyLineToLose,
    DependencyLinesReading,
    LibraryFile,
    ProgramFile,
    TwoSides,
};

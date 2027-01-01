//! What:
//!  The public facade of the split library code use reading.
//! Why:
//!  A follow-up module binds to one import path for the crate order,
//!  crate-name spelling,
//!  library use predicates,
//!  crate-name path reader,
//!  use categories,
//!  counts and counted path readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import ... from './the-crate-split-rounds-left-library-uses.ts';
//! // import ... from './the-crate-split-rounds-left-crate-names-in-a-text.ts';
//! // import ... from './the-crate-split-rounds-left-library-file-uses.ts';
//! ```

/// Re-export the order and library use predicates.
pub use crate::split_library_code_uses_library_uses::{
    crate_of_package,
    is_above,
    is_the_program,
    module_named_by_a_path,
    order_of,
    written_name_of,
};

/// Re-export the crate-name path record and reader.
pub use crate::split_library_code_uses_crate_names_in_a_text::{
    CrateNamePath,
    crate_paths_in,
};

/// Re-export the use categories,
/// path beginnings,
/// counts and counted path record.
pub use crate::split_library_code_uses_library_path_counts::{
    CountedPath,
    CountsByBeginning,
    FoundPaths,
    LIBRARY_PATH_BEGINNINGS,
    LibraryPathBeginning,
    Use,
    beginning_label_of,
    counted_by,
    no_paths_counted,
    no_uses_found,
    total_of,
};

/// Re-export the lifted crate record and both counted path readers.
pub use crate::split_library_code_uses_library_file_uses::{
    LiftedCrate,
    counted_paths_of_a_crate_file,
    counted_paths_of_a_lifted_file,
};

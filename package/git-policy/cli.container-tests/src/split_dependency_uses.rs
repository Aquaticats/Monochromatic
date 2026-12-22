//! What:
//!  The public surface of the split dependency uses group:
//!  the library manifest path and tree-name helpers,
//!  the forbidden manifest uses reading,
//!  and the lifted crate holdings reading.
//! Why:
//!  Follow-up round bindings import one facade for these modules while each
//!  implementation stays in a small sibling file.
//!  Captured from the three assigned TypeScript modules under
//!  `package/git-policy/cli/bin/`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // libraryManifestOf, namedInTree, libraryManifestUsesOf, liftedCratesOf
//! ```

/// Re-export the library manifest path and tree-relative name helpers.
pub use crate::split_dependency_uses_library_and_folder_readings::{
    library_manifest_of,
    named_in_tree,
};
/// Re-export the manifest use record and reading.
pub use crate::split_dependency_uses_library_manifest_uses::{
    LibraryManifestUse,
    library_manifest_uses_of,
};
/// Re-export the lifted crates record and reading.
pub use crate::split_dependency_uses_lifted_crates::{
    LiftedCrates,
    lifted_crates_of,
};

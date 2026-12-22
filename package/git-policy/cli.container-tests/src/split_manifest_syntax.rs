//! What:
//!  The public manifest dependency grammar for the crate-split readings.
//! Why:
//!  One export surface gives later modules the dependency entries,
//!  package name and path facts
//!  without each module choosing its own manifest reader.
//!  Captured from the five TypeScript manifest files under
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-*manifest*.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
//! export * from './the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts';
//! ```

/// Re-export the walked-line and entry-line readers.
pub use crate::split_manifest_syntax_entries::{
    WalkedLine,
    WrittenLine,
    crate_of_dependency_line,
    dependency_on,
    entries_walked,
    entry_line_of,
    package_of,
};
/// Re-export the dependency entry record and reader.
pub use crate::split_manifest_syntax_lines::{
    DependencyEntry,
    dependency_lines_in,
};
/// Re-export the manifest name helpers and field record.
pub use crate::split_manifest_syntax_names::{
    ENTRY_SEPARATOR,
    ManifestField,
    PACKAGE_NAME_PREFIX,
    SEGMENT_SEPARATOR,
    fields_of_value,
    is_quoted,
    name_length_of,
    names_of_path,
    unquoted,
};
/// Re-export the package name and path dependency readers.
pub use crate::split_manifest_syntax_paths::{
    PathDependency,
    package_name_of,
    path_dependency_of,
};
/// Re-export the dependency table and section readers.
pub use crate::split_manifest_syntax_tables::{
    DependencyTable,
    dependency_table_of,
    section_of,
};

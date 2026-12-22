//! What:
//!  The wrapper source snapshot entries and their recursive copying port.
//! Why:
//!  Every gate and end-to-end image copies the wrapper and its path crates
//!  into one repository-shaped build context,
//!  keeping relative symlinks verbatim and reporting every failed copy together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { copySnapshotEntries, copyWrapperSnapshot, wrapperSnapshotEntries } from './native-wrapper-snapshot.ts';
//! ```

/// What:
///  `SnapshotEntry` is the source and destination pair copied into a build context.
/// Why:
///  The wrapper table and the copy function share one entry record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SnapshotEntry = { readonly from: string; readonly to: string };
/// ```
pub use crate::fuzz_options_inputs::SnapshotEntry;
/// What:
///  `wrapper_snapshot_entries` and the crate lists are the existing ported table.
/// Why:
///  Reusing the single table avoids duplicating the wrapper crate and entry lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperSnapshotEntries, subjectCrate, pathCrates, wrapperCrates } from './native-wrapper-snapshot.ts';
/// ```
pub use crate::fuzz_options_snapshot::{
    PATH_CRATES,
    SUBJECT_CRATE,
    WRAPPER_CRATES,
    wrapper_snapshot_entries,
};
/// What:
///  `copy_tree` copies one file,
///  folder tree or verbatim symlink with its permission bits.
/// Why:
///  The build context needs same bytes and preserved relative links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cp(from, to, { recursive: true, verbatimSymlinks: true });
/// ```
use crate::fuzz_options_copy_entry::copy_tree;
/// What:
///  `SourceSnapshotError` carries the captured copy refusal sentence.
/// Why:
///  The caller compares the TypeScript error name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(`Copying ${count} snapshot entries into ${context} failed.`);
/// ```
use crate::source_snapshot_error::SourceSnapshotError;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The copy helpers take borrowed source,
///  context and destination paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  Copy every entry into the build context and report all failures together.
/// Why:
///  TypeScript settles every concurrent copy before throwing one refusal naming the count,
///  so no copy is still in flight when the caller removes the context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copySnapshotEntries({ context, entries }): Promise<void> {
///   const copies = await Promise.allSettled(entries.map(entry => cp(entry.from, entry.to, { recursive: true, verbatimSymlinks: true })));
///   const failures = copies.filter(copy => copy.status === 'rejected').map(copy => copy.reason);
///   if (failures.length > 0) throw new NativeVerificationError(`Copying ${failures.length} snapshot entries into ${context} failed.`, { cause: failures });
/// }
/// ```
pub fn copy_snapshot_entries(
    context: &Path,
    entries: &[SnapshotEntry],
) -> Result<(), SourceSnapshotError> {
    // Collect the failure sentences in entry order.
    let mut failures: Vec<String> = Vec::new();
    for entry in entries {
        // Copy one entry recursively and keep its refusal text when it fails.
        if let Err(problem) = copy_tree(&entry.from, &entry.to, true) {
            failures.push(problem.message());
        }
    }
    // Throw the one count sentence after every entry settled.
    if !failures.is_empty() {
        return Err(SourceSnapshotError::CopyFailed {
            count: failures.len(),
            context: context.to_path_buf(),
            failures,
        });
    }
    return Ok(());
}

/// What:
///  Copy the wrapper snapshot entries plus the harness's own additional entries.
/// Why:
///  Each image adds only its own root files over the one shared wrapper list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyWrapperSnapshot({ context, additionalEntries = [] }): Promise<void> {
///   await copySnapshotEntries({ context, entries: [...wrapperSnapshotEntries({ context }), ...additionalEntries] });
/// }
/// ```
pub fn copy_wrapper_snapshot(
    package_root: &Path,
    context: &Path,
    additional_entries: &[SnapshotEntry],
) -> Result<(), SourceSnapshotError> {
    // Start with the shared wrapper table and append the harness entries.
    let mut entries: Vec<SnapshotEntry> = wrapper_snapshot_entries(package_root, context);
    for entry in additional_entries {
        entries.push(entry.clone());
    }
    return copy_snapshot_entries(context, entries.as_slice());
}

/// What:
///  Copy the wrapper snapshot tree the end-to-end image compiles from.
/// Why:
///  The end-to-end snapshot needs no extra repository file over the wrapper tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function copyEndToEndSnapshot({ context }): Promise<void> {
///   await copyWrapperSnapshot({ context });
/// }
/// ```
pub fn copy_end_to_end_snapshot(
    package_root: &Path,
    context: &Path,
) -> Result<(), SourceSnapshotError> {
    // Delegate to the shared wrapper copy with no additional entries.
    return copy_wrapper_snapshot(package_root, context, &[]);
}

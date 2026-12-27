//! UniFFI surface for the apps' File details dialog.
//!
//! What:
//! `AudioFileFactsHandle` reads one open descriptor once in its constructor and gives the finished D188 groups
//! through `ordered_groups`,
//! with records mirroring the package's public rows and app-known values.
//! Why:
//! The Android app generates Kotlin bindings from this surface through the same UniFFI JNI generator it uses for
//! `search-core`,
//! so no hand-written length format,
//! raw address or decoder crosses the boundary.

/// Import what this package answers.
/// What:
///     These package items build the rows and values D188 orders.
/// Why:
///     The UniFFI records only mirror the package's own facts,
///     rows and app-known fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts, FactGroup, FactRow, KnownByTheApp, ordered_groups, read_facts } from "./lib";
/// ```
use crate::{
    AudioFileFacts,
    FactGroup as CoreFactGroup,
    FactRow as CoreFactRow,
    KnownByTheApp as CoreKnownByTheApp,
    ordered_groups,
    read_facts,
};
/// Import the owned file.
/// What:
///     `File` is the owned file descriptor the shared reader consumes.
/// Why:
///     `read_facts` takes a boxed `Read + Seek`,
///     built from our duplicated descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.FileHandle
/// ```
#[cfg(unix)]
use std::fs::File;
/// Import the types of an open descriptor.
/// What:
///     `BorrowedFd` and `RawFd` wrap the caller's open descriptor number.
/// Why:
///     Kotlin keeps and closes its descriptor,
///     so the reader borrows it once and duplicates it for its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
#[cfg(unix)]
use std::os::fd::{
    BorrowedFd,
    RawFd,
};
/// Import the shared pointer.
/// What:
///     `Arc` is the shared ownership pointer UniFFI objects cross the boundary with.
/// Why:
///     UniFFI stores object handles behind an atomically counted pointer shared across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript objects are shared by reference.
/// ```
use std::sync::Arc;

/// One finished row as UniFFI sends it to Kotlin.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FactRow {
    /// The label at the start of the row.
    pub label: String,
    /// What the row says.
    pub value: String,
    /// Whether the value stands on its own below the label over the whole width.
    pub stands_below_its_label: bool,
}

/// One group of finished rows as UniFFI sends it to Kotlin.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FactGroup {
    /// Heading above the rows;
    /// empty for the recording's own rows.
    pub heading: String,
    /// Rows in the order D188 gives.
    pub rows: Vec<FactRow>,
}

/// The values only the app knows,
/// as UniFFI receives them from Kotlin.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct KnownByTheApp {
    /// File size in bytes,
    /// when the app could ask the drive.
    pub size_bytes: Option<u64>,
    /// Modification time as the app words it.
    pub modified: Option<String>,
    /// Creation time where the platform knows it.
    pub created: Option<String>,
    /// Duration in seconds from the app's own measurement,
    /// when it has one.
    pub duration_secs: Option<f64>,
    /// True peak as the app words it.
    pub true_peak: String,
    /// Playback level as the app words it.
    pub playback_level: String,
}

/// Reads facts from the caller's borrowed descriptor on Unix targets.
#[cfg(unix)]
fn read_from_descriptor(
    fd: i32,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    // What: `BorrowedFd::borrow_raw` wraps the caller's open descriptor without owning it.
    // Why: Kotlin keeps and closes its descriptor; duplicating it gives the reader its own file.
    let borrowed: BorrowedFd = unsafe { BorrowedFd::borrow_raw(fd as RawFd) };
    // What: `try_clone_to_owned` makes our duplicate of the descriptor, closed when the reader drops it.
    // Why: The read can outlive the Kotlin wrapper only through our own file.
    let owned = borrowed.try_clone_to_owned().ok();
    // What: The facts read from the file, or nothing when the copy or the read failed.
    // Why: The handle still exists when the read fails, so Kotlin can ask for the Unknown rows.
    return match owned {
        Some(descriptor) => {
            // What: The owned file the shared reader consumes.
            // Why: `read_facts` takes a boxed `Read + Seek`.
            let file: File = File::from(descriptor);
            read_facts(Box::new(file), extension)
        }
        None => None,
    };
}

/// Reads no facts on targets without Unix descriptors,
/// keeping the UniFFI surface compiling.
#[cfg(not(unix))]
fn read_from_descriptor(
    _fd: i32,
    _extension: Option<&str>,
) -> Option<AudioFileFacts> {
    return None;
}

/// Facts read once from one descriptor,
/// held while the dialog is open.
#[derive(uniffi::Object)]
pub struct AudioFileFactsHandle {
    /// The file facts,
    /// or nothing when the file could not be read.
    facts: Option<AudioFileFacts>,
}

/// Exported constructor and row ordering method of the facts handle.
#[uniffi::export]
impl AudioFileFactsHandle {
    /// Reads the header,
    /// tags,
    /// pictures and chapters from the open descriptor [fd] once.
    ///
    /// The descriptor is borrowed only for this constructor;
    /// the caller closes it after this call returns.
    #[uniffi::constructor]
    pub fn new(
        fd: i32,
        extension: Option<String>,
    ) -> Arc<Self> {
        // What: The facts read from the descriptor, or nothing when the copy or the read failed.
        // Why: The handle still exists when the read fails, so Kotlin can ask for the Unknown rows.
        let facts: Option<AudioFileFacts> = read_from_descriptor(fd, extension.as_deref());
        return Arc::new(AudioFileFactsHandle {
            facts,
        });
    }

    /// Returns the finished D188 groups for the app-known values passed by Kotlin.
    pub fn ordered_groups(
        &self,
        app: KnownByTheApp,
    ) -> Vec<FactGroup> {
        // What: `CoreKnownByTheApp` rebuilds the package's app-known value from the UniFFI record.
        // Why: The package orders its own rows with that type and the app only supplies the values.
        let known = CoreKnownByTheApp {
            size_bytes: app.size_bytes,
            modified: app.modified,
            created: app.created,
            duration_secs: app.duration_secs,
            true_peak: app.true_peak,
            playback_level: app.playback_level,
        };
        // What: `ordered_groups` returns the package's groups for the stored facts or for unreadable facts.
        // Why: The dialog asks again when a measurement arrives without re-reading the file.
        let groups: Vec<CoreFactGroup> = ordered_groups(self.facts.as_ref(), &known);
        return groups.into_iter().map(convert_group).collect();
    }
}

/// Converts one package group into its UniFFI record.
fn convert_group(group: CoreFactGroup) -> FactGroup {
    // What: Rows converted one by one for the UniFFI record.
    // Why: UniFFI records mirror the package rows field by field.
    let rows: Vec<FactRow> = group.rows.into_iter().map(convert_row).collect();
    return FactGroup {
        heading: group.heading,
        rows,
    };
}

/// Converts one package row into its UniFFI record.
fn convert_row(row: CoreFactRow) -> FactRow {
    return FactRow {
        label: row.label,
        value: row.value,
        stands_below_its_label: row.stands_below_its_label,
    };
}

/// Tests of the UniFFI records,
/// values and unreadable handle,
/// in the sidecar file `uniffi_ffi_tests.rs`.
#[cfg(test)]
#[path = "uniffi_ffi_tests.rs"]
mod tests;

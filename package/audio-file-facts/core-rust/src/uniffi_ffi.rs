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

// What: `Arc` is the shared ownership pointer UniFFI objects cross the boundary with.
// Why: UniFFI stores object handles behind an atomically counted pointer shared across threads.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: JavaScript objects are shared by reference.
// ```
use std::sync::Arc;
// What: `BorrowedFd` and `RawFd` wrap the caller's open descriptor number.
// Why: Kotlin keeps and closes its descriptor, so the reader borrows it once and duplicates it for its own file.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FileHandle } from "node:fs/promises";
// ```
#[cfg(unix)]
use std::os::fd::{
    BorrowedFd,
    RawFd,
};
// What: `File` is the owned file descriptor the shared reader consumes.
// Why: `read_facts` takes a boxed `Read + Seek`, built from our duplicated descriptor.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: fs.FileHandle
// ```
#[cfg(unix)]
use std::fs::File;
// What: These package items build the rows and values D188 orders.
// Why: The UniFFI records only mirror the package's own facts, rows and app-known fields.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AudioFileFacts, FactGroup, FactRow, KnownByTheApp, ordered_groups, read_facts } from "./lib";
// ```
use crate::{
    AudioFileFacts,
    FactGroup as CoreFactGroup,
    FactRow as CoreFactRow,
    KnownByTheApp as CoreKnownByTheApp,
    ordered_groups,
    read_facts,
};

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
/// values and unreadable handle.
#[cfg(test)]
mod tests {
    /// Imports the tested items.
    use super::{
        AudioFileFactsHandle,
        FactGroup,
        FactRow,
        KnownByTheApp,
    };

    /// Builds app-known values matching the Android host fixture.
    fn app_values() -> KnownByTheApp {
        return KnownByTheApp {
            size_bytes: Some(1536),
            modified: Some("17 Mar 2024, 14:05".to_string()),
            created: None,
            duration_secs: Some(84.0),
            true_peak: "−0.4 dBTP".to_string(),
            playback_level: "−0.6 dB".to_string(),
        };
    }

    /// Collects row labels into a new list.
    fn row_labels(rows: &[FactRow]) -> Vec<String> {
        // What: The labels are copied into their own list.
        // Why: Comparison reads them beside the expected words without a closure.
        let mut labels: Vec<String> = Vec::new();
        for row in rows {
            labels.push(row.label.clone());
        }
        return labels;
    }

    /// Collects row values into a new list.
    fn row_values(rows: &[FactRow]) -> Vec<String> {
        // What: The values are copied into their own list.
        // Why: Comparison reads them beside the expected words without a closure.
        let mut values: Vec<String> = Vec::new();
        for row in rows {
            values.push(row.value.clone());
        }
        return values;
    }

    /// An unreadable handle keeps Sound and File groups in D188 order with no Created row.
    #[test]
    fn unreadable_handle_returns_d188_groups_without_created() {
        // What: A handle whose read failed holds no facts.
        // Why: The constructor stores None when the read cannot answer.
        let handle = AudioFileFactsHandle {
            facts: None,
        };
        // What: The Android app's order request for unreadable facts.
        // Why: The UniFFI method must mirror ordered_groups and convert each row.
        let groups: Vec<FactGroup> = handle.ordered_groups(app_values());
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].heading, "Sound");
        assert_eq!(groups[1].heading, "File");
        assert_eq!(
            row_labels(&groups[0].rows),
            vec![
                "Format".to_string(),
                "Bit rate".to_string(),
                "Sample rate".to_string(),
                "Channels".to_string(),
                "Duration".to_string(),
                "True peak".to_string(),
                "Playback level".to_string(),
            ],
        );
        assert_eq!(
            row_values(&groups[0].rows),
            vec![
                "Unknown".to_string(),
                "0 kbps".to_string(),
                "Unknown".to_string(),
                "Unknown".to_string(),
                "1:24".to_string(),
                "−0.4 dBTP".to_string(),
                "−0.6 dB".to_string(),
            ],
        );
        assert_eq!(
            row_labels(&groups[1].rows),
            vec!["File size".to_string(), "Modified".to_string()],
        );
        assert_eq!(
            row_values(&groups[1].rows),
            vec!["1.5 KB".to_string(), "17 Mar 2024, 14:05".to_string()],
        );
        // What: The first row is a cell row, not a long text below its label.
        // Why: The flag must cross the boundary unchanged.
        assert_eq!(
            groups[0].rows[0],
            FactRow {
                label: "Format".to_string(),
                value: "Unknown".to_string(),
                stands_below_its_label: false,
            },
        );
    }

    /// A valid descriptor of an unreadable file yields a handle that still answers the Unknown rows.
    #[cfg(unix)]
    #[test]
    fn unreadable_descriptor_keeps_an_unreadable_handle() {
        use std::os::fd::AsRawFd;
        // What: `/dev/null` is a valid open descriptor whose contents are not an audio file.
        // Why: The constructor sees a real borrowable descriptor and a failed read.
        let file = std::fs::File::open("/dev/null").expect("open /dev/null");
        // What: The handle built from that descriptor.
        // Why: It must keep the unreadable handle rather than fail to build.
        let handle = AudioFileFactsHandle::new(file.as_raw_fd(), Some("flac".to_string()));
        // What: The groups it answers for the app-known values.
        // Why: The dialog shows the Unknown rows rather than failing to open.
        let groups: Vec<FactGroup> = handle.ordered_groups(app_values());
        assert_eq!(groups[0].heading, "Sound");
        assert_eq!(groups[0].rows[0].value, "Unknown");
    }
}

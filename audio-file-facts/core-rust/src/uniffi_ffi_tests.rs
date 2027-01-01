//! Tests of the UniFFI records,
//! values and unreadable handle.

/// Imports the way from a file to its descriptor number.
#[cfg(unix)]
use std::os::fd::AsRawFd;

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

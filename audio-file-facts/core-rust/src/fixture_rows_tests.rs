//! Regression record for the app-visible groups,
//! labels,
//! values,
//! order and text layout.
//! See the package README for the prior-player capture and verified additions.

use crate::{
    KnownByTheApp,
    ordered_groups,
    read_facts,
};
use serde_json::{
    Value,
    to_value,
};
use std::{
    io::Cursor,
    path::Path,
    time::Instant,
};

/// Exercise exactly the values that an app lacking its own duration would pass.
/// The reference includes the physical file size,
/// so compressed bit rates are checked too.
#[test]
fn each_captured_fixture_preserves_every_file_details_row() {
    let snapshot: Value =
        serde_json::from_str(include_str!("fixture_rows.json")).expect("captured details");
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../music-player/desktop-app/fixture");
    let expected = snapshot.as_object().expect("rows by name");
    assert!(!expected.is_empty());
    // A fixture added for a new decoder is also an input to both dialogs.
    // Requiring its name catches a forgotten metadata comparison.
    for entry in directory.read_dir().expect("player fixtures") {
        let path = entry.expect("fixture").path();
        // The player leaves a folder of its own beside the songs of every folder somebody opens in it.
        if path.is_dir() {
            continue;
        }
        let key = path
            .file_name()
            .expect("fixture name")
            .to_str()
            .expect("UTF-8 fixture name");
        assert!(
            expected.contains_key(key),
            "capture the File details rows for {key}"
        );
    }
    for (name, rows) in expected {
        let file = directory.join(name);
        let data = std::fs::read(&file).expect("captured input");
        let app = KnownByTheApp {
            size_bytes: Some(data.len() as u64),
            duration_secs: None,
            modified: None,
            created: None,
            true_peak: "unknown".to_string(),
            playback_level: "unknown".to_string(),
        };
        let start = Instant::now();
        let facts = read_facts(
            Cursor::new(data),
            file.extension().and_then(|s| return s.to_str()),
        )
        .expect("readable header");
        let groups = ordered_groups(Some(&facts), &app);
        eprintln!("{name} produced File details in {:?}", start.elapsed());
        let actual = groups
            .iter()
            .map(|group| {
                let entries = group
                    .rows
                    .iter()
                    .map(|row| return (&row.label, &row.value, row.stands_below_its_label))
                    .collect::<Vec<_>>();
                return (&group.heading, entries);
            })
            .collect::<Vec<_>>();
        assert_eq!(&to_value(actual).expect("display rows"), rows, "{name}");
    }
}

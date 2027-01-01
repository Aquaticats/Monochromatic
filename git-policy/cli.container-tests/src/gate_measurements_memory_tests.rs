//! Sidecar tests for the watch lifecycle branches.

use super::*;
use crate::gate_measurements_memory::{
    GATE_MEMORY_POLL_MILLISECONDS,
    watch_container_memory,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Make a disposable directory under the package target folder.
fn target_scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
    fs::create_dir_all(&base).expect("gate measurement scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("gate measurement scratch directory is made");
}

#[test]
fn watch_reports_the_not_there_sentinel_for_an_absent_scope_and_stops_twice() {
    let tree: tempfile::TempDir = target_scratch("watch-absent-");
    let watch = watch_container_memory(
        "3f2a9c1e",
        Some(tree.path()),
        Some(1_000),
        Duration::from_millis(10),
    );
    std::thread::sleep(Duration::from_millis(30));
    watch.stop().expect("watch stops");
    watch.stop().expect("second stop does nothing");
    assert_eq!(watch.last_read(), ContainerMemoryRead::CgroupNotThere);
    assert_eq!(GATE_MEMORY_POLL_MILLISECONDS, 100);
}

#[test]
fn kill_line_names_the_unique_kept_last_whole_reading() {
    let tree: tempfile::TempDir = target_scratch("watch-reading-");
    let watch = watch_container_memory(
        "3f2a9c1e",
        Some(tree.path()),
        Some(1_000),
        Duration::from_millis(10),
    );
    watch.stop().expect("watch stops");
    let line: MemoryKillLine = container_memory_killed_line(
        GateContainerRole::Clippy,
        &ContainerMemoryRead::ReadingNotWhole,
    );
    assert_eq!(line, MemoryKillLine::NoKill);
}

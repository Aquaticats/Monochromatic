//! Sidecar tests for counter parsing and whole-reading parts from TypeScript branches.

use super::*;
use crate::gate_measurements_types::{
    ContainerMemorySample,
    NamedCounters,
};
use crate::scope_accounting_whole_readings::parts_of;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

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
fn fields_of_splits_tabs_and_runs_of_spaces() {
    assert_eq!(
        fields_of("VmRSS:\t   12345 kB"),
        vec![
            String::from("VmRSS:"),
            String::from("12345"),
            String::from("kB")
        ]
    );
    assert_eq!(fields_of("   "), Vec::<String>::new());
}

#[test]
fn counters_of_keeps_line_order_and_updates_a_repeated_name_in_place() {
    let tree: tempfile::TempDir = target_scratch("counters-");
    let path: PathBuf = tree.path().join("memory.events");
    fs::write(&path, "max 1\nbad line here\noom 2\noom_kill 1\nmax 3\n")
        .expect("counter file writes");
    let counters: NamedCounters = counters_of(&path).expect("counter file reads");
    assert_eq!(
        counters.entries(),
        [
            (String::from("max"), 3),
            (String::from("oom"), 2),
            (String::from("oom_kill"), 1),
        ]
    );
}

#[test]
fn reading_of_sample_names_only_the_parts_the_sample_answered() {
    let sample: ContainerMemorySample = ContainerMemorySample {
        cgroup_path: PathBuf::from("/fixture/scope.scope"),
        read_at: String::from("2026-11-27T13:00:00.000Z"),
        current_bytes: Some(629_145_600),
        peak_bytes: None,
        max_bytes: Some(3_221_225_472),
        swap_current_bytes: None,
        swap_max_bytes: None,
        pids_current: Some(23),
        pids_peak: None,
        stat: NamedCounters::new(),
        events: {
            let mut events = NamedCounters::new();
            events.insert(String::from("oom_kill"), 1);
            events
        },
    };
    let reading: CgroupReading = reading_of_sample(&sample);
    let parts: BTreeSet<String> = parts_of(&reading);
    let expected: BTreeSet<String> = BTreeSet::from([
        String::from("currentBytes"),
        String::from("maxBytes"),
        String::from("pidsCurrent"),
        String::from("events.oom_kill"),
    ]);
    assert_eq!(parts, expected);
}

#[test]
fn figure_of_refuses_absent_and_non_whole_numbers() {
    let tree: tempfile::TempDir = target_scratch("figure-");
    let absent: PathBuf = tree.path().join("absent");
    assert_eq!(figure_of(&absent).expect("absent figure is none"), None);
    let malformed: PathBuf = tree.path().join("malformed");
    fs::write(&malformed, "12x\n").expect("malformed figure writes");
    assert_eq!(
        figure_of(&malformed).expect("malformed figure is none"),
        None
    );
    let whole: PathBuf = tree.path().join("whole");
    fs::write(&whole, " 42 \n").expect("whole figure writes");
    assert_eq!(figure_of(&whole).expect("whole figure reads"), Some(42));
}

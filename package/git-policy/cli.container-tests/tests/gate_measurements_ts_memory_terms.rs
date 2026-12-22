//! What:
//!  Rust tests named from the terms of `native-gate-container-memory.unit.test.ts`.
//! Why:
//!  The ported memory reader and kill line must cover the TypeScript terms,
//!  including absent,
//!  partial and lost-part readings.

use git_policy_cli_container_tests::gate_measurements_cgroup_path::container_cgroup_path_of;
use git_policy_cli_container_tests::gate_measurements_cgroup_memory::read_container_memory;
use git_policy_cli_container_tests::gate_measurements_memory::{
    MemoryKillLine,
    container_memory_killed,
    container_memory_killed_line,
};
use git_policy_cli_container_tests::gate_measurements_types::{
    ContainerMemoryRead,
    ContainerMemorySample,
    GateContainerRole,
    NamedCounters,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Make one disposable directory under the package target folder.
fn scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
    fs::create_dir_all(&base).expect("gate measurement scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("gate measurement scratch directory is made");
}

/// Write one fixture scope file,
/// creating its parent directories.
fn write_scope_file(
    scope: &Path,
    name: &str,
    text: &str,
) {
    let path: PathBuf = scope.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("scope file parent exists");
    }
    fs::write(&path, text).expect("scope file is written");
}

/// Write a bounded fixture scope with every kernel file the reader names.
fn bounded_scope(path: &Path) {
    let files: [(&str, &str); 9] = [
        ("memory.current", "629145600\n"),
        ("memory.peak", "1589641216\n"),
        ("memory.max", "3221225472\n"),
        ("memory.swap.current", "11534336\n"),
        ("memory.swap.max", "0\n"),
        ("pids.current", "23\n"),
        ("pids.peak", "133\n"),
        (
            "memory.stat",
            "anon 71093452\nfile 481349632\nshmem 860160\nkernel 25894912\n",
        ),
        (
            "memory.events",
            "low 0\nhigh 0\nmax 0\noom 0\noom_kill 0\noom_group_kill 0\n",
        ),
    ];
    for (name, text) in files {
        write_scope_file(path, name, text);
    }
}

/// Build a counter record from named values.
fn counters_of(pairs: &[(&str, u64)]) -> NamedCounters {
    let mut counters: NamedCounters = NamedCounters::new();
    for (name, value) in pairs {
        counters.insert(name.to_string(), *value);
    }
    return counters;
}

/// Build a killed sample matching the TypeScript fixture.
fn killed_sample() -> ContainerMemorySample {
    return ContainerMemorySample {
        cgroup_path: PathBuf::from("/sys/fs/cgroup/libpod-x.scope"),
        read_at: String::from("2026-11-27T13:00:00.000Z"),
        current_bytes: Some(3_221_225_472),
        peak_bytes: Some(3_221_225_472),
        max_bytes: Some(3_221_225_472),
        swap_current_bytes: Some(0),
        swap_max_bytes: Some(0),
        pids_current: Some(4),
        pids_peak: Some(576),
        stat: counters_of(&[("anon", 1_073_741_824)]),
        events: counters_of(&[("max", 1_024), ("oom", 1), ("oom_kill", 1)]),
    };
}

#[test]
fn names_the_scope_podman_makes_for_a_container_under_the_accounts_own_slice() {
    let id: String = "3f2a9c1e".repeat(8);
    let path: PathBuf = container_cgroup_path_of(
        id.as_str(),
        Some(Path::new("/sys/fs/cgroup")),
        Some(1_000),
    );
    assert_eq!(
        path.to_string_lossy(),
        format!("/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-{id}.scope")
    );
}

#[test]
fn reads_the_kernels_own_figures_of_one_container_its_anonymous_file_and_shared_charges_among_them() {
    let tree = scratch("read-figures-");
    let scope: PathBuf = tree.path().join("bounded.scope");
    bounded_scope(scope.as_path());
    let read: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::CgroupNotThere,
    )
    .expect("bounded scope reads");
    let sample: &ContainerMemorySample = read.as_sample().expect("whole sample");
    assert_eq!(sample.current_bytes, Some(629_145_600));
    assert_eq!(sample.peak_bytes, Some(1_589_641_216));
    assert_eq!(sample.max_bytes, Some(3_221_225_472));
    assert_eq!(sample.swap_current_bytes, Some(11_534_336));
    assert_eq!(sample.pids_current, Some(23));
    assert_eq!(sample.pids_peak, Some(133));
    assert_eq!(sample.stat.get("anon"), Some(71_093_452));
    assert_eq!(sample.stat.get("file"), Some(481_349_632));
    assert_eq!(sample.stat.get("shmem"), Some(860_160));
    assert_eq!(sample.events.get("oom_kill"), Some(0));
    assert!(sample.read_at.contains('T'));
}

#[test]
fn answers_that_the_cgroup_is_not_there_once_a_container_ended_rather_than_failing_the_gate_it_watched() {
    let tree = scratch("read-gone-");
    let scope: PathBuf = tree.path().join("gone.scope");
    let read: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::CgroupNotThere,
    )
    .expect("missing scope is a reading");
    assert_eq!(read, ContainerMemoryRead::CgroupNotThere);
}

#[test]
fn answers_the_files_a_scope_holds_and_nothing_for_the_ones_it_has_not_so_a_kernel_without_one_is_no_failure() {
    let tree = scratch("read-partial-");
    let scope: PathBuf = tree.path().join("partial.scope");
    write_scope_file(scope.as_path(), "memory.events", "oom_kill 1\n");
    let read: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::CgroupNotThere,
    )
    .expect("partial scope reads");
    let sample: &ContainerMemorySample = read.as_sample().expect("partial sample is whole");
    assert_eq!(sample.events.get("oom_kill"), Some(1));
    assert_eq!(sample.peak_bytes, None);
    assert_eq!(sample.stat.len(), 0);
}

#[test]
fn answers_that_the_reading_is_no_whole_reading_of_a_group_that_is_there_and_answered_no_file_of_its_own() {
    let tree = scratch("read-empty-");
    let scope: PathBuf = tree.path().join("empty.scope");
    fs::create_dir_all(scope.as_path()).expect("empty scope directory is made");
    let read: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::CgroupNotThere,
    )
    .expect("empty scope reads");
    assert_eq!(read, ContainerMemoryRead::ReadingNotWhole);
}

#[test]
fn answers_that_the_reading_is_no_whole_reading_of_one_that_lost_a_part_of_the_reading_it_would_replace() {
    let tree = scratch("read-lost-part-");
    let scope: PathBuf = tree.path().join("bounded.scope");
    bounded_scope(scope.as_path());
    let first: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::CgroupNotThere,
    )
    .expect("whole scope reads");
    let whole: ContainerMemorySample = match &first {
        ContainerMemoryRead::Sample(found) => found.as_ref().clone(),
        _ => panic!("bounded scope gives one whole sample"),
    };
    let replaced: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::Sample(Box::new(whole)),
    )
    .expect("whole replaces whole");
    assert!(replaced.as_sample().is_some());
    fs::remove_file(scope.join("memory.events")).expect("events file is removed");
    let lost: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &first,
    )
    .expect("lost part reads");
    assert_eq!(lost, ContainerMemoryRead::ReadingNotWhole);
    let fresh: ContainerMemoryRead = read_container_memory(
        scope.as_path(),
        &ContainerMemoryRead::CgroupNotThere,
    )
    .expect("lost part without replaces reads");
    assert_ne!(fresh, ContainerMemoryRead::CgroupNotThere);
}

#[test]
fn counts_a_cgroup_whose_events_hold_a_kill_and_not_one_whose_out_of_memory_event_ended_no_process() {
    assert!(container_memory_killed(&counters_of(&[("oom_kill", 1)])));
    assert!(!container_memory_killed(&counters_of(&[("oom", 1), ("oom_kill", 0)])));
    assert!(!container_memory_killed(&counters_of(&[("oom", 0), ("oom_kill", 0)])));
    assert!(!container_memory_killed(&counters_of(&[])));
}

#[test]
fn names_the_container_the_kill_the_bound_the_kernel_held_it_at_and_the_two_options_that_raise_it() {
    let sample: ContainerMemoryRead =
        ContainerMemoryRead::Sample(Box::new(killed_sample()));
    let line: MemoryKillLine =
        container_memory_killed_line(GateContainerRole::Suite, &sample);
    let text: String = match line {
        MemoryKillLine::Line(found) => found,
        MemoryKillLine::NoKill => panic!("killed sample gives a line"),
    };
    assert!(text.contains("The suite's container"));
    assert!(text.contains("killed for memory"));
    assert!(text.contains("3.0 GiB"));
    assert!(text.contains("--memory"));
    assert!(text.contains("--container-memory"));
    assert!(text.contains("not a failing test"));
}

#[test]
fn names_clippys_container_as_its_own_when_clippy_was_the_one_killed() {
    let sample: ContainerMemoryRead =
        ContainerMemoryRead::Sample(Box::new(killed_sample()));
    let line: MemoryKillLine =
        container_memory_killed_line(GateContainerRole::Clippy, &sample);
    let text: String = match line {
        MemoryKillLine::Line(found) => found,
        MemoryKillLine::NoKill => panic!("killed sample gives a line"),
    };
    assert!(text.contains("Clippy's container"));
}

#[test]
fn says_nothing_when_the_container_met_no_kill_so_a_green_log_carries_no_such_line() {
    let mut survived: ContainerMemorySample = killed_sample();
    survived.current_bytes = Some(629_145_600);
    survived.peak_bytes = Some(1_516_845_056);
    survived.events = counters_of(&[("max", 0), ("oom", 0), ("oom_kill", 0)]);
    let sample: ContainerMemoryRead = ContainerMemoryRead::Sample(Box::new(survived));
    assert_eq!(
        container_memory_killed_line(GateContainerRole::Suite, &sample),
        MemoryKillLine::NoKill
    );
}

#[test]
fn says_nothing_about_a_container_whose_cgroup_was_never_read() {
    assert_eq!(
        container_memory_killed_line(
            GateContainerRole::Suite,
            &ContainerMemoryRead::CgroupNotThere,
        ),
        MemoryKillLine::NoKill
    );
    assert_eq!(
        container_memory_killed_line(
            GateContainerRole::Suite,
            &ContainerMemoryRead::ReadingNotWhole,
        ),
        MemoryKillLine::NoKill
    );
}

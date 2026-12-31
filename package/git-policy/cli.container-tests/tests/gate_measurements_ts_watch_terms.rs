//! What:
//!  Rust tests named from the watch terms of `native-gate-container-memory.unit.test.ts`.
//! Why:
//!  A watch must keep the last whole reading while a container's scope goes away.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::gate_measurements_memory::{
    GATE_MEMORY_POLL_MILLISECONDS,
    MemoryKillLine,
    container_memory_killed,
    container_memory_killed_line,
    watch_container_memory,
};
use git_policy_cli_container_tests::gate_measurements_types::{
    ContainerMemoryRead,
    ContainerMemorySample,
    GateContainerRole,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The container ID in the shape podman writes.
const CONTAINER_ID: &str = "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e";
/// The account whose user manager runs the fixture container.
const USER_ID: u32 = 1_000;

/// Make one disposable directory under the package target folder.
fn scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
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

/// Write a bounded fixture scope under the host's user slice shape.
fn bounded_scope(root: &Path) -> PathBuf {
    let scope: PathBuf = root
        .join("user.slice")
        .join(format!("user-{USER_ID}.slice"))
        .join(format!("user@{USER_ID}.service"))
        .join("user.slice")
        .join(format!("libpod-{CONTAINER_ID}.scope"));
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
        write_scope_file(scope.as_path(), name, text);
    }
    return scope;
}

/// Wait until one bounded watch condition holds.
fn wait_until(
    mut condition: impl FnMut() -> bool,
    description: &str,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    loop {
        if condition() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{description}: condition timed out"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn keeps_the_last_figures_a_running_containers_cgroup_gave_so_a_kill_counted_while_it_ran_is_still_there_when_it_ends()
 {
    let tree = scratch("watch-kill-");
    let scope: PathBuf = bounded_scope(tree.path());
    let watch = watch_container_memory(
        CONTAINER_ID,
        Some(tree.path()),
        Some(USER_ID),
        Duration::from_millis(GATE_MEMORY_POLL_MILLISECONDS),
    );
    wait_until(
        || return watch.last_read() != ContainerMemoryRead::CgroupNotThere,
        "watch reads the scope",
    );
    let first: ContainerMemoryRead = watch.last_read();
    let first_sample: &ContainerMemorySample = first.as_sample().expect("first reading is whole");
    assert_eq!(first_sample.peak_bytes, Some(1_589_641_216));
    write_scope_file(
        scope.as_path(),
        "memory.events",
        "low 0\nhigh 0\nmax 1024\noom 1\noom_kill 1\noom_group_kill 0\n",
    );
    wait_until(
        || {
            return match watch.last_read().as_sample() {
                Some(sample) => container_memory_killed(&sample.events),
                None => false,
            };
        },
        "watch reads the kill",
    );
    watch.stop().expect("watch stops");
    let last: ContainerMemoryRead = watch.last_read();
    assert_eq!(
        last.as_sample()
            .and_then(|sample| return sample.events.get("oom_kill")),
        Some(1)
    );
}

#[test]
fn answers_nothing_for_a_container_whose_cgroup_never_appeared_rather_than_failing_the_gate_it_watches()
 {
    let tree = scratch("watch-absent-");
    let watch = watch_container_memory(
        CONTAINER_ID,
        Some(tree.path()),
        Some(USER_ID),
        Duration::from_millis(GATE_MEMORY_POLL_MILLISECONDS),
    );
    std::thread::sleep(Duration::from_millis(50));
    watch.stop().expect("watch stops");
    assert_eq!(watch.last_read(), ContainerMemoryRead::CgroupNotThere);
}

#[test]
fn keeps_the_whole_reading_a_killed_container_gave_when_its_group_loses_memory_events_part_way_through_the_next_so_the_gate_still_names_the_kill()
 {
    let tree = scratch("watch-lost-events-");
    let scope: PathBuf = bounded_scope(tree.path());
    write_scope_file(
        scope.as_path(),
        "memory.events",
        "low 0\nhigh 0\nmax 1\noom 1\noom_kill 1\noom_group_kill 0\n",
    );
    let interval: u64 = 20;
    let watch = watch_container_memory(
        CONTAINER_ID,
        Some(tree.path()),
        Some(USER_ID),
        Duration::from_millis(interval),
    );
    wait_until(
        || {
            return match watch.last_read().as_sample() {
                Some(sample) => container_memory_killed(&sample.events),
                None => false,
            };
        },
        "watch reads the kill",
    );
    fs::remove_file(scope.join("memory.events")).expect("events file is removed");
    std::thread::sleep(Duration::from_millis(interval * 4));
    watch.stop().expect("watch stops");
    let last: ContainerMemoryRead = watch.last_read();
    let line: MemoryKillLine = container_memory_killed_line(GateContainerRole::Suite, &last);
    let text: String = match line {
        MemoryKillLine::Line(found) => found,
        MemoryKillLine::NoKill => panic!("kept whole reading still names the kill"),
    };
    assert!(text.contains("1 out-of-memory kill"));
}

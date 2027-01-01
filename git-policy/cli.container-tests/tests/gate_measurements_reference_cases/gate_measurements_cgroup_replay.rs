//! What:
//!  Replays the captured container cgroup path,
//!  memory reading,
//!  kill line and watch cases against the Rust port.
//! Why:
//!  The memory reader and watch are the durable oracle for the gate's kill report.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    array,
    error_outcome,
    json_object,
    killed_line_to_json,
    read_outcome,
    read_to_json,
    sample_from_json,
    target_scratch,
    write_bounded_scope,
    write_entries,
    write_scope_file,
};
/// Import the cgroup memory reader and field splitter.
use git_policy_cli_container_tests::gate_measurements_cgroup_memory::{
    fields_of,
    read_container_memory,
};
/// Import the container cgroup path builder.
use git_policy_cli_container_tests::gate_measurements_cgroup_path::container_cgroup_path_of;
/// Import the memory watch,
/// kill predicate and kill line.
use git_policy_cli_container_tests::gate_measurements_memory::{
    MemoryKillLine,
    container_memory_killed,
    container_memory_killed_line,
    watch_container_memory,
};
/// Import the container reading,
/// role and count record types.
use git_policy_cli_container_tests::gate_measurements_types::{
    ContainerMemoryRead,
    GateContainerRole,
    NamedCounters,
};
/// Import serde's JSON value type.
use serde_json::Value;
/// Import path types for the fixture tree.
use std::path::PathBuf;
/// Import timing types for the bounded watch waits.
use std::time::{
    Duration,
    Instant,
};

/// Build the named counter record from one fixture object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(events)
/// ```
fn counters_of_input(value: &Value) -> NamedCounters {
    return super::gate_measurements_case_support::counters_from_json(value);
}

/// Replay one container cgroup path case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerCgroupPathOf(input)
/// ```
fn replay_cgroup_path(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let container_id: &str = input["containerId"]
        .as_str()
        .expect("containerId is a string");
    let root: PathBuf = PathBuf::from(input["root"].as_str().expect("root is a string"));
    let user_id: u32 = u32::try_from(input["userId"].as_u64().expect("userId is a number"))
        .expect("userId fits u32");
    let actual: PathBuf =
        container_cgroup_path_of(container_id, Some(root.as_path()), Some(user_id));
    assert_eq!(
        Value::String(actual.to_string_lossy().into_owned()),
        *expected,
        "{id}"
    );
}

/// Replay one field splitter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fieldsOf(input.line)
/// ```
fn replay_fields(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let line: &str = input["line"].as_str().expect("line is a string");
    let fields: Vec<Value> = fields_of(line).into_iter().map(Value::String).collect();
    assert_eq!(Value::Array(fields), *expected, "{id}");
}

/// Replay one container memory reading case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readContainerMemory({ cgroupPath, replaces })
/// ```
fn replay_read(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("read-");
    let root_text: String = tree.path().to_string_lossy().into_owned();
    let entries: &[Value] = input.get("entries").map(array).unwrap_or(&[]);
    write_entries(
        tree.path(),
        entries,
        &[("{{CASE_DIR}}", root_text.as_str())],
    );
    let relative: &str = input["cgroupPath"]
        .as_str()
        .expect("cgroupPath is a string");
    let cgroup_path: PathBuf = tree.path().join(relative);
    let replaces: ContainerMemoryRead = match input.get("replaces") {
        Some(Value::Object(_)) => {
            ContainerMemoryRead::Sample(Box::new(sample_from_json(&input["replaces"])))
        }
        _ => ContainerMemoryRead::CgroupNotThere,
    };
    let actual: Value = match read_container_memory(cgroup_path.as_path(), &replaces) {
        Ok(read) => read_outcome(&read, tree.path()),
        Err(error) => error_outcome(&error),
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one out-of-memory kill predicate case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerMemoryKilled({ events })
/// ```
fn replay_killed(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let events: NamedCounters = counters_of_input(&input["events"]);
    assert_eq!(
        Value::Bool(container_memory_killed(&events)),
        *expected,
        "{id}"
    );
}

/// Replay one memory kill line case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerMemoryKilledLine({ role, sample })
/// ```
fn replay_killed_line(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let role_text: &str = input["role"].as_str().expect("role is a string");
    let role: GateContainerRole = GateContainerRole::from_name(role_text).expect("known role");
    let sample_kind: &str = input["sampleKind"]
        .as_str()
        .expect("sampleKind is a string");
    let sample: ContainerMemoryRead = match sample_kind {
        "sample" => ContainerMemoryRead::Sample(Box::new(sample_from_json(&input["sample"]))),
        "reading-not-whole" => ContainerMemoryRead::ReadingNotWhole,
        _ => ContainerMemoryRead::CgroupNotThere,
    };
    let line: MemoryKillLine = container_memory_killed_line(role, &sample);
    assert_eq!(killed_line_to_json(&line), *expected, "{id}");
}

/// Wait until one bounded condition holds,
/// failing with the case name after five seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await until({ condition, description });
/// ```
fn wait_until(
    mut condition: impl FnMut() -> bool,
    id: &str,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    loop {
        if condition() {
            return;
        }
        assert!(Instant::now() < deadline, "{id}: condition timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Replay one container memory watch case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchContainerMemory({ containerId, root, userId, intervalMilliseconds })
/// ```
fn replay_watch(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("watch-");
    let scenario: &str = input["scenario"].as_str().expect("scenario is a string");
    let container_id: &str = input["containerId"]
        .as_str()
        .expect("containerId is a string");
    let user_id: u32 = u32::try_from(input["userId"].as_u64().expect("userId is a number"))
        .expect("userId fits u32");
    let interval: u64 = input["intervalMilliseconds"]
        .as_u64()
        .expect("intervalMilliseconds is a number");
    let root: PathBuf = tree
        .path()
        .join(input["root"].as_str().expect("root is a string"));
    let relative: String = format!(
        "user.slice/user-{user_id}.slice/user@{user_id}.service/user.slice/libpod-{container_id}.scope"
    );
    let actual: Value = match scenario {
        "full-then-kill" => {
            let scope: PathBuf = write_bounded_scope(root.as_path(), relative.as_str());
            let watch = watch_container_memory(
                container_id,
                Some(root.as_path()),
                Some(user_id),
                Duration::from_millis(interval),
            );
            wait_until(
                || return watch.last_read() != ContainerMemoryRead::CgroupNotThere,
                id,
            );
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
                id,
            );
            watch.stop().expect("watch stops");
            json_object(vec![(
                "lastRead",
                read_to_json(&watch.last_read(), tree.path()),
            )])
        }
        "absent" => {
            let watch = watch_container_memory(
                container_id,
                Some(root.as_path()),
                Some(user_id),
                Duration::from_millis(interval),
            );
            std::thread::sleep(Duration::from_millis(60));
            watch.stop().expect("watch stops");
            json_object(vec![(
                "lastRead",
                read_to_json(&watch.last_read(), tree.path()),
            )])
        }
        _ => {
            let scope: PathBuf = write_bounded_scope(root.as_path(), relative.as_str());
            write_scope_file(
                scope.as_path(),
                "memory.events",
                "low 0\nhigh 0\nmax 1\noom 1\noom_kill 1\noom_group_kill 0\n",
            );
            let watch = watch_container_memory(
                container_id,
                Some(root.as_path()),
                Some(user_id),
                Duration::from_millis(interval),
            );
            wait_until(
                || {
                    return match watch.last_read().as_sample() {
                        Some(sample) => container_memory_killed(&sample.events),
                        None => false,
                    };
                },
                id,
            );
            std::fs::remove_file(scope.join("memory.events")).expect("events file is removed");
            std::thread::sleep(Duration::from_millis(interval * 4));
            watch.stop().expect("watch stops");
            let last_read: ContainerMemoryRead = watch.last_read();
            let line: MemoryKillLine =
                container_memory_killed_line(GateContainerRole::Suite, &last_read);
            json_object(vec![
                ("lastRead", read_to_json(&last_read, tree.path())),
                ("killedLine", killed_line_to_json(&line)),
            ])
        }
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one cgroup memory or watch operation,
/// answering whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (operation) { ... }
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "containerCgroupPathOf" => replay_cgroup_path(input, expected, id),
        "fieldsOf" => replay_fields(input, expected, id),
        "readContainerMemory" => replay_read(input, expected, id),
        "containerMemoryKilled" => replay_killed(input, expected, id),
        "containerMemoryKilledLine" => replay_killed_line(input, expected, id),
        "watchContainerMemory" => replay_watch(input, expected, id),
        _ => return false,
    }
    return true;
}

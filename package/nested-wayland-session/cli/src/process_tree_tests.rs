//! Unit tests for the bounded `/proc` process-tree readers.

/// Imports process spawning and the result channel.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Imports the bound of the wait for the child's name.
use std::time::{
    Duration,
    Instant,
};

/// Imports the result channel.
use anyhow::Result;

/// Imports the readers under test.
use super::{
    process_belongs_to_roots,
    process_is_named_descendant,
    process_name_and_parent,
};

/// How long the child may take to carry the name of its program.
const NAME_BOUND: Duration = Duration::from_secs(10);

/// How long the test rests between two looks at the child's name.
const NAME_POLL_INTERVAL: Duration = Duration::from_millis(5);

/// A child `sleep` process killed and reaped when the test ends.
struct SleepGuard {
    /// The running child.
    child: Child,
}

/// Stops a still-running sleep child.
impl Drop for SleepGuard {
    /// Kills and reaps the child.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The current test process belongs to itself and never to an empty root list.
#[test]
fn a_process_belongs_to_itself_as_a_root() {
    let pid = std::process::id();
    assert!(process_belongs_to_roots(pid, &[pid]));
    assert!(!process_belongs_to_roots(pid, &[]));
    assert!(!process_belongs_to_roots(u32::MAX, &[pid]));
    assert!(process_name_and_parent(pid).is_some());
}

/// A spawned child is a descendant of the test process and carries its own command name.
#[test]
fn a_child_process_is_found_under_its_parent() -> Result<()> {
    let child = Command::new("sleep")
        .arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let guard = SleepGuard {
        child,
    };
    let pid = guard.child.id();
    let parent = std::process::id();
    assert!(process_belongs_to_roots(pid, &[parent]));
    // The kernel lets the parent go on before it renames the child after its new program, so the name is asked for until it
    // is there.
    let deadline = Instant::now() + NAME_BOUND;
    while !process_is_named_descendant(pid, "sleep", parent) {
        assert!(
            Instant::now() < deadline,
            "the child never carried the name of its program"
        );
        std::thread::sleep(NAME_POLL_INTERVAL);
    }
    assert!(!process_is_named_descendant(pid, "orca", parent));
    return Ok(());
}

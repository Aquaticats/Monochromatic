//! What:
//!  A live old-style `flock` holder for the legacy compatibility tests.
//! Why:
//!  Probing and keeping the earlier release's lock needs another process holding that lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using holder = await startOldHolder(path);
//! ```

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// A live old-style holder running `flock` on a path.
pub struct OldHolder {
    child: Option<Child>,
    group: u32,
}

impl OldHolder {
    /// Kills the holder's process group and reaps it.
    pub fn kill(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let pid = i32::try_from(self.group)
            .ok()
            .and_then(rustix::process::Pid::from_raw);
        if let Some(named) = pid {
            let _sent = rustix::process::kill_process_group(
                named,
                rustix::process::Signal::KILL,
            );
        }
        let _waited = child.wait();
        if let Some(named) = pid {
            let deadline: Instant = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline
                && rustix::process::test_kill_process_group(named).is_ok()
            {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

impl Drop for OldHolder {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Starts a live `flock` holder on a path and waits until it holds the lock.
pub fn start_old_holder(path: &Path) -> OldHolder {
    let mut child: Child = Command::new("flock")
        .args([
            "--nonblock",
            "--exclusive",
            "--conflict-exit-code",
            "200",
            path.to_str().expect("UTF-8 fixture path"),
            "sh",
            "-c",
            "echo held; exec sleep 60",
        ])
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .expect("old holder starts");
    let group: u32 = child.id();
    let stdout = child.stdout.take().expect("holder stdout pipe");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let _read = reader.read_line(&mut line);
    assert_eq!(line.trim(), "held", "old holder reports the lock");
    return OldHolder {
        child: Some(child),
        group,
    };
}

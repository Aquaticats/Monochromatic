//! Tests of `private_bus.rs`.

use super::*;

/// What:
///     `Command` describes a program to start,
///     and `Instant` measures how long a start took.
/// Why:
///     A stand-in daemon that prints no address needs a program of its own,
///     and the check needs the time the start took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// import { performance } from 'node:perf_hooks';
/// ```
use std::process::Command;
/// What:
///     `Instant` is a point on the clock that never goes back.
/// Why:
///     The test checks that a silent daemon ends at the address wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::Instant;

/// The most bytes the path of a Unix socket holds.
const SOCKET_PATH_LIMIT: usize = 107;

#[test]
fn a_daemon_that_never_prints_its_address_ends_at_the_address_wait() {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let folder = Path::new(&runtime).join(format!("silent-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the scratch folder is made");
    // `sleep` stays alive without printing anything, as a daemon that never reports its address.
    let mut daemon = Command::new("sleep");
    daemon.arg("1");
    let started = Instant::now();
    // `catch_unwind` takes the panic of the failed start as an answer; `AssertUnwindSafe` lets the closure take `daemon`.
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        return PrivateBus::start_spawned_in(folder.clone(), daemon, Duration::from_millis(100));
    }));
    assert!(
        outcome.is_err(),
        "a daemon that prints no address fails the start"
    );
    assert!(
        started.elapsed() < Duration::from_millis(700),
        "the start ends at its address wait, not when the daemon exits: {:?}",
        started.elapsed()
    );
}

#[test]
fn the_socket_path_stays_short_under_a_runtime_folder_of_the_largest_account_number() {
    // The daemon names its socket itself, so the length of that name is read from a running one.
    let bus = PrivateBus::start();
    let socket = bus
        .address
        .strip_prefix("unix:path=")
        .and_then(|rest| return rest.split(',').next())
        .expect("the address names the socket's path");
    let name = Path::new(socket)
        .file_name()
        .expect("the socket has a name");
    let longest = socket_folder(
        Path::new(&format!("/run/user/{}", u32::MAX)),
        u32::MAX,
        u32::MAX,
    )
    .join(name);
    assert!(
        longest.as_os_str().len() <= SOCKET_PATH_LIMIT,
        "{} bytes: {}",
        longest.as_os_str().len(),
        longest.display()
    );
}

#[test]
#[should_panic(expected = "Socket name too long")]
fn a_start_that_fails_says_what_the_daemon_said() {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    // An invented folder name long enough on its own to pass the limit.
    let long = Path::new(&runtime).join(format!(
        "too-long-{}-{}",
        std::process::id(),
        "x".repeat(SOCKET_PATH_LIMIT)
    ));
    // Removed when the test unwinds, so no folder is left behind.
    let _left = Removed(long.clone());
    drop(PrivateBus::start_in(&long));
}

/// A folder that is removed when this value goes away.
struct Removed(PathBuf);

/// Removes the folder.
impl Drop for Removed {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            tracing::debug!(%error, "the test's folder could not be removed");
        }
    }
}

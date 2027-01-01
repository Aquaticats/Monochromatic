//! Tests of `private_bus.rs`.

use super::*;

/// The most bytes the path of a Unix socket holds.
const SOCKET_PATH_LIMIT: usize = 107;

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

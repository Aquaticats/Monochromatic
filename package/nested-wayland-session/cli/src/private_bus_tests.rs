//! Unit tests for the private bus configuration.

/// What:
///      `use super::PRIVATE_BUS_CONFIG;`.
///  The configuration text under test.
/// Why:
///       The test compares it with the host's stock session bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PRIVATE_BUS_CONFIG } from "./private_bus";
/// ```
use super::PRIVATE_BUS_CONFIG;
/// What:
///      `use super::PrivateBus;`.
///  The private bus whose start is under test.
/// Why:
///       One test starts it in a directory it cannot use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivateBus } from "./private_bus";
/// ```
use super::PrivateBus;
/// What:
///      `use crate::test_scratch::scratch_root;`.
///  The folder under the build directory that tests may write in.
/// Why:
///       The test makes a directory with a long path there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratchRoot } from "./test_scratch";
/// ```
use crate::test_scratch::scratch_root;

/// Every limit the stock session bus sets is set to the same value on the private buses,
/// because a limit left out falls back to a much lower built-in default.
#[test]
fn private_bus_keeps_every_stock_session_limit() {
    let stock = std::fs::read_to_string("/usr/share/dbus-1/session.conf")
        .expect("the stock session bus configuration is readable");
    // What:     `.lines().map(str::trim).filter(..)` walks the file and keeps its limit lines.
    // Why:      A commented-out example must not count, and indentation differs.
    let limits: Vec<&str> = stock
        .lines()
        .map(str::trim)
        .filter(|line| return line.starts_with("<limit name="))
        .collect();
    assert!(
        !limits.is_empty(),
        "no limit found in the stock configuration"
    );
    for limit in limits {
        assert!(PRIVATE_BUS_CONFIG.contains(limit), "missing {limit}");
    }
}

/// A bus socket whose path is too long is refused by dbus-daemon,
/// and the error names `XDG_RUNTIME_DIR`,
/// its value and what to do.
#[test]
fn a_runtime_directory_too_long_for_the_bus_socket_is_named_in_the_error() {
    // What:     `std::mem::size_of::<...SocketAddr>()` is the size in bytes of the system's socket address,
    //           path field included. `"l".repeat(n)` is `n` letters.
    // Why:      A name longer than the whole address is too long for any socket, whatever limit D-Bus sets,
    //           with no number written here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longName = "l".repeat(sizeOfSocketAddress);
    // ```
    let long_name: String = "l".repeat(std::mem::size_of::<std::os::unix::net::SocketAddr>());
    // What:     `.join` appends a name to a path and `format!` fills the process number into the text.
    // Why:      Two runs must not share the directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(scratchRoot(), `long-runtime-${process.pid}`);
    // ```
    let folder = scratch_root().join(format!("long-runtime-{}", std::process::id()));
    // The directory given as `XDG_RUNTIME_DIR`.
    let runtime = folder.join(long_name);
    // `.expect` stops the test with this text when the directory cannot be made.
    std::fs::create_dir_all(&runtime).expect("make the long runtime directory");

    // What:     `.expect_err(text)` takes the error out of the answer, and stops the test if the start worked.
    // Why:      dbus-daemon must not be able to listen there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = assertThrows(() => startUnder(runtime, "", context));
    // ```
    let error = PrivateBus::start_under(&runtime, "", "starting private dbus-daemon for a test")
        .expect_err("dbus-daemon cannot listen under a path this long");
    // `{error:#}` writes the error with everything that caused it, on one line.
    let message = format!("{error:#}");
    // What:     `assert!(condition, text)` stops the test with the text when the condition is false.
    // Why:      The variable with its value, the path's length and the way out each have to be there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(message.includes(`XDG_RUNTIME_DIR=${runtime}`), message);
    // ```
    assert!(
        message.contains(&format!("XDG_RUNTIME_DIR={}", runtime.display())),
        "{message}"
    );
    assert!(message.contains(" bytes), under"), "{message}");
    assert!(message.contains("a shorter directory"), "{message}");
    std::fs::remove_dir_all(&folder).expect("remove the long runtime directory");
}

//! What:
//!     The unit tests for the startup memory check,
//!     in the sidecar file `start_tests.rs`.
//! Why:
//!     They check that `roomy` accepts a phone with enough free memory
//!     and refuses one that is full or has too little total memory,
//!     so the game knows when to use small pictures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     `roomy` is the parent module's reader of `/proc/meminfo`
///     that reports whether a phone has enough free memory for the full-size pictures.
/// Why:
///     The test feeds it fake `/proc/meminfo` text instead of reading the real device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { roomy } from './start.ts';
/// ```
use super::roomy;

/// What:
///     `a_phone_with_little_memory_gets_small_pictures` gives `roomy` an eight-gigabyte phone,
///     the same phone low on free memory,
///     a four-gigabyte phone and an empty file.
/// Why:
///     It pins the memory threshold so a Pixel 6 gets full pictures
///     while a full or smaller phone drops to the small ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a phone with little memory gets small pictures', () => { });
/// ```
#[test]
fn a_phone_with_little_memory_gets_small_pictures() {
    let says = |all: u32, free: u32| format!("MemTotal:        {all} kB\nMemFree:          200000 kB\nMemAvailable:    {free} kB\nBuffers: 1 kB\n");
    // A Pixel 6 with eight gigabytes, the same one crammed full, and a phone with four.
    assert!(roomy(&says(7_800_000, 3_500_000)));
    assert!(!roomy(&says(7_800_000, 900_000)));
    assert!(!roomy(&says(3_800_000, 1_900_000)));
    assert!(!roomy(""));
}

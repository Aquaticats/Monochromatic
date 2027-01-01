//! Controls for reading the Windows BootId value.

/// What:
///     `use super::*;` pulls `boot_id` out of the file `boot_id_windows.rs` into this test module,
///     its private helpers included.
/// Why:
///     The one control below calls the crate's BootId reader on this Windows machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bootIdWindows from './boot_id_windows.ts';
/// ```
use super::*;

/// Reading BootId twice returns the same non-zero number for this boot.
#[test]
fn boot_id_is_stable_and_nonzero() {
    // What:     `boot_id()` returns a `Result`; `.expect("...")` unwraps the `Ok` value
    //           or panics with the given message on `Err`.
    // Why:      A failing BootId read is a real failure on this test machine,
    //           and the test wants the number itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = bootId(); // throws on failure
    // ```
    let first = boot_id().expect("reading BootId");
    let second = boot_id().expect("reading BootId again");
    // `assert!(first > 0)` checks the boot number is positive,
    // and `assert_eq!(first, second)` checks both reads saw the same boot.
    assert!(first > 0);
    assert_eq!(first, second);
}

//! Controls for reading the Windows BootId value.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// Reading BootId twice returns the same non-zero number for this boot.
#[test]
fn boot_id_is_stable_and_nonzero() {
    let first = boot_id().expect("reading BootId");
    let second = boot_id().expect("reading BootId again");
    assert!(first > 0);
    assert_eq!(first, second);
}

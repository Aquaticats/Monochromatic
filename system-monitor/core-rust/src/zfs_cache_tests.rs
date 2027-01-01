//! What:
//!     The controls of `zfs_cache.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('zfsCache', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './zfs_cache.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::AKernel;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn the_numbers_are_found_by_name() {
    let kernel: AKernel = AKernel::new();
    // The first lines and the columns are those of a real file; the numbers are made up.
    kernel.write(
        "proc/spl/kstat/zfs/arcstats",
        "9 1 0x01 147 39984 5555 6666\n\
         name                            type data\n\
         hits                            4    100\n\
         misses                          4    7\n\
         c                               4    300\n\
         c_max                           4    500\n\
         size                            4    200\n\
         broken                          4    word\n",
    );
    assert_eq!(
        zfs_cache(&kernel.folders),
        Some(ZfsCache {
            size: 200,
            target: 300,
            limit: 500,
            hits: 100,
            misses: 7,
        })
    );
}

#[test]
fn a_computer_without_zfs_has_no_cache() {
    assert_eq!(zfs_cache(&AKernel::new().folders), None);
}

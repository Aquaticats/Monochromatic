//! What:
//!     The controls of `folders_of_the_kernel.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('textIn', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './folders_of_the_kernel.ts';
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
fn the_real_folders_are_where_linux_has_them() {
    let folders: KernelFolders = KernelFolders::default();
    assert_eq!(folders.proc, Path::new("/proc"));
    assert_eq!(folders.sys, Path::new("/sys"));
}

#[test]
fn a_file_gives_its_text_or_its_number() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/speed", " 42 \n");
    kernel.write("sys/name", "nvme\n");
    kernel.write("sys/empty", "\n");
    let sys: &Path = &kernel.folders.sys;
    assert_eq!(text_in(&sys.join("speed")).as_deref(), Some("42"));
    assert_eq!(number_in(&sys.join("speed")), Some(42.0));
    assert_eq!(number_in(&sys.join("name")), None);
    assert_eq!(text_in(&sys.join("empty")), None);
    assert_eq!(text_in(&sys.join("missing")), None);
}

#[test]
fn names_come_in_the_order_a_person_counts() {
    let kernel: AKernel = AKernel::new();
    for name in ["cpu10", "cpu2", "cpu2a", "alpha"] {
        kernel.write(&format!("sys/{name}"), "");
    }
    assert_eq!(
        names_in(&kernel.folders.sys),
        ["alpha", "cpu2", "cpu2a", "cpu10"]
    );
    assert!(names_in(&kernel.folders.proc).is_empty());
}

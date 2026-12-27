//! What:
//!     The controls of `used_space.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('UsedSpace', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './used_space.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::AKernel;

/// What:
///     A list of names and values in the kernel module's own format.
/// Why:
///     ZFS answers with one,
///     and no test computer has ZFS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type NvList } from '@monochromatic-dev/zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::nvlist::NvList;

/// The mount table of a computer with these rows.
fn mounted(rows: &str) -> AKernel {
    let kernel: AKernel = AKernel::new();
    kernel.write("proc/self/mountinfo", rows);
    return kernel;
}

/// The names of all lines.
fn names(sheet: &Sheet) -> Vec<&str> {
    return sheet
        .lines()
        .iter()
        .map(|line| return line.name.as_str())
        .collect();
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_disk_is_counted_once_and_what_is_no_disk_is_left_out() {
    let kernel: AKernel = mounted(
        "1 1 8:1 / / rw - ext4 /dev/sda1 rw\n\
         2 1 8:1 /home /home rw - ext4 /dev/sda1 rw\n\
         3 1 0:5 / /dev rw - devtmpfs devtmpfs rw\n\
         4 1 0:6 / /tank rw - zfs tank rw\n\
         5 1 7:0 / /snap ro - squashfs /dev/loop0 ro\n\
         6 1 8:2 / /this-folder-is-not-there rw - ext4 /dev/sdb1 rw\n",
    );
    let mut sheet: Sheet = Sheet::default();
    UsedSpace::default().read(&kernel.folders, &mut sheet);
    // `/` exists on every test computer, whatever file system it really has.
    assert_eq!(names(&sheet), ["/"]);
    let reading: Reading = sheet.readings()[0].expect("a reading");
    assert!(
        reading
            .top
            .is_some_and(|size| return size >= reading.value && size > 0.0)
    );
    assert_eq!(sheet.lines()[0].about, "/dev/sda1");
}

#[test]
fn a_mount_table_that_cannot_be_read_leaves_the_sheet_empty() {
    let mut sheet: Sheet = Sheet::default();
    UsedSpace::default().read(&AKernel::new().folders, &mut sheet);
    UsedSpace::default().read(&mounted("not a mount table\n").folders, &mut sheet);
    assert!(sheet.lines().is_empty());
}

#[test]
fn a_volume_without_a_size_is_left_out() {
    let mut sheet: Sheet = Sheet::default();
    put(&mut sheet, "empty", "", 0.0, 0.0);
    assert!(sheet.lines().is_empty());
    put(&mut sheet, "tank", "a pool", 1.0, 4.0);
    assert!(sheet.lines()[0].is_used_space);
}

#[test]
fn pools_need_the_zfs_module_this_program_knows() {
    let kernel: AKernel = AKernel::new();
    // A folder is a pool; a file beside it is not.
    kernel.write("proc/spl/kstat/zfs/tank/state", "ONLINE\n");
    kernel.write("proc/spl/kstat/zfs/arcstats", "");
    let mut space: UsedSpace = UsedSpace::default();
    let mut sheet: Sheet = Sheet::default();
    // The stand-in has no description of the module, so it is refused, once and for all.
    // The check goes on beside the looks, and each look only sees whether it is over.
    while !matches!(space.zfs, Zfs::Refused) {
        space.read(&kernel.folders, &mut sheet);
        std::thread::yield_now();
    }
    assert!(
        space
            .take_missing()
            .is_some_and(|reason| return reason.starts_with("ZFS pools have no used space here"))
    );
    space.read(&kernel.folders, &mut sheet);
    assert_eq!(space.take_missing(), None);
    // The pool has its place and no number.
    assert_eq!(names(&sheet), ["tank"]);
    assert_eq!(sheet.readings(), [None]);
}

#[test]
fn a_property_of_a_pool_is_the_number_inside_its_own_list() {
    // ZFS answers `{ used: { value: 7 } }`.
    let mut used: NvList = NvList::default();
    used.add_u64("value", 7);
    let mut properties: NvList = NvList::default();
    properties.add_nvlist("used", used);
    assert_eq!(property(&properties, "used"), Some(7.0));
    assert_eq!(property(&properties, "available"), None);
}

//! What:
//!  Refusals of an ordinary filesystem and unusable mount namespace inodes.
//! Why:
//!  A staged unmount may resume only in the recorded namespace.
//!  Accepting a
//!  mount ID or an arbitrary file system ID could match the wrong record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(() => descriptorInode('mnt_id: 1')).toThrow();
//! ```

use super::{
    descriptor_inode,
    namespace_device,
};

/// The boot identifier is a kernel file on procfs,
/// outside nsfs.
#[test]
fn a_proc_file_cannot_supply_the_namespace_device() {
    let file = std::fs::File::open(super::BOOT_ID_PATH).expect("the boot identifier opens");
    let held: std::os::fd::OwnedFd = file.into();
    let error = namespace_device(&held).expect_err("procfs cannot identify a namespace");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
}

/// A missing,
/// malformed,
/// zero or repeated inode must leave the record unwritten.
#[test]
fn the_mount_id_does_not_replace_one_unambiguous_inode() {
    let inode = u64::from(std::process::id());
    let mount = inode + 1;
    let report = format!("mnt_id:\t{mount}\nino:\t{inode}\n");
    assert_eq!(descriptor_inode(&report).expect("one inode"), inode);
    let only_mount = format!("mnt_id:\t{mount}\n");
    let repeated = format!("{report}ino:\t{inode}\n");
    let overflow = format!("ino:\t{}0\n", u64::MAX);
    for sample in [
        "",
        "ino:\t\n",
        "ino: invalid",
        "ino: 0",
        &only_mount,
        &repeated,
        &overflow,
    ] {
        let error = descriptor_inode(sample).expect_err("no usable inode");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData, "{sample:?}");
    }
}

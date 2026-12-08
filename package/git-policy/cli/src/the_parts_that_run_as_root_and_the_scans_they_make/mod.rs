//! The parts of the program that run as the machine's administrator (root) for the clone route, the start probe and the kernel gate they begin with, and the scans of this machine's mounts and other mount namespaces they make.

pub mod finding_who_holds_a_zfs_clone_folder;
pub mod the_root_modes_that_attach_and_unmount_zfs_clones;

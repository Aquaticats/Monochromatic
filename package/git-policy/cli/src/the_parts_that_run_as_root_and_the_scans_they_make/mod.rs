//! The parts of the program that run as the machine's administrator (root) for the clone route,
//! the start probe and the kernel gate they begin with,
//! the requests a mount handler reads and the live state of one clone slot,
//! the origin mark a removal checks,
//! and the scans of this machine's mounts and other mount namespaces they make.

pub mod checking_the_origin_mark_and_where_a_process_stands;
pub mod reading_the_live_state_of_one_clone_slot;
pub mod scanning_for_holders_and_reading_the_answer_back;
pub mod scanning_other_mount_namespaces;
pub mod the_mode_and_worker_that_run_the_probe_and_the_namespaces_they_scan;
pub mod the_paths_and_module_identity_a_compatibility_check_reads;
#[cfg(target_os = "linux")]
pub mod the_root_modes_that_attach_and_unmount_zfs_clones;
pub mod the_root_start_probe;
pub mod the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam;
pub mod the_zfs_kernel_gate;
pub mod writing_the_requests_a_clone_mount_handler_reads;

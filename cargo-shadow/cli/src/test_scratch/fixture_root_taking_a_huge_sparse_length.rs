//! What:
//! Whether a fixture root's file system takes a sparse file of `i64::MAX` bytes,
//! and the re-execution that puts the control on a tmpfs at the fixture root where it does not.
//! Why:
//! `acceptance_rows_tests::kept_entries_with_huge_sparse_lengths_are_summed_exactly_and_never_refuse`
//! needs three entries of `i64::MAX` bytes.
//! ext4's `ext4_max_size` caps a file at `((1 << 32) - 1) << blkbits` (`fs/ext4/super.c`),
//! which is 16 TiB less one block with 4 KiB blocks,
//! while tmpfs uses `MAX_LFS_FILESIZE` (`include/linux/fs.h:1325`),
//! which is `(loff_t)LLONG_MAX` on 64-bit.
//! A control that skipped on ext4 would never exercise the wide sum there.
//! It asks the fixture root whether it takes the length,
//! and only where it does not starts the same test binary again for the same test
//! inside a user and mount namespace of its own,
//! with a tmpfs mounted at the fixture root
//! (`in_a_private_mount_namespace.rs` owns that re-execution).
//! That mount lives only inside the namespace:
//! no other namespace sees it,
//! nothing on the host is mounted,
//! and the fixture root stays the run's own rather than `/tmp` or `/dev/shm`,
//! whose backing device and quota this suite does not choose.
//! Gotcha:
//! Where the root refuses the length and this host lets no unprivileged user namespace either,
//! the control panics with this package's own line for a test that did not run
//! (`cargo-shadow tests: not run [<name>]: ...`,
//! which the `test` task reads),
//! so no run counts it as one that passed.

/// What:
/// `this_process_is_the_inner_half` and `start_the_same_test_inside_a_namespace` are the re-execution this file needs
/// and the questions around it,
/// which `in_a_private_mount_namespace.rs` owns.
/// Why:
/// The control needs the same re-execution as the other controls that mount a tmpfs,
/// so it stands in one file and each control differs only in what it mounts and why.
use super::in_a_private_mount_namespace::{
    start_the_same_test_inside_a_namespace,
    this_process_is_the_inner_half,
};
/// What:
/// `CStr` is borrowed C text:
/// bytes that end with one zero byte,
/// which the kernel reads.
/// The sibling a reader might expect is `CString`,
/// the owned one.
/// Why:
/// The mount takes its options as this type,
/// and this file gives it none.
use std::ffi::CStr;
/// What:
/// `File` is an open file,
/// the sibling a reader might expect being `std::fs::File`'s borrowed descriptor type when it is already open.
/// Why:
/// The probe calls `File::set_len` on the temporary file it made under the fixture root.
use std::fs::File;
/// What:
/// `Path` is a borrowed file-system path.
/// The sibling a reader might expect is `PathBuf`,
/// which owns the text behind a path.
/// Why:
/// The fixture root is lent to this file and never kept past the call.
use std::path::Path;

/// What:
/// The variable the outer half sets for the child it starts,
/// so the re-executed test knows which half of itself it is.
/// Why:
/// One name serves this fixture,
/// because the child is started with `--exact` for exactly one test,
/// so no other test of the same binary ever reads it;
/// the kernel's own user-id mapping is asked too before anything is mounted.
const INSIDE_VARIABLE: &str = "CARGO_SHADOW_FIXTURE_ROOT_HUGE_SPARSE_LENGTH";

/// What:
/// The phrase this file gives the re-execution as why a namespace is needed,
/// which its failure lines carry.
/// Why:
/// The reason is the file system refusing the sparse length,
/// and the reader of a log needs to know what the mount was for.
const WHY: &str = "a tmpfs at the fixture root, because the file system there refuses a sparse length the wide sum needs";

/// What:
/// The length the control sets on each huge sparse entry:
/// `i64::MAX`,
/// the largest length a signed 64-bit offset holds.
/// Why:
/// Three entries of it overflow a 64-bit sum,
/// and tmpfs takes it because its maximum is `MAX_LFS_FILESIZE`.
const HUGE_SPARSE_LENGTH: u64 = i64::MAX as u64;

/// What:
/// `fn the_fixture_root_takes_a_huge_sparse_length(root: &Path) -> bool` asks `root` whether a file there accepts
/// `HUGE_SPARSE_LENGTH`.
/// Why:
/// The question is the property the control needs of its fixture root;
/// a refusal with `EFBIG` is that property absent,
/// and any other refusal is a root this control cannot use and is stated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFixtureRootTakesAHugeSparseLength(root: string): boolean;
/// ```
fn the_fixture_root_takes_a_huge_sparse_length(root: &Path) -> bool {
    // What: `tempfile::NamedTempFile::new_in(root)` makes a fresh file inside the fixture root that removes itself on drop.
    // Why: the probe must not collide with another test's file and must leave the root as it found it.
    let probe: tempfile::NamedTempFile =
        tempfile::NamedTempFile::new_in(root).expect("a probe file under the fixture root");
    let file: &File = probe.as_file();
    // What: `file.set_len(HUGE_SPARSE_LENGTH)` asks the file system to give the file that length without writing bytes.
    // Why: that is the operation the control's three huge entries will make, so it is the property to ask about.
    match file.set_len(HUGE_SPARSE_LENGTH) {
        // What: `Ok(())` is the success variant of `Result`.
        // Why: this file system takes the length, so the control can make its fixture here.
        Ok(()) => return true,
        // What: `Err(error)` is the failure variant, and `raw_os_error` asks whether the kernel's answer is `EFBIG`.
        // Why: `EFBIG` is a file system whose maximum file size is below the requested length, which is the refusal a tmpfs can replace.
        Err(error) if error.raw_os_error() == Some(rustix::io::Errno::FBIG.raw_os_error()) => {
            return false;
        }
        // What: any other error is the fixture root being unusable for a reason that is not the sparse limit.
        Err(error) => panic!(
            "the fixture root {} was asked to give a file the length {HUGE_SPARSE_LENGTH}: {error}",
            root.display()
        ),
    }
}

/// What:
/// `fn mount_a_tmpfs(root: &Path)` mounts one tmpfs at `root`,
/// with the default options.
/// Why:
/// It is called only inside the namespace a control was re-executed in,
/// where this process may mount,
/// and the mount lives in that namespace alone;
/// a tmpfs takes the sparse length the control needs.
/// Gotcha:
/// `None::<&CStr>` is the mount's options argument:
/// the kernel reads that argument as C text,
/// and this mount asks for the default options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountATmpfs(root: string): void; // throws when the mount is refused
/// ```
fn mount_a_tmpfs(root: &Path) {
    // What: `rustix::mount::mount` is the kernel's `mount`: the file-system type, the folder it goes on, the same type again, its flags, and its options.
    // Why: it is the safe wrapper this crate already depends on, so no raw pointer is written here.
    let mounted: Result<(), rustix::io::Errno> = rustix::mount::mount(
        "tmpfs",
        root,
        "tmpfs",
        rustix::mount::MountFlags::empty(),
        None::<&CStr>,
    );
    assert!(
        mounted.is_ok(),
        "a tmpfs is mounted at the fixture root {}: {:?}",
        root.display(),
        mounted.err()
    );
}

/// What:
/// `pub(crate) fn in_a_fixture_root_taking_a_huge_sparse_length(root: &Path) -> bool` says whether the caller may go on
/// to make its huge sparse entries under `root`,
/// starting the same test inside a namespace of its own and mounting a tmpfs at `root` when it may not.
/// `false` means this run is the outer half and the inner one has already run and passed.
/// Why:
/// `false` is returned only once the inner half passed,
/// because a control that passed without running would claim coverage it does not have;
/// a host with no unprivileged user namespace panics here with this package's line for a test that did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inAFixtureRootTakingAHugeSparseLength(root: string): boolean;
/// ```
pub(crate) fn in_a_fixture_root_taking_a_huge_sparse_length(root: &Path) -> bool {
    // What: this process is the half the outer one started, inside a namespace of its own.
    // Why: only there may a tmpfs be mounted, and only there does this file mount one.
    if this_process_is_the_inner_half(INSIDE_VARIABLE) {
        mount_a_tmpfs(root);
        assert!(
            the_fixture_root_takes_a_huge_sparse_length(root),
            "the control mounted a tmpfs at {} because the file system there refused a sparse length of \
             {HUGE_SPARSE_LENGTH} bytes, and the tmpfs refused it too",
            root.display()
        );
        eprintln!(
            "the fixture root {} is a tmpfs this test mounted, and it takes a sparse length of {HUGE_SPARSE_LENGTH} bytes that no other namespace sees",
            root.display()
        );
        return true;
    }
    if the_fixture_root_takes_a_huge_sparse_length(root) {
        return true;
    }
    start_the_same_test_inside_a_namespace(INSIDE_VARIABLE, WHY);
    return false;
}

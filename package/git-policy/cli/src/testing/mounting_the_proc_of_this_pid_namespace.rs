//! What:
//!  The one way a control of this crate mounts the procfs of the PID namespace it made for itself,
//!  as the restricted view `subset=pid` shows it.
//! Why:
//!  The records such a control reads are files of `/proc`,
//!  and the numbers in them are the namespace's own,
//!  so the namespace's own procfs has to stand at that path before the first read.
//!  The gate's container lets a user namespace mount this view and no full one:
//!  podman overmounts parts of the container's `/proc`
//!  (`/proc/sys` among them,
//!  read-only),
//!  so the kernel's visibility check refuses a full procfs mount there
//!  (`proc(5)`,
//!  "Mount restrictions",
//!  and `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
//!  Written once here,
//!  the pin control and the writer control answer the same way,
//!  and neither asks `unshare` for `--mount-proc`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! mountProcOfThisPidNamespace(); // mount('proc', '/proc', 'proc', 0, 'subset=pid')
//! ```

/// What:
///  `CString` is a text buffer with one extra zero byte at its end,
///  which is the only kind of text this call takes.
/// Why:
///  `mount(2)` reads the three texts until their own zero byte,
///  so each one is built into this type and outlives the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TS strings are not NUL-terminated buffers handed to a kernel call.
/// ```
use std::ffi::CString;

/// What:
///  Mount the procfs of this PID namespace at `/proc`,
///  as the restricted view `subset=pid` shows it.
/// Why:
///  Every record a control of a namespace of its own reads is a file of `/proc`
///  (`process_tree::member_read`),
///  and the numbers in it are this namespace's,
///  so the namespace's own procfs has to stand at that path before the first read.
///  A control that mounts it here reads its own namespace's tasks and nothing of the outer one's,
///  and the mount stays inside this mount namespace.
/// Gotcha:
///  This must run inside the namespace:
///  the mount namespace is made by the `unshare` line that starts the control's child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mount('proc', '/proc', 'proc', 0, 'subset=pid'); // throws when the kernel refuses
/// ```
pub(crate) fn mount_the_proc_of_this_pid_namespace() {
    // The file system type, the path it is mounted at, and the one option that asks for the process entries alone.
    let kind: CString = CString::new("proc").expect("a file system type holds no NUL");
    let target: CString = CString::new("/proc").expect("a path holds no NUL");
    let options: CString = CString::new("subset=pid").expect("a mount option holds no NUL");
    // What: `libc::mount` is the kernel's own mount call, written out here because no safe binding offers `subset=pid`.
    // Why: the restricted instance is the one view the gate's container lets a user namespace mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mount(null, '/proc', 'proc', 0, 'subset=pid');
    // ```
    // SAFETY: all three values are NUL-terminated and outlive the call, and `mount` reads no other memory of ours.
    let mounted: libc::c_int = unsafe {
        libc::mount(
            std::ptr::null(),
            target.as_ptr(),
            kind.as_ptr(),
            0,
            options.as_ptr().cast(),
        )
    };
    // What: `assert_eq!` ends the control unless the call answered zero, which is the kernel's word for a mount made.
    // Why: a read of `/proc` that this mount never reached would read the outer table and prove the wrong numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mounted !== 0) throw new Error(`a procfs of this PID namespace is mounted at ${target}: ${lastOsError()}`);
    // ```
    assert_eq!(
        mounted,
        0,
        "a procfs of this PID namespace is mounted at {}: {}",
        target.to_string_lossy(),
        std::io::Error::last_os_error()
    );
}

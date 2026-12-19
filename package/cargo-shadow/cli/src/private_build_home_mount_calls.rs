//! Mount helpers for the private Cargo namespace.
//!
//! Builds the tmpfs home view,
//! copy-on-write registry and git overlays and bind mounts that give one Pi run a private package-cache lock
//! while keeping Cargo's shared paths and build fingerprints unchanged.

/// Process environment access for the private state and Cargo home paths.
use std::env;
/// NUL-terminated C strings and operating-system strings for mount arguments.
use std::ffi::{
    CString,
    OsString,
};
/// File-system operations for creating the state and reading the shared Cargo home.
use std::fs;
/// Unix byte conversion for path strings handed to the kernel.
use std::os::unix::ffi::OsStrExt;
/// Borrowed and owned path types for mount targets.
use std::path::{
    Path,
    PathBuf,
};

/// The environment variable holding the private Cargo state folder.
use crate::private_build_home::PRIVATE_STATE_VARIABLE;
/// Planning the top-level entries while the shared Cargo home is still visible.
use crate::private_build_home_entry_plan::{
    PlannedEntry,
    configured_shared_build_top_level,
    plan_view_entries,
};
/// Rules and file copies for the entries placed into the private Cargo home view.
use crate::private_build_home_mount_entries::{
    copy_shared_file,
    make_private_directory,
    make_private_empty_file,
    make_private_symlink,
    validate_overlay_option_path,
};
/// Selects the shared mounts that must be made private before mounting.
use crate::private_build_home_mount_rows::mounts_to_make_private;

/// What:
/// `fn shared_cargo_home() -> Result<PathBuf, String>` names the Cargo home this command's environment uses.
/// Why:
/// The private namespace mounts a view over that home so Cargo's paths and build fingerprints stay the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedCargoHome(): string {
///   return process.env.CARGO_HOME || join(process.env.HOME, '.cargo');
/// }
/// ```
fn shared_cargo_home() -> Result<PathBuf, String> {
    if let Some(home) = env::var_os("CARGO_HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home));
    }
    match env::var_os("HOME") {
        Some(home) if !home.is_empty() => return Ok(PathBuf::from(home).join(".cargo")),
        _ => {
            return Err(String::from(
                "neither CARGO_HOME nor HOME names a Cargo home",
            ));
        }
    }
}

/// What:
/// `fn path_c_string(path: &Path) -> Result<CString, String>` converts a path to the bytes the kernel takes.
/// Why:
/// Every mount call needs a NUL-terminated path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathCString(path: string): Buffer { return Buffer.from(path + '\0'); }
/// ```
fn path_c_string(path: &Path) -> Result<CString, String> {
    // `as_bytes` lends the path's bytes; `CString::new` copies them with a trailing NUL.
    return CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        return format!(
            "a path for a private Cargo mount holds a NUL byte: {}",
            path.display()
        );
    });
}

/// What:
/// `fn mount_call(source, target, filesystem, flags, data) -> Result<(), String>` makes one mount syscall and names a
/// failure with its operands.
/// Why:
/// The private view is made of tmpfs and overlay mounts,
/// and a failure must say which mount failed without hiding the kernel's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountCall(source: string, target: string, filesystem: string, flags: number, data: string): void { /* syscall */ }
/// ```
fn mount_call(
    source: &str,
    target: &Path,
    filesystem: &str,
    flags: libc::c_ulong,
    data: &str,
) -> Result<(), String> {
    // `CString::new` copies the source text with the NUL the kernel expects.
    let source_c: CString = CString::new(source).map_err(|_| {
        return format!("a mount source for a private Cargo namespace holds a NUL byte: {source}");
    })?;
    // The filesystem name is "tmpfs" or "overlay" here; the NUL check keeps the same shape as the others.
    let filesystem_c: CString = CString::new(filesystem).map_err(|_| {
        return format!(
            "a mount filesystem for a private Cargo namespace holds a NUL byte: {filesystem}"
        );
    })?;
    // The data is the tmpfs mode or the overlay's lower, upper and work folder lists.
    let data_c: CString = CString::new(data).map_err(|_| {
        return format!("mount data for a private Cargo namespace holds a NUL byte: {data}");
    })?;
    let target_c: CString = path_c_string(target)?;
    // What:     `unsafe { libc::mount(..) }` makes the raw mount system call.
    // Why:      The standard library has no mount wrapper, and the kernel is the only one that can create the private
    //           view.
    // Gotcha:   The pointers must stay valid for the call; the CString bindings above own them until it returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node has no bindings for mount(2).
    // ```
    let result: libc::c_int = unsafe {
        libc::mount(
            source_c.as_ptr(),
            target_c.as_ptr(),
            filesystem_c.as_ptr(),
            flags,
            data_c.as_ptr().cast(),
        )
    };
    if result == 0 {
        return Ok(());
    }
    return Err(format!(
        "could not mount {filesystem} from {source} at {}: {}",
        target.display(),
        std::io::Error::last_os_error()
    ));
}

/// What:
/// `fn mount_bind_tree(source: &Path, target: &Path) -> Result<(), String>` binds one folder and every mount below it
/// over another folder.
/// Why:
/// The shared Cargo home and its child mounts are locked in the new user namespace,
/// so only a recursive bind can copy them into the private view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountBindTree(source: string, target: string): void { /* mount(source, target, null, MS_BIND | MS_REC, null) */ }
/// ```
fn mount_bind_tree(
    source: &Path,
    target: &Path,
) -> Result<(), String> {
    let source_c: CString = path_c_string(source)?;
    let target_c: CString = path_c_string(target)?;
    // `MS_BIND | MS_REC` copies the mount tree; `null` supplies no filesystem name or data.
    let result: libc::c_int = unsafe {
        libc::mount(
            source_c.as_ptr(),
            target_c.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND | libc::MS_REC,
            std::ptr::null(),
        )
    };
    if result == 0 {
        return Ok(());
    }
    return Err(format!(
        "could not recursively bind {} over {} for a private Cargo namespace: {}",
        source.display(),
        target.display(),
        std::io::Error::last_os_error()
    ));
}

/// What:
/// `fn detach_mount(path: &Path) -> Result<(), String>` lazily detaches one mount point with `MNT_DETACH`.
/// Why:
/// The saved recursive bind of the shared Cargo home must not stay reachable inside the namespace once the private
/// view is built;
/// otherwise a namespaced program could write or delete shared files through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detachMount(path: string): void { /* umount2(path, MNT_DETACH) */ }
/// ```
fn detach_mount(path: &Path) -> Result<(), String> {
    let target_c: CString = path_c_string(path)?;
    // `MNT_DETACH` removes the mount from this namespace lazily while every open reference stays valid.
    let result: libc::c_int = unsafe { libc::umount2(target_c.as_ptr(), libc::MNT_DETACH) };
    if result == 0 {
        return Ok(());
    }
    return Err(format!(
        "could not detach the saved shared Cargo home bind {} for a private Cargo namespace: {}",
        path.display(),
        std::io::Error::last_os_error()
    ));
}

/// What:
/// `fn mount_private_overlay(lower, target, state, label)` puts a copy-on-write overlay over one shared folder.
/// Why:
/// The shared registry and git trees must stay untouched,
/// so writes go to upper and work folders inside the state tmpfs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPrivateOverlay(lower: string, target: string, state: string, label: string): void {
///   const upper = join(state, `${label}-upper`);
///   const work = join(state, `${label}-work`);
///   mkdirSync(upper); mkdirSync(work);
///   mount('overlay', target, 'overlay', 0, `lowerdir=${lower},upperdir=${upper},workdir=${work}`);
/// }
/// ```
fn mount_private_overlay(
    lower: &Path,
    target: &Path,
    state: &Path,
    label: &str,
) -> Result<(), String> {
    validate_overlay_option_path(lower, "the overlay lower folder")?;
    // `format!` builds the upper and work folder names from the fixed label.
    let upper: PathBuf = state.join(format!("{label}-upper"));
    let work: PathBuf = state.join(format!("{label}-work"));
    make_private_directory(&upper)?;
    make_private_directory(&work)?;
    validate_overlay_option_path(&upper, "the overlay upper folder")?;
    validate_overlay_option_path(&work, "the overlay work folder")?;
    // `format!` builds the overlay's option text; the lower layer is the saved shared copy and writes go to the state.
    let options: String = format!(
        "lowerdir={},upperdir={},workdir={}",
        lower.display(),
        upper.display(),
        work.display(),
    );
    return mount_call("overlay", target, "overlay", 0, &options);
}

/// What:
/// `fn mount_private_view() -> Result<(), String>` builds the namespace's Cargo home view.
/// Why:
/// A private tmpfs home lets the lock files and SQLite database and rollback journal stay in private memory even when
/// the shared Cargo home has locked child mounts,
/// while shared directories are bound into it with copy-on-write overlays for registry and git and a live shared bind
/// for build output,
/// and the shared home's path stays unchanged for build fingerprints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPrivateView(): void {
///   mount('tmpfs', state, 'tmpfs', 0, 'mode=700');
///   rbind(shared, join(state, 'shared-source'));
///   const planned = planViewEntries(shared, join(state, 'shared-source'), join(state, 'staged-files'));
///   mount('tmpfs', shared, 'tmpfs', 0, 'mode=700');
///   makePrivateFiles(shared);
///   placePlannedEntries(shared, state, planned);
///   umount2(join(state, 'shared-source'), MNT_DETACH);
/// }
/// ```
pub(super) fn mount_private_view() -> Result<(), String> {
    let state_text: OsString = env::var_os(PRIVATE_STATE_VARIABLE)
        .ok_or_else(|| format!("{PRIVATE_STATE_VARIABLE} names no private Cargo state folder"))?;
    if state_text.is_empty() {
        return Err(format!(
            "{PRIVATE_STATE_VARIABLE} names no private Cargo state folder"
        ));
    }
    let state: PathBuf = PathBuf::from(state_text);
    validate_overlay_option_path(&state, "the private Cargo state folder")?;
    let requested_shared: PathBuf = shared_cargo_home()?;
    fs::create_dir_all(&requested_shared).map_err(|error| {
        return format!(
            "could not make the shared Cargo home {}: {error}",
            requested_shared.display()
        );
    })?;
    // `canonicalize` resolves a linked Cargo home path so mounts over it cover the folder Cargo actually reads.
    let shared: PathBuf = fs::canonicalize(&requested_shared).map_err(|error| {
        return format!(
            "could not resolve the shared Cargo home {} for a private Cargo namespace: {error}",
            requested_shared.display()
        );
    })?;
    // A configured build folder under the shared home that does not exist yet is created before the view is planned,
    // so Cargo's build output reaches the shared folder rather than disappearing in the private tmpfs.
    if let Some(top_level) = configured_shared_build_top_level(&shared) {
        let build_folder: PathBuf = shared.join(&top_level);
        if fs::symlink_metadata(&build_folder).is_err() {
            fs::create_dir_all(&build_folder).map_err(|error| {
                return format!(
                    "could not make {} in the shared Cargo home for the configured build directory: {error}",
                    build_folder.display()
                );
            })?;
        }
    }

    let mountinfo: String = fs::read_to_string("/proc/self/mountinfo").map_err(|error| {
        return format!(
            "could not read /proc/self/mountinfo for a private Cargo namespace: {error}"
        );
    })?;
    let targets: [&Path; 2] = [&state, &shared];
    let private_mounts: Vec<PathBuf> = mounts_to_make_private(&targets, &mountinfo);
    make_mounts_private(&private_mounts)?;

    make_private_directory(&state)?;
    mount_call("tmpfs", &state, "tmpfs", 0, "mode=700")?;
    let source: PathBuf = state.join("shared-source");
    make_private_directory(&source)?;
    // What:     Save a recursive bind of the shared Cargo home inside the state tmpfs.
    // Why:      A recursive bind loads the locked child mounts into a copy the new user namespace may read and bind,
    //           before the private tmpfs home hides them.
    // Gotcha:   This saved copy is detached once the private view is placed, so no namespaced path can reach the
    //           shared home through it.
    mount_bind_tree(&shared, &source)?;
    let staging: PathBuf = state.join("staged-files");
    let planned: Vec<PlannedEntry> = plan_view_entries(&shared, &source, &staging)?;
    mount_call("tmpfs", &shared, "tmpfs", 0, "mode=700")?;
    for name in [".package-cache", ".package-cache-mutate", ".global-cache"] {
        make_private_empty_file(&shared.join(name))?;
    }

    for entry in planned {
        match entry {
            PlannedEntry::CopyFile {
                name,
                staged,
            } => {
                let target_path: PathBuf = shared.join(&name);
                let metadata: fs::Metadata = fs::metadata(&staged).map_err(|error| {
                    return format!(
                        "could not read the staged Cargo home file {} for a private Cargo namespace: {error}",
                        staged.display()
                    );
                })?;
                copy_shared_file(&staged, &target_path, &metadata)?;
            }
            PlannedEntry::Symlink {
                name,
                target,
            } => {
                make_private_symlink(&target, &shared.join(&name))?;
            }
            PlannedEntry::Directory {
                name,
                source: entry_source,
                overlay,
            } => {
                let target_path: PathBuf = shared.join(&name);
                make_private_directory(&target_path)?;
                if overlay {
                    let name_text: String = name.to_string_lossy().to_string();
                    mount_private_overlay(&entry_source, &target_path, &state, &name_text)?;
                } else {
                    mount_bind_tree(&entry_source, &target_path)?;
                }
            }
        }
    }
    detach_mount(&source)?;
    return Ok(());
}

/// What:
/// `fn make_mounts_private(mounts: &[PathBuf]) -> Result<(), String>` calls `libc::mount` with `MS_PRIVATE` on each
/// mount,
/// just that mount and none below it.
/// Why:
/// A user namespace normally receives inherited shared mounts as slaves,
/// which receive host events and send none back;
/// this defensive call still makes any holder that mountinfo reports as shared private before mounting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeMountsPrivate(mounts: string[]): void {
///   for (const mount of mounts) {
///     if (mount(null, mount, null, MS_PRIVATE, null) !== 0) throw new Error(mount);
///   }
/// }
/// ```
/// A slave mount carries `master:` rather than `shared:`,
/// so it is left as it is:
/// events from its master reach it,
/// while mounts under it never reach the master.
fn make_mounts_private(mounts: &[PathBuf]) -> Result<(), String> {
    for mount_point in mounts {
        let target_c: CString = path_c_string(mount_point)?;
        // What:     unsafe { libc::mount(..) } changes the propagation flag of one mount.
        // Why:      MS_PRIVATE with no MS_REC stops this mount from forwarding new mounts to its peers, while its
        //           child mounts keep their own shared propagation and still follow the host's unmounts.
        // Gotcha:   The source, filesystem and data pointers are null because only the propagation flag changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Node has no bindings for mount(2).
        // ```
        let result: libc::c_int = unsafe {
            libc::mount(
                std::ptr::null(),
                target_c.as_ptr(),
                std::ptr::null(),
                libc::MS_PRIVATE,
                std::ptr::null(),
            )
        };
        if result != 0 {
            return Err(format!(
                "could not make the mount {} private for a private Cargo namespace: {}",
                mount_point.display(),
                std::io::Error::last_os_error()
            ));
        }
    }
    return Ok(());
}

//! Mount helpers for the private Cargo namespace.
//!
//! Builds the tmpfs,
//! overlay and bind mounts that give one Pi run a private package-cache lock
//! while keeping Cargo's shared paths and build fingerprints unchanged.

/// Process environment access for the private state and Cargo home paths.
use std::env;
/// NUL-terminated C strings for mount system-call arguments.
use std::ffi::CString;
/// File-system operations for creating state and shared Cargo folders.
use std::fs;
/// Unix byte conversion for path strings handed to the kernel.
use std::os::unix::ffi::OsStrExt;
/// Borrowed and owned path types for mount targets.
use std::path::{Path, PathBuf};

/// The environment variable holding the private Cargo state folder.
use crate::private_build_home::PRIVATE_STATE_VARIABLE;
/// Selects the shared mounts that must be made private before mounting.
use crate::private_build_home_mount_rows::mounts_to_make_private;

/// What:
/// `fn shared_cargo_home() -> Result<PathBuf, String>` names the Cargo home this command's environment uses.
/// Why:
/// The private namespace overlays and mounts inside that home so Cargo's paths and build fingerprints stay the same.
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
/// The private view is made of tmpfs,
/// overlay and bind mounts,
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
/// `fn mount_bind(source: &Path, target: &Path) -> Result<(), String>` binds one file or folder over another.
/// Why:
/// The lock files and the shared paths are mounted with one bind call each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountBind(source: string, target: string): void { /* mount(source, target, null, MS_BIND, null) */ }
/// ```
fn mount_bind(
    source: &Path,
    target: &Path,
) -> Result<(), String> {
    let source_c: CString = path_c_string(source)?;
    let target_c: CString = path_c_string(target)?;
    // `null()` is the null pointer: a bind mount has no filesystem name or data.
    let result: libc::c_int = unsafe {
        libc::mount(
            source_c.as_ptr(),
            target_c.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND,
            std::ptr::null(),
        )
    };
    if result == 0 {
        return Ok(());
    }
    return Err(format!(
        "could not bind {} over {} for a private Cargo namespace: {}",
        source.display(),
        target.display(),
        std::io::Error::last_os_error()
    ));
}


/// What:
/// `fn ensure_shared_target(path: &Path) -> Result<(), String>` makes sure a file Cargo would create already exists
/// before the private file is bound over it.
/// Why:
/// A bind mount needs its target to exist,
/// and creating an empty lock or cache file in the shared home does not overwrite anything Cargo keeps there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureSharedTarget(path: string): void {
///   mkdirSync(dirname(path), { recursive: true });
///   closeSync(openSync(path, 'a'));
/// }
/// ```
fn ensure_shared_target(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            return format!(
                "could not make {} for a private Cargo namespace: {error}",
                parent.display()
            );
        })?;
    }
    match fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
    {
        Ok(_) => return Ok(()),
        Err(error) => {
            return Err(format!(
                "could not create the Cargo target {} for a private Cargo namespace: {error}",
                path.display()
            ));
        }
    }
}


/// What:
/// `fn mount_private_view() -> Result<(), String>` builds the namespace's Cargo home view.
/// Why:
/// The lock files are private,
/// the shared registry and git folders are copy-on-write overlays that upper layers receive any write offline Cargo
/// makes,
/// and the shared home's paths stay unchanged for build fingerprints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPrivateView(): void {
///   mount('tmpfs', state, 'tmpfs', 0, 'mode=700');
///   mount('overlay', join(cargoHome, 'registry'), 'overlay', 0, overlayOptions);
///   mount('overlay', join(cargoHome, 'git'), 'overlay', 0, overlayOptions);
///   bind(join(state, 'package-cache'), join(cargoHome, '.package-cache'));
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
    let shared: PathBuf = shared_cargo_home()?;
    let shared_registry: PathBuf = shared.join("registry");
    let shared_git: PathBuf = shared.join("git");
    let shared_package_cache: PathBuf = shared.join(".package-cache");
    let shared_package_cache_mutate: PathBuf = shared.join(".package-cache-mutate");
    let shared_global_cache: PathBuf = shared.join(".global-cache");

    let mountinfo: String = fs::read_to_string("/proc/self/mountinfo").map_err(|error| {
        return format!(
            "could not read /proc/self/mountinfo for a private Cargo namespace: {error}"
        );
    })?;
    let targets: [&Path; 6] = [
        &state,
        &shared_registry,
        &shared_git,
        &shared_package_cache,
        &shared_package_cache_mutate,
        &shared_global_cache,
    ];
    let private_mounts: Vec<PathBuf> = mounts_to_make_private(&targets, &mountinfo);
    make_mounts_private(&private_mounts)?;

    fs::create_dir_all(&state).map_err(|error| {
        return format!(
            "could not make the private Cargo state folder {}: {error}",
            state.display()
        );
    })?;
    mount_call("tmpfs", &state, "tmpfs", 0, "mode=700")?;

    // PathBuf joins an owned path for each of the overlay's upper and work folders.
    let registry_upper: PathBuf = state.join("registry-upper");
    let registry_work: PathBuf = state.join("registry-work");
    let git_upper: PathBuf = state.join("git-upper");
    let git_work: PathBuf = state.join("git-work");
    for folder in [&registry_upper, &registry_work, &git_upper, &git_work] {
        fs::create_dir_all(folder).map_err(|error| {
            return format!(
                "could not make {} in the private Cargo namespace: {error}",
                folder.display()
            );
        })?;
    }
    let package_cache: PathBuf = state.join("package-cache");
    let package_cache_mutate: PathBuf = state.join("package-cache-mutate");
    let global_cache: PathBuf = state.join("global-cache");
    for file in [&package_cache, &package_cache_mutate, &global_cache] {
        // .truncate(false) keeps an existing private file's bytes; these are newly made empty files.
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(file)
            .map_err(|error| {
                return format!(
                    "could not make {} in the private Cargo namespace: {error}",
                    file.display()
                );
            })?;
    }

    fs::create_dir_all(&shared).map_err(|error| {
        return format!(
            "could not make the shared Cargo home {}: {error}",
            shared.display()
        );
    })?;
    for folder in [&shared_registry, &shared_git] {
        fs::create_dir_all(folder).map_err(|error| {
            return format!(
                "could not make {} in the shared Cargo home: {error}",
                folder.display()
            );
        })?;
    }

    // What:     Bind each shared folder onto a copy of its own mount before overlaying it.
    // Why:      Mounted directly over the shared mount, the kernel creates the overlay's parent as a new mount in the
    //           parent's peer group, which could propagate to the host when that parent is shared.
    // Gotcha:   MS_BIND | MS_REC copies the mount tree, so the overlay's lower layer is the private copy.
    let bind_tree: libc::c_ulong = libc::MS_BIND | libc::MS_REC;
    let registry_text: String = shared_registry.to_string_lossy().to_string();
    let git_text: String = shared_git.to_string_lossy().to_string();
    mount_call(&registry_text, &shared_registry, "overlay", bind_tree, "")?;
    mount_call(&git_text, &shared_git, "overlay", bind_tree, "")?;

    // format! builds the overlay's option text; the lower layer is the private copy and writes go to the state.
    let registry_options: String = format!(
        "lowerdir={},upperdir={},workdir={}",
        shared_registry.display(),
        registry_upper.display(),
        registry_work.display(),
    );
    mount_call("overlay", &shared_registry, "overlay", 0, &registry_options)?;
    let git_options: String = format!(
        "lowerdir={},upperdir={},workdir={}",
        shared_git.display(),
        git_upper.display(),
        git_work.display(),
    );
    mount_call("overlay", &shared_git, "overlay", 0, &git_options)?;

    for target in [
        &shared_package_cache,
        &shared_package_cache_mutate,
        &shared_global_cache,
    ] {
        ensure_shared_target(target)?;
    }
    mount_bind(&package_cache, &shared_package_cache)?;
    mount_bind(&package_cache_mutate, &shared_package_cache_mutate)?;
    mount_bind(&global_cache, &shared_global_cache)?;
    return Ok(());
}


/// What:
/// `fn make_mounts_private(mounts: &[PathBuf]) -> Result<(), String>` calls `libc::mount` with `MS_PRIVATE` on each
/// mount,
/// just that mount and none below it.
/// Why:
/// A new mount namespace inherits shared peer-group membership;
/// a mount made without first privatizing its exact holder reaches every shared peer on the host.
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

/// What:
/// `pub(crate) fn verb_is_private(verb: &str) -> bool` says whether one command word is safe in the private view.
/// Why:
/// The unit tests check the fixed list without starting `unshare`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function verbIsPrivate(verb: string): boolean {
///   return PRIVATE_VERBS.includes(verb);
/// }
/// ```
#[cfg(test)]

//! Rules and file copies for populating the private Cargo home view from the shared Cargo home.
//!
//! The mount module uses these to make private files and folders,
//! copy top-level shared files,
//! recreate symbolic links,
//! decide whether a shared build folder is needed,
//! and refuse paths overlay options cannot carry.

/// File-system operations for creating private folders and files and copying shared files.
use std::fs;
/// Unix byte conversion for checking overlay option delimiters in paths.
use std::os::unix::ffi::OsStrExt;
/// Borrowed path type for the state,
/// shared Cargo home and links.
use std::path::Path;

/// What:
/// `fn make_private_directory(path: &Path) -> Result<(), String>` makes one directory inside the private state tmpfs.
/// Why:
/// Every directory in the private view must exist before a bind or overlay mounts on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivateDirectory(path: string): void { mkdirSync(path, { recursive: true }); }
/// ```
pub(crate) fn make_private_directory(path: &Path) -> Result<(), String> {
    return fs::create_dir_all(path).map_err(|error| {
        return format!(
            "could not make {} in the private Cargo namespace: {error}",
            path.display()
        );
    });
}


/// What:
/// `fn make_private_empty_file(path: &Path) -> Result<(), String>` creates an empty private lock or database file.
/// Why:
/// Cargo expects `.package-cache`,
/// `.package-cache-mutate` and `.global-cache` to already exist as files it may open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivateEmptyFile(path: string): void { closeSync(openSync(path, 'a')); }
/// ```
pub(crate) fn make_private_empty_file(path: &Path) -> Result<(), String> {
    // `.truncate(false)` keeps an existing private file's bytes; these are newly made empty files.
    return fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map(|_| {})
        .map_err(|error| {
            return format!(
                "could not make {} in the private Cargo namespace: {error}",
                path.display()
            );
        });
}


/// What:
/// `fn copy_shared_file(source, target, metadata)` copies one top-level shared file into the private tmpfs home.
/// Why:
/// Cargo reads `config.toml` and `credentials.toml`,
/// and a namespaced Cargo must not write those shared files;
/// a private copy lets it read them and keeps writes in the private home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copySharedFile(source: string, target: string, metadata: Stats): void { copyFileSync(source, target); chmodSync(target, metadata.mode); }
/// ```
pub(crate) fn copy_shared_file(
    source: &Path,
    target: &Path,
    metadata: &fs::Metadata,
) -> Result<(), String> {
    fs::copy(source, target).map_err(|error| {
        return format!(
            "could not copy {} into the private Cargo home {}: {error}",
            source.display(),
            target.display()
        );
    })?;
    return fs::set_permissions(target, metadata.permissions()).map_err(|error| {
        return format!(
            "could not set the permissions of {} in the private Cargo home: {error}",
            target.display()
        );
    });
}


/// What:
/// `pub(crate) fn make_private_symlink(target, path)` recreates one top-level symbolic link in the private home.
/// Why:
/// Cargo may read a top-level file through a relative or absolute link,
/// including a dangling link that Cargo ignores;
/// the private view has to keep the link instead of failing on its target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makePrivateSymlink(target: string, path: string): void { symlinkSync(target, path); }
/// ```
pub(crate) fn make_private_symlink(
    target: &Path,
    path: &Path,
) -> Result<(), String> {
    return std::os::unix::fs::symlink(target, path).map_err(|error| {
        return format!(
            "could not recreate the symlink {} -> {} in the private Cargo home: {error}",
            path.display(),
            target.display()
        );
    });
}


/// What:
/// `pub(crate) fn validate_overlay_option_path(path, role)` refuses a path whose characters an overlay mount option
/// cannot carry.
/// Why:
/// Overlay options separate lower layers at `:` and options at `,`,
/// and a backslash can start an escape;
/// a path holding one would mount the wrong folder or fail with a kernel error that names no cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateOverlayOptionPath(path: string, role: string): void {
///   for (const bad of [':', ',', '\\']) if (path.includes(bad)) throw new Error(`${role} ${path} holds ${bad}`);
/// }
/// ```
pub(crate) fn validate_overlay_option_path(
    path: &Path,
    role: &str,
) -> Result<(), String> {
    let bytes: &[u8] = path.as_os_str().as_bytes();
    for forbidden in [b':', b',', b'\\'] {
        if bytes.contains(&forbidden) {
            // `as char` turns the ASCII delimiter byte into the character the message shows.
            let shown: char = forbidden as char;
            return Err(format!(
                "{role} {} holds `{shown}`, which an overlay mount option cannot carry; choose a path without `:`, `,` or `\\`",
                path.display()
            ));
        }
    }
    return Ok(());
}


/// What:
/// `fn is_private_cargo_home_entry(name: &str) -> bool` names the shared top-level entries the private view replaces
/// with private empty files.
/// Why:
/// The lock files and the SQLite database and all its sibling journal files must be private to the namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPrivateCargoHomeEntry(name: string): boolean {
///   return name === '.package-cache' || name === '.package-cache-mutate' || name.startsWith('.global-cache');
/// }
/// ```
pub(crate) fn is_private_cargo_home_entry(name: &str) -> bool {
    return name == ".package-cache"
        || name == ".package-cache-mutate"
        || name.starts_with(".global-cache");
}

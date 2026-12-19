//! Rules and file copies for populating the private Cargo home view from the shared Cargo home.
//!
//! The mount module uses these to make private files and folders,
//! copy top-level shared files,
//! decide whether a shared build folder is needed,
//! and refuse state paths overlay options cannot carry.

/// Process environment access for the Cargo build directory setting.
use std::env;
/// File-system operations for creating private folders and files and copying shared files.
use std::fs;
/// Unix byte conversion for checking overlay option delimiters in the state path.
use std::os::unix::ffi::OsStrExt;
/// Borrowed and owned path types for the state and shared Cargo home.
use std::path::{
    Path,
    PathBuf,
};

/// Reads Cargo's configuration to see whether a build directory lives under the shared `build` folder.
use toml_edit::DocumentMut;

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
/// `pub(crate) fn validate_overlay_option_path(path: &Path) -> Result<(), String>` refuses a state folder whose path
/// cannot be written into an overlay mount option.
/// Why:
/// Overlay options separate lower layers at `:` and options at `,`,
/// and a backslash can start an escape;
/// a state path holding one would mount the wrong folder or fail with a kernel error that names no cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateOverlayOptionPath(path: string): void {
///   for (const bad of [':', ',', '\\']) if (path.includes(bad)) throw new Error(`state folder ${path} holds ${bad}`);
/// }
/// ```
pub(crate) fn validate_overlay_option_path(path: &Path) -> Result<(), String> {
    let bytes: &[u8] = path.as_os_str().as_bytes();
    for forbidden in [b':', b',', b'\\'] {
        if bytes.contains(&forbidden) {
            // `as char` turns the ASCII delimiter byte into the character the message shows.
            let shown: char = forbidden as char;
            return Err(format!(
                "the private Cargo state folder {} holds `{shown}`, which an overlay mount option cannot carry; choose a state folder without `:`, `,` or `\\`",
                path.display()
            ));
        }
    }
    return Ok(());
}


/// What:
/// `fn build_dir_uses_shared_build(shared, shared_build) -> bool` says whether Cargo's configured build directory
/// lies under the shared `build` folder.
/// Why:
/// A `build` folder that does not exist yet must be created in the shared Cargo home when Cargo will write there,
/// so its build output stays shared rather than disappearing in the private tmpfs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildDirUsesSharedBuild(shared: string, sharedBuild: string): boolean {
///   const env = process.env.CARGO_BUILD_BUILD_DIR;
///   if (env && (env === sharedBuild || env.startsWith(sharedBuild + '/'))) return true;
///   for (const name of ['config.toml', 'config']) {
///     const text = readFileSync(join(shared, name), 'utf8');
///     const template = parseToml(text).build?.['build-dir'];
///     if (typeof template === 'string' && template.replaceAll('{cargo-cache-home}', shared).startsWith(sharedBuild)) return true;
///   }
///   return false;
/// }
/// ```
pub(crate) fn build_dir_uses_shared_build(
    shared: &Path,
    shared_build: &Path,
) -> bool {
    if let Some(value) = env::var_os("CARGO_BUILD_BUILD_DIR")
        && !value.is_empty()
        && PathBuf::from(value).starts_with(shared_build)
    {
        return true;
    }
    for name in ["config.toml", "config"] {
        // `read_to_string` reads the small Cargo config file; an absent or unreadable file has no setting here.
        let text: String = match fs::read_to_string(shared.join(name)) {
            Ok(found) => found,
            Err(_) => continue,
        };
        // `parse::<DocumentMut>()` reads the TOML document; an unreadable document has no setting here.
        let document: DocumentMut = match text.parse() {
            Ok(found) => found,
            Err(_) => continue,
        };
        // `as_str()` lends the template only when the value is a string.
        let Some(template) = document
            .get("build")
            .and_then(|table| return table.get("build-dir"))
            .and_then(|value| return value.as_str()) else {
            continue;
        };
        // `replace` expands Cargo's Cargo-home template token with the shared home path.
        let expanded: String = template.replace("{cargo-cache-home}", &shared.to_string_lossy());
        if PathBuf::from(expanded).starts_with(shared_build) {
            return true;
        }
    }
    return false;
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

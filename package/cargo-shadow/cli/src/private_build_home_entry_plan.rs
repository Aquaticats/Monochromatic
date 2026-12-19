//! Planning the top-level entries of the private Cargo home view while the shared home is still visible.
//!
//! Resolves each entry on the real shared path before a tmpfs hides it,
//! stages regular files and classifies folders,
//! links and special entries.

/// Process environment access for Cargo's build directory setting.
use std::env;
/// Owned operating-system string type for entry names.
use std::ffi::OsString;
/// File-system operations for reading shared entries and staging files.
use std::fs;
/// Path components for finding the top-level build folder under the shared home.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Reads Cargo's configuration to see whether a build directory lives under the shared home.
use toml_edit::DocumentMut;

/// File copies and private-entry rules the planner uses while the shared home is still visible.
use crate::private_build_home_mount_entries::{
    copy_shared_file,
    is_private_cargo_home_entry,
    make_private_directory,
};

/// What:
/// One top-level shared entry the private view places into its tmpfs home.
/// Why:
/// Regular files are staged before the shared path is hidden,
/// links keep their target text,
/// and folders keep either a live bind or a copy-on-write overlay source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedEntry =
///   | { kind: 'copy-file'; name: string; staged: string }
///   | { kind: 'symlink'; name: string; target: string }
///   | { kind: 'directory'; name: string; source: string; overlay: boolean };
/// ```
pub(crate) enum PlannedEntry {
    /// A regular file copied privately into the view.
    CopyFile {
        /// The shared entry's file name.
        name: OsString,
        /// Path of the staged copy under the private state tmpfs.
        staged: PathBuf,
    },
    /// A symbolic link recreated with the same target on the real shared path.
    Symlink {
        /// The shared entry's file name.
        name: OsString,
        /// The link's target text as read from the real shared path.
        target: PathBuf,
    },
    /// A folder bound live or overlaid copy-on-write.
    Directory {
        /// The shared entry's file name.
        name: OsString,
        /// The resolved folder to bind live or use as the overlay lower layer.
        source: PathBuf,
        /// Whether this folder gets a copy-on-write overlay instead of a live bind.
        overlay: bool,
    },
}

/// What:
/// `fn resolve_future_path(path: &Path) -> PathBuf` resolves every existing ancestor and appends missing parts.
/// Why:
/// A build folder that does not exist yet,
/// or a Cargo home spelled through a link,
/// must compare equal to the canonical shared home path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveFuturePath(path: string): string {
///   const missing: string[] = [];
///   let current = path;
///   while (true) {
///     try { return join(realpathSync(current), ...missing.reverse()); }
///     catch { missing.push(basename(current)); current = dirname(current); }
///   }
/// }
/// ```
fn resolve_future_path(path: &Path) -> PathBuf {
    // Vec<OsString> (siblings: &[OsString], Vec<PathBuf>) collects missing trailing names in reverse order.
    let mut missing: Vec<OsString> = Vec::new();
    let mut current: PathBuf = path.to_path_buf();
    loop {
        match fs::canonicalize(&current) {
            Ok(mut resolved) => {
                for part in missing.iter().rev() {
                    resolved.push(part);
                }
                return resolved;
            }
            Err(_) => {
                let Some(name) = current.file_name() else {
                    return path.to_path_buf();
                };
                missing.push(name.to_os_string());
                let Some(parent) = current.parent() else {
                    return path.to_path_buf();
                };
                if parent.as_os_str().is_empty() {
                    return path.to_path_buf();
                }
                current = parent.to_path_buf();
            }
        }
    }
}

/// What:
/// `fn top_level_under_shared(shared, build_dir) -> Option<OsString>` names the first folder of a build directory
/// that lies under the shared Cargo home.
/// Why:
/// Only a literal top-level folder can be created in the shared home before the private view is planned;
/// a placeholder or a relative path cannot be known then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function topLevelUnderShared(shared: string, buildDir: string): string | undefined {
///   const relative = relativeTo(shared, resolveFuturePath(buildDir));
///   const first = relative?.split('/')[0];
///   return first && !first.includes('{') && !first.includes('}') ? first : undefined;
/// }
/// ```
fn top_level_under_shared(
    shared: &Path,
    build_dir: &Path,
) -> Option<OsString> {
    let resolved: PathBuf = resolve_future_path(build_dir);
    let relative: &Path = resolved.strip_prefix(shared).ok()?;
    let first: Component<'_> = relative.components().next()?;
    match first {
        Component::Normal(name) => {
            // `to_string_lossy()` lets a template placeholder or private Cargo file name be refused.
            let text: String = name.to_string_lossy().to_string();
            if text.contains('{') || text.contains('}') || is_private_cargo_home_entry(&text) {
                return None;
            }
            return Some(name.to_os_string());
        }
        _ => return None,
    }
}

/// What:
/// `pub(crate) fn configured_shared_build_top_level(shared) -> Option<OsString>` names the shared top-level build
/// folder from `CARGO_BUILD_BUILD_DIR` or the shared Cargo configuration.
/// Why:
/// A build folder under the shared home that does not exist yet must be created there before the view is planned,
/// so Cargo's build output stays shared instead of disappearing in the tmpfs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configuredSharedBuildTopLevel(shared: string): string | undefined {
///   const env = process.env.CARGO_BUILD_BUILD_DIR;
///   if (env) return topLevelUnderShared(shared, env);
///   const template = readSharedConfig(shared).build?.['build-dir'];
///   if (typeof template !== 'string') return undefined;
///   const expanded = template.replaceAll('{cargo-cache-home}', shared);
///   return topLevelUnderShared(shared, expanded);
/// }
/// ```
pub(crate) fn configured_shared_build_top_level(shared: &Path) -> Option<OsString> {
    if let Some(value) = env::var_os("CARGO_BUILD_BUILD_DIR")
        && !value.is_empty()
    {
        return top_level_under_shared(shared, &PathBuf::from(value));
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
            .and_then(|value| return value.as_str())
        else {
            continue;
        };
        // `replace` expands Cargo's Cargo-home template token with the shared home path.
        let expanded: String = template.replace("{cargo-cache-home}", &shared.to_string_lossy());
        let path: PathBuf = PathBuf::from(expanded);
        if !path.is_absolute() {
            return None;
        }
        return top_level_under_shared(shared, &path);
    }
    return None;
}

/// What:
/// `pub(crate) fn plan_view_entries(shared, saved_source, staging)` resolves every real top-level entry into a plan
/// and stages regular files.
/// Why:
/// Looking at entries through the saved bind would resolve relative links against the state folder and refuse
/// special files;
/// resolving on the real shared path first lets links keep their targets and lets FIFOs and sockets be omitted
/// without stopping a build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planViewEntries(shared: string, savedSource: string, staging: string): PlannedEntry[] {
///   mkdirSync(staging);
///   return readdirSync(shared).sort().flatMap((name) => {
///     if (isPrivateCargoHomeEntry(name)) return [];
///     const path = join(shared, name); const st = lstatSync(path);
///     if (st.isSymbolicLink()) { /* special registry/git dir overlay else recreate link */ }
///     if (st.isDirectory()) return [{ kind: 'directory', name, source: join(savedSource, name), overlay: name === 'registry' || name === 'git' }];
///     if (st.isFile()) { const staged = join(staging, name); copyFileSync(path, staged); return [{ kind: 'copy-file', name, staged }]; }
///     return [];
///   });
/// }
/// ```
pub(crate) fn plan_view_entries(
    shared: &Path,
    saved_source: &Path,
    staging: &Path,
) -> Result<Vec<PlannedEntry>, String> {
    make_private_directory(staging)?;
    // Vec<OsString> (siblings: &[OsString], Vec<PathBuf>) collects the shared entry names before planning.
    let mut names: Vec<OsString> = Vec::new();
    let listing = fs::read_dir(shared).map_err(|error| {
        return format!(
            "could not read the shared Cargo home {} for a private Cargo namespace: {error}",
            shared.display()
        );
    })?;
    for entry in listing {
        let found = entry.map_err(|error| {
            return format!(
                "could not read one entry of the shared Cargo home {} for a private Cargo namespace: {error}",
                shared.display()
            );
        })?;
        names.push(found.file_name());
    }
    names.sort();

    // Vec<PlannedEntry> (siblings: &[PlannedEntry], Vec<PathBuf>) holds the planned view entries.
    let mut planned: Vec<PlannedEntry> = Vec::new();
    for name in names {
        // `to_string_lossy()` lets fixed private file names and registry/git be compared by name.
        let name_text: String = name.to_string_lossy().to_string();
        if is_private_cargo_home_entry(&name_text) {
            continue;
        }
        let entry_path: PathBuf = shared.join(&name);
        let metadata: fs::Metadata = fs::symlink_metadata(&entry_path).map_err(|error| {
            return format!(
                "could not read the Cargo home entry {} for a private Cargo namespace: {error}",
                entry_path.display()
            );
        })?;
        let file_type: fs::FileType = metadata.file_type();
        if file_type.is_symlink() {
            let target: PathBuf = fs::read_link(&entry_path).map_err(|error| {
                return format!(
                    "could not read the link target of the Cargo home entry {} for a private Cargo namespace: {error}",
                    entry_path.display()
                );
            })?;
            // `fs::metadata` follows the link on the real shared path; a dangling or looping link has no target here.
            let followed: Result<fs::Metadata, std::io::Error> = fs::metadata(&entry_path);
            let special_overlay: bool = matches!(
                &followed,
                Ok(found) if found.is_dir() && (name_text == "registry" || name_text == "git")
            );
            if special_overlay {
                let resolved: PathBuf = fs::canonicalize(&entry_path).map_err(|error| {
                    return format!(
                        "could not resolve the Cargo home entry {} for a private Cargo namespace: {error}",
                        entry_path.display()
                    );
                })?;
                let source: PathBuf = match resolved.strip_prefix(shared) {
                    Ok(relative) if relative.as_os_str().is_empty() => {
                        return Err(format!(
                            "the Cargo home entry {} links to the Cargo home root, which a private Cargo namespace cannot overlay",
                            entry_path.display()
                        ));
                    }
                    Ok(relative) => saved_source.join(relative),
                    Err(_) => resolved,
                };
                planned.push(PlannedEntry::Directory {
                    name,
                    source,
                    overlay: true,
                });
            } else {
                planned.push(PlannedEntry::Symlink {
                    name,
                    target,
                });
            }
            continue;
        }
        if file_type.is_dir() {
            let overlay: bool = name_text == "registry" || name_text == "git";
            planned.push(PlannedEntry::Directory {
                name: name.clone(),
                source: saved_source.join(&name),
                overlay,
            });
            continue;
        }
        if file_type.is_file() {
            let staged: PathBuf = staging.join(&name);
            copy_shared_file(&entry_path, &staged, &metadata)?;
            planned.push(PlannedEntry::CopyFile {
                name,
                staged,
            });
            continue;
        }
        // FIFOs, sockets and other special entries are not Cargo inputs, so the view omits them.
    }
    return Ok(planned);
}

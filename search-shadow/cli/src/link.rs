//! What:
//! The `link` subcommand's work:
//! for every shadowed name whose REAL tool exists on PATH,
//! put a symlink with that name in one directory pointing at the `search-shadow` executable;
//! remove a shadow link whose real tool has gone;
//! skip the rest,
//! and leave an entry that is not a shadow link where it is.
//! It also answers which path of the executable a link should name,
//! so the link outlives the version folder an upgrade removes.
//! Why:
//! Starting the binary under a tool's name is what switches it into shadow mode.
//! Linking only names that have a real tool keeps `command -v ag` honest:
//! a link for a tool that is not installed would make scripts believe it is
//! and then fail with "not found" when they run it.
//! The directory is any directory the user names
//! (`~/.local/bin` as readily as the suggested `.cache/search-shadow-bin`),
//! so an entry there that is not this program's own link is somebody else's file
//! and is never deleted.
//! A link names a version folder when it is written from one,
//! and every install removes the version folders that came before it:
//! so the path chosen here decides whether the next upgrade leaves every other checkout's links dangling,
//! where a search runs the next tool on PATH with none of the shadow's refusals
//! (issue 6772).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // link.ts
//! export function survivingTarget(executable: string): string { ... }
//! export function linkShadows(directory: string, executable: string, pathVariable: string): LinkReport { ... }
//! ```

/// Imports the file-system module
/// (create directories / remove files / resolve symlinks).
use std::fs;

/// Imports the borrowed operating-system text type,
/// which names a file whose bytes need not be valid UTF-8
/// (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;

/// What:
/// `use std::io;` imports the standard input/output module for `io::Result`.
/// Why:
/// The function reports failures with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Errors are thrown in TS.
/// ```
use std::io;

/// What:
/// `use std::os::unix::fs::symlink;` imports the function that creates a symbolic link.
/// Why:
/// The shadow links are symlinks to one binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Imports `Path` (borrowed) and `PathBuf` (owned) path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the list of names that get a shadow link.
use crate::constants::SHADOWED_NAMES;

/// Imports the PATH lookup that finds the real tool.
use crate::real_binary::find_in_path;

/// Check execute access with the same account that looks up the real search tools.
use crate::real_binary::may_the_caller_execute;
/// Inspect the installed program itself and recognize existing links to shadows.
use crate::shadow_identity::{
    identity_of_open_file,
    shadow_behind,
};

/// What:
/// `const CURRENT_LINK_NAME: &str = "current";` is the name of the link the toolchain keeps beside a
/// repository-published tool's version folders,
/// naming the newest installed version.
/// Why:
/// `env::current_exe()` answers a path inside one version folder,
/// and an install removes the folders that came before it,
/// so this link is the one name of the program that survives an upgrade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CURRENT_LINK_NAME = 'current';
/// ```
const CURRENT_LINK_NAME: &str = "current";

/// What:
/// `pub struct RepairedLink { ... }` declares a record of one link a run found dangling and rewrote:
/// the link's own path and the target it named before.
/// `PathBuf` is the owned path (`&Path` is the borrowed sibling);
/// it is owned because the record outlives the loop that fills it.
/// Why:
/// A link whose target an upgrade removed is the one case worth saying out loud:
/// while it dangled,
/// a search through it ran the next tool on PATH,
/// silently and at the caller's disk priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairedLink = { path: string; targetItNamed: string };
/// ```
#[derive(Debug, PartialEq)]
pub struct RepairedLink {
    /// The link a run rewrote.
    pub path: PathBuf,
    /// The target the link named before the run rewrote it,
    /// which no longer exists.
    pub target_it_named: PathBuf,
}

/// What:
/// `pub struct LinkReport { ... }` declares a record with five lists:
/// the links made,
/// the names skipped because no real tool exists,
/// the stale links removed,
/// and the entries left where they were because they are not shadow links.
/// `Vec<PathBuf>` is an owned growable list of owned paths.
/// `#[derive(Debug, PartialEq)]` generates printing and `==` for the tests.
/// Why:
/// The `link` subcommand prints what happened and the tests check it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkReport = { linked: string[]; skipped: string[]; removed: string[]; leftAlone: string[] };
/// ```
#[derive(Debug, PartialEq)]
pub struct LinkReport {
    /// The links created or refreshed.
    pub linked: Vec<PathBuf>,
    /// The links a run found dangling and rewrote,
    /// with the target each named before.
    pub repaired: Vec<RepairedLink>,
    /// The names with no real tool on PATH and no link to remove.
    pub skipped: Vec<String>,
    /// The links removed because their real tool is gone.
    pub removed: Vec<PathBuf>,
    /// The entries of a shadowed name that stay in place because they are not shadow links
    /// (somebody's own file,
    /// directory or link).
    pub left_alone: Vec<PathBuf>,
}

/// What:
/// `fn is_a_shadow_link(link_path: &Path, own_real_path: &Path) -> bool` declares a private function that answers
/// whether the entry at `link_path` is a link a shadow may replace:
/// one that resolves to `own_real_path`,
/// this program's own resolved path,
/// or to a shadow of any version.
/// Why:
/// The link directory is any directory the user names,
/// so an entry of a shadowed name may be somebody's own file or link,
/// and deleting it would destroy their work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAShadowLink = (linkPath: string, ownRealPath: string): boolean => {
///   if (!lstatSync(linkPath).isSymbolicLink()) return false;
///   return realpathSync(linkPath) === ownRealPath || shadowBehind(linkPath) !== undefined;
/// };
/// ```
fn is_a_shadow_link(
    link_path: &Path,
    own_real_path: &Path,
) -> bool {
    // `symlink_metadata` describes the link itself rather than the file it points at, so a broken link still
    // answers; `.is_err()` means nothing is there at all.
    let Ok(metadata) = link_path.symlink_metadata() else {
        return false;
    };
    // `.file_type().is_symlink()` is true only for a symbolic link, not for a regular file or a directory.
    if !metadata.file_type().is_symlink() {
        return false;
    }
    // A link to this very program is ours; `fs::canonicalize` resolves the link so a relative spelling still matches.
    if let Ok(link_target) = fs::canonicalize(link_path)
        && link_target == own_real_path
    {
        return true;
    }
    // What:     `fs::read_link` gives the target as it is spelled in the link, which answers even when the target
    // itself no longer exists; the comparison asks whether that target is named `search-shadow`.
    // Why:      A prune removes the version directory an older release's link named, leaving a dangling link that no
    // file check can recognize, and the upgrade still has to take it over rather than leave it behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = readlinkSync(linkPath);
    // if (path.basename(target) === 'search-shadow') return true;
    // ```
    if let Ok(target) = fs::read_link(link_path)
        && target.file_name() == Some(OsStr::new("search-shadow"))
    {
        return true;
    }
    // A link to a shadow of another version is the link an upgrade replaces, and a launcher record is followed to
    // the shadow it leads to; any other target is somebody else's.
    return shadow_behind(link_path).is_some();
}

/// What:
/// Whether `current` moved between starting a managed copy and writing its links.
/// Why:
/// Only an installed release has a per-version link back to the running file.
/// A separate copy must keep naming itself,
/// even beside a working installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supersededInstall(folder: string, own: string, replacement: string): boolean
/// ```
fn superseded_install(
    folder: &Path,
    own: &Path,
    replacement: &Path,
) -> bool {
    // Chromapm places all releases of this package under one tool directory.
    // Never inspect a program under a different ancestor's current link.
    if folder.file_name() != Some(OsStr::new(concat!("cargo-", env!("CARGO_PKG_NAME"))))
        || !replacement.starts_with(folder)
    {
        return false;
    }
    // The first component inside the tool directory names this process's version.
    let Some(version) = own
        .strip_prefix(folder)
        .ok()
        .and_then(|rest| return rest.iter().next())
    else {
        return false;
    };
    // Both versions must have the installer's links. A matching basename alone
    // tells us nothing about a binary copied into a subdirectory by hand.
    let original = folder.join(version).join("search-shadow");
    let current = folder.join(CURRENT_LINK_NAME);
    if !original.is_symlink()
        || fs::canonicalize(&original).as_deref().ok() != Some(own)
        || !current.is_symlink()
        || !current.join("search-shadow").is_symlink()
        || !replacement.is_file()
        || !may_the_caller_execute(replacement)
    {
        return false;
    }
    // Check the program's own identity without running it or following a launcher record.
    // The space separates the exact crate name from its version.
    let Ok(file) = fs::File::open(replacement) else {
        return false;
    };
    return identity_of_open_file(&file)
        .is_some_and(|identity| return identity.starts_with(concat!(env!("CARGO_PKG_NAME"), " ")));
}

/// What:
/// `pub fn surviving_target(executable: &Path) -> PathBuf` declares a public function that answers the path a shadow
/// link should name:
/// the toolchain's `current/<program name>` path for a managed installation,
/// and this program's own path otherwise.
/// Why:
/// A link names the program that wrote it,
/// and that program sits in a folder named for its version,
/// which the next install of any checkout removes
/// (`package/chromapm/cli/src/toolchain/published_archive.rs`,
/// `remove_older_archives`).
/// The toolchain keeps two names that survive that removal:
/// the `current` link beside the version folders,
/// and the version-independent link of the program's own name inside each version folder
/// (`package/chromapm/cli/src/toolchain/install_archive.rs`,
/// `link_stable_programs`),
/// so `current/<program name>` is the one path a link can name and keep resolving.
/// Another install can promote a new release before the old one writes its links.
/// In that case both the install layout and the new program's identity must agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function survivingTarget(executable: string): string {
///   const own = realpathSync(executable);
///   for (const ancestor of ancestorsOf(executable)) {
///     const candidate = join(ancestor, 'current', basename(executable));
///     if (!existsSync(candidate)) continue;
///     const resolved = realpathSync(candidate);
///     if (resolved === own || supersededInstall(ancestor, own, resolved)) return candidate;
///   }
///   return executable;
/// }
/// ```
pub fn surviving_target(executable: &Path) -> PathBuf {
    // What:     `executable.file_name()` answers the path's last segment as `Some(&OsStr)`, and `None` for a path that
    //           ends in `..` or `/`; `let Some(name) = ... else { ... }` names the present case and runs the block for
    //           the absent one, which hands back the path unchanged.
    // Why:      The stable path is `<tool folder>/current/<program name>`, so the program's own name is the piece that
    //           carries over from one version folder to the next.
    let Some(name) = executable.file_name() else {
        // `.to_path_buf()` turns the borrowed path into an owned copy to hand back.
        return executable.to_path_buf();
    };
    // What:     `fs::canonicalize(executable)` follows every symbol on the way and gives the file the path ends at;
    //           `let Ok(own) = ... else { ... }` runs the block for the failure case.
    // Why:      Whether a `current` path is usable is decided by the file it leads to, not by its text.
    let Ok(own) = fs::canonicalize(executable) else {
        return executable.to_path_buf();
    };
    // What:     `executable.ancestors()` yields the path itself, then its parent, then the parent's parent, up to `/`;
    //           `.skip(1)` drops the program itself so every step is a directory it sits in.
    // Why:      How many steps up the `current` link sits is the install's business (the archive folder, then the
    //           version folder, then the tool's folder), and walking answers it without knowing that layout.
    for ancestor in executable.ancestors().skip(1) {
        // What:     `ancestor.join(CURRENT_LINK_NAME).join(name)` builds `<directory>/current/<program name>`.
        // Why:      This is the version-independent path of the program, which the next upgrade leaves in place.
        let candidate: PathBuf = ancestor.join(CURRENT_LINK_NAME).join(name);
        // Most runs find their own file. Read a second program only when the
        // installed copy might have been superseded during this invocation.
        if let Ok(resolved) = fs::canonicalize(&candidate)
            && (resolved == own || superseded_install(ancestor, &own, &resolved))
        {
            return candidate;
        }
    }
    // The fallback: a program outside a toolchain install, such as one copied into a fixture.
    return executable.to_path_buf();
}

/// What:
/// `pub fn link_shadows(...) -> io::Result<LinkReport>` declares a public function.
/// `io::Result<LinkReport>` is a `Result` that is either `Ok(report)` or `Err(an I/O error)`.
/// `impl AsRef<OsStr>` is a trait bound,
/// a promise the caller's type meets:
/// the list may arrive as `&str`,
/// `&String`,
/// `&OsStr` or `&OsString`,
/// and every one of them lends itself as operating-system text.
/// Why:
/// `path_variable` is the PATH to search for real tools.
/// It is not `&str` because a value the caller's environment holds may carry bytes that are not valid UTF-8,
/// and a list that is not text still names folders (issue 6775).
/// The shadow links themselves resolve to `executable` and are skipped by that search,
/// so running `link` twice gives the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function linkShadows(directory: string, executable: string, pathVariable: Buffer): LinkReport { // throws on I/O errors
/// ```
pub fn link_shadows(
    directory: &Path,
    executable: &Path,
    path_variable: impl AsRef<OsStr>,
) -> io::Result<LinkReport> {
    // Linux can still run an unlinked executable. Its former path cannot be
    // the target of a working symlink, even when the command itself can run.
    // Check before creating the directory or changing any of its entries.
    if !executable.try_exists()? {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the selected search-shadow executable is gone. Run link again with the installed current/search-shadow",
        ));
    }
    // What:     `fs::create_dir_all(directory)?;` makes the directory and any missing parents. The trailing `?` means "if this
    // returned an error, stop and return that error to my caller; otherwise continue".
    // Why:      The links need somewhere to live.
    // Gotcha:   `?` is an early `return Err(...)`, not an exception: control leaves the function at that line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(directory, { recursive: true }); // throws on failure
    // ```
    fs::create_dir_all(directory)?;

    // The resolved path of the executable is what the PATH search must skip; fall back to the given path if it cannot resolve.
    let mut skip: PathBuf = executable.to_path_buf();
    if let Ok(real) = fs::canonicalize(executable) {
        skip = real;
    }

    let mut report: LinkReport = LinkReport {
        linked: Vec::new(),
        repaired: Vec::new(),
        skipped: Vec::new(),
        removed: Vec::new(),
        left_alone: Vec::new(),
    };
    for name in SHADOWED_NAMES {
        let link_path: PathBuf = directory.join(name);
        let has_real_tool: bool = find_in_path(name, &path_variable, &skip).is_some();

        // `symlink_metadata` looks at the link itself, not its target, so a dangling link still counts as present.
        let link_exists: bool = link_path.symlink_metadata().is_ok();

        // What:     `if link_exists && !is_a_shadow_link(...)` runs for an entry that is there but is not a link a
        // shadow made.
        // Why:      That entry is somebody else's file, directory or link, and this subcommand only owns its own links.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (linkExists && !isAShadowLink(linkPath, executable)) { report.leftAlone.push(linkPath); continue; }
        // ```
        if link_exists && !is_a_shadow_link(&link_path, &skip) {
            report.left_alone.push(link_path);
            continue;
        }

        // What:     `link_path.exists()` follows the link and answers false when what it names is gone, which is the
        //           state an upgrade leaves behind; `fs::read_link` then gives the target as it is spelled, which is
        //           the path that went away.
        // Why:      The run has to be able to say it repaired such a link, because while it dangled a search through
        //           it ran the next tool on PATH instead of the shadow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const danglingTarget: string | undefined = linkExists && !existsSync(linkPath) ? readlinkSync(linkPath) : undefined;
        // ```
        let dangling_target: Option<PathBuf> = if link_exists && !link_path.exists() {
            // `.ok()` turns the read's `Result` into `Some(target)` or `None`, dropping an error nothing can mend.
            fs::read_link(&link_path).ok()
        } else {
            None
        };

        if has_real_tool {
            if link_exists {
                fs::remove_file(&link_path)?;
            }
            // What:     `symlink(executable, &link_path)?` writes the link's target as `executable`, the argument the
            //           caller chose, and the trailing `?` stops the run with that error when the link cannot be made.
            // Why:      The target is not this program's own path: `cli::link_into` hands the answer of
            //           `surviving_target`, which is `<tool folder>/current/<program name>` when a `current` link leads to
            //           this program, so the link names the path an upgrade leaves in place rather than the version
            //           folder the next install of any checkout removes (issue 6772).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // symlinkSync(executable, linkPath);
            // ```
            symlink(executable, &link_path)?;
            // What:     `if let Some(target_it_named) = dangling_target` runs the first arm when the entry named a file
            //           that is gone; `RepairedLink { ... }` builds the record of that repair, and `link_path.clone()`
            //           copies the owned path because the record and the report each keep one.
            // Why:      A repair is a different fact from a link this run made or refreshed, and the caller reports the
            //           two in different words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (danglingTarget !== undefined) {
            //   report.repaired.push({ path: linkPath, targetItNamed: danglingTarget });
            // } else {
            //   report.linked.push(linkPath);
            // }
            // ```
            if let Some(target_it_named) = dangling_target {
                report.repaired.push(RepairedLink {
                    path: link_path.clone(),
                    target_it_named,
                });
            } else {
                report.linked.push(link_path);
            }
        } else if link_exists {
            fs::remove_file(&link_path)?;
            report.removed.push(link_path);
        } else {
            report.skipped.push((*name).to_string());
        }
    }

    // What:     `Ok(report)` wraps the record in the success case of `Result`.
    // Why:      Hand what happened to the caller and signal "no error".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return report;
    // ```
    return Ok(report);
}

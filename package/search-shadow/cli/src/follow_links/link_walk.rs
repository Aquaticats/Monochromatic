//! What:
//! The walk a following search runs before the real tool starts:
//! it reads each folder without following links,
//! remembers every directory and file by its device and inode,
//! and answers the link paths whose targets no walked folder already reached.
//! Why:
//! This walk is what stops a circle of links and what finds a file that only a link reaches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // link-walk.ts
//! export function walkExtraLinkPaths(cwd: string, roots: string[]): ExtraLinkWalk;
//! ```

/// Imports the owned operating-system text type,
/// because a link path may hold bytes that are not valid UTF-8.
use std::ffi::OsString;

/// Imports the borrowed and owned path types for the folders read and the spellings kept.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the owned set type that remembers devices and inodes already walked.
use std::collections::HashSet;

/// Imports the trait that adds `.dev()` and `.ino()` to a file's metadata.
use std::os::unix::fs::MetadataExt;

/// What:
/// `pub struct ExtraLinkWalk` is what the walk answers:
/// the link paths to add to the real tool's argument list,
/// and how many links were not followed because their targets were already reached.
/// Why:
/// The caller needs both counts for the line it prints,
/// and the paths themselves must be borrowed as operating-system text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExtraLinkWalk = { paths: string[]; skippedLinks: number };
/// ```
#[derive(Debug)]
pub struct ExtraLinkWalk {
    /// The link paths whose targets lie outside every root the real tool walks.
    pub paths: Vec<OsString>,
    /// How many links were left unfollowed because a root or an earlier path already reached their target.
    pub skipped_links: usize,
}

/// What:
/// `struct SeenInodes` remembers the devices and inodes the walk has met.
/// A directory and a file are remembered apart by two sets,
/// so a device file and a directory with the same number cannot hide each other.
/// Why:
/// The walk must stop a circle of links at the first directory it has seen and read a file reached by two paths only
/// once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenInodes = { directories: Set<string>; files: Set<string> };
/// ```
struct SeenInodes {
    /// The device and inode pairs of directories already walked.
    directories: HashSet<(u64, u64)>,
    /// The device and inode pairs of regular files already reached.
    files: HashSet<(u64, u64)>,
}

/// What:
/// `fn device_and_inode(metadata: &fs::Metadata) -> (u64, u64)` reads the pair that names one file system object.
/// Why:
/// Two paths to one file share this pair whatever their spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deviceAndInode = (m: Stats): [number, number] => [m.dev, m.ino];
/// ```
fn device_and_inode(metadata: &std::fs::Metadata) -> (u64, u64) {
    return (metadata.dev(), metadata.ino());
}

/// What:
/// `fn is_inside_a_root(canonical: &Path, roots: &[PathBuf]) -> bool` answers whether a resolved path lies under one
/// of the resolved roots.
/// Why:
/// A link whose target lies inside a walked root is already reached through that root,
/// so following it would only search the same folder again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isInside = (path: string, roots: string[]): boolean => roots.some((root) => path === root || path.startsWith(root + '/'));
/// ```
fn is_inside_a_root(
    canonical: &Path,
    roots: &[PathBuf],
) -> bool {
    for root in roots {
        if canonical.starts_with(root) {
            // What:     This resolved target lies under a root the real tool walks without following links.
            // Why:      The physical walk of that root reaches the target, so the link needs no added path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return true;
        }
    }
    // What:     No root contains this path, so it is a link target outside every walked folder.
    // Why:      The caller must add it so the real tool still searches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
/// `pub fn walk_extra_link_paths(working_directory, roots) -> ExtraLinkWalk` walks the roots without following links
/// and answers the link paths whose targets are not already reached through the roots.
/// Why:
/// Removing a follow flag stops a circle,
/// and the link paths returned here put back every file and directory a link reaches from outside the walked folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkExtraLinkPaths(cwd: string, roots: string[]): ExtraLinkWalk { ... }
/// ```
pub fn walk_extra_link_paths(
    working_directory: &Path,
    roots: &[OsString],
) -> ExtraLinkWalk {
    // What:     `let mut seen = SeenInodes { ... }` is the walk's memory of devices and inodes.
    // Why:      Without it the walk itself would go round a circle of links forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen: SeenInodes = { directories: new Set(), files: new Set() };
    // ```
    let mut seen: SeenInodes = SeenInodes {
        directories: HashSet::new(),
        files: HashSet::new(),
    };
    // What:     `let mut resolved_roots: Vec<PathBuf> = Vec::new()` holds the resolved path of every existing root.
    // Why:      A link target is called inside a root by comparing resolved paths, not spellings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedRoots: string[] = [];
    // ```
    let mut resolved_roots: Vec<PathBuf> = Vec::new();
    // What:     `let mut queue: Vec<(PathBuf, PathBuf)> = Vec::new()` holds each directory to read as its file-system
    // path and the spelling a person typed.
    // Why:      The spelling is what an added path keeps so the tool prints the same path it would have printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queue: Array<[string, string]> = [];
    // ```
    let mut queue: Vec<(PathBuf, PathBuf)> = Vec::new();
    // What:     `let mut extra: Vec<OsString> = Vec::new()` collects the added link paths in discovery order.
    // Why:      The caller appends them to the rewritten argument list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra: string[] = [];
    // ```
    let mut extra: Vec<OsString> = Vec::new();
    // What:     `let mut skipped_links: usize = 0` counts links whose targets were already reached.
    // Why:      The notice line reports this count beside the added count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let skippedLinks = 0;
    // ```
    let mut skipped_links: usize = 0;

    // What:     This loop seeds the queue with every root that is a directory and remembers every root that is a file.
    // Why:      A root itself may be a symlink, which the tool would follow on its own command line; `fs::metadata`
    //           follows it for us so its target inode and resolved path are remembered.
    for root in roots {
        let display: PathBuf = PathBuf::from(root);
        let actual: PathBuf = if display.is_absolute() {
            display.clone()
        } else {
            working_directory.join(&display)
        };
        // What:     `fs::metadata(&actual)` follows a link root and answers `Result<Metadata>`.
        // Why:      The walk needs the target's kind and inode; a missing root walks nothing and the tool reports it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = statSync(actual, { throwIfNoEntry: false });
        // ```
        let Ok(metadata) = std::fs::metadata(&actual) else {
            continue;
        };
        if let Ok(resolved) = std::fs::canonicalize(&actual) {
            // What:     The resolved root path is remembered for the inside-a-root check.
            // Why:      A path inside this root is already walked physically.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // resolvedRoots.push(resolved);
            // ```
            resolved_roots.push(resolved);
        }
        if metadata.is_dir() {
            let key: (u64, u64) = device_and_inode(&metadata);
            if seen.directories.insert(key) {
                // What:         This pair holds the file-system path and the spelling for one directory to read.
                // Why:          The queue below reads the directory and names what it finds under the spelling.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // queue.push([actual, display]);
                // ```
                queue.push((actual, display));
            }
        } else if metadata.is_file() {
            // What:         `seen.files.insert(...)` remembers this root file so a link to it adds no second path.
            // Why:          A file is read once whatever number of ways reaches it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // seen.files.add(key(metadata));
            // ```
            seen.files.insert(device_and_inode(&metadata));
        }
    }

    // What:     `let mut next: usize = 0` walks the queue while it grows, because an unseen link target adds a folder.
    // Why:      A queue visit visits each reachable folder once and terminates on any circle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let next = 0; next < queue.length; next++) { ... }
    // ```
    let mut next: usize = 0;
    while next < queue.len() {
        let (actual_directory, display_directory): (PathBuf, PathBuf) = queue[next].clone();
        next += 1;
        // What:     `fs::read_dir(&actual_directory)` answers the entries or an error the walk quietly skips.
        // Why:      An unreadable folder makes the real tool report it and the walk must not stop the whole search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = readdirSync(actualDirectory, { withFileTypes: true, throwIfNoEntry: false });
        // ```
        let Ok(entries) = std::fs::read_dir(&actual_directory) else {
            continue;
        };
        for listed_entry in entries {
            // What:     `let Ok(found_entry) = listed_entry` skips an entry the file system refused to answer.
            // Why:      One unreadable name must not end the walk of the rest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!entry) continue;
            // ```
            let Ok(found_entry) = listed_entry else {
                continue;
            };
            let name: OsString = found_entry.file_name();
            let actual_entry: PathBuf = actual_directory.join(&name);
            let display_entry: PathBuf = display_directory.join(&name);
            // What:     `entry.file_type()` reads the entry's own kind without following a symlink.
            // Why:      A symlink must be recognized as a link, not as its target's kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kind = entry.fileType();
            // ```
            let Ok(kind) = found_entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                // What:         `fs::metadata(&actual_entry)` follows the link to learn what it reaches.
                // Why:          A broken link reaches nothing and the real tool reports it itself.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const target = statSync(actualEntry, { throwIfNoEntry: false });
                // ```
                let Ok(target) = std::fs::metadata(&actual_entry) else {
                    continue;
                };
                let Ok(canonical_target) = std::fs::canonicalize(&actual_entry) else {
                    continue;
                };
                if is_inside_a_root(&canonical_target, &resolved_roots) {
                    // What:             This link's target is already walked through a root.
                    // Why:              Following it would search the same folder a second time.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // skippedLinks += 1; continue;
                    // ```
                    skipped_links += 1;
                    continue;
                }
                if target.is_dir() {
                    let key: (u64, u64) = device_and_inode(&target);
                    if seen.directories.insert(key) {
                        // What:             This link path reaches a directory no root reaches, so it is handed to the
                        // tool.
                        // Why:              Without it the rewritten non-following walk would miss every file under it.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // extra.push(displayEntry);
                        // ```
                        extra.push(display_entry.as_os_str().to_os_string());
                        // What:             The target folder is queued under the link path's spelling to find nested links.
                        // Why:              The real tool will walk this link path without following links inside it.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // queue.push([actualEntry, displayEntry]);
                        // ```
                        queue.push((actual_entry, display_entry));
                    } else {
                        // What:             An already seen directory reached by another link is skipped.
                        // Why:              Each directory is walked once.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // skippedLinks += 1;
                        // ```
                        skipped_links += 1;
                    }
                } else if target.is_file() {
                    let key: (u64, u64) = device_and_inode(&target);
                    if seen.files.insert(key) {
                        // What:             This link path reaches a regular file no other path reached.
                        // Why:              Adding it searches a file that only a link reaches.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // extra.push(displayEntry);
                        // ```
                        extra.push(display_entry.as_os_str().to_os_string());
                    } else {
                        // What:             A file already reached by another path is not added again.
                        // Why:              Each file is read once.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // skippedLinks += 1;
                        // ```
                        skipped_links += 1;
                    }
                }
            } else if kind.is_dir() {
                // What:         `entry.metadata()` reads the directory's own metadata to get its device and inode.
                // Why:              A real subdirectory is walked once, however many links point at it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const metadata = entry.metadata();
                // ```
                let Ok(metadata) = found_entry.metadata() else {
                    continue;
                };
                let key: (u64, u64) = device_and_inode(&metadata);
                if seen.directories.insert(key) {
                    // What:             A directory not seen before is queued to look for links inside it.
                    // Why:              The tool will walk it because it lies under a root already given to the tool.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // queue.push([actualEntry, displayEntry]);
                    // ```
                    queue.push((actual_entry, display_entry));
                }
            } else if kind.is_file() {
                // What:         `entry.metadata()` reads the file's metadata for its device and inode.
                // Why:              Marking it seen stops a link to this same file from being added.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const metadata = entry.metadata();
                // ```
                let Ok(metadata) = found_entry.metadata() else {
                    continue;
                };
                seen.files.insert(device_and_inode(&metadata));
            }
        }
    }
    // What:     This tail returns the added link paths and the skipped-link count.
    // Why:      The caller appends the paths and prints the count in its notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths: extra, skippedLinks };
    // ```
    return ExtraLinkWalk {
        paths: extra,
        skipped_links,
    };
}

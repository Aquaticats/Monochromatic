//! What:
//!  Removal of the latency benchmark's scratch tree without racing a process that still writes in it.
//! Why:
//!  Git detaches maintenance after a commit,
//!  so removal waits until no other process has its working directory,
//!  executable,
//!  root or open descriptor inside the tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { DEFAULT_HOLDER_DEADLINE_MILLISECONDS, findHolders, removeScratchRoot } from './native-perf-scratch.ts';
//! ```

/// What:
///  `MeasureGitError` is the shared failure returned by holder scans and removal.
/// Why:
///  a refused removal reports its holder list through the same error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message);
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `Serialize` and `Deserialize` map one holder record through JSON.
///  Their sibling `std::fmt::Display` would print text instead.
/// Why:
///  fixture cases compare holder fields by their recorded names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize, Deserialize } from 'serde';
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///  `Path` and `PathBuf` name the scratch tree and `/proc` entries.
/// Why:
///  every scan reads links under the running process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Duration` and `Instant` bound the wait for holders.
/// Why:
///  a holder that never ends fails at the caller's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() + deadlineMilliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  `DEFAULT_HOLDER_DEADLINE_MILLISECONDS` is how long cleanup waits for holders before failing.
/// Why:
///  the exported deadline is part of the reference behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEFAULT_HOLDER_DEADLINE_MILLISECONDS = 30_000;
/// ```
pub const DEFAULT_HOLDER_DEADLINE_MILLISECONDS: u64 = 30_000;

/// What:
///  `SCAN_INTERVAL_MILLISECONDS` is the pause between two scans of the process table.
/// Why:
///  repeated scans wait without spinning the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCAN_INTERVAL_MILLISECONDS = 50;
/// ```
const SCAN_INTERVAL_MILLISECONDS: u64 = 50;

/// What:
///  `Holder` names one process that touches the scratch tree:
///  its process number,
///  command line and the first link or descriptor that lies inside.
///       `pid` is a signed integer (siblings `u32`,
///  `i32`) because the reference process table prints signed numbers.
/// Why:
///  a failed removal names every remaining holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Holder = { readonly pid: number; readonly command: string; readonly via: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Holder {
    /// Process number that holds the tree.
    pub pid: i32,
    /// Command line with separators shown as spaces.
    pub command: String,
    /// First place the process touches inside the tree.
    pub via: String,
}

/// What:
///  Return whether a link target is the tree itself or lies below it.
/// Why:
///  both the tree root and descendants count as holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInside({ target, root }): boolean { return target === root || target.startsWith(`${root}${sep}`); }
/// ```
fn is_inside(
    target: &str,
    root: &str,
) -> bool {
    if target == root {
        return true;
    }
    // What: Build the root prefix with its trailing separator.
    // Why:  a sibling whose name starts with the root text is not inside the tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${root}/`;
    // ```
    let prefix: String = format!("{root}/");
    return target.starts_with(prefix.as_str());
}

/// What:
///  Return whether a `/proc` read failed because the process ended or is not ours.
/// Why:
///  those ordinary failures produce no diagnostic or holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOrdinaryProcessFailure(error: unknown): boolean
/// ```
fn is_ordinary_process_failure(error: &std::io::Error) -> bool {
    if error.kind() == std::io::ErrorKind::NotFound
        || error.kind() == std::io::ErrorKind::PermissionDenied
    {
        return true;
    }
    return error.raw_os_error() == Some(3);
}

/// What:
///  Read one `/proc` link as text,
///  returning no target when the process vanished or the link is unreadable.
/// Why:
///  a process may end between listing and reading its links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function targetOf(path: string): Promise<readonly string[]>
/// ```
fn target_of(path: &Path) -> Option<String> {
    // What: Read the link target with the standard library.
    // Why:  `/proc` links expose cwd, exe, root and descriptor paths as symlink targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [await readlink(path)];
    // ```
    return match std::fs::read_link(path) {
        Ok(target) => Some(target.to_string_lossy().into_owned()),
        Err(error) => {
            if !is_ordinary_process_failure(&error) {
                // What: Report an unexpected link-read failure.
                // Why:  only vanished or foreign processes are ordinary.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(`Cannot read the link ${path}: ${String(error)}`);
                // ```
                eprintln!("Cannot read the link {}: {error}", path.to_string_lossy());
            }
            None
        }
    };
}

/// What:
///  List the descriptor names of one process.
/// Why:
///  an open file inside the tree is a holder even when cwd and exe are elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function descriptorsOf(base: string): Promise<readonly string[]>
/// ```
fn descriptors_of(base: &Path) -> Vec<String> {
    // What: Read the process's `fd` directory.
    // Why:  each entry names one open descriptor link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readdir(join(base, 'fd'));
    // ```
    return match std::fs::read_dir(base.join("fd")) {
        Ok(entries) => {
            // What: `names` collects each descriptor name as text.
            // Why:  the scan reads each descriptor link by name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const names: string[] = [];
            // ```
            let mut names: Vec<String> = Vec::new();
            for descriptor_entry in entries {
                if let Ok(found_entry) = descriptor_entry {
                    // `file_name()` borrows the entry's name and conversion owns the text.
                    names.push(found_entry.file_name().to_string_lossy().into_owned());
                }
            }
            names
        }
        Err(error) => {
            if !is_ordinary_process_failure(&error) {
                // What: Report an unexpected descriptor-list failure.
                // Why:  a vanished process is ordinary while another refusal is worth seeing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(`Cannot list the descriptors of ${base}: ${String(error)}`);
                // ```
                eprintln!(
                    "Cannot list the descriptors of {}: {error}",
                    base.to_string_lossy()
                );
            }
            Vec::new()
        }
    };
}

/// What:
///  Find the first place one process touches the tree.
/// Why:
///  a refusal names what the process holds so a reader can trace the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function touchOf({ pid, root }): Promise<readonly string[]>
/// ```
fn touch_of(
    pid: i32,
    root: &str,
) -> Option<String> {
    // What: `base` is the process's directory under `/proc`.
    // Why:  its links name the working directory, executable, root and descriptors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join('/proc', String(pid));
    // ```
    let base: PathBuf = PathBuf::from("/proc").join(pid.to_string());
    for link in ["cwd", "exe", "root"] {
        // What: Read one process link and test whether it lies inside the tree.
        // Why:  the first matching link is the process's `via` description.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = await targetOf(join(base, link));
        // ```
        if let Some(target) = target_of(base.join(link).as_path())
            && is_inside(target.as_str(), root)
        {
            // What: Build the link description with its target.
            // Why:  the failure sentence names what the process holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [`${link} ${target}`];
            // ```
            return Some(format!("{link} {target}"));
        }
    }
    // What: Inspect open descriptors when no direct link lies inside.
    // Why:  a detached process can hold an open file in the tree from elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const descriptors = await descriptorsOf(base);
    // ```
    let descriptors: Vec<String> = descriptors_of(base.as_path());
    for descriptor in descriptors {
        // What: Read this descriptor link and test it against the tree.
        // Why:  an open file inside counts as holding the tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = await targetOf(join(base, 'fd', descriptor));
        // ```
        if let Some(target) = target_of(base.join("fd").join(descriptor.as_str()).as_path())
            && is_inside(target.as_str(), root)
        {
            // What: Build the descriptor description with its name and target.
            // Why:  the refusal shows which open file holds the tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [`fd ${descriptor} ${target}`];
            // ```
            return Some(format!("fd {descriptor} {target}"));
        }
    }
    return None;
}

/// What:
///  Read a process's command line with NUL separators shown as spaces.
/// Why:
///  a removal failure names the holder by command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commandOf(pid: number): Promise<string>
/// ```
fn command_of(pid: i32) -> String {
    // What: `path` is the process's `cmdline` file.
    // Why:  Linux publishes argument bytes there separated by NUL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join('/proc', String(pid), 'cmdline');
    // ```
    let path: PathBuf = PathBuf::from("/proc").join(pid.to_string()).join("cmdline");
    // What: Read the command line bytes.
    // Why:  a process that ended between scan and read is named by its number instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (await readFile(path, 'utf8')).replaceAll('\0', ' ').trim();
    // ```
    return match std::fs::read(path.as_path()) {
        Ok(bytes) => {
            // What: Replace argument separators with spaces and trim the ends.
            // Why:  the holder record prints one readable command line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = bytes.toString('utf8').replaceAll('\0', ' ').trim();
            // ```
            let text: String = String::from_utf8_lossy(bytes.as_slice()).replace('\0', " ");
            text.trim().to_string()
        }
        Err(error) => {
            if !is_ordinary_process_failure(&error) {
                // What: Report an unexpected command-line read failure.
                // Why:  only a process that just ended is ordinary.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // console.error(`Cannot read the command line of ${String(pid)}: ${String(error)}`);
                // ```
                eprintln!("Cannot read the command line of {pid}: {error}");
            }
            pid.to_string()
        }
    };
}

/// What:
///  List every process other than this one that touches the tree,
///  in process-number order.
/// Why:
///  cleanup waits until the list is empty and reports whoever remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function findHolders(root: string): Promise<readonly Holder[]>
/// ```
pub fn find_holders(root: &Path) -> Result<Vec<Holder>, MeasureGitError> {
    // What: `numeric_pids` collects process numbers from `/proc` names.
    // Why:  only decimal canonical names are process entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pids = (await readdir('/proc')).filter(...).map(Number).filter((pid) => pid !== process.pid).toSorted(...);
    // ```
    let mut numeric_pids: Vec<i32> = Vec::new();
    for proc_entry in std::fs::read_dir("/proc")? {
        // `proc_entry` borrows one `/proc` name; the filter keeps positive canonical decimal numbers.
        let found_entry = proc_entry?;
        let name: String = found_entry.file_name().to_string_lossy().into_owned();
        let Ok(parsed) = name.parse::<i32>() else {
            continue;
        };
        if parsed > 0 && parsed.to_string() == name && parsed != (std::process::id() as i32) {
            numeric_pids.push(parsed);
        }
    }
    numeric_pids.sort_unstable();
    // What: `root_text` is the canonical root path text links are compared against.
    // Why:  `/proc` links hold canonical paths while callers may pass a linked spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = String(root);
    // ```
    let root_text: String = root.to_string_lossy().into_owned();
    // What: `holders` collects one record per process that touches the tree.
    // Why:  the list is returned in process-number order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holders: Holder[] = [];
    // ```
    let mut holders: Vec<Holder> = Vec::new();
    for pid in numeric_pids {
        if let Some(via) = touch_of(pid, root_text.as_str()) {
            // What: Read the command line and record the holder.
            // Why:  a failed cleanup reports process number, command and held link.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holders.push({ pid, command: await commandOf(pid), via });
            // ```
            holders.push(Holder {
                pid,
                command: command_of(pid),
                via,
            });
        }
    }
    return Ok(holders);
}

/// What:
///  Scan the process table until no holder remains or the deadline passes.
/// Why:
///  a detached Git process may keep writing for a short time after its commit answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForNoHolders({ root, deadline }): Promise<readonly Holder[]>
/// ```
async fn wait_for_no_holders(
    root: &Path,
    deadline: Instant,
) -> Result<Vec<Holder>, MeasureGitError> {
    loop {
        // What: Read the holders at this scan.
        // Why:  an empty list ends the wait at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const holders = await findHolders(root);
        // ```
        let holders: Vec<Holder> = find_holders(root)?;
        if holders.is_empty() || Instant::now() >= deadline {
            return Ok(holders);
        }
        // What: Wait one scan interval before the next process-table read.
        // Why:  the wait avoids a busy loop on the runtime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await pause(SCAN_INTERVAL_MILLISECONDS);
        // ```
        tokio::time::sleep(Duration::from_millis(SCAN_INTERVAL_MILLISECONDS)).await;
    }
}

/// What:
///  Remove a path recursively and tolerate a path that is already gone.
/// Why:
///  the reference forced recursive removal succeeds when the tree does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(root, { recursive: true, force: true });
/// ```
fn remove_tree_force(root: &Path) -> Result<(), MeasureGitError> {
    // What: Read the target's metadata without following a symlink.
    // Why:
    //  a directory is removed recursively while a file or link is unlinked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rm(root, { recursive: true, force: true });
    // ```
    return match std::fs::symlink_metadata(root) {
        Ok(metadata) => {
            if metadata.is_dir() {
                // What: Remove the whole directory tree.
                // Why:  the scratch root and its fixtures form one tree.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await rm(root, { recursive: true, force: true });
                // ```
                match std::fs::remove_dir_all(root) {
                    Ok(()) => Ok(()),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    Err(error) => Err(MeasureGitError::from(error)),
                }
            } else {
                // What: Unlink a file or symbolic link at the path.
                // Why:  forced removal accepts any path kind.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await rm(root, { force: true });
                // ```
                match std::fs::remove_file(root) {
                    Ok(()) => Ok(()),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                    Err(error) => Err(MeasureGitError::from(error)),
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(MeasureGitError::from(error)),
    };
}

/// What:
///  Remove the scratch tree after no process touches it or fail naming every holder.
/// Why:
///  a tree left half removed behind a live writer is a defect the caller must see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function removeScratchRoot({ root, deadlineMilliseconds = DEFAULT_HOLDER_DEADLINE_MILLISECONDS }): Promise<void>
/// ```
pub async fn remove_scratch_root(
    root: &Path,
    deadline_milliseconds: Option<u64>,
) -> Result<(), MeasureGitError> {
    // What: Choose the caller's deadline or the default.
    // Why:  the default is the exported thirty-second wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitMilliseconds = deadlineMilliseconds ?? DEFAULT_HOLDER_DEADLINE_MILLISECONDS;
    // ```
    let wait_milliseconds: u64 =
        deadline_milliseconds.unwrap_or(DEFAULT_HOLDER_DEADLINE_MILLISECONDS);
    // What: Resolve the tree to the canonical spelling `/proc` links use.
    // Why:  a caller may pass through a symbolic link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const canonicalRoot = await realpath(root);
    // ```
    let canonical_root: PathBuf = std::fs::canonicalize(root)?;
    // What: Bound the wait from now.
    // Why:  a holder that never ends fails when the deadline passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + waitMilliseconds;
    // ```
    let deadline: Instant = Instant::now() + Duration::from_millis(wait_milliseconds);
    let holders: Vec<Holder> = wait_for_no_holders(canonical_root.as_path(), deadline).await?;
    if !holders.is_empty() {
        // What: `descriptions` renders one sentence per remaining holder.
        // Why:  the failure lists every process, its command and what it holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const descriptions = holders.map((holder) => `${holder.pid} (${holder.command}) holds ${holder.via}`);
        // ```
        let mut descriptions: Vec<String> = Vec::new();
        for holder in holders.as_slice() {
            descriptions.push(format!(
                "{} ({}) holds {}",
                holder.pid, holder.command, holder.via
            ));
        }
        // What: Join holder descriptions with the recorded separator.
        // Why:  the error names every holder on one line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const joined = descriptions.join('; ');
        // ```
        let joined: String = descriptions.join("; ");
        // What: Build the recorded refusal sentence.
        // Why:  callers name the tree, deadline and every holder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${holders.length} process(es) still touch ${root} after ${waitMilliseconds} ms, so it was not removed: ${joined}`);
        // ```
        let message: String = format!(
            "{} process(es) still touch {} after {wait_milliseconds} ms, so it was not removed: {joined}",
            holders.len(),
            root.to_string_lossy()
        );
        return Err(MeasureGitError::message(message));
    }
    // What: Remove the tree after the holder list became empty.
    // Why:  removal is safe only when no process still writes inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rm(root, { recursive: true, force: true });
    // ```
    return remove_tree_force(root);
}

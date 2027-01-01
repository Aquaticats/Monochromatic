//! What:
//! The clean that takes a workspace's own member crates out of an existing keyed build folder
//! when a newer worktree stands at a path an earlier worktree used.
//! Why:
//! Cargo judges freshness by modification times,
//! so a new worktree whose files are older than the build units in the folder would reuse the earlier worktree's own
//! crates,
//! while the folder's registry and git dependency builds stay usable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function prepareForABuild(cargo, root, base, toolchain, folder, arguments): void;
//! export function cleanOwnMembersForANewerWorktree(cargo, root, folder, arguments): void;
//! ```

/// Import the claim held beside the folder and the tool runner the filling shares.
use super::{
    claim,
    main_checkout_of_linked_worktree,
    tools,
};
/// Import the checkout lookup that reads Git's files and starts no Git program.
use crate::lean_checkouts::{
    checkout_above,
    common_git_directory,
};
/// Import the lock reading and restoring the filling uses across a clean.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock::{
    read_lock,
    restore_only_the_cleans_own,
};
/// Import the lock file's name and the directory its displaced bytes are kept in.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_names::{
    LOCK_FILE,
    copies_directory,
};
/// Import the arguments of the clean the filling uses.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::locked_clean_arguments;
/// Import the tool command,
/// its end,
/// its run and the tool bounds of the library's runner.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
/// Import the owned argument a command is started with.
use std::ffi::OsString;
/// Import the file system reads.
use std::fs;
/// Import the status-change and modification times of a file system entry.
use std::os::unix::fs::MetadataExt;
/// Import the borrowed and owned paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the epoch a creation time is compared against.
use std::time::UNIX_EPOCH;

/// What:
/// `fn say(line: &str)` prints one line on standard error.
/// Why:
/// The claim's waiter notice is printed through a function the borrow can hold mutably,
/// as a named function rather than a closure.
fn say(line: &str) {
    eprintln!("{line}");
}

/// What:
/// `pub(crate) fn prepare_for_a_build(cargo, root, base, toolchain, folder, arguments)` fills a missing keyed folder
/// from the main checkout or cleans the workspace's own crates out of one that already stands.
/// Why:
/// Both run before Cargo of a command that may compile,
/// so the keyed folder rule keeps one entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function prepareForABuild(cargo, root, base, toolchain, folder, arguments): void;
/// ```
pub(crate) fn prepare_for_a_build(
    cargo: &Path,
    root: &Path,
    base: &Path,
    toolchain: &str,
    folder: &Path,
    arguments: &[OsString],
) {
    if folder.exists() {
        clean_own_members_for_a_newer_worktree(cargo, root, folder, arguments);
    } else {
        super::fill_from_main_checkout(cargo, root, base, toolchain, folder);
    }
}

/// What:
/// `fn worktree_is_newer_than_the_record(root, folder) -> bool` says whether the checkout holding `root` was made after
/// the keyed `folder`'s ledger was last marked.
/// Why:
/// A path used by an earlier worktree can be made again with files dated older than the build units in its keyed folder,
/// and Cargo then takes the earlier worktree's own crates as fresh although the source differs;
/// the worktree's birth time,
/// or its `.git` entry's birth or change time,
/// tells that new worktree from the old one,
/// and a missing ledger takes one clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeIsNewerThanTheRecord = (root: string, folder: string): boolean => { ... };
/// ```
fn worktree_is_newer_than_the_record(
    root: &Path,
    folder: &Path,
) -> bool {
    let entry: PathBuf = match checkout_above(root) {
        Some(checkout) => checkout.join(".git"),
        None => root.to_path_buf(),
    };
    let record: PathBuf = folder.join(crate::lean_keyed_folder::LEDGER_FILE);
    let Ok(tree_time) = fs::metadata(entry) else {
        return false;
    };
    let Ok(record_time) = fs::metadata(record) else {
        return true;
    };
    let born_after: bool = match (tree_time.created(), record_time.modified()) {
        (Ok(created), Ok(modified)) if created > UNIX_EPOCH => created > modified,
        _ => false,
    };
    let touched_after: bool = (tree_time.ctime(), tree_time.ctime_nsec())
        > (record_time.mtime(), record_time.mtime_nsec());
    return born_after || touched_after;
}

/// What:
/// `fn clean_folder_once(cargo, root, folder, members, limits) -> ToolRun` runs Cargo's clean of `members` against
/// `folder` as the build directory.
/// Why:
/// It is the same clean the first build's filling runs,
/// applied to the folder that already exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cleanFolderOnce = (cargo, root, folder, members, limits): ToolRun => runTool(cargo, { arguments: lockedCleanArguments(members), directory: root, set: [['CARGO_BUILD_BUILD_DIR', folder]] }, limits);
/// ```
fn clean_folder_once(
    cargo: &Path,
    root: &Path,
    folder: &Path,
    members: &[String],
    limits: ToolLimits,
) -> ToolRun {
    let command: ToolCommand = ToolCommand {
        arguments: locked_clean_arguments(members),
        directory: root.to_path_buf(),
        set: vec![(
            OsString::from("CARGO_BUILD_BUILD_DIR"),
            folder.as_os_str().to_os_string(),
        )],
    };
    return tools::run_tool(cargo, &command, limits);
}

/// What:
/// `fn resolve_the_lock_of(cargo, root, limits) -> ToolRun` asks Cargo to resolve the workspace's lock before a clean
/// runs again.
/// Why:
/// The clean passes `--locked` and refuses a lock that does not match its manifest;
/// the resolution writes Cargo's own bytes,
/// which the restore then recognises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolveTheLockOf = (cargo, root, limits): ToolRun => runTool(cargo, { arguments: ['metadata', '--offline', '--format-version', '1'], directory: root, set: [] }, limits);
/// ```
fn resolve_the_lock_of(
    cargo: &Path,
    root: &Path,
    limits: ToolLimits,
) -> ToolRun {
    let arguments: Vec<OsString> = ["metadata", "--offline", "--format-version", "1"]
        .iter()
        .map(OsString::from)
        .collect();
    let command: ToolCommand = ToolCommand {
        arguments,
        directory: root.to_path_buf(),
        set: Vec::new(),
    };
    return tools::run_tool(cargo, &command, limits);
}

/// What:
/// `fn copies_of_the_kept_lock(kept_in, root)` returns the directory that holds the displaced bytes of the workspace lock,
/// or nothing,
/// when no Git directory is known.
/// Why:
/// The directory is the lock's own path named by the program's encoder,
/// and no Git directory means no place for those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiesOfTheKeptLock = (keptIn: string | undefined, root: string) => keptIn === undefined ? undefined : copiesDirectory(keptIn, encode(root + '/Cargo.lock'));
/// ```
fn copies_of_the_kept_lock(
    kept_in: Option<&Path>,
    root: &Path,
) -> Option<PathBuf> {
    let git_dir: &Path = kept_in?;
    let lock: PathBuf = root.join(LOCK_FILE);
    return Some(copies_directory(
        git_dir,
        tools::encode_path(lock.as_path()).as_str(),
    ));
}

/// What:
/// `pub(crate) fn clean_own_members_for_a_newer_worktree(cargo, root, folder, arguments)` removes the workspace's own
/// crates from an existing keyed `folder` when the checkout is newer than the folder's ledger.
/// Why:
/// It runs before Cargo when the folder already stands at a reused path,
/// holding the claim beside the folder so a second build waits and a killed clean leaves the old ledger for the next one,
/// keeping registry and git dependencies usable,
/// and marking the ledger before the claim drops so the next build skips the clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cleanOwnMembersForANewerWorktree(cargo, root, folder, arguments): void;
/// ```
pub(crate) fn clean_own_members_for_a_newer_worktree(
    cargo: &Path,
    root: &Path,
    folder: &Path,
    arguments: &[OsString],
) {
    if !worktree_is_newer_than_the_record(root, folder) {
        return;
    }
    let mut say: fn(&str) = say;
    let _claim = match claim::hold_claim(folder, "cleaning", &mut say) {
        Ok(claim) => claim,
        Err(error) => {
            eprintln!(
                "cargo-shadow: could not clean the build folder at {}: the claim beside it could not be held ({error}); cargo continues with it",
                folder.display()
            );
            return;
        }
    };
    if !worktree_is_newer_than_the_record(root, folder) {
        return;
    }
    let limits: ToolLimits = tools::tool_limits();
    let members: Vec<String> = tools::workspace_members(cargo, root, limits);
    let lock_before: Option<Vec<u8>> = read_lock(root);
    let mut run: ToolRun = clean_folder_once(cargo, root, folder, &members, limits);
    if !matches!(run.end, ToolEnd::Succeeded) {
        let resolved: ToolRun = resolve_the_lock_of(cargo, root, limits);
        if matches!(resolved.end, ToolEnd::Succeeded) {
            let the_cleans_own: Option<Vec<u8>> = read_lock(root);
            run = clean_folder_once(cargo, root, folder, &members, limits);
            if let Some(written) = the_cleans_own.as_deref() {
                let kept_in: Option<PathBuf> = match main_checkout_of_linked_worktree(root) {
                    Some(checkout) => Some(checkout.git_dir),
                    None => common_git_directory(root),
                };
                let copies: Option<PathBuf> = copies_of_the_kept_lock(kept_in.as_deref(), root);
                let restored: Option<String> = restore_only_the_cleans_own(
                    root,
                    lock_before.as_deref(),
                    copies.as_deref(),
                    written,
                    tools::write_exclusive,
                );
                if let Some(line) = restored {
                    eprintln!("cargo-shadow: {line}");
                }
            }
        }
    }
    if !matches!(run.end, ToolEnd::Succeeded) {
        eprintln!(
            "cargo-shadow: could not clean the workspace's own crates out of the build folder at {}; cargo continues with it",
            folder.display()
        );
        return;
    }
    crate::lean_keyed_folder::leave_ledger(folder, root);
    crate::lean_keyed_folder::mark_built(folder, arguments);
}

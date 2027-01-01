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
/// Import the exit status a stopped run answers with and the shell quoting of a printed command.
use crate::constants::INSTALL_FAILED_EXIT_CODE;
/// Import the checkout lookup that reads Git's files and starts no Git program.
use crate::lean_checkouts::{
    checkout_above,
    common_git_directory,
};
/// Import the removal primitive that renames a folder into the trash beside its base.
use crate::lean_removal::{
    Item,
    Refusal,
    TRASH_DIRECTORY_NAME,
    claim_into_trash,
    item_of,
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
/// Import the quoter of a word a person pastes into a shell.
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote;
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
/// Import the epoch and the clock type a creation time is compared against.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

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
/// export function prepareForABuild(cargo, root, base, toolchain, folder, arguments): Result<void, string>;
/// ```
pub(crate) fn prepare_for_a_build(
    cargo: &Path,
    root: &Path,
    base: &Path,
    toolchain: &str,
    folder: &Path,
    arguments: &[OsString],
) -> Result<(), String> {
    let record: PathBuf = folder.join(crate::lean_keyed_folder::LEDGER_FILE);
    let leave = || crate::lean_keyed_folder::leave_ledger(folder, root);
    return prepare_folder_for_a_build(
        cargo,
        root,
        base,
        Some(toolchain),
        folder,
        &record,
        &leave,
        arguments,
    );
}

/// What:
/// `pub(crate) fn prepare_folder_for_a_build(cargo, root, base, toolchain, folder, record, leave_record, arguments)`
/// fills a missing build folder from the main checkout or cleans the workspace's own crates out of one that already
/// stands,
/// with `record` the file whose time marks the last build and `leave_record` the writer of its workspace record.
/// Why:
/// A toolchain-keyed folder and a folder Cargo names share the same copy,
/// clean,
/// claim and failed-clean handling,
/// and differ only in where their folder and record stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function prepareFolderForABuild(cargo, root, base, toolchain, folder, record, leaveRecord, arguments): Result<void, string>;
/// ```
pub(crate) fn prepare_folder_for_a_build(
    cargo: &Path,
    root: &Path,
    base: &Path,
    toolchain: Option<&str>,
    folder: &Path,
    record: &Path,
    leave_record: &dyn Fn(),
    arguments: &[OsString],
) -> Result<(), String> {
    if folder.exists() {
        return clean_own_members_for_a_newer_worktree(
            cargo,
            root,
            base,
            folder,
            record,
            leave_record,
            arguments,
        );
    }
    super::fill_from_main_checkout(cargo, root, base, toolchain, folder);
    return Ok(());
}

/// What:
/// `fn worktree_is_newer_than_the_record(root, record) -> bool` says whether the checkout holding `root` was made after
/// the build folder's `record` was last marked.
/// Why:
/// A path used by an earlier worktree can be made again with files dated older than the build units in its build folder,
/// and Cargo then takes the earlier worktree's own crates as fresh although the source differs;
/// the worktree's birth time,
/// or its `.git` entry's birth or change time for a file,
/// tells that new worktree from the old one,
/// and a missing record takes one clean.
/// A folder is judged by its birth time alone.
/// Its change time moves with every commit,
/// fetch or file made in it,
/// so it is not read.
/// Where the file system tells no birth time,
/// an ordinary repository is left as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeIsNewerThanTheRecord = (root: string, record: string): boolean => { ... };
/// ```
fn worktree_is_newer_than_the_record(
    root: &Path,
    record: &Path,
) -> bool {
    let entry: PathBuf = match checkout_above(root) {
        Some(checkout) => checkout.join(".git"),
        None => root.to_path_buf(),
    };
    let Ok(tree_time) = fs::metadata(entry) else {
        return false;
    };
    let Ok(record_time) = fs::metadata(record) else {
        return true;
    };
    let created: Option<SystemTime> = match tree_time.created() {
        Ok(time) if time > UNIX_EPOCH => Some(time),
        _ => None,
    };
    let born_after: bool = match (created, record_time.modified()) {
        (Some(born), Ok(modified)) => born > modified,
        _ => false,
    };
    if tree_time.is_dir() {
        return created.is_some() && born_after;
    }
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
/// `fn take_the_failed_folder_away(base, folder) -> Result<(), String>` renames a keyed folder whose clean failed into
/// the trash beside the build base.
/// Why:
/// What cannot be cleaned is not used by Cargo;
/// the rename is atomic,
/// so another build sees no folder and a kill leaves only a claim in the trash.
/// The existing lean cleanup deletes it later,
/// so no build waits for the deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeTheFailedFolderAway = (base: string, folder: string): void => { ... };
/// ```
fn take_the_failed_folder_away(
    base: &Path,
    folder: &Path,
) -> Result<(), String> {
    let item: Item = match item_of(folder) {
        Ok(found) => found,
        Err(error) => return Err(format!("{} could not be read ({error})", folder.display())),
    };
    let trash: PathBuf = base.join(TRASH_DIRECTORY_NAME);
    return match claim_into_trash(&item, &trash, 1) {
        Ok(_) => Ok(()),
        Err(Refusal::Gone(_)) => Ok(()),
        Err(refusal) => Err(refusal.to_string()),
    };
}

/// What:
/// `fn failed_clean(base, folder, reason) -> Result<(), String>` takes away a keyed folder whose clean did not finish,
/// or answers the message that stops Cargo when even that fails.
/// Why:
/// A folder that could not be cleaned is not used,
/// and a person needs the folder's name,
/// the status and a command that helps when it cannot be moved either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failedClean = (base: string, folder: string, reason: string): Result<void, string> => { ... };
/// ```
fn failed_clean(
    base: &Path,
    folder: &Path,
    reason: &str,
) -> Result<(), String> {
    let Err(take_error) = take_the_failed_folder_away(base, folder) else {
        return Ok(());
    };
    let quoted: String = shell_quote(folder.as_os_str().as_encoded_bytes());
    return Err(format!(
        "cargo-shadow: could not clean the build folder at {} ({reason}), and could not take it away ({take_error})\ncargo-shadow: what to do: remove that folder by hand (`rm -rf {quoted}`) and run the command again\ncargo-shadow: exit status {INSTALL_FAILED_EXIT_CODE} means cargo-shadow stopped before starting Cargo",
        folder.display()
    ));
}

/// What:
/// `pub(crate) fn clean_own_members_for_a_newer_worktree(cargo, root, base, folder, record, leave_record, arguments)`
/// removes the workspace's own crates from an existing `folder` when the checkout is newer than its `record`,
/// and takes the folder away if that clean cannot finish.
/// Why:
/// It runs before Cargo when the folder already stands at a reused path,
/// holding the claim beside the folder so a second build waits and a killed clean leaves the old record for the next one,
/// keeping registry and git dependencies usable,
/// and marking the record before the claim drops so the next build skips the clean.
/// A clean that cannot finish leaves a folder Cargo must not use,
/// so it goes into the trash,
/// and if even that fails the message stops Cargo with the folder and a command that helps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cleanOwnMembersForANewerWorktree(cargo, root, base, folder, record, leaveRecord, arguments): Result<void, string>;
/// ```
pub(crate) fn clean_own_members_for_a_newer_worktree(
    cargo: &Path,
    root: &Path,
    base: &Path,
    folder: &Path,
    record: &Path,
    leave_record: &dyn Fn(),
    arguments: &[OsString],
) -> Result<(), String> {
    if !worktree_is_newer_than_the_record(root, record) {
        return Ok(());
    }
    let mut say: fn(&str) = say;
    let _claim = match claim::hold_claim(folder, "cleaning", &mut say) {
        Ok(claim) => claim,
        Err(error) => {
            return failed_clean(
                base,
                folder,
                &format!("the claim beside it could not be held ({error})"),
            );
        }
    };
    if !worktree_is_newer_than_the_record(root, record) {
        return Ok(());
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
        return failed_clean(
            base,
            folder,
            "the clean of the workspace's own crates did not finish",
        );
    }
    leave_record();
    crate::lean_cargo_folder::mark_file(record, arguments);
    return Ok(());
}

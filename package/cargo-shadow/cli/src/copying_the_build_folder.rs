//! What:
//! The copy that fills a linked worktree's keyed build folder from the main checkout
//! before the real Cargo's first build of a package,
//! and the clean that removes the workspace's own crates from a folder a worktree new to its path found.
//! Why:
//! A new worktree starts with no copy of Cargo's build folders,
//! and its first build reuses the dependency builds the main checkout made without compiling them again,
//! while a path used by an earlier worktree must not reuse that worktree's own crates when its source is older
//! than the build units,
//! and nothing about either may stop Cargo when it cannot happen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function fillFromMainCheckout(cargo, root, base, toolchain, destination): void;
//! export function cleanOwnMembersForANewerWorktree(cargo, root, folder, arguments): void;
//! ```

/// Import the checkout lookup that reads Git's files and starts no Git program.
use crate::lean_checkouts::{
    checkout_above,
    common_git_directory,
};
/// Import the reads of names and text that never wait on a pipe.
use crate::lean_text::{
    name_of,
    read_regular_text,
};
/// Import the library's Fill,
/// manifest facts and door.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::build_folder_filling::Fill;
/// Import the clean's arguments and the reading and restoring of the lock across it.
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
/// Import the door and its two manifests.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::the_crate_door::{
    CopyOutcome,
    DestinationPackageManifest,
    SourcePackageManifest,
    copy_build_folder,
};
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
/// Import the borrowed and owned paths the copy works between.
use std::path::{
    Path,
    PathBuf,
};
/// Import the channel and span of the slow-copy notice.
use std::sync::mpsc;
/// Import the span of the slow-copy notice and the epoch a creation time is compared against.
use std::time::{
    Duration,
    UNIX_EPOCH,
};

/// The claim one copy holds beside its build folder.
#[path = "copying_the_build_folder_claim.rs"]
mod claim;
/// The runner,
/// write,
/// encoder,
/// file copy and member question the library calls.
#[path = "copying_the_build_folder_tools.rs"]
mod tools;

/// How long a copy goes before one line says what it is copying and from where.
/// Why:
/// The change's own brief asks for one line when the copy takes longer than about a second,
/// and a shorter copy stays silent.
const SLOW_COPY_NOTICE_AFTER: Duration = Duration::from_secs(1);

/// The main checkout,
/// linked worktree and own Git directory of one workspace.
struct MainCheckout {
    /// The linked worktree root where `.git` is the file.
    worktree: PathBuf,
    /// The main checkout root above its `.git` directory.
    main: PathBuf,
    /// The linked worktree's own Git directory.
    git_dir: PathBuf,
}

/// What:
/// `fn main_checkout_of_linked_worktree(start: &Path) -> Option<MainCheckout>` finds the main checkout
/// from the `.git` file and its `commondir` alone.
/// Why:
/// A linked worktree's `.git` file names `<main>/.git/worktrees/<name>`,
/// whose `commondir` leads to `<main>/.git`;
/// the main checkout itself,
/// an ordinary repository and a folder outside one answer nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mainCheckoutOfLinkedWorktree = (start) => { ... };
/// ```
fn main_checkout_of_linked_worktree(start: &Path) -> Option<MainCheckout> {
    let worktree: PathBuf = checkout_above(start)?;
    let dot_git: PathBuf = worktree.join(".git");
    if dot_git.is_dir() {
        return None;
    }
    let text: String = read_regular_text(&dot_git).ok()?;
    let own_path: PathBuf = PathBuf::from(text.trim().strip_prefix("gitdir:")?.trim());
    let own_joined: PathBuf = if own_path.is_absolute() {
        own_path
    } else {
        worktree.join(own_path)
    };
    let own_canonical: PathBuf = fs::canonicalize(own_joined).ok()?;
    let common_text: String = read_regular_text(&own_canonical.join("commondir")).ok()?;
    let common_path: PathBuf = PathBuf::from(common_text.trim());
    let common_joined: PathBuf = if common_path.is_absolute() {
        common_path
    } else {
        own_canonical.join(common_path)
    };
    let common_canonical: PathBuf = fs::canonicalize(common_joined).ok()?;
    let worktrees: &Path = own_canonical.parent()?;
    if name_of(worktrees) != "worktrees" || worktrees.parent()? != common_canonical.as_path() {
        return None;
    }
    if name_of(common_canonical.as_path()) != ".git" {
        return None;
    }
    let main: PathBuf = common_canonical.parent()?.to_path_buf();
    return Some(MainCheckout {
        worktree,
        main,
        git_dir: own_canonical,
    });
}

/// What:
/// `fn copy_with_its_notice` runs `work` on a thread of its own and prints `notice` once
/// when `work` has not ended after `SLOW_COPY_NOTICE_AFTER`.
/// Why:
/// A short copy stays silent,
/// and a copy that takes longer says what it copies and from where in one line
/// while the thread that does the work keeps going.
fn copy_with_its_notice<T: Send>(
    notice: &str,
    say: &mut dyn FnMut(&str),
    work: impl FnOnce() -> T + Send,
) -> std::thread::Result<T> {
    let (done_sender, done_receiver) = mpsc::channel::<()>();
    return std::thread::scope(|scope| {
        let handle = scope.spawn(move || {
            let value: T = work();
            let _sent = done_sender.send(());
            return value;
        });
        if done_receiver.recv_timeout(SLOW_COPY_NOTICE_AFTER).is_err() {
            say(notice);
        }
        return handle.join();
    });
}

/// What:
/// `fn fill_from_main_checkout` copies the main checkout's keyed build folder of the same workspace
/// into a linked worktree's missing one.
/// Why:
/// It is called before the first Cargo build of a package in a linked worktree;
/// the main checkout's folder is found by reading files alone,
/// a missing source or a failed copy prints one plain line and lets Cargo run,
/// and the claim makes two first builds wait in turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fillFromMainCheckout(cargo, root, base, toolchain, destination): void { ... }
/// ```
pub(crate) fn fill_from_main_checkout(
    cargo: &Path,
    root: &Path,
    base: &Path,
    toolchain: &str,
    destination: &Path,
) {
    let Some(checkout): Option<MainCheckout> = main_checkout_of_linked_worktree(root) else {
        return;
    };
    let Ok(relative) = root.strip_prefix(&checkout.worktree) else {
        return;
    };
    let candidate: PathBuf = checkout.main.join(relative);
    let main_workspace: PathBuf = match fs::canonicalize(&candidate) {
        Ok(found) => found,
        Err(_) => {
            eprintln!(
                "cargo-shadow: not copying a build folder: the main checkout has no workspace at {}",
                candidate.display()
            );
            return;
        }
    };
    let source: PathBuf =
        crate::lean_keyed_folder::keyed_build_dir(base, toolchain, &main_workspace);
    if !source.is_dir() {
        eprintln!(
            "cargo-shadow: not copying a build folder: none was built yet at {}",
            source.display()
        );
        return;
    }
    let mut say = |line: &str| return eprintln!("{line}");
    let _claim = match claim::hold_claim(destination, "copying", &mut say) {
        Ok(claim) => claim,
        Err(error) => {
            eprintln!(
                "cargo-shadow: could not copy the build folder from {}: the claim beside it could not be held ({error}); cargo continues without it",
                source.display()
            );
            return;
        }
    };
    if destination.is_dir() {
        return;
    }
    let limits: ToolLimits = tools::tool_limits();
    let members: Vec<String> = tools::workspace_members(cargo, root, limits);
    let fill: Fill = Fill {
        cargo: cargo.to_path_buf(),
        limits,
        kept_in: Some(checkout.git_dir),
        write: tools::write_exclusive,
        encode: tools::encode_path,
        copy: tools::copy_file_exclusive,
        run_tool: tools::run_tool,
    };
    let source_manifest: SourcePackageManifest = SourcePackageManifest {
        build_directory: source.clone(),
    };
    let destination_manifest: DestinationPackageManifest = DestinationPackageManifest {
        workspace_root: root.to_path_buf(),
        build_directory: destination.to_path_buf(),
        members,
        staged_in: None,
    };
    let notice: String = format!(
        "cargo-shadow: copying the build folder from {} to {}",
        source.display(),
        destination.display()
    );
    let copied: std::thread::Result<CopyOutcome> =
        copy_with_its_notice(&notice, &mut say, move || {
            return copy_build_folder(&source_manifest, &destination_manifest, &fill);
        });
    let outcome: CopyOutcome = match copied {
        Ok(outcome) => outcome,
        Err(_) => {
            eprintln!(
                "cargo-shadow: could not copy the build folder from {}: the copy stopped unexpectedly; cargo continues without it",
                source.display()
            );
            return;
        }
    };
    match outcome {
        CopyOutcome::Filled(_) | CopyOutcome::AlreadyThere(_) => {}
        CopyOutcome::NothingToCopy => eprintln!(
            "cargo-shadow: not copying a build folder: none was built yet at {}",
            source.display()
        ),
        CopyOutcome::Failed(failure) => {
            let reason: String = failure.reason.replace('\n', " ");
            eprintln!(
                "cargo-shadow: could not copy the build folder from {}: {reason}; cargo continues without it",
                source.display()
            );
        }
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
    let mut say = |line: &str| return eprintln!("{line}");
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
                let kept_in: Option<PathBuf> = main_checkout_of_linked_worktree(root)
                    .map(|checkout| return checkout.git_dir)
                    .or_else(|| return common_git_directory(root));
                let lock: PathBuf = root.join(LOCK_FILE);
                let copies: Option<PathBuf> = kept_in.as_deref().map(|git_dir| {
                    return copies_directory(git_dir, tools::encode_path(lock.as_path()).as_str());
                });
                let said: Option<String> = restore_only_the_cleans_own(
                    root,
                    lock_before.as_deref(),
                    copies.as_deref(),
                    written,
                    tools::write_exclusive,
                );
                if let Some(said) = said {
                    eprintln!("cargo-shadow: {said}");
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

/// The controls of the line a slow copy prints.
#[cfg(test)]
#[path = "copying_the_build_folder_tests.rs"]
mod copying_the_build_folder_tests;

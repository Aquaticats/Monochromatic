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
//! ```

/// Import the checkout lookup that reads Git's files and starts no Git program.
use crate::lean_checkouts::checkout_above;
/// Import the reads of names and text that never wait on a pipe.
use crate::lean_text::{
    name_of,
    read_regular_text,
};
/// Import the library's Fill,
/// manifest facts and door.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::build_folder_filling::Fill;
/// Import the door and its two manifests.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::the_crate_door::{
    CopyOutcome,
    DestinationPackageManifest,
    SourcePackageManifest,
    copy_build_folder,
};
/// Import the tool bounds of the library's runner.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::ToolLimits;
/// Import the file system reads.
use std::fs;
/// Import the borrowed and owned paths the copy works between.
use std::path::{
    Path,
    PathBuf,
};
/// Import the channel and span of the slow-copy notice.
use std::sync::mpsc;
/// Import the span of the slow-copy notice.
use std::time::Duration;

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
/// `fn fill_from_main_checkout` copies the main checkout's build folder of the same workspace
/// into a linked worktree's missing one,
/// under the toolchain the call named or under Cargo's own folder name when it named none.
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
    toolchain: Option<&str>,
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
    let source: PathBuf = match toolchain {
        Some(name) => crate::lean_keyed_folder::keyed_build_dir(base, name, &main_workspace),
        None => crate::lean_cargo_folder::cargo_folder(base, &main_workspace.join("Cargo.toml")),
    };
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

/// The clean of an existing keyed folder a newer worktree found at its reused path.
#[path = "copying_the_build_folder_clean.rs"]
mod clean;
/// Re-export the preparation entry points the keyed and Cargo-named folder rules call before Cargo.
pub(crate) use clean::{
    prepare_folder_for_a_build,
    prepare_for_a_build,
};

/// The controls of the line a slow copy prints.
#[cfg(test)]
#[path = "copying_the_build_folder_tests.rs"]
mod copying_the_build_folder_tests;

//! What:
//! The one copy that fills a linked worktree's keyed build folder from the main checkout
//! before the real Cargo's first build of a package,
//! with its claim beside the folder,
//! its plain lines on standard error,
//! and the runner the copying library calls.
//! Why:
//! A new worktree starts with no copy of Cargo's build folders,
//! and its first build reuses the dependency builds the main checkout made
//! without compiling them again,
//! while nothing about the copy may stop Cargo when it cannot happen.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function fillFromMainCheckout(cargo, root, base, toolchain, destination): void;
//! ```

/// Import the bounds and runner of one bounded Cargo call.
use crate::bounded_run::{
    Bound,
    output_within,
    rerun_text,
};
/// Import the measured bound of one Cargo call of this tool.
use crate::cargo_run::CARGO_CALL_SECONDS;
/// Import the checkout lookup that reads Git's files and starts no Git program.
use crate::lean_checkouts::checkout_above;
/// Import the reads of names and text that never wait on a pipe.
use crate::lean_text::{
    name_of,
    read_regular_text,
};
/// Import the door,
/// the filling and the tool answers of the copying library.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::build_folder_filling::Fill;
/// Import the one door of the copying library and its manifest facts.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::the_crate_door::{
    CopyOutcome,
    DestinationPackageManifest,
    SourcePackageManifest,
    copy_build_folder,
};
/// Import the command,
/// its bounds,
/// its end and its run.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
/// Import the one-file copy and its failure.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tree_clone_placing::CopyFileFailure;
/// Import the owned argument a command is started with.
use std::ffi::OsString;
/// Import the file system calls and the file types the copy and claim use.
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// Import the writing trait and the process start of the Cargo runner.
use std::io::{
    self,
    Write as _,
};
/// Import the Unix open options,
/// file identity,
/// the descriptor number and the raw path bytes.
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{
    MetadataExt as _,
    OpenOptionsExt as _,
};
use std::os::unix::io::AsRawFd as _;
/// Import the borrowed and owned paths the copy works between.
use std::path::{
    Path,
    PathBuf,
};
/// Import the command builder of the copying library's Cargo runs.
use std::process::Command;
/// Import the channel and the two spans of time the notice and the tool bound use.
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

/// The suffix of the claim file held beside a build folder while it is copied.
pub(crate) const CLAIM_SUFFIX: &str = ".cargo-shadow-copy-claim";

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
/// `fn tool_limits() -> ToolLimits` is the bounds one Cargo call of the copy runs under.
/// Why:
/// The copying library passes all six bounds with its command,
/// and this runner uses the ceiling that `cargo_run` measured for one Cargo call.
fn tool_limits() -> ToolLimits {
    let bound: Duration = Duration::from_secs(CARGO_CALL_SECONDS);
    return ToolLimits {
        window: bound,
        connected_window: bound,
        ceiling: bound,
        notice_after: bound,
        start: bound,
        notice_write_ceiling: bound,
    };
}

/// What:
/// `fn run_tool` is the copying library's synchronous Cargo runner,
/// started under the measured Cargo bound and capturing its output.
/// Why:
/// The library names no process runner of this program,
/// so the caller hands one in `Fill`;
/// `metadata` and `clean` run through the same bounded runner every other Cargo call uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runTool = (program, command, limits) => { ... };
/// ```
fn run_tool(
    program: &Path,
    command: &ToolCommand,
    limits: ToolLimits,
) -> ToolRun {
    let started: Instant = Instant::now();
    let mut running: Command = Command::new(program);
    running
        .args(&command.arguments)
        .current_dir(&command.directory);
    for (name, value) in &command.set {
        running.env(name, value);
    }
    let words: String = command
        .arguments
        .iter()
        .map(|argument| return argument.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    let bound: Bound = Bound {
        limit: limits.ceiling,
        what: format!("`{} {words}`", program.display()),
        rerun: rerun_text(),
    };
    return match output_within(&mut running, None, &bound) {
        Ok(output) => ToolRun {
            end: if output.status.success() {
                ToolEnd::Succeeded
            } else {
                ToolEnd::Failed(format!("it ended with status {}", output.status))
            },
            millis: started.elapsed().as_millis(),
            stdout: output.stdout,
            notes: Vec::new(),
            exit_code: output.status.code(),
        },
        Err(error) => ToolRun {
            end: ToolEnd::Failed(format!("it could not run ({error})")),
            millis: started.elapsed().as_millis(),
            stdout: Vec::new(),
            notes: Vec::new(),
            exit_code: None,
        },
    };
}

/// What:
/// `fn write_exclusive` creates one file exclusively and syncs its bytes.
/// Why:
/// The copying library makes its markers and the copies of a displaced lock with the write its caller hands in,
/// and a file at that name is never replaced.
fn write_exclusive(
    path: &Path,
    bytes: &[u8],
) -> io::Result<()> {
    let mut file: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(libc::O_NOFOLLOW)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    return file.sync_all();
}

/// What:
/// `fn encode_path` writes a path's bytes as lowercase hexadecimal digits.
/// Why:
/// The copying library takes its lock-copy directory name from its caller's encoder
/// and builds no path bytes itself.
fn encode_path(path: &Path) -> String {
    return crate::verify::hex(path.as_os_str().as_bytes());
}

/// What:
/// `fn copy_file_exclusive` creates the destination exclusively and fills it with the source's bytes,
/// cloning the filesystem's blocks where it can and copying the bytes otherwise.
/// Why:
/// The tree clone creates its files through this function,
/// and a source file written through a shared memory map is read through the page cache,
/// so the copy holds its bytes as they are now.
fn copy_file_exclusive(
    source: &Path,
    destination: &Path,
) -> Result<(), CopyFileFailure> {
    let input: File = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(source)
        .map_err(|error| {
            return CopyFileFailure {
                error,
                made_the_destination: false,
            };
        })?;
    let metadata: fs::Metadata = input.metadata().map_err(|error| {
        return CopyFileFailure {
            error,
            made_the_destination: false,
        };
    })?;
    if !metadata.is_file() {
        return Err(CopyFileFailure {
            error: io::Error::from(io::ErrorKind::InvalidInput),
            made_the_destination: false,
        });
    }
    let output: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(destination)
        .map_err(|error| {
            return CopyFileFailure {
                error,
                made_the_destination: false,
            };
        })?;
    let cloned: bool =
        unsafe { libc::ioctl(output.as_raw_fd(), libc::FICLONE, input.as_raw_fd()) } == 0;
    if !cloned {
        let mut reader: &File = &input;
        let mut writer: &File = &output;
        if let Err(error) = io::copy(&mut reader, &mut writer) {
            return Err(CopyFileFailure {
                error,
                made_the_destination: true,
            });
        }
    }
    return Ok(());
}

/// What:
/// `fn workspace_members` asks Cargo which packages of the workspace are its members.
/// Why:
/// The filling cleans exactly the workspace's own crates out of the copy,
/// so a dependency the workspace uses alone keeps its compiled unit;
/// `--no-deps` resolves nothing and leaves the lock alone.
fn workspace_members(
    cargo: &Path,
    root: &Path,
    limits: ToolLimits,
) -> Vec<String> {
    let arguments: Vec<OsString> = [
        "metadata",
        "--offline",
        "--no-deps",
        "--format-version",
        "1",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let command: ToolCommand = ToolCommand {
        arguments,
        directory: root.to_path_buf(),
        set: Vec::new(),
    };
    let run: ToolRun = run_tool(cargo, &command, limits);
    if !matches!(run.end, ToolEnd::Succeeded) || !run.notes.is_empty() {
        return Vec::new();
    }
    let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&run.stdout) else {
        return Vec::new();
    };
    let Some(packages) = parsed.get("packages").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut members: Vec<String> = Vec::new();
    for package in packages {
        if package
            .get("source")
            .and_then(serde_json::Value::as_str)
            .is_some()
        {
            continue;
        }
        if let Some(name) = package.get("name").and_then(serde_json::Value::as_str) {
            members.push(name.to_string());
        }
    }
    return members;
}

/// What:
/// `fn claim_file_of(folder: &Path) -> PathBuf` is the claim file beside one build folder.
/// Why:
/// A second copy of the same folder waits on this file's `flock`,
/// and the kernel releases that lock when the holder exits,
/// even by a kill.
fn claim_file_of(folder: &Path) -> PathBuf {
    let mut named: OsString = folder.as_os_str().to_os_string();
    named.push(CLAIM_SUFFIX);
    return PathBuf::from(named);
}

/// The claim one copy holds beside its build folder.
/// Why:
/// Dropping it removes the claim name while its file still holds the lock,
/// so a waiter that later acquires that inode sees the name gone and opens it again.
struct Claim {
    /// The open claim file whose `flock` is held.
    _file: File,
    /// The path the claim was taken at.
    path: PathBuf,
}

impl Drop for Claim {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// What:
/// `fn names_held_file(file: &File, path: &Path) -> bool` says whether `path` still names the open `file`.
/// Why:
/// A claim file is removed while its holder's lock is still held,
/// so a waiter that acquires the old inode must open the path again when it names nothing or another file.
fn names_held_file(
    file: &File,
    path: &Path,
) -> bool {
    let Ok(held) = file.metadata() else {
        return false;
    };
    let Ok(named) = fs::symlink_metadata(path) else {
        return false;
    };
    return held.dev() == named.dev() && held.ino() == named.ino();
}

/// What:
/// `fn hold_claim(folder: &Path, say: &mut dyn FnMut(&str)) -> io::Result<Claim>` takes the exclusive `flock`
/// of the claim file beside `folder`.
/// Why:
/// A second copy waits as it would for Cargo's own lock and says so in one line;
/// the returned claim keeps the lock until it drops and removes the file then.
fn hold_claim(
    folder: &Path,
    say: &mut dyn FnMut(&str),
) -> io::Result<Claim> {
    let parent: &Path = folder.parent().unwrap_or(Path::new(""));
    fs::create_dir_all(parent)?;
    let path: PathBuf = claim_file_of(folder);
    let mut said: bool = false;
    loop {
        let file: File = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .custom_flags(libc::O_NOFOLLOW)
            .mode(0o600)
            .open(path.as_path())?;
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            if names_held_file(&file, path.as_path()) {
                return Ok(Claim {
                    _file: file,
                    path,
                });
            }
            continue;
        }
        let error: io::Error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::WouldBlock {
            return Err(error);
        }
        if !said {
            say(&format!(
                "cargo-shadow: waiting for another cargo command to finish copying the build folder at {}",
                folder.display()
            ));
            said = true;
        }
        loop {
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
                break;
            }
            let again: io::Error = io::Error::last_os_error();
            if again.kind() != io::ErrorKind::Interrupted {
                return Err(again);
            }
        }
        if names_held_file(&file, path.as_path()) {
            return Ok(Claim {
                _file: file,
                path,
            });
        }
    }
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
    let claim: Claim = match hold_claim(destination, &mut say) {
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
        drop(claim);
        return;
    }
    let limits: ToolLimits = tool_limits();
    let members: Vec<String> = workspace_members(cargo, root, limits);
    let fill: Fill = Fill {
        cargo: cargo.to_path_buf(),
        limits,
        kept_in: Some(checkout.git_dir),
        write: write_exclusive,
        encode: encode_path,
        copy: copy_file_exclusive,
        run_tool,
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
    drop(claim);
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

/// The controls of the line a slow copy prints.
#[cfg(test)]
#[path = "copying_the_build_folder_tests.rs"]
mod copying_the_build_folder_tests;

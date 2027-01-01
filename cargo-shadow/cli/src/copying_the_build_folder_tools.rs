//! What:
//! The runner,
//! write,
//! encoder,
//! file copy and member question the copying library calls.
//! Why:
//! The library names no process runner,
//! file writer,
//! path encoder or exclusive file copy of this program,
//! so the caller hands them in through `Fill`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tools = { runTool, writeExclusive, encodePath, copyFileExclusive, workspaceMembers };
//! ```

/// Import the bounds and runner of one bounded Cargo call.
use crate::bounded_run::{
    Bound,
    output_within,
    rerun_text,
};
/// Import the measured bound of one Cargo call of this tool.
use crate::cargo_run::CARGO_CALL_SECONDS;
/// Import the command,
/// its end,
/// its limits and its run.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
/// Import the copy failure type of the tree clone.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tree_clone_placing::CopyFileFailure;
/// Import the owned argument,
/// file types,
/// open flags and raw path bytes.
use std::ffi::OsString;
/// Import the file types and file system calls.
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// Import the I/O type and the write trait.
use std::io::{
    self,
    Write as _,
};
/// Import the raw path bytes.
use std::os::unix::ffi::OsStrExt as _;
/// Import the Unix open options trait.
use std::os::unix::fs::OpenOptionsExt as _;
/// Import the raw descriptor number.
use std::os::unix::io::AsRawFd as _;
/// Import the borrowed path type.
use std::path::Path;
/// Import the command builder.
use std::process::Command;
/// Import the spans of time of the tool bound.
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `pub(super) fn tool_limits() -> ToolLimits` is the bounds one Cargo call of the copy runs under.
/// Why:
/// The copying library passes all six bounds with its command,
/// and this runner uses the ceiling that `cargo_run` measured for one Cargo call.
pub(super) fn tool_limits() -> ToolLimits {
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
/// `pub(super) fn run_tool` is the copying library's synchronous Cargo runner,
/// started under the measured Cargo bound and capturing its output.
/// Why:
/// The library names no process runner of this program,
/// so the caller hands one in `Fill`;
/// `metadata` and `clean` run through the same bounded runner every other Cargo call uses.
pub(super) fn run_tool(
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
/// `pub(super) fn write_exclusive` creates one file exclusively and syncs its bytes.
/// Why:
/// The copying library makes its markers and lock copies with the write its caller hands in,
/// and a file at that name is never replaced.
pub(super) fn write_exclusive(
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
/// `pub(super) fn encode_path` writes a path's bytes as lowercase hexadecimal digits.
/// Why:
/// The copying library takes its lock-copy directory name from its caller's encoder
/// and builds no path bytes itself.
pub(super) fn encode_path(path: &Path) -> String {
    return crate::verify::hex(path.as_os_str().as_bytes());
}

/// What:
/// `pub(super) fn copy_file_exclusive` creates the destination exclusively and fills it with the source's bytes,
/// cloning blocks where the filesystem allows and reading bytes otherwise.
/// Why:
/// The tree clone creates its files through this function,
/// and a file written through a shared memory map is read through the page cache,
/// so the copy holds its bytes as they are now.
pub(super) fn copy_file_exclusive(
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
/// `pub(super) fn workspace_members` asks Cargo which packages of the workspace are its members.
/// Why:
/// The filling and the clean of an existing keyed folder remove exactly the workspace's own crates,
/// so a dependency the workspace uses alone keeps its compiled unit;
/// `--no-deps` resolves nothing and leaves the lock alone.
pub(super) fn workspace_members(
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

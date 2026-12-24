//! What:
//! The question whether a build of this account is running now.
//! Why:
//! A Buildah working container is mounted while its build runs,
//! and `podman rm --force` would unmount and delete it even then.
//! A leftover from an ended build can stay mounted too,
//! so a mount count alone cannot tell the two apart.
//! Any build process of this account keeps every working container,
//! and so does any process entry the scan cannot read:
//! when that cannot be known,
//! the container stays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function buildsRunning(procRoot: string, ownUid: number, deadline: Deadline): boolean  // throws when unknown
//! ```

/// Files and paths of the procfs.
use std::{
    fs,
    path::Path,
};

/// The run's deadline.
use monochromatic_old_leftover_removal::deadline::Deadline;

/// What:
/// The program names a build of this account runs as:
/// `buildah` itself (its `build`,
/// `bud`,
/// `from`,
/// `run`,
/// `mount` and other commands all hold working containers),
/// and the `podman` and `podman-remote` programs.
/// Why:
/// These are the programs whose working containers the cleanup may remove,
/// and any one of their build commands can hold such a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_PROGRAMS = ['buildah', 'podman', 'podman-remote'];
/// ```
const BUILD_PROGRAMS: [&[u8]; 3] = [b"buildah", b"podman", b"podman-remote"];

/// What:
/// The subcommands of `podman` that build an image and hold working containers:
/// `build`,
/// its Buildah aliases `bud` and `build-using-dockerfile`,
/// and `buildx` (`podman buildx build`).
/// Why:
/// A `podman ps` or `podman rm` of this cleanup is not a build,
/// while any of these can hold a working container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_SUBCOMMANDS = ['build', 'bud', 'build-using-dockerfile', 'buildx'];
/// ```
const BUILD_SUBCOMMANDS: [&[u8]; 4] = [b"build", b"bud", b"build-using-dockerfile", b"buildx"];

/// What:
/// `pub fn builds_running(proc_root: &Path, own_uid: u32, deadline: &Deadline) -> Result<bool, String>` says whether the procfs at
/// `proc_root` holds a running build process of `own_uid`.
/// Why:
/// Any answer other than `Ok(false)` keeps every working container,
/// because a build that is running or a process whose answer could not be read cannot be proved not to hold one.
/// The deadline is checked on every entry,
/// so a scan cut by the run's bound is an error and not a false "no build".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildsRunning(procRoot: string, ownUid: number, deadline: Deadline): boolean {
///   for (const entry of readdirSync(procRoot)) {
///     if (!/^[0-9]+$/.test(entry)) continue;
///     if (deadline.passed()) throw new Error('the deadline passed while scanning the processes for a running build');
///     const status = readFileSync(`${procRoot}/${entry}/status`, 'utf8');
///     const uid = Number(/^Uid:\s+(\d+)/m.exec(status)?.[1]);
///     if (uid !== ownUid) continue;
///     const cmdline = readFileSync(`${procRoot}/${entry}/cmdline`);
///     if (isBuildProcess(cmdline.split('\0').filter(Boolean))) return true;
///   }
///   return false;
/// }
/// ```
pub fn builds_running(
    proc_root: &Path,
    own_uid: u32,
    deadline: &Deadline,
) -> Result<bool, String> {
    let entries = match fs::read_dir(proc_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "{} could not be listed: {error}",
                proc_root.display()
            ));
        }
    };
    for entry in entries {
        // What: `deadline.passed()` stops the scan once the run's bound has come.
        // Why: the processes it never reached could include the build holding a working container, so a cut scan is uncertain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (deadline.passed()) throw new Error('the deadline passed while scanning the processes for a running build');
        // ```
        if deadline.passed() {
            return Err(String::from(
                "the deadline passed while scanning the processes for a running build",
            ));
        }
        let found_entry = match entry {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "{} could not be read further: {error}",
                    proc_root.display()
                ));
            }
        };
        let name = found_entry.file_name();
        // What: `to_str()` is the name as text when it is valid UTF-8, and `None` otherwise.
        // Why: only numeric process directories are processes; any other entry holds no command line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = name.toString();
        // if (!/^[0-9]+$/.test(text)) continue;
        // ```
        let Some(text) = name.to_str() else {
            continue;
        };
        if !text.bytes().all(byte_is_digit) {
            continue;
        }
        let folder = found_entry.path();
        let status_path = folder.join("status");
        // What: `fs::read_to_string` reads `/proc/<pid>/status`; `ErrorKind::NotFound` means the process ended between the listing and
        // this read.
        // Why: an ended process holds no container; any other refusal leaves its user unknown, so the scan cannot tell and keeps
        // every working container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let status: string;
        // try { status = readFileSync(statusPath, 'utf8'); } catch (error) { if (error.code === 'ENOENT') continue; throw error; }
        // ```
        let status = match fs::read_to_string(&status_path) {
            Ok(read) => read,
            Err(error) if process_ended(&error) => {
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "{} could not be read: {error}",
                    status_path.display()
                ));
            }
        };
        let Some(uid) = real_uid(&status) else {
            return Err(format!(
                "{} names no user id, so the process's account is unknown",
                status_path.display()
            ));
        };
        if uid != own_uid {
            continue;
        }
        let cmdline_path = folder.join("cmdline");
        // What: `fs::read` reads the NUL-separated program and arguments of the process.
        // Why: the basename of the program and its subcommand say whether this process is a build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let cmdline: Buffer;
        // try { cmdline = readFileSync(cmdlinePath); } catch (error) { if (error.code === 'ENOENT') continue; throw error; }
        // ```
        let cmdline = match fs::read(&cmdline_path) {
            Ok(read) => read,
            Err(error) if process_ended(&error) => {
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "{} could not be read: {error}",
                    cmdline_path.display()
                ));
            }
        };
        // What: `split(|byte| *byte == 0)` breaks the command line into its arguments at the NUL bytes the kernel writes.
        // Why: a running build must be recognised by its program and subcommand and by no other spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const arguments_ = cmdline.toString().split('\0').filter((part) => part.length > 0);
        // ```
        let mut arguments: Vec<&[u8]> = Vec::new();
        for part in cmdline.split(is_nul_byte) {
            if !part.is_empty() {
                arguments.push(part);
            }
        }
        if arguments.is_empty() {
            continue;
        }
        // What: `is_build_process(&arguments)` is whether this process is a buildah or `podman build` process.
        // Why: such a process can hold a working container that a forced removal would take from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isBuildProcess(arguments_)) return true;
        // ```
        if is_build_process(&arguments) {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
/// `pub fn process_ended(error: &std::io::Error) -> bool` says whether a failed read of a `/proc/<pid>` file means the process is
/// gone.
/// Why:
/// An ended process holds no container and no layer.
/// The open of its files answers "no such file",
/// and the read of one opened before it ended answers "no such process",
/// which a pass of 2026-12-24 met and read as unknown,
/// so that it kept 269 images.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processEnded = (error: NodeJS.ErrnoException): boolean => error.code === 'ENOENT' || error.code === 'ESRCH';
/// ```
pub fn process_ended(error: &std::io::Error) -> bool {
    return error.kind() == std::io::ErrorKind::NotFound
        || error.raw_os_error() == Some(rustix::io::Errno::SRCH.raw_os_error());
}

/// What:
/// `fn real_uid(status: &str) -> Option<u32>` is the first field of the `Uid:` line of `/proc/<pid>/status`,
/// which is the real user id of the process.
/// Why:
/// A build of another account must not keep this account's containers,
/// and a status without the line leaves the process's account unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realUid = (status: string): number | undefined => {
///   const line = status.split('\n').find((one) => one.startsWith('Uid:'));
///   return line === undefined ? undefined : Number(line.slice(4).trim().split(/\s+/)[0]);
/// };
/// ```
fn real_uid(status: &str) -> Option<u32> {
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let first = rest.split_whitespace().next()?;
            return first.parse::<u32>().ok();
        }
    }
    return None;
}

/// What:
/// `fn byte_is_digit(byte: u8) -> bool` is whether a byte is an ASCII digit.
/// Why:
/// It names the test as a function so the iterator call passes a path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byteIsDigit = (byte: number): boolean => byte >= 48 && byte <= 57;
/// ```
fn byte_is_digit(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
/// `fn is_nul_byte(byte: &u8) -> bool` is whether a byte is the NUL separator of `/proc/<pid>/cmdline`.
/// Why:
/// It names the test as a function so the split call passes a path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNulByte = (byte: number): boolean => byte === 0;
/// ```
fn is_nul_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
/// `fn is_slash_byte(byte: &u8) -> bool` is whether a byte is a slash.
/// Why:
/// It names the test as a function so the search call passes a path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlashByte = (byte: number): boolean => byte === 47;
/// ```
fn is_slash_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
/// `fn program_name(argument: &[u8]) -> &[u8]` is the part of a program path after its last slash,
/// or the whole argument when it has no slash.
/// Why:
/// `/usr/bin/podman` and `podman` are the same program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programName = (argument: Uint8Array): Uint8Array => { const at = argument.lastIndexOf(47); return at < 0 ? argument : argument.subarray(at + 1); };
/// ```
fn program_name(argument: &[u8]) -> &[u8] {
    // What: `rposition` finds the last index of the slash byte, and `Some(index)` takes the part after it.
    // Why: a program may be found by its full path, and its name is the last component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = argument.lastIndexOf(47);
    // return at < 0 ? argument : argument.slice(at + 1);
    // ```
    return match argument.iter().rposition(is_slash_byte) {
        Some(index) => &argument[index + 1..],
        None => argument,
    };
}

/// What:
/// `fn is_build_process(arguments: &[&[u8]]) -> bool` says whether these NUL-separated arguments name a running build process.
/// Why:
/// Any `buildah` process may hold a working container,
/// and a `podman` process is a build only when one of its arguments names a build subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isBuildProcess = (arguments_: Uint8Array[]): boolean => {
///   for (const [index, argument] of arguments_.entries()) {
///     const program = programName(argument);
///     if (program === 'buildah') return true;
///     if (program !== 'podman' && program !== 'podman-remote') continue;
///     if (arguments_.slice(index + 1).some((one) => ['build', 'bud', 'build-using-dockerfile', 'buildx'].includes(one))) return true;
///   }
///   return false;
/// };
/// ```
fn is_build_process(arguments: &[&[u8]]) -> bool {
    // What: every argument is checked for the program's name;
    // a script run through its interpreter has the interpreter first and the script path later.
    // Why: a stand-in or wrapper script named `podman` runs as `/bin/sh /path/podman build`, and its build must be seen too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, argument] of arguments_.entries()) { ... }
    // ```
    for (index, argument) in arguments.iter().enumerate() {
        let program: &[u8] = program_name(argument);
        if program == BUILD_PROGRAMS[0] {
            return true;
        }
        if program != BUILD_PROGRAMS[1] && program != BUILD_PROGRAMS[2] {
            continue;
        }
        for later in arguments.iter().skip(index + 1) {
            for word in &BUILD_SUBCOMMANDS {
                if *later == *word {
                    return true;
                }
            }
        }
    }
    return false;
}

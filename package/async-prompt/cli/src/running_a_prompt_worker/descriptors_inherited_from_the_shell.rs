//! What:
//! Handles the descriptors `start` inherits from the shell:
//! removes the hook-created named-pipe paths and marks every other inherited descriptor close-on-exec.
//! Why:
//! A shell that passes a liveness or result pipe must not leave its other writing ends in the worker,
//! or the pipe would never close,
//! and the hook's named pipes must not stay in the runtime folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function removeHookPipePath(pipeFd: number, namePrefix: string): void;
//! function openResultPipe(resultPipeFd: number | undefined): File | undefined | Error;
//! function markOtherDescriptorsCloseOnExec(keepFd: number, keepResultFd: number | undefined): void;
//! ```

/// Import the file type,
/// its option builder and the folder lister.
/// What:
/// `File` is an opened file or pipe end;
/// `OpenOptions` opens the result pipe write-only without truncating it;
/// `read_dir` lists this process's `/proc/self/fd` entries so other inherited descriptors can be closed on exec.
/// Why:
/// The worker needs a write-only result notification descriptor,
/// and must not inherit the shell's writing end of the liveness pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readdirSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs::{
    File,
    OpenOptions,
    read_dir,
};

/// Import the borrowed descriptor wrapper.
/// What:
/// `BorrowedFd` lends an existing descriptor number to a call without closing it,
/// while its sibling `OwnedFd` closes the descriptor when dropped.
/// Why:
/// `fcntl_setfd` takes a descriptor value rather than a raw number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node descriptors are plain numbers.
/// ```
#[cfg(unix)]
use std::os::fd::BorrowedFd;

/// Import the rustix descriptor flags.
/// What:
/// `FdFlags::CLOEXEC` is the close-on-exec flag.
/// Why:
/// Every other inherited descriptor is marked close-on-exec so the worker keeps only its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node sets CLOEXEC on descriptors it opens itself.
/// ```
#[cfg(unix)]
use rustix::io::FdFlags;

/// Import the rustix descriptor-flag setter.
/// What:
/// `fcntl_setfd` sets or clears the per-descriptor flags of one open descriptor.
/// Why:
/// It sets close-on-exec on every inherited descriptor the worker does not keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call; Node tracks descriptors internally.
/// ```
#[cfg(unix)]
use rustix::io::fcntl_setfd;

/// What:
/// Removes one hook-created named pipe path once `start` has opened it.
/// `pipe_fd` is the inherited descriptor number whose link target is looked up;
/// `name_prefix` is the file-name prefix the hook gave that pipe.
/// Why:
/// The hook creates named pipes without starting background processes so `$!`
/// stays unchanged,
/// and the paths must not stay in the runtime folder after the
/// worker holds the pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeHookPipePath(pipeFd: number, namePrefix: string): void {
///   try {
///     const target = fs.readlinkSync(`/proc/self/fd/${pipeFd}`);
///     if (path.basename(target).startsWith(namePrefix)) fs.unlinkSync(target);
///   } catch {}
/// }
/// ```
#[cfg(unix)]
pub(super) fn remove_hook_pipe_path(
    pipe_fd: i32,
    name_prefix: &str,
) {
    // What:
    // `format!` builds the `/proc/self/fd` link path for the inherited descriptor number.
    // Why:
    // Reading that link names the named pipe path the hook created, when there is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkPath = `/proc/self/fd/${pipeFd}`;
    // ```
    let link_path: String = format!("/proc/self/fd/{pipe_fd}");
    // What:
    // `std::fs::read_link` answers the link's target path or an error for an anonymous pipe.
    // `let Ok(target) = ... else { return; }` leaves this function when no path is named.
    // Why:
    // Anonymous pipes have a `pipe:[...]` target and no file to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let target;
    // try { target = fs.readlinkSync(linkPath); } catch { return; }
    // ```
    let Ok(target) = std::fs::read_link(&link_path) else {
        return;
    };
    // What:
    // `.file_name()` gives the target's last path piece and `.and_then(...)` lends it as text;
    // `let Some(name) = ... else { return; }` leaves when no text name exists.
    // Why:
    // Only a path whose file name starts with the hook's prefix is this hook's named pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = path.basename(target);
    // ```
    let Some(name) = target.file_name().and_then(|name| return name.to_str()) else {
        return;
    };
    // What:
    // `starts_with` checks the hook's chosen file-name prefix.
    // Why:
    // An unrelated path passed by another caller must not be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!name.startsWith('async-prompt-liveness-')) return;
    // ```
    if !name.starts_with(name_prefix) {
        return;
    }
    // What:
    // `std::fs::remove_file(&target)` deletes the named pipe path;
    // `let _remove_result` ignores a failure because the open descriptor still works.
    // Why:
    // The shell already holds the pipe open, so a removal failure does not stop the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { fs.unlinkSync(target); } catch {}
    // ```
    let _remove_result: Result<(), std::io::Error> = std::fs::remove_file(&target);
}

/// What:
/// Opens the optional result notification pipe write-only and removes its hook-created path.
/// `result_pipe_fd` is the inherited descriptor number or `None` when the shell gave none.
/// `Result<Option<File>, String>` is the opened pipe or `None`,
/// and one error message;
/// its sibling `Option<File>` could not say why opening failed.
/// Why:
/// The worker writes result notifications to its own write-only descriptor,
/// while the shell keeps its descriptor open to the same pipe for `zle -F`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openResultPipe(resultPipeFd: number | undefined): File | undefined | Error {
///   if (resultPipeFd === undefined) return undefined;
///   const file = openSync(`/proc/self/fd/${resultPipeFd}`, 'w');
///   removeHookPipePath(resultPipeFd, 'async-prompt-results-');
///   return file;
/// }
/// ```
#[cfg(unix)]
pub(super) fn open_result_pipe(result_pipe_fd: Option<i32>) -> Result<Option<File>, String> {
    // What:
    // `let Some(fd) = result_pipe_fd else { ... }` takes the descriptor number or returns `Ok(None)`.
    // Why:
    // Shells that redraw without a result pipe pass no descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (resultPipeFd === undefined) return undefined;
    // ```
    let Some(fd) = result_pipe_fd else {
        // `Ok(None)` constructs the success variant with no pipe.
        return Ok(None);
    };
    // `format!` builds the `/proc/self/fd` path of the inherited descriptor number.
    let source_path: String = format!("/proc/self/fd/{fd}");
    // What:
    // `OpenOptions::new().write(true).open(&source_path)` opens a write-only duplicate on the same pipe.
    // `.map_err(|error| ...)` turns its failure into this function's message and `?` returns it early.
    // Why:
    // The worker gets a writing end of the result pipe and never truncates it like `File::create` would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(sourcePath, 'w');
    // ```
    let file: File = OpenOptions::new()
        .write(true)
        .open(&source_path)
        .map_err(|error| {
            return format!("cannot open the result pipe descriptor {fd}: {error}");
        })?;
    // `Ok(Some(file))` wraps the opened pipe as the present answer.
    return Ok(Some(file));
}

/// What:
/// Marks every open descriptor of this process except standard input,
/// output,
/// error,
/// `keep_fd` and `keep_result_fd` close-on-exec.
/// Why:
/// A shell passing a liveness pipe may also hold its writing end open in another descriptor;
/// the worker must not inherit that writing end or the pipe would never close,
/// and it must inherit its liveness and result notification descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markOtherDescriptorsCloseOnExec(keepFd: number, keepResultFd: number | undefined): void {
///   for (const fd of listOpenDescriptors()) {
///     if (fd > 2 && fd !== keepFd && fd !== keepResultFd) setCloseOnExec(fd);
///   }
/// }
/// ```
#[cfg(unix)]
pub(super) fn mark_other_descriptors_close_on_exec(
    keep_fd: i32,
    keep_result_fd: Option<i32>,
) {
    // What:
    // `read_dir("/proc/self/fd")` lists this process's open descriptor entries and returns a `Result`.
    // `let Ok(entries) = ... else { return; }` returns without marking when the listing fails.
    // Why:
    // The owned-pipe check needs the descriptors inherited from the shell, which `/proc/self/fd` names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries;
    // try { entries = readdirSync('/proc/self/fd'); } catch { return; }
    // ```
    let Ok(entries) = read_dir("/proc/self/fd") else {
        return;
    };
    // What:
    // `for entry_result in entries` yields each entry as a `Result<DirEntry, io::Error>`.
    // Why:
    // One descriptor number is marked at a time while the listing's own directory descriptor is skipped by number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for entry_result in entries {
        // What:
        // `let Ok(entry) = entry_result else { continue; }` skips an entry that could not be read.
        // Why:
        // An unreadable entry cannot be marked and must not stop the other descriptors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entryResult;
        // if (entry === undefined) continue;
        // ```
        let Ok(entry) = entry_result else {
            continue;
        };
        // What:
        // `.file_name()` returns an owned `OsString`; `.to_str()` borrows it as text and `let Some(name) = ... else { continue; }` skips a non-text name.
        // Why:
        // Descriptor names in `/proc/self/fd` are ASCII numbers, and another process's odd name needs no handling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // if (name === undefined) continue;
        // ```
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        // What:
        // `name.parse::<i32>()` reads the descriptor number; `let Ok(fd) = ... else { continue; }` skips a name that is not a number.
        // `i32` is the type `as_raw_fd` and `BorrowedFd` use; its siblings `u32` and `usize` would need conversions.
        // Why:
        // The descriptor is compared with the keep number and passed to the flag call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fd = Number(name);
        // if (!Number.isInteger(fd)) continue;
        // ```
        let Ok(fd) = name.parse::<i32>() else {
            continue;
        };
        // What:
        // `if fd <= 2 || fd == keep_fd` checks whether this is a standard stream or the descriptor the worker keeps.
        // `continue` leaves its flags unchanged.
        // Why:
        // Standard streams are set to `/dev/null` by the command's own stream selection,
        // and the liveness descriptor must reach the worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fd <= 2 || fd === keepFd) continue;
        // ```
        if fd <= 2 || fd == keep_fd || Some(fd) == keep_result_fd {
            continue;
        }
        // What:
        // `unsafe { BorrowedFd::borrow_raw(fd) }` lends the raw descriptor number without closing it.
        // The `unsafe` is required because the number must name an open descriptor;
        // it came from this process's own `/proc/self/fd` listing just read, and this program has one thread here.
        // Why:
        // `fcntl_setfd` takes a descriptor value rather than a raw number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const descriptor = fd;
        // ```
        let descriptor: BorrowedFd<'_> = unsafe { BorrowedFd::borrow_raw(fd) };
        // What:
        // `fcntl_setfd(descriptor, FdFlags::CLOEXEC)` sets the close-on-exec flag on that descriptor.
        // `let _ = ...` ignores a failure for an entry that closed while the listing ran.
        // Why:
        // Every descriptor except the worker's liveness one closes when the worker program starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setCloseOnExec(fd);
        // ```
        let _set_result: Result<(), rustix::io::Errno> = fcntl_setfd(descriptor, FdFlags::CLOEXEC);
    }
}

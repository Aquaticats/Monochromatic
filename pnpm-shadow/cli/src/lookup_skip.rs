//! What:
//! Why the `PATH` lookup passed a candidate over,
//! and the words the shadow prints for each entry it passed over.
//! Why:
//! Issue 6754:
//! a dangling link,
//! a folder and a file with no execute bit,
//! each named `pnpm`,
//! all made the lookup answer nothing,
//! and the one line the person read named neither the entry nor the reason,
//! so there was nothing to remove or repair.
//! The reason is decided here and the words live here,
//! so the lookup can stay one loop of decisions and the line can be read by a test.
//! Issue 6752:
//! the lookup accepted a file named `pnpm` whose only execute bit is for a class of user the account is not in,
//! its start failed with `Permission denied`,
//! and the working `pnpm` behind it on `PATH` never ran.
//! So the execute question here is the system's own "may this account execute it",
//! never "is any execute bit set".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lookup-skip.ts
//! export type SkipReason = { kind: 'dangling-link' } | { kind: 'folder' } | ...;
//! export type PassedOver = { path: string; reason: SkipReason };
//! export function judge(path: string): 'runnable' | SkipReason { ... }
//! export function passedOverText(entries: PassedOver[], name: string): string { ... }
//! ```

/// What:
/// `use std::ffi::CString;` imports the owned C text type (siblings:
/// `String`,
/// which carries no terminator,
/// and `&str`,
/// the borrowed kind).
/// Why:
/// The system's own "may this account execute it" call reads a NUL-terminated buffer and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `Buffer` plays this part, with the terminating zero written by hand.
/// ```
use std::ffi::CString;

/// Imports the file-system module,
/// which describes a candidate and reads its mode.
use std::fs;

/// What:
/// `use std::io;` imports the input/output module,
/// whose `ErrorKind` names a family of failures and whose `Error` carries the system's own sentence.
/// Why:
/// A candidate the system will not describe is one of the reasons,
/// and the person reading the line needs the system's answer
/// (`Too many levels of symbolic links`,
/// `Permission denied`) rather than a word of ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws an Error whose `code` ('ELOOP', 'EACCES') plays the part of ErrorKind.
/// ```
use std::io;

/// What:
/// `use std::os::unix::ffi::OsStrExt;` imports a trait (a named bundle of methods,
/// like a TS interface) that lends a path's exact bytes with `.as_bytes()`.
/// Why:
/// A path may carry bytes that are not valid UTF-8,
/// and the system's own call takes the bytes as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: every Node path is text, and `Buffer.from(path)` encodes it.
/// ```
use std::os::unix::ffi::OsStrExt;

/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports a trait (a named bundle of methods,
/// like a TS interface) that makes `.mode()` available on a file's permissions.
/// Why:
/// The execute bits live in the Unix mode number,
/// and a file without them cannot be run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node, `stats.mode` is always available; no import is needed.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const EXECUTE_BITS: u32 = 0o111;` is an unsigned 32-bit integer (siblings:
/// `i32`,
/// `u64`) written in base 8 by the `0o` prefix:
/// the owner,
/// group and other execute bits.
/// Why:
/// A file is runnable when any of those bits is set,
/// and `u32` because `.mode()` returns that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// `pub enum SkipReason` is a type whose value is exactly one of the listed cases,
/// each naming one reason the lookup passed a candidate over.
/// Why:
/// Every reason needs its own sentence in the line,
/// and an enumeration makes the compiler refuse a reason nobody wrote words for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SkipReason =
///   | { kind: 'empty-entry' }
///   | { kind: 'dangling-link' }
///   | { kind: 'folder' }
///   | { kind: 'no-execute-bit' }
///   | { kind: 'not-executable-by-this-account' }
///   | { kind: 'not-a-regular-file' }
///   | { kind: 'undescribed'; errorKind: string; systemText: string }
///   | { kind: 'is-this-shadow' }
///   | { kind: 'passed-over-by-an-earlier-start' }
///   | { kind: 'shadow'; identity: string };
/// ```
pub enum SkipReason {
    /// The `PATH` entry held no bytes at all.
    EmptyEntry,
    /// A symbolic link that leads to no file.
    DanglingLink,
    /// A folder,
    /// or a link that leads to one.
    Folder,
    /// A file whose mode has no execute bit at all.
    NoExecuteBit,
    /// A file whose mode sets an execute bit for a class of user this account is not in,
    /// so this account may not run it.
    NotExecutableByThisAccount,
    /// A socket,
    /// a pipe or a device:
    /// something no shell would run as a program.
    NotARegularFile,
    /// The system would not describe the candidate,
    /// so no test of it could be made.
    Undescribed {
        /// The family of failure the system reported.
        kind: io::ErrorKind,
        /// The system's own sentence about the failure.
        system_text: String,
    },
    /// The candidate resolves to this shadow's own program,
    /// which stands on `PATH` on purpose.
    IsThisShadow,
    /// An earlier start of this shadow in the same chain already picked this candidate,
    /// and that start came back to the shadow.
    PassedOverByAnEarlierStart,
    /// A file that carries a shadow's identity text:
    /// running it would run a shadow.
    Shadow {
        /// The identity text the file carries,
        /// which names the shadow and its version.
        identity: String,
    },
}

/// What:
/// `pub struct PassedOver` is one entry the lookup passed over:
/// the path the line names,
/// and the reason it was passed over.
/// Why:
/// The reason alone does not say which entry needs removing or repairing,
/// and the path alone does not say what is wrong with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassedOver = { path: string; reason: SkipReason };
/// ```
pub struct PassedOver {
    /// What:
    /// `path: PathBuf` is the entry as the line names it:
    /// the `PATH` entry itself when it held no bytes,
    /// and the candidate `entry/pnpm` when an entry named one.
    /// Why:
    /// The empty entry has no `pnpm` inside it to name,
    /// and every other entry is named by the file the lookup looked at,
    /// which is what a person has to remove.
    /// `PathBuf` and not `&Path` because the entry outlives the loop that read the `PATH` value
    /// (the borrowed sibling is `&Path`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: PathBuf,
    /// The reason this entry was passed over.
    pub reason: SkipReason,
}

/// What:
/// `pub enum Judgement` is what the file system says about one candidate:
/// either the system would run it,
/// or it is passed over for the reason it carries.
/// Why:
/// One look at the candidate decides everything the mode and the file kind can decide,
/// and the lookup then only has to act on the two cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Judgement = { kind: 'runnable' } | { kind: 'nothing-there' } | { kind: 'passed-over'; reason: SkipReason };
/// ```
pub enum Judgement {
    /// The candidate is a file this account may execute,
    /// so a shell would try to run it.
    Runnable,
    /// Nothing stands at the path,
    /// so the entry names no `pnpm` and the line says nothing about it.
    NothingStandsThere,
    /// The candidate is passed over,
    /// and this is why.
    PassedOver {
        /// The reason this candidate is passed over;
        /// the line is built from it.
        reason: SkipReason,
    },
}

/// What:
/// `fn this_account_may_execute(path: &Path) -> bool` asks the system whether this process's effective account may
/// execute the file at `path`,
/// and answers `true` or `false`.
/// Why:
/// The kernel decides that right from the whole of the file's state:
/// the owner's bits when the account owns the file,
/// the group's when the account is in the file's group,
/// otherwise other users',
/// and whether the file system the file stands on records execution at all.
/// No reading of the mode number alone gives the same answer:
/// mode `0010` sets an execute bit for the file's group,
/// so "any execute bit is set" says yes where the kernel says no to the account that owns the file (issue 6752).
/// It never starts the candidate:
/// it asks about the file,
/// so the lookup cannot run a program it is still deciding about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisAccountMayExecute(path: string): boolean {
///   try { accessSync(path, fs.constants.X_OK); return true; } catch { return false; }
/// }
/// ```
fn this_account_may_execute(path: &Path) -> bool {
    // What:     `path.as_os_str().as_bytes()` lends the path's exact bytes, and `CString::new(...)` copies them into an
    // owned buffer with a NUL byte appended; it answers `Result`, `Ok(buffer)` or `Err` when the bytes already hold a
    // NUL, which no file name can.
    // Why:      The C function below reads a NUL-terminated buffer and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nulTerminated = Buffer.concat([Buffer.from(path), Buffer.from([0])]);
    // ```
    let nul_terminated: Result<CString, std::ffi::NulError> =
        CString::new(path.as_os_str().as_bytes());
    // What:     `match ... { Ok(text) => text, Err(_) => return false }` takes the buffer out of the `Result`, and
    // leaves the function with `false` in the failure case; `Err(_)` throws the error value away unread.
    // Why:      A path that cannot be handed to the system's call is a file this account cannot be shown to execute,
    // and the search goes on to the next entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nulTerminated === undefined) return false;
    // ```
    let call_path: CString = match nul_terminated {
        Ok(text) => text,
        Err(_) => return false,
    };
    // What:     `unsafe { ... }` is a block where the compiler stops checking memory safety, because it cannot see the
    // inside of a C function; `libc::euidaccess(call_path.as_ptr(), libc::X_OK)` asks the C library's `euidaccess`,
    // which is the system's `faccessat` with `X_OK` and its "use the effective account" flag, and answers `0` when the
    // account may execute the file and `-1` when it may not.
    // Why:      This is the system's own answer to the question the kernel asks when it starts a program,
    // so a set-user-identifier file, an access-control list or a file system that records no permissions is answered
    // the way a shell would be answered.
    // Gotcha:   `unsafe` does not mean the call is dangerous here; it means the compiler cannot prove it safe.
    // SAFETY:   the pointer is a NUL-terminated buffer this function owns for the call's length, and the mode is a
    // constant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer: number = nativeEuidAccess(callPath, fs.constants.X_OK);
    // ```
    let answer: i32 = unsafe { libc::euidaccess(call_path.as_ptr(), libc::X_OK) };
    // What:     `answer == 0` is the tail expression of this function, so it is the answer: the system answers `0` for
    // "may execute" and `-1` for every refusal.
    // Why:      Hand the yes-or-no form of the system's answer to the lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer === 0;
    // ```
    return answer == 0;
}

/// What:
/// `pub fn judge(path: &Path) -> Judgement` asks the file system about one candidate and answers whether this account
/// could run a program that stands there,
/// or why it could not.
/// Why:
/// The lookup followed `path.is_file()` and then the execute bits,
/// and that answer is what this function keeps.
/// Two questions follow:
/// whether the mode sets an execute bit at all,
/// which is the missing bit a person repairs with `chmod`,
/// and whether the account asking may use an execute bit that is set,
/// which is what a shell tests and what the kernel decides when it starts a program (issue 6752).
/// It follows a symbolic link,
/// as the crate always did,
/// so a link that leads to a folder is a folder and a link that leads nowhere is seen to lead nowhere.
/// A path where nothing at all stands is no entry named after the tool,
/// so it answers [`Judgement::NothingStandsThere`] instead of filling the line with `No such file or directory`:
/// the caller records nothing for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judge(path: string): Judgement {
///   const described = statSync(path, { throwIfNoEntry: false });
///   if (described === undefined) return { kind: 'nothing-there' };
///   if (!described.isFile()) return { kind: 'passed-over', reason: { kind: 'folder' } };
///   if ((described.mode & EXECUTE_BITS) === 0) return { kind: 'passed-over', reason: { kind: 'no-execute-bit' } };
///   if (!thisAccountMayExecute(path)) return { kind: 'passed-over', reason: { kind: 'not-executable-by-this-account' } };
///   return { kind: 'runnable' };
/// }
/// ```
pub fn judge(path: &Path) -> Judgement {
    // What:     `fs::metadata(path)` asks the system to describe the path, following every symbolic link on the way,
    // and answers `Result`: `Ok(metadata)` with the description, or `Err(error)` with the system's answer.
    // Why:      The description is the whole question: whether a file stands there and which execute bits it has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let described: Stats;
    // try { described = fs.statSync(path); } catch (error) { /* the error cases below */ }
    // ```
    let described: Result<fs::Metadata, io::Error> = fs::metadata(path);
    let metadata: fs::Metadata = match described {
        // What:     `Ok(metadata)` is the `Result` case that carries the description.
        // Why:      The two questions below are asked of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // the success branch
        // ```
        Ok(metadata) => metadata,
        // What:     `Err(error)` is the `Result` case that carries the system's answer, and the tail of this arm asks
        // whether anything stands at the path at all.
        // Why:      A path with nothing at it is no entry named after the tool, and every other failure is a reason
        // the line has to name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // the failure branch, returning absent or a passed-over reason
        // ```
        Err(error) => return judge_undescribed(path, &error),
    };
    // What:     `metadata.is_file()` answers whether the description is a regular file (not a folder, a socket, a pipe
    // or a device).
    // Why:      No shell runs anything but a regular file as a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isFile()) return { kind: 'passed-over', reason: { kind: 'folder' } };
    // ```
    if !metadata.is_file() {
        // What:     `metadata.file_type().is_dir()` tells a folder from everything else that is no regular file.
        // Why:      A person repairs a folder and a socket differently: one is renamed or removed, the other removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reason = metadata.isDirectory() ? { kind: 'folder' } : { kind: 'not-a-regular-file' };
        // return { kind: 'passed-over', reason };
        // ```
        let reason: SkipReason = if metadata.file_type().is_dir() {
            // What:     `SkipReason::Folder` is the case for a folder, or a link that leads to one.
            // Why:      The line tells the person to remove or rename it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { kind: 'folder' }
            // ```
            SkipReason::Folder
        } else {
            // What:     `SkipReason::NotARegularFile` is the case for a socket, a pipe or a device.
            // Why:      The line says what stands there, so the person knows the entry is not a program at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { kind: 'not-a-regular-file' }
            // ```
            SkipReason::NotARegularFile
        };
        // What:     `Judgement::PassedOver { reason }` wraps a reason in the "passed over" case, and the missing `;` makes
        // it this arm's value (an implicit return).
        // Why:      Hand the reason to the lookup, which records the entry and goes on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'passed-over', reason };
        // ```
        return Judgement::PassedOver {
            reason,
        };
    }
    // What:     `metadata.permissions().mode()` reads the file's mode number, and `& EXECUTE_BITS` keeps only the three
    // execute bits; `== 0` asks whether none of them is set.
    // Why:      A file with no execute bit at all is a program no user may run, and `chmod` is the repair,
    // which is the third state of issue 6754.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((metadata.mode & EXECUTE_BITS) === 0) return { kind: 'passed-over', reason: { kind: 'no-execute-bit' } };
    // ```
    if (metadata.permissions().mode() & EXECUTE_BITS) == 0 {
        // What:     `Judgement::PassedOver { reason: SkipReason::NoExecuteBit }` is this arm's answer: the mode sets no
        // execute bit, so the reason is the missing bit.
        // Why:      The line can then name the file and say `chmod +x` repairs it,
        // which is true of a file whose mode sets no execute bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'passed-over', reason: { kind: 'no-execute-bit' } };
        // ```
        return Judgement::PassedOver {
            reason: SkipReason::NoExecuteBit,
        };
    }
    // What:     `this_account_may_execute(path)` asks the system whether this account may use the file's execute bit,
    // and `!` inverts the answer.
    // Why:      One execute bit is set, but a mode names three classes of user and the kernel reads only the one this
    // account belongs to; a file of mode `0010` that this account owns is the state issue 6752 was filed about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!thisAccountMayExecute(path)) return { kind: 'passed-over', reason: { kind: 'not-executable-by-this-account' } };
    // ```
    if !this_account_may_execute(path) {
        // What:     `Judgement::PassedOver { reason: SkipReason::NotExecutableByThisAccount }` is this arm's answer: the
        // mode names an execute bit, and this account may not use it.
        // Why:      The line has to say that the bit is there and the account may not use it,
        // because the repair is not the `chmod +x` that a missing bit needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'passed-over', reason: { kind: 'not-executable-by-this-account' } };
        // ```
        return Judgement::PassedOver {
            reason: SkipReason::NotExecutableByThisAccount,
        };
    }
    // What:     `Judgement::Runnable` is the tail expression of this function: the file is a regular file, its mode sets
    // an execute bit, and this account may use one.
    // Why:      The lookup goes on to the checks only a file's bytes can answer, and a shell would try to run it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'runnable' };
    // ```
    return Judgement::Runnable;
}

/// What:
/// `fn judge_undescribed(path: &Path, error: &io::Error) -> Judgement` decides what the system's refusal means:
/// nothing stands at the path,
/// a link stands there that leads to no file,
/// or something stands there the system will not describe.
/// Why:
/// The three states are one `Result` on the surface,
/// and they are three different things to a person:
/// the first is no entry to report,
/// the second is the dangling link an upgrade leaves behind,
/// and the third needs the system's own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeUndescribed(path: string, error: Error): Judgement { ... }
/// ```
fn judge_undescribed(
    path: &Path,
    error: &io::Error,
) -> Judgement {
    // What:     `error.kind()` answers which family of failure this is; `io::ErrorKind::NotFound` is the family that
    // says the system found nothing at the path.
    // Why:      `NotFound` is the only family that needs a second look: a path with no link and a link that leads
    // nowhere both answer it, and only the second is reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notFound: boolean = error.kind === 'not-found';
    // ```
    let not_found: bool = error.kind() == io::ErrorKind::NotFound;
    if !not_found {
        // What:     `SkipReason::Undescribed` carries the family and the system's sentence, so nothing is guessed.
        // Why:      A link that leads to itself, a folder that denies the way and a name that is not a folder under a
        // folder that is not there are all different, and the system's own words tell them apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'passed-over', reason: { kind: 'undescribed', errorKind: error.kind, systemText: error.message } };
        // ```
        return Judgement::PassedOver {
            reason: SkipReason::Undescribed {
                kind: error.kind(),
                system_text: error.to_string(),
            },
        };
    }
    // What:     `fs::symlink_metadata(path)` describes the path itself rather than what it leads to, and answers
    // `Result`; `.is_ok()` turns it into "is there something at this path at all".
    // Why:      A dangling link is a link the system cannot follow but can see, so this answers yes where the
    // description above answered nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thereIsSomething: boolean = lstatSync(path, { throwIfNoEntry: false }) !== undefined;
    // ```
    let something_is_there: bool = fs::symlink_metadata(path).is_ok();
    if !something_is_there {
        // What:     `Judgement::NothingStandsThere` is the case for a path with nothing at it, link or file.
        // Why:      The entry names no `pnpm`, so the lookup records nothing and the line stays quiet about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'nothing-there' };
        // ```
        return Judgement::NothingStandsThere;
    }
    // What:     `SkipReason::DanglingLink` is the tail expression: a link that stands at the path and leads to no file.
    // Why:      It is the state an upgrade in progress leaves behind, and the one the issue names first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'passed-over', reason: { kind: 'dangling-link' } };
    // ```
    return Judgement::PassedOver {
        reason: SkipReason::DanglingLink,
    };
}

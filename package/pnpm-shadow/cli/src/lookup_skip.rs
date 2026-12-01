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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lookup-skip.ts
//! export type SkipReason = { kind: 'dangling-link' } | { kind: 'folder' } | ...;
//! export type PassedOver = { path: string; reason: SkipReason };
//! export function judge(path: string): 'runnable' | SkipReason { ... }
//! export function passedOverText(entries: PassedOver[], name: string): string { ... }
//! ```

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
    /// A file whose mode has no execute bit.
    NoExecuteBit,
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
    /// The candidate is a file with an execute bit,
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
/// `pub fn judge(path: &Path) -> Judgement` asks the file system about one candidate and answers whether a program
/// could stand there,
/// or why nothing could.
/// Why:
/// The lookup followed `path.is_file()` and then the execute bits,
/// and that answer is what this function keeps.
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
    // execute bits; `!= 0` asks whether any of them is set.
    // Why:      A file without an execute bit is a program the system will not run, which is the third state of
    // issue 6754.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((metadata.mode & EXECUTE_BITS) !== 0) return { kind: 'runnable' };
    // ```
    if (metadata.permissions().mode() & EXECUTE_BITS) != 0 {
        // What:     `Judgement::Runnable` is the case that says a program could stand here.
        // Why:      The lookup goes on to the checks only a file's bytes can answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'runnable' };
        // ```
        return Judgement::Runnable;
    }
    // What:     `Judgement::PassedOver(SkipReason::NoExecuteBit)` is the tail expression of this function: a file with
    // no execute bit is passed over, and the reason is the missing bit.
    // Why:      The line can then name the file and say `chmod +x` repairs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'passed-over', reason: { kind: 'no-execute-bit' } };
    // ```
    return Judgement::PassedOver {
        reason: SkipReason::NoExecuteBit,
    };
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

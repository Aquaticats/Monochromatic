//! What:
//! The paths inside the store that a process's command line names.
//! Why:
//! A process that hides its program,
//! working folder,
//! open files and mappings still answers its command line,
//! and a command line that names a path inside a copy is readable evidence that the process uses that copy.
//! Only a word that itself names a path,
//! or the value after the first `=` of one,
//! is compared with the store's two spellings:
//! a path the kernel resolved and the path this account spells are both what a person's command line carries.
//! A command line this run cannot read names nothing,
//! so it keeps nothing by itself.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-command-line-a-process-names.ts
//! export function thePathsACommandLineNames(commandLine: Buffer, store: TheStoreThePathIsIn): string[];
//! ```

/// Imports the borrowed OS string a path is built from,
/// and the bytes of a Unix OS string.
/// Why:
/// A command line is a sequence of NUL-terminated byte strings,
/// which are OS strings before they are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::ffi::OsStr;
/// Imports `fs` from `std`,
/// whose one call reads a process's command line.
use std::fs;
/// Imports the byte view of a Unix OS string,
/// which turns each NUL-separated word into a path without a text copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer bytes are passed to path functions directly.
/// ```
use std::os::unix::ffi::OsStrExt;
/// Imports the borrowed path the read names and the owned paths it answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports the store in its two spellings,
/// which is what a word of a command line is compared against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheStoreThePathIsIn } from './the-store-the-path-is-in.ts';
/// ```
use super::the_store_the_path_is_in::TheStoreThePathIsIn;

/// What:
/// The paths inside the store that the command line of the process at `process` names.
/// Why:
/// The command line is one of the readable records of a process whose other records may be hidden,
/// and a word naming a path in a copy is evidence the process uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsTheCommandLineNames(process: string, store: TheStoreThePathIsIn): string[] {
///   let bytes = Buffer.alloc(0);
///   try { bytes = readFileSync(join(process, 'cmdline')); } catch { return []; }
///   return thePathsACommandLineNames(bytes, store);
/// }
/// ```
pub(super) fn the_paths_the_command_line_names(
    process: &Path,
    store: &TheStoreThePathIsIn,
) -> Vec<PathBuf> {
    // What: the command line's bytes, or nothing when this run cannot read it.
    // Why: a command line nobody can read names no path, so it keeps no copy.
    let bytes: Vec<u8> = match fs::read(process.join("cmdline")) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    return the_paths_a_command_line_names(&bytes, store);
}

/// What:
/// The paths inside the store that one command line's bytes name.
/// Why:
/// The kernel writes the arguments as a sequence of byte strings separated by NUL bytes,
/// and each argument is either a path itself or an option whose value after `=` is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsACommandLineNames(bytes: Buffer, store: TheStoreThePathIsIn): string[] {
///   const paths: string[] = [];
///   for (const word of bytes.toString('utf8').split('\0')) {
///     for (const candidate of [word, word.slice(word.indexOf('=') + 1)]) {
///       const path = asPathInThisStore(candidate, store);
///       if (path !== undefined) paths.push(path);
///     }
///   }
///   return paths;
/// }
/// ```
pub(super) fn the_paths_a_command_line_names(
    bytes: &[u8],
    store: &TheStoreThePathIsIn,
) -> Vec<PathBuf> {
    // What: the paths inside the store that the words seen so far name.
    // Why: every word of the command line is evidence, not only the program's own name.
    let mut paths: Vec<PathBuf> = Vec::new();
    for word in bytes.split(is_the_word_separator) {
        // What: a trailing empty word after the last NUL names no path.
        // Why: the kernel ends every command line with a NUL byte.
        if word.is_empty() {
            continue;
        }
        if let Some(path) = a_path_in_this_store_from_bytes(word, store) {
            paths.push(path);
        }
        // What: the value after the first `=` of an option word, when the word has one.
        // Why: a program is often invoked as `--config=/path` or `--root=/path`,
        //  and the path is the part after `=` rather than the whole word.
        if let Some(equals) = word.iter().position(is_the_option_value_separator) {
            let value: &[u8] = &word[equals + 1..];
            if let Some(path) = a_path_in_this_store_from_bytes(value, store) {
                paths.push(path);
            }
        }
    }
    return paths;
}

/// What:
/// Whether `byte` is the NUL that separates two command-line words.
/// Why:
/// The kernel writes arguments separated by NUL bytes,
/// and a named predicate keeps the split free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTheWordSeparator(byte: number): boolean { return byte === 0; }
/// ```
fn is_the_word_separator(byte: &u8) -> bool {
    return *byte == b'\0';
}

/// What:
/// Whether `byte` is the `=` after an option name.
/// Why:
/// An option such as `--root=/path` carries a path after its first `=`,
/// and a named predicate keeps the position search free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTheOptionValueSeparator(byte: number): boolean { return byte === 0x3d; }
/// ```
fn is_the_option_value_separator(byte: &u8) -> bool {
    return *byte == b'=';
}

/// What:
/// One command-line word as a path inside the store,
/// in the spelling this account uses,
/// or nothing when it names no path in the store.
/// Why:
/// The deletion sites name version directories in the account's spelling,
/// so a path in the kernel's spelling is translated before it is answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPathInThisStoreFromBytes(word: Uint8Array, store: TheStoreThePathIsIn): string | undefined {
///   const path = fromBytes(word);
///   if (path.startsWith(store.asTheKernelReportsIt)) return store.aPathOfThisStore(path);
///   if (path.startsWith(store.asTheAccountSpellsIt)) return path;
///   return undefined;
/// }
/// ```
fn a_path_in_this_store_from_bytes(
    word: &[u8],
    store: &TheStoreThePathIsIn,
) -> Option<PathBuf> {
    // What: the command-line word as a path, without copying its bytes into text first.
    // Why: a path is bytes on Unix, and converting through text could alter a name this run could compare.
    let path: &Path = Path::new(OsStr::from_bytes(word));
    if path.starts_with(&store.as_the_kernel_reports_it) {
        return store.a_path_of_this_store(path);
    }
    if path.starts_with(&store.as_the_account_spells_it) {
        return Some(path.to_path_buf());
    }
    return None;
}

//! What:
//! Finds the state folder and the one file that belongs to a folder.
//! Why:
//! A folder is named by its canonical path,
//! so two paths that reach the same folder through a link find one file,
//! and the path itself is never written into the file's name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_what_a_folder_needed/where_the_state_of_a_folder_lives.ts
//! function stateDirectory(): string | undefined;
//! function stateFileFor(folder: string, stateDirectory: string): string | undefined;
//! ```

/// Import the environment variables.
/// What:
/// `env` is the part of the standard library that reads how this program was started:
/// its variables and its arguments.
/// A variable that is not set comes back as `None` instead of an empty text.
/// Why:
/// The state folder is under `XDG_STATE_HOME` when that is set,
/// and under `HOME` when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const home: string | undefined = process.env.HOME;
/// ```
use std::env;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes and can be kept;
/// its sibling `str` is always valid UTF-8 and would refuse some folder names.
/// Why:
/// Environment values are given as `OsString`,
/// and looking at one before making a path needs only to borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// function stateDirectory(xdgStateHome?: string, home?: string): string | undefined;
/// ```
use std::ffi::OsStr;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Canonicalizing a folder asks the file system where its links lead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync } from 'node:fs';
/// ```
use std::fs;

/// Import the bytes of an operating system text.
/// What:
/// `OsStrExt` is a trait that shows a name from the operating system as the bytes it consists of.
/// It is under `os::unix` because file names are bytes only there;
/// on Windows they are 16-bit numbers.
/// Why:
/// The file name is made from a hash of the canonical path's bytes,
/// which gives the same name on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const bytes: Buffer = Buffer.from(canonicalPath, 'utf8');
/// ```
use std::os::unix::ffi::OsStrExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Finding a folder's state file only reads the folder and state folder paths,
/// so it borrows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function stateFileFor(folder: string, stateDirectory: string): string | undefined;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The state folder and the file inside it are put together here and returned to the caller to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the program's name.
/// What:
/// `PROGRAM_NAME` is the fixed text a person types to start the program,
/// borrowed for the whole run.
/// Why:
/// The state folder is named after the program,
/// so it is read from the one place that holds the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRAM_NAME } from '../naming_the_program/program_name.ts';
/// ```
use crate::naming_the_program::program_name::PROGRAM_NAME;

/// What:
/// The folder under the state home that holds every program of this repository.
/// Why:
/// These files are the program's remembered state,
/// kept apart from the configuration a person writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FOLDER_OWNER = 'monochromatic-dev';
/// ```
const STATE_FOLDER_OWNER: &str = "monochromatic-dev";

/// What:
/// The end of a state file's name.
/// Why:
/// A state file can then be told from the folders and other files around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FILE_SUFFIX = '.state';
/// ```
const STATE_FILE_SUFFIX: &str = ".state";

/// What:
/// The starting number of the 64-bit FNV-1a hash,
/// a whole number of 64 bits.
/// Its siblings `u32` and `u128` hold fewer or more bits,
/// and FNV-1a defines a version for each width.
/// Why:
/// This value is part of the published FNV-1a definition for 64 bits,
/// not a number chosen here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET_BASIS = 0xcbf29ce484222325n;
/// ```
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// What:
/// The number each byte is multiplied by in the 64-bit FNV-1a hash.
/// Why:
/// This value is part of the published FNV-1a definition,
/// not a number chosen here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x100000001b3n;
/// ```
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// What:
/// Hashes bytes into one 64-bit number with FNV-1a.
/// `&[u8]` is a borrowed list of bytes,
/// its siblings `Vec<u8>` and `[u8; N]` own the bytes or fix their count.
/// `u64` is an unsigned 64-bit whole number,
/// its siblings `u32` and `u128` hold fewer or more bits.
/// Why:
/// A canonical path can hold more bytes than a file name may,
/// and the hash gives every run the same short file name for the same path.
/// Nobody attacks a state file they write themselves,
/// so this simple published hash is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stableHash(bytes: Uint8Array): bigint {
///   let hash = FNV_OFFSET_BASIS;
///   for (const byte of bytes) {
///     hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * FNV_PRIME);
///   }
///   return hash;
/// }
/// ```
fn stable_hash(bytes: &[u8]) -> u64 {
    // What:
    // `mut` marks a binding that changes later,
    // here as each byte is mixed into it.
    // Why:
    // The hash starts from the FNV-1a starting number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hash = FNV_OFFSET_BASIS;
    // ```
    let mut hash: u64 = FNV_OFFSET_BASIS;
    for byte in bytes {
        // What:
        // `*byte` borrows the byte out of the reference the loop hands over,
        // `u64::from` widens it to 64 bits,
        // and `^=` mixes it into the lowest bits of the hash.
        // Why:
        // FNV-1a defines each byte as exclusive-or with the hash before multiplying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = hash ^ BigInt(byte);
        // ```
        hash ^= u64::from(*byte);
        // What:
        // `wrapping_mul` multiplies and drops what does not fit into 64 bits.
        // Why:
        // A plain `*` treats that overflow as a mistake in the program and can end it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hash = BigInt.asUintN(64, hash * FNV_PRIME);
        // ```
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    // What:
    // `return hash;` hands the finished number back to the caller.
    // Why:
    // The caller needs the number to write the file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash;
    // ```
    return hash;
}

/// What:
/// Builds the state folder path from the two environment values it may rest on.
/// `Option<&OsStr>` is either a borrowed environment value or nothing;
/// its siblings `OsString` and `&str` would own the value or require UTF-8.
/// Why:
/// Keeping the environment read outside this function lets tests check every case without changing process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateDirectoryFrom(xdgStateHome?: string, home?: string): string | undefined
/// ```
pub fn state_directory_from(
    xdg_state_home: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    // What:
    // `if let Some(base) = xdg_state_home && !base.is_empty()` reads the present variant out of the `Option`
    // and adds a second condition on the borrowed value.
    // `Option` is Rust's way to say a value may be absent without using `null`.
    // Why:
    // The XDG standard says an empty variable counts as not set,
    // so an empty `XDG_STATE_HOME` falls through to the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (xdgStateHome !== undefined && xdgStateHome !== '') { /* ... */ }
    // ```
    if let Some(base) = xdg_state_home
        && !base.is_empty()
    {
        // What:
        // `Some(...)` wraps a present value in `Option`,
        // `PathBuf::from` turns the borrowed operating system text into an owned path,
        // and `join` adds one folder at a time with its slash.
        // Why:
        // This is the folder `${XDG_STATE_HOME}/monochromatic-dev/async-prompt`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `${xdgStateHome}/monochromatic-dev/async-prompt`;
        // ```
        return Some(
            PathBuf::from(base)
                .join(STATE_FOLDER_OWNER)
                .join(PROGRAM_NAME),
        );
    }
    // What:
    // This second `if let Some` checks the home folder the same way.
    // Why:
    // When no usable `XDG_STATE_HOME` is set,
    // the fallback is `${HOME}/.local/state/monochromatic-dev/async-prompt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (home !== undefined && home !== '') { /* ... */ }
    // ```
    if let Some(home_folder) = home
        && !home_folder.is_empty()
    {
        // `PathBuf::from` turns the borrowed home text into an owned path;
        // the joins build the standard fallback folder.
        return Some(
            PathBuf::from(home_folder)
                .join(".local")
                .join("state")
                .join(STATE_FOLDER_OWNER)
                .join(PROGRAM_NAME),
        );
    }
    // What:
    // `None` is the absent variant of `Option`.
    // Why:
    // With neither variable there is no folder to put state in,
    // and guessing one could read or write another account's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// Gives the state folder for the account this program runs under.
/// Why:
/// The caller gets `None` when neither environment variable is set,
/// and can then treat the folder's state as missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateDirectory(): string | undefined {
///   return stateDirectoryFrom(process.env.XDG_STATE_HOME, process.env.HOME);
/// }
/// ```
pub fn state_directory() -> Option<PathBuf> {
    // What:
    // `env::var_os` returns the variable as an owned operating system text or `None`.
    // `.as_deref()` borrows the text out of that `Option` as `Option<&OsStr>`,
    // so the two variables can be handed to `state_directory_from` without copying.
    // Why:
    // The state folder follows the XDG state variable, with the home folder as fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stateDirectoryFrom(process.env.XDG_STATE_HOME, process.env.HOME);
    // ```
    return state_directory_from(
        env::var_os("XDG_STATE_HOME").as_deref(),
        env::var_os("HOME").as_deref(),
    );
}

/// What:
/// Gives the file in `state_directory` that keeps what `folder` needed.
/// `folder` is a `&Path` because it is only read,
/// and `state_directory` is a `&Path` for the same reason.
/// Why:
/// The folder's canonical path hashes to one name,
/// so two paths that reach the same folder through a link share one file.
/// The design requires a name made from the canonical path without choosing a scheme;
/// the 64-bit FNV-1a hash is the narrowest name that fits any path length into one file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFileFor(folder: string, stateDirectory: string): string | undefined {
///   const canonical = realpathSync(folder);
///   return join(stateDirectory, `${stableHash(canonical).toString(16)}.state`);
/// }
/// ```
pub fn state_file_for(
    folder: &Path,
    state_directory: &Path,
) -> Option<PathBuf> {
    // What:
    // `fs::canonicalize` asks the file system for the folder's absolute path with links resolved,
    // and returns a `Result`.
    // `.ok()` turns that `Result` into an `Option`, dropping the error,
    // and the `?` returns `None` from this function when it is absent.
    // Why:
    // A folder that does not exist has no canonical path and no state file to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let canonical: string;
    // try { canonical = realpathSync(folder); } catch { return undefined; }
    // ```
    let canonical: PathBuf = fs::canonicalize(folder).ok()?;
    // What:
    // `.as_os_str()` lends the path as operating system text,
    // `.as_bytes()` lends its bytes,
    // and `stable_hash` turns them into one number.
    // Why:
    // A path can hold bytes that are not valid text,
    // and hashing the bytes works for every path the system allows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hash = stableHash(Buffer.from(canonical));
    // ```
    let hash: u64 = stable_hash(canonical.as_os_str().as_bytes());
    // What:
    // `format!` writes the hash in lowercase hexadecimal digits into a `String`,
    // and appends the state file's suffix.
    // Why:
    // Hexadecimal keeps the file name short and readable,
    // and every run gives the same name for the same path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `${hash.toString(16)}${STATE_FILE_SUFFIX}`;
    // ```
    let file_name: String = format!("{hash:x}{STATE_FILE_SUFFIX}");
    // `Some(...)` wraps the complete file path as a present `Option` value.
    return Some(state_directory.join(file_name));
}

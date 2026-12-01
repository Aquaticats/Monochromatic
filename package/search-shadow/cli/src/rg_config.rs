//! What:
//! Reads the ripgrep configuration file that the environment variable `RIPGREP_CONFIG_PATH` names,
//! the way ripgrep reads it:
//! every line is one shell argument after trimming whitespace,
//! a line starting with `#` is ignored,
//! and the words are prepended to the command line.
//! Why:
//! ripgrep reads those words before the command line,
//! so one `--hidden` line in that file widens a walk exactly as a `--hidden` word on the command line does.
//! The wide-walk refusal reads the words, or the file is a second way around it (issue 6780).
//! Gotcha:
//! A regular file is read twice:
//! once here and again when ripgrep starts.
//! A file that changes between the two reads is a limit the README names,
//! because the shadow decides on the words it saw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-config.ts
//! export type RipgrepConfig = { kind: 'not-read' } | { kind: 'words'; path: string; words: string[] } | { kind: 'unknown'; path: string };
//! export function readRipgrepConfig(configuredPath: string | undefined, commandLine: string[]): RipgrepConfig { ... }
//! ```

/// What:
/// `use std::env;` imports the module that reads the process environment
/// (the variable name and its value).
/// Why:
/// The configuration file's path is the value of `RIPGREP_CONFIG_PATH`, and only the environment holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env is a global in Node.
/// ```
use std::env;

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text type,
/// the sibling of `String` (valid UTF-8 only) and of `&str` (a borrowed view).
/// Why:
/// An environment value is bytes, not necessarily UTF-8,
/// and the file open below takes exactly those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node gives environment values as strings (or undefined); a Buffer would be the byte-exact analogue.
/// ```
use std::ffi::OsString;

/// What:
/// `use std::fs;` imports the file-system module (read the file, ask what the path is).
/// Why:
/// The configuration file is a file, and reading it is the whole job of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed path type (`Path`)
/// and its owned sibling (`PathBuf`).
/// Why:
/// The record below keeps the path it read, so it must own the text; the reading functions only lend it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses plain strings for paths, so there is no owned/borrowed choice.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub const CONFIG_PATH_VARIABLE: &str = "RIPGREP_CONFIG_PATH";` is ripgrep's own name for the variable
/// that holds the configuration file's path (`&str` is a borrowed read-only text; `String` is the owned sibling).
/// Why:
/// The shim asks this module for the file through one name,
/// and a test reads the same name, so no literal repeats a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CONFIG_PATH_VARIABLE = 'RIPGREP_CONFIG_PATH';
/// ```
pub const CONFIG_PATH_VARIABLE: &str = "RIPGREP_CONFIG_PATH";

/// What:
/// `const NO_CONFIG_FLAG: &str = "--no-config";` is the one word that makes ripgrep ignore the file
/// (spelled `--no-config` in ripgrep's manual).
/// Why:
/// When the word is on the command line ripgrep reads no file at all,
/// so the shadow must not read one either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_CONFIG_FLAG = '--no-config';
/// ```
const NO_CONFIG_FLAG: &str = "--no-config";

/// What:
/// `pub enum RipgrepConfig { ... }` declares a type whose value is exactly one of three named cases:
/// no file is read,
/// the words read from a file,
/// or a path the shadow could not read the way ripgrep will.
/// Why:
/// The refusal needs the words when they are known,
/// and must tell "no words" apart from "words I could not see":
/// the first decides as today, the second may hide a widening flag the shadow must not guess about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RipgrepConfig =
///   | { kind: 'not-read' }
///   | { kind: 'words'; path: string; words: string[] }
///   | { kind: 'unknown'; path: string };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum RipgrepConfig {
    /// ripgrep reads no configuration file:
    /// the variable is unset or empty,
    /// or `--no-config` is on the command line.
    NotRead,
    /// The words ripgrep prepends to the command line,
    /// and the file they were read from.
    Words {
        /// The file the words came from, for the refusal message.
        path: PathBuf,
        /// One word per line, in the file's order.
        words: Vec<String>,
    },
    /// The variable names a path,
    /// but the shadow could not read it as the regular file ripgrep will read:
    /// it is missing,
    /// unreadable,
    /// not a regular file,
    /// or not valid UTF-8.
    Unknown {
        /// The path that could not be read, kept for tests and for a future message.
        path: PathBuf,
    },
}

/// What:
/// `pub fn from_environment(command_line: &[String]) -> RipgrepConfig` reads the variable and hands the work to
/// `read`.
/// Why:
/// The shim has the command line and nothing else, so this is the one call production makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromEnvironment(commandLine: string[]): RipgrepConfig {
///   return read(process.env[RIPGREP_CONFIG_VARIABLE], commandLine);
/// }
/// ```
pub fn from_environment(command_line: &[String]) -> RipgrepConfig {
    // `env::var_os` returns `Some(value)` when the variable is set (bytes, no UTF-8 check) and `None` when it is not.
    let configured: Option<OsString> = env::var_os(CONFIG_PATH_VARIABLE);
    return read(configured, command_line);
}

/// What:
/// `pub fn read(configured: Option<OsString>, command_line: &[String]) -> RipgrepConfig` decides whether ripgrep
/// will read a file and, when the shadow can read the same file, splits it into the words ripgrep prepends.
/// Why:
/// The answer is taken from a value, not the environment, so a test can drive every case without touching the
/// process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(configured: string | undefined, commandLine: string[]): RipgrepConfig {
///   if (configured === undefined || configured === '') return { kind: 'not-read' };
///   if (commandLineStopsConfig(commandLine)) return { kind: 'not-read' };
///   const path = configured;
///   if (!fs.statSync(path, { throwIfNoEntry: false })?.isFile()) return { kind: 'unknown', path };
///   const bytes = fs.readFileSync(path);
///   const words = parseConfig(bytes);
///   if (words === undefined) return { kind: 'unknown', path };
///   return { kind: 'words', path, words };
/// }
/// ```
pub fn read(
    configured: Option<OsString>,
    command_line: &[String],
) -> RipgrepConfig {
    // `match` here splits the two cases of `Option`; `None` means the variable is not set.
    let value: OsString = match configured {
        Some(found) => found,
        None => return RipgrepConfig::NotRead,
    };
    // `.is_empty()` asks whether the value holds no bytes; ripgrep reads no file for an empty value either.
    if value.is_empty() {
        return RipgrepConfig::NotRead;
    }
    // `PathBuf::from(value)` wraps the bytes in the owned path type without copying them.
    let path: PathBuf = PathBuf::from(value);
    // The word `--no-config` on the command line stops ripgrep reading the file, so it must stop the shadow too.
    if command_line_stops_config(command_line) {
        return RipgrepConfig::NotRead;
    }
    // `fs::metadata(&path)` follows symlinks and asks the file system what the path is; it is a `Result`.
    let looked_at: Result<fs::Metadata, std::io::Error> = fs::metadata(&path);
    let metadata: fs::Metadata = match looked_at {
        Ok(found) => found,
        Err(_) => return RipgrepConfig::Unknown { path },
    };
    // Only a regular file can be opened twice without losing bytes: ripgrep reads it after this process, and a pipe
    // or a character device would hand this read the bytes ripgrep then misses.
    if !metadata.is_file() {
        return RipgrepConfig::Unknown { path };
    }
    // `fs::read(&path)` reads the whole file into a list of bytes; it is a `Result`.
    let read_bytes: Result<Vec<u8>, std::io::Error> = fs::read(&path);
    let bytes: Vec<u8> = match read_bytes {
        Ok(found) => found,
        Err(_) => return RipgrepConfig::Unknown { path },
    };
    // `String::from_utf8(bytes)` turns the bytes into text and fails on invalid UTF-8.
    // ripgrep refuses a configuration file it cannot read as UTF-8, so the shadow treats that file as one it cannot read.
    let text: String = match String::from_utf8(bytes) {
        Ok(found) => found,
        Err(_) => return RipgrepConfig::Unknown { path },
    };
    let words: Vec<String> = words_of(&text);
    return RipgrepConfig::Words { path, words };
}

/// What:
/// `fn command_line_stops_config(command_line: &[String]) -> bool` answers whether `--no-config` stands on the
/// command line as a flag.
/// Why:
/// After `--` every word is positional, so a `--no-config` there is ripgrep's pattern or path and stops nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandLineStopsConfig(args: string[]): boolean {
///   for (const token of args) {
///     if (token === '--') return false;
///     if (token === '--no-config') return true;
///   }
///   return false;
/// }
/// ```
fn command_line_stops_config(command_line: &[String]) -> bool {
    for token in command_line {
        if token == "--" {
            return false;
        }
        if token == NO_CONFIG_FLAG {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn words_of(text: &str) -> Vec<String>` splits a configuration file's text into the shell arguments ripgrep
/// prepends:
/// one per line,
/// trimmed of surrounding whitespace,
/// with blank lines and `#` comments dropped.
/// `&str` is the borrowed view of the text; `Vec<String>` is the owned list of owned strings.
/// Why:
/// ripgrep's manual defines exactly these two rules for the file,
/// and the refusal must count the same words ripgrep counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOf = (text: string): string[] =>
///   text.split('\n').map((line) => line.trim()).filter((line) => line !== '' && !line.startsWith('#'));
/// ```
fn words_of(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    // `.lines()` splits on `\n` and drops a trailing `\r`, as a file written on Windows has.
    for line in text.lines() {
        // `.trim()` removes leading and trailing whitespace, which the manual's first rule asks for.
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // `.starts_with('#')` answers whether the first character is `#`; the manual's second rule ignores such lines.
        if trimmed.starts_with('#') {
            continue;
        }
        // `.to_string()` copies the borrowed text into an owned `String` the list keeps.
        words.push(trimmed.to_string());
    }
    return words;
}

/// What:
/// `fn path_text(path: &Path) -> String` renders a path for a message, replacing bytes that are not UTF-8.
/// Why:
/// The refusal message names the file, and a lossy rendering is enough for a person to find it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathText = (path: string): string => path;
/// ```
pub fn path_text(path: &Path) -> String {
    // `.to_string_lossy()` borrows the path's bytes and substitutes U+FFFD for invalid UTF-8; `.to_string()` owns it.
    return path.to_string_lossy().to_string();
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "rg_config_tests.rs"]
mod tests;

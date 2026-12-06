//! What:
//! Reads the ripgrep configuration file that the environment variable `RIPGREP_CONFIG_PATH` names,
//! the way ripgrep reads it:
//! every line is one shell argument after trimming whitespace,
//! a line starting with `#` is ignored,
//! and the words are prepended to the command line.
//! Why:
//! ripgrep reads those words before the command line,
//! so one `--hidden` line in that file widens a walk exactly as a `--hidden` word on the command line does.
//! The wide-walk refusal reads the words,
//! or the file is a second way around it (issue 6780).
//! A file that cannot be read is not a reason to stop deciding:
//! ripgrep itself warns about such a file and searches with the command line alone
//! (measured with ripgrep 16.0.0:
//! a missing file,
//! a file this user may not read,
//! and a directory each print one warning and run the search),
//! so the words ripgrep reads are the command line's and every refusal is judged on them.
//! The bytes are read as bytes,
//! not as text,
//! because that is what ripgrep does:
//! a line that is not valid UTF-8 is still one of the arguments ripgrep parses
//! (measured:
//! a comment line carrying the byte `0xFF` is skipped and the `--hidden` beside it still applies).
//! Only a path the shadow must not read decides nothing:
//! a pipe,
//! a socket or a device hands out bytes one reader consumes,
//! so the shadow says its words cannot be known (`words_are_known`).
//! Gotcha:
//! A regular file is read twice:
//! once here and again when ripgrep starts.
//! A file that changes between the two reads is a limit the README names,
//! because the shadow decides on the words it saw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-config.ts
//! export type RipgrepConfig = { kind: 'not-read' } | { kind: 'words'; path: string; words: string[] } | { kind: 'unreadable'; path: string } | { kind: 'words-cannot-be-known'; path: string };
//! export function readRipgrepConfig(configuredPath: string | undefined, commandLine: string[]): RipgrepConfig { ... }
//! ```

/// What:
/// `use std::env;` imports the module that reads the process environment
/// (the variable name and its value).
/// Why:
/// The configuration file's path is the value of `RIPGREP_CONFIG_PATH`,
/// and only the environment holds it.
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
/// An environment value is bytes,
/// not necessarily UTF-8,
/// and the file open below takes exactly those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node gives environment values as strings (or undefined); a Buffer would be the byte-exact analogue.
/// ```
use std::ffi::OsString;

/// What:
/// `use std::fs;` imports the file-system module (read the file,
/// ask what the path is).
/// Why:
/// The configuration file is a file,
/// and reading it is the whole job of this module.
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
/// The record below keeps the path it read,
/// so it must own the text;
/// the reading functions only lend it.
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
/// that holds the configuration file's path (`&str` is a borrowed read-only text;
/// `String` is the owned sibling).
/// Why:
/// The shim asks this module for the file through one name,
/// and a test reads the same name,
/// so no literal repeats a second time.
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
/// `pub enum RipgrepConfig { ... }` declares a type whose value is exactly one of four named cases:
/// no file is read,
/// the words read from a file,
/// a path that cannot be read at all,
/// or a path whose words cannot be known without taking bytes ripgrep needs.
/// Why:
/// The refusal needs the words when they are known,
/// and must tell "ripgrep reads no word from it" (the first and third cases) apart from
/// "a word of it may add to this reading" (the fourth):
/// the first decides as it does with no file at all,
/// and only the fourth may hide a widening flag or a search path the shadow cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RipgrepConfig =
/// | { kind: 'not-read' }
/// | { kind: 'words'; path: string; words: string[] }
/// | { kind: 'unreadable'; path: string }
/// | { kind: 'words-cannot-be-known'; path: string };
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
        /// The file the words came from,
        /// for the refusal message.
        path: PathBuf,
        /// One word per line,
        /// in the file's order.
        words: Vec<String>,
    },
    /// The variable names a file that cannot be read:
    /// it is missing,
    /// this user may not read it,
    /// it is a directory,
    /// or it cannot be read as bytes.
    /// ripgrep prints one warning about it and searches with the command line alone,
    /// so the words ripgrep reads are exactly the command line's.
    Unreadable {
        /// The path that could not be read,
        /// which the refusal message names.
        path: PathBuf,
    },
    /// The variable names a path that is neither a file nor a directory:
    /// a pipe,
    /// a socket,
    /// or a device.
    /// ripgrep reads such a path and applies its words,
    /// while a second reader would consume the bytes ripgrep then misses,
    /// so the shadow must say the words cannot be known.
    WordsCannotBeKnown {
        /// The path whose words the shadow must not read,
        /// which the refusal message names.
        path: PathBuf,
    },
}

/// What:
/// `impl RipgrepConfig { pub fn words_are_known(&self) -> bool }` declares a method on the record above,
/// answering whether the words the refusal decides on are all the words ripgrep will parse.
/// Why:
/// A pipe,
/// a socket and a device hold words the shadow never saw,
/// and one of them may widen the walk or name a search path,
/// so the two decisions that turn on those (`rg_refusal.rs`) decline while it answers `false`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RipgrepConfig {
/// wordsAreKnown(): boolean {
///     return this.kind !== 'words-cannot-be-known';
/// }
/// }
/// ```
impl RipgrepConfig {
    /// What:
    /// `pub fn words_are_known(&self) -> bool` answers `true` for three of the four cases and `false` for
    /// `WordsCannotBeKnown`.
    /// `&self` lends the record read-only,
    /// and `bool` is the answer type this crate's other questions return.
    /// Why:
    /// The caller asks one question instead of matching four cases itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wordsAreKnown(): boolean { return this.kind !== 'words-cannot-be-known'; }
    /// ```
    pub fn words_are_known(&self) -> bool {
        // `match` splits the record's four cases; the `|` pattern groups the three that answer the same way.
        return match self {
            RipgrepConfig::NotRead
            | RipgrepConfig::Words {
                ..
            }
            | RipgrepConfig::Unreadable {
                ..
            } => true,
            RipgrepConfig::WordsCannotBeKnown {
                ..
            } => false,
        };
    }
}

/// What:
/// `pub fn from_environment(command_line: &[String]) -> RipgrepConfig` reads the variable and hands the work to
/// `read`.
/// Why:
/// The shim has the command line and nothing else,
/// so this is the one call production makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromEnvironment(commandLine: string[]): RipgrepConfig {
/// return read(process.env[RIPGREP_CONFIG_VARIABLE], commandLine);
/// }
/// ```
pub fn from_environment(command_line: &[String]) -> RipgrepConfig {
    // `env::var_os` returns `Some(value)` when the variable is set (bytes, no UTF-8 check) and `None` when it is not.
    let configured: Option<OsString> = env::var_os(CONFIG_PATH_VARIABLE);
    return read(configured, command_line);
}

/// What:
/// `pub fn read(configured: Option<OsString>, command_line: &[String]) -> RipgrepConfig` decides whether ripgrep
/// will read a file and,
/// when the shadow can read the same file,
/// splits it into the words ripgrep prepends.
/// Why:
/// The answer is taken from a value,
/// not the environment,
/// so a test can drive every case without touching the
/// process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(configured: string | undefined, commandLine: string[]): RipgrepConfig {
/// if (configured === undefined || configured === '') return { kind: 'not-read' };
/// if (commandLineStopsConfig(commandLine)) return { kind: 'not-read' };
/// const path = configured;
/// let stat; try { stat = fs.statSync(path); } catch { return { kind: 'unreadable', path }; }
/// if (stat.isDirectory()) return { kind: 'unreadable', path };
/// if (!stat.isFile()) return { kind: 'words-cannot-be-known', path };
/// let bytes; try { bytes = fs.readFileSync(path); } catch { return { kind: 'unreadable', path }; }
/// const words = parseConfig(bytes);
/// return { kind: 'words', path, words };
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
        // A path nobody can ask about (it is missing, a folder on the way denies the walk, or a link loops) is one
        // ripgrep warns about and searches without, so its words are not part of the reading.
        Err(_) => {
            return RipgrepConfig::Unreadable {
                path,
            };
        }
        Ok(found) => found,
    };
    // A directory is what ripgrep answers `Is a directory` about and then searches without, so it adds no word.
    if metadata.is_dir() {
        return RipgrepConfig::Unreadable {
            path,
        };
    }
    // Only a regular file can be opened twice without losing bytes: ripgrep reads it after this process, and a pipe,
    // a socket or a device would hand this read the bytes ripgrep then misses, or hold this process until a writer
    // appears. So those are the one state whose words the shadow cannot know.
    if !metadata.is_file() {
        return RipgrepConfig::WordsCannotBeKnown {
            path,
        };
    }
    // `fs::read(&path)` reads the whole file into a list of bytes; it is a `Result`.
    let read_bytes: Result<Vec<u8>, std::io::Error> = fs::read(&path);
    let bytes: Vec<u8> = match read_bytes {
        // A regular file this user may not read is the case ripgrep answers `Permission denied` about and then
        // searches without, so it adds no word either.
        Err(_) => {
            return RipgrepConfig::Unreadable {
                path,
            };
        }
        Ok(found) => found,
    };
    // The file's bytes are split into words for ripgrep, and a line that is not valid UTF-8 is still a word.
    let words: Vec<String> = words_of(&bytes);
    return RipgrepConfig::Words {
        path,
        words,
    };
}

/// What:
/// `fn command_line_stops_config(command_line: &[String]) -> bool` answers whether `--no-config` stands on the
/// command line as a flag.
/// Why:
/// After `--` every word is positional,
/// so a `--no-config` there is ripgrep's pattern or path and stops nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandLineStopsConfig(args: string[]): boolean {
/// for (const token of args) {
///     if (token === '--') return false;
///     if (token === '--no-config') return true;
/// }
/// return false;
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
/// `const ASCII_SPACE: &[u8] = b" \t\r\n\x0b\x0c";` is the list of bytes a configuration file's line is trimmed of.
/// `&[u8]` is a borrowed list of bytes (the siblings `Vec<u8>` and `[u8; N]` own theirs).
/// Why:
/// ripgrep trims each line's surroundings before it reads it as an argument
/// (measured:
/// `\t--hidden\t` applies,
/// and `--hidden\r\n` applies as the manual's `--hidden`),
/// and the shadow must trim exactly what ripgrep trims or it reads a different word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASCII_SPACE = Buffer.from(' \t\r\n\x0b\x0c', 'latin1');
/// ```
const ASCII_SPACE: &[u8] = b" \t\r\n\x0b\x0c";

/// What:
/// `fn is_newline_byte(byte: &u8) -> bool` answers whether one byte of a configuration file ends its line.
/// `&u8` is a borrowed byte and `bool` the answer type.
/// Why:
/// The byte list is cut into lines with this question,
/// and a named function says it once instead of a closure inside the loop below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNewlineByte = (byte: number): boolean => byte === 0x0a;
/// ```
fn is_newline_byte(byte: &u8) -> bool {
    // What:     `*byte == b'\n'` reads the borrowed byte and compares it with the newline byte's value.
    // Why:      A line ends at that byte alone, whatever else the line holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return byte === 0x0a;
    // ```
    return *byte == b'\n';
}

/// What:
/// `fn words_of(bytes: &[u8]) -> Vec<String>` splits a configuration file's bytes into the shell arguments ripgrep
/// prepends:
/// one per line,
/// trimmed of surrounding whitespace,
/// with blank lines and `#` comments dropped.
/// `&[u8]` is a borrowed list of bytes,
/// not of text,
/// because a line need not be valid UTF-8;
/// `Vec<String>` is the owned list of texts the refusal reads.
/// Why:
/// ripgrep's manual defines those two rules for the file and stops at nothing else,
/// and a line whose bytes are not valid UTF-8 is still one of the arguments ripgrep parses
/// (measured:
/// a file whose only bad byte sits on a `#` line still applies the `--hidden` below it),
/// so the refusal must count the same words ripgrep counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsOf = (bytes: Buffer): string[] =>
/// bytes
///     .toString('latin1')
///     .split('\n')
///     .map((line) => line.replace(/^[ \t\r\n\x0b\x0c]+|[ \t\r\n\x0b\x0c]+$/g, ''))
///     .filter((line) => line !== '' && !line.startsWith('#'));
/// ```
fn words_of(bytes: &[u8]) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    // What:     `bytes.split(is_newline_byte)` cuts the byte list at each newline byte, one line at a time, and calls
    // the named function above for every byte it asks about.
    // Why:      The manual's unit is the line, and a line ends at a newline byte alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of splitOnNewlineByte(bytes)) {
    // ```
    for line in bytes.split(is_newline_byte) {
        // What:     `trim_bytes_around(line)` cuts the surrounding space bytes off both ends, and answers a borrowed
        // slice of the same list; nothing is copied.
        // Why:      ripgrep trims each line before reading it as one argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = trimAround(line);
        // ```
        let trimmed: &[u8] = trim_bytes_around(line);
        // `.is_empty()` asks whether the trimmed line holds no byte; a blank line is no argument.
        if trimmed.is_empty() {
            continue;
        }
        // `trimmed.first()` answers the line's first byte as `Option<&u8>` ("a byte or nothing"), and
        // `Some(first) if *first == b'#'` runs the block only when that byte is `#`.
        // The manual's second rule ignores such a line, and ripgrep trims first (measured: `   # --hidden` is no
        // argument), so the check comes after the trim.
        match trimmed.first() {
            Some(first) if *first == b'#' => continue,
            _ => {}
        }
        // What:     `String::from_utf8_lossy(trimmed)` reads the bytes as text and writes `U+FFFD` where they are not
        // valid UTF-8, and `.to_string()` copies that text into an owned `String`.
        // Why:      The list the refusal reads holds text; a word that is not text can never spell a flag or a known
        // path command, and it is still one positional word, which is what ripgrep counts it as.
        // Gotcha:   Two different byte sequences can become the same text here. The refusal only asks whether a word
        // is a known flag, so a word that is text this way is one ripgrep cannot place either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words.push(Buffer.from(trimmed).toString('utf8')); // invalid bytes become U+FFFD
        // ```
        words.push(String::from_utf8_lossy(trimmed).to_string());
    }
    return words;
}

/// What:
/// `fn trim_bytes_around(line: &[u8]) -> &[u8]` cuts the space bytes off both ends of one line and answers the rest,
/// borrowed from the same list.
/// Why:
/// The line loop above needs the trim on bytes,
/// because `str::trim` would first require valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimBytesAround = (line: Buffer): Buffer => line.subarray(start, end);
/// ```
fn trim_bytes_around(line: &[u8]) -> &[u8] {
    let mut start: usize = 0;
    let mut end: usize = line.len();
    // `&line[start]` borrows the byte at that position and `ASCII_SPACE.contains(...)` asks the constant above whether
    // it is one that is trimmed; `start < end` keeps the walk inside the line.
    while start < end && ASCII_SPACE.contains(&line[start]) {
        start += 1;
    }
    while end > start && ASCII_SPACE.contains(&line[end - 1]) {
        end -= 1;
    }
    // What:     `&line[start..end]` borrows the byte range that is left, which is the line without its surroundings.
    // Why:      Only the bounds change, so no byte is copied and the answer still belongs to the caller's list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line.subarray(start, end);
    // ```
    return &line[start..end];
}

/// What:
/// `fn path_text(path: &Path) -> String` renders a path for a message,
/// replacing bytes that are not UTF-8.
/// Why:
/// The refusal message names the file,
/// and a lossy rendering is enough for a person to find it.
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

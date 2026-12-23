//! What:
//! Reads one ignore file without blocking on a named pipe,
//! and builds the `ignore` crate's matcher from its bytes.
//! Why:
//! `WorkspaceIgnore` asks only for matchers and notes;
//! the risky open,
//! the regular-file check and the `.git` pointer walk live here,
//! so a pipe at `.gitignore` or `.git` becomes a note or a missing file instead of a wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scan/ignore_rules/reading_an_ignore_file.ts
//! export type RegularFileRead = { kind: 'missing' } | { kind: 'bytes'; bytes: Buffer } | { kind: 'failed'; error: Error };
//! export function readRegularFile(path: string): RegularFileRead;
//! export function patternMatcher(directory: string, source: string, bytes: Buffer): Gitignore;
//! export function excludeFileOf(directory: string): string | undefined;
//! ```

/// Imports the ignore crate's pattern builder and matcher.
use ignore::gitignore::{
    Gitignore,
    GitignoreBuilder,
};

/// Imports the options that pass `O_NONBLOCK` to an open.
use std::fs::OpenOptions;

/// Imports `Read` for `read_to_end`,
/// which fills the owned byte list.
use std::io::Read;

/// Imports `OpenOptionsExt`,
/// which adds `custom_flags` on Unix.
use std::os::unix::fs::OpenOptionsExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const NOT_A_REGULAR_FILE: &str = ...` is the error text for a pipe,
/// socket or device standing where an ignore
/// file belongs.
/// Why:
/// The report's note names the file and why it could not be read,
/// and opening such a file for reading can wait forever or return no end.
const NOT_A_REGULAR_FILE: &str = "not a regular file (a pipe, a socket or a device)";

/// What:
/// `const UTF8_BOM: &[u8; 3] = ...` is the byte order mark the `ignore` crate strips from the first line of an ignore
/// file.
/// Why:
/// Keeping the same first-line trimming keeps BOM-prefixed `.gitignore` files working as before.
const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// What:
/// `const GIT_DIR_PREFIX: &[u8] = b"gitdir: ";` is the first line's prefix in a `.git` file that names its real
/// directory.
/// Why:
/// A linked worktree keeps its ignore exclude file in the common git directory the `.git` file points to.
const GIT_DIR_PREFIX: &[u8] = b"gitdir: ";

/// What:
/// `enum RegularFileRead` is the answer of reading an ignore file without blocking:
/// a missing file,
/// its bytes,
/// or the error that kept it unread.
/// Why:
/// Missing ignore files are ordinary and make no note,
/// while unreadable ones become notes in the report,
/// and both differ from a file whose read returned bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RegularFileRead = { kind: 'missing' } | { kind: 'bytes'; bytes: Buffer } | { kind: 'failed'; error: Error };
/// ```
pub(super) enum RegularFileRead {
    /// The path has no file there.
    Missing,
    /// The regular file's bytes.
    Bytes(
        /// What:
        /// The whole bytes the read returned,
        /// as `Vec<u8>`,
        /// an owned growable list of bytes;
        /// its sibling `&[u8]` borrows a list that someone else owns.
        /// Why:
        /// `read_to_end` appends to a list whose final size is known only after the read.
        Vec<u8>,
    ),
    /// The error that kept the path from being read as a regular file.
    Failed(
        /// What:
        /// The operating system's reason the open,
        /// the metadata read or the read failed,
        /// as `std::io::Error`,
        /// which carries the error kind and its message;
        /// its sibling `rustix::io::Errno` is the same reason as a raw error number.
        /// Why:
        /// The report quotes the message it carries,
        /// so a person sees why the ignore file was skipped.
        std::io::Error,
    ),
}

/// What:
/// `fn read_regular_file(path: &Path) -> RegularFileRead` reads a regular file without waiting on a named pipe or
/// reading a special file.
/// Why:
/// `O_NONBLOCK` makes an open of a named pipe return at once,
/// and checking the opened descriptor's own metadata before reading refuses a pipe,
/// socket or device,
/// while a symlink to a regular file is still read as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRegularFile(path: string): RegularFileRead {
///   const fd = openSync(path, O_RDONLY | O_NONBLOCK);
///   if (!fstatSync(fd).isFile()) throw new Error('not a regular file');
///   return { kind: 'bytes', bytes: readFileSync(fd) };
/// }
/// ```
pub(super) fn read_regular_file(path: &Path) -> RegularFileRead {
    // What: `OpenOptions::new()` starts an empty open description; `.read(true)` opens it for reading and
    //       `.custom_flags(libc::O_NONBLOCK)` passes the nonblocking open flag.
    // Why: A named pipe open for reading without `O_NONBLOCK` waits for a writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { flags: constants.O_RDONLY | constants.O_NONBLOCK };
    // ```
    let mut options: OpenOptions = OpenOptions::new();
    options.read(true);
    options.custom_flags(libc::O_NONBLOCK);
    // What: `.open(path)` returns the open file or the system's error; a missing path is `Missing`, any other error is
    //       `Failed`.
    // Why: A missing `.gitignore` is ordinary, while a permission error is a note the report must show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file: File;
    // try { file = openSync(path, flags); } catch (error) { return error.code === 'ENOENT' ? { kind: 'missing' } : { kind: 'failed', error }; }
    // ```
    let mut file = match options.open(path) {
        Ok(opened) => opened,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return RegularFileRead::Missing;
            }
            return RegularFileRead::Failed(error);
        }
    };
    // What: `.metadata()` describes the opened descriptor itself, and `!metadata.is_file()` refuses a directory, pipe,
    //       socket or device.
    // Why: Checking the opened descriptor and not the path closes the wait on a named pipe before any byte is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fstatSync(file.fd);
    // if (!metadata.isFile()) return { kind: 'failed', error: new Error('not a regular file') };
    // ```
    let metadata = match file.metadata() {
        Ok(described) => described,
        Err(error) => return RegularFileRead::Failed(error),
    };
    if !metadata.is_file() {
        let not_a_file: std::io::Error =
            std::io::Error::new(std::io::ErrorKind::InvalidInput, NOT_A_REGULAR_FILE);
        return RegularFileRead::Failed(not_a_file);
    }
    // What: `Vec::new()` starts an empty growable byte list, and `.read_to_end(&mut bytes)` fills it from the regular
    //       file.
    // Why: A regular file's end bounds this read, unlike a device or pipe that never ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.alloc(metadata.size);
    // readSync(file.fd, bytes);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    match file.read_to_end(&mut bytes) {
        Ok(_) => return RegularFileRead::Bytes(bytes),
        Err(error) => return RegularFileRead::Failed(error),
    }
}

/// What:
/// `fn first_line(bytes: &[u8]) -> &[u8]` returns the bytes before the first newline,
/// without a trailing carriage
/// return.
/// Why:
/// A `.git` file and a `commondir` file hold one text line per pointer,
/// and the ignore crate reads only that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstLine = (bytes: Buffer): Buffer => bytes.toString('utf8').split(/\r?\n/, 1)[0];
/// ```
fn first_line(bytes: &[u8]) -> &[u8] {
    // What: `bytes.iter().position(...)` finds the first newline byte, and `.unwrap_or(bytes.len())` uses the end of
    //       the buffer when no newline stands there.
    // Why: Both pointer files may end with or without a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = bytes.indexOf(0x0a) === -1 ? bytes.length : bytes.indexOf(0x0a);
    // ```
    let end: usize = bytes
        .iter()
        .position(|byte| return *byte == b'\n')
        .unwrap_or(bytes.len());
    // What: `&bytes[..end]` borrows the line without its newline.
    // Why: Only the text before the line ending is the pointer value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let line = bytes.subarray(0, end);
    // ```
    let mut line: &[u8] = &bytes[..end];
    if line.last() == Some(&b'\r') {
        line = &line[..line.len() - 1];
    }
    // What: the tail expression returns the borrowed line.
    // Why: The caller reads it as text or compares it with the prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return line;
    // ```
    return line;
}

/// What:
/// `fn pattern_matcher(directory: &Path, source: &Path, bytes: &[u8]) -> Gitignore` builds a matcher rooted at
/// `directory` from the ignore file's bytes.
/// Why:
/// The `ignore` crate's parser and matcher are its public API,
/// so feeding them the safely read bytes keeps the exact glob semantics without its blocking file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function patternMatcher(directory: string, source: string, bytes: Buffer): Gitignore {
///   const builder = new GitignoreBuilder(directory);
///   for (const [index, line] of splitLines(bytes).entries()) builder.addLine(source, index === 0 ? stripBom(line) : line);
///   return builder.build();
/// }
/// ```
pub(super) fn pattern_matcher(
    directory: &Path,
    source: &Path,
    bytes: &[u8],
) -> Gitignore {
    // What: `GitignoreBuilder::new(directory)` starts a matcher whose patterns are relative to `directory`.
    // Why: A nested `.gitignore` anchors its rules at its own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builder = new GitignoreBuilder(directory);
    // ```
    let mut builder: GitignoreBuilder = GitignoreBuilder::new(directory);
    // What: `.split(|byte| *byte == b'\n')` walks the file one line at a time without copying the whole file.
    // Why: The `ignore` crate parses one line per call, and invalid UTF-8 skips only that line as its reader did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, raw] of bytes.toString('utf8').split('\n').entries()) { ... }
    // ```
    for (index, raw) in bytes.split(|byte| return *byte == b'\n').enumerate() {
        // What: `line` borrows this line, and the first line drops a leading UTF-8 byte order mark.
        // Why: `ignore` strips the BOM from the first line and leaves later lines unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let line = raw;
        // if (index === 0 && startsWith(line, BOM)) line = line.subarray(BOM.length);
        // ```
        let mut line: &[u8] = raw;
        if index == 0
            && let Some(without_bom) = line.strip_prefix(&UTF8_BOM)
        {
            line = without_bom;
        }
        if line.last() == Some(&b'\r') {
            line = &line[..line.len() - 1];
        }
        // What: `std::str::from_utf8(line)` borrows the line as text, and an invalid line is skipped.
        // Why: The `ignore` crate's line reader also skips an invalid UTF-8 line and keeps the rest of the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text: string;
        // try { text = line.toString('utf8'); } catch { continue; }
        // ```
        let text: &str = match std::str::from_utf8(line) {
            Ok(decoded) => decoded,
            Err(_) => continue,
        };
        // What: `.add_line(Some(source.to_path_buf()), text)` adds one pattern and names its source file; a pattern
        //       error is ignored so later valid patterns still apply.
        // Why: `ignore` reports partial parse errors while keeping the valid globs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { builder.addLine(source, text); } catch { /* keep the rest of the lines */ }
        // ```
        let _ = builder.add_line(Some(source.to_path_buf()), text);
    }
    // What: `.build()` returns the finished matcher, and an unlikely build error falls back to an empty matcher.
    // Why: A malformed ignore file must not make the advisory scan fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return builder.build(); } catch { return Gitignore.empty(); }
    // ```
    return match builder.build() {
        Ok(matcher) => matcher,
        Err(_) => Gitignore::empty(),
    };
}

/// What:
/// `fn exclude_file_of(directory: &Path) -> Option<PathBuf>` finds the `info/exclude` file Git reads for `directory`
/// when it stands inside a repository.
/// Why:
/// Git and the `ignore` crate honor the repository's local exclude file,
/// and the `.git` pointer or `commondir` files a linked worktree reads are themselves opened only as regular files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excludeFileOf(directory: string): string | undefined {
///   const dotGit = join(directory, '.git');
///   const metadata = statSync(dotGit);
///   if (metadata.isDirectory()) return join(dotGit, 'info/exclude');
///   if (!metadata.isFile()) return undefined;
///   const line = firstLine(readRegularFile(dotGit));
///   const gitDir = resolve(directory, line.slice('gitdir: '.length));
///   const commonDir = resolveCommonDir(gitDir);
///   return join(commonDir, 'info/exclude');
/// }
/// ```
pub(super) fn exclude_file_of(directory: &Path) -> Option<PathBuf> {
    // What: `directory.join(".git")` is the repository marker path, and `.metadata()` describes what stands there
    //       without opening it.
    // Why: A `.git` entry that is a pipe or socket is refused before any open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = statSync(join(directory, '.git'));
    // ```
    let dot_git: PathBuf = directory.join(".git");
    let metadata: std::fs::Metadata = std::fs::metadata(&dot_git).ok()?;
    if metadata.is_dir() {
        return Some(dot_git.join("info").join("exclude"));
    }
    if !metadata.is_file() {
        return None;
    }
    // What: `read_regular_file(&dot_git)` reads the pointer file without blocking, and only `Bytes` continues.
    // Why: A special file at `.git` is not a repository pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = readRegularFile(dotGit);
    // if (read.kind !== 'bytes') return undefined;
    // ```
    let pointer: Vec<u8> = match read_regular_file(&dot_git) {
        RegularFileRead::Bytes(bytes) => bytes,
        _ => return None,
    };
    // What: `first_line(&pointer)` takes the pointer line, and `.strip_prefix(GIT_DIR_PREFIX)` checks its prefix.
    // Why: Only a line beginning `gitdir: ` names the worktree's real git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = firstLine(pointer);
    // if (!line.startsWith('gitdir: ')) return undefined;
    // ```
    let line: &[u8] = first_line(&pointer);
    // What: `?` returns `None` when the line does not begin with the gitdir pointer prefix.
    // Why: Any other text is not a worktree pointer.
    let rest: &[u8] = line.strip_prefix(GIT_DIR_PREFIX)?;
    let text: &str = std::str::from_utf8(rest).ok()?;
    // What: `PathBuf::from(text)` reads the git directory path, and a relative spelling joins `directory`.
    // Why: Git writes either an absolute path or one relative to the folder holding the `.git` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let gitDir = resolve(text);
    // if (!isAbsolute(text)) gitDir = join(directory, text);
    // ```
    let spelled_git_dir: PathBuf = PathBuf::from(text);
    let git_dir: PathBuf = if spelled_git_dir.is_absolute() {
        spelled_git_dir
    } else {
        directory.join(spelled_git_dir)
    };
    // What: `git_dir.join("commondir")` names the optional common directory file, read only when it is a regular file.
    // Why: A linked worktree stores its shared exclude file under the common directory that file names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonRead = readRegularFile(join(gitDir, 'commondir'));
    // const commonDir = commonRead.kind === 'bytes' ? resolve(gitDir, firstLine(commonRead.bytes).toString()) : gitDir;
    // ```
    let common_file: PathBuf = git_dir.join("commondir");
    let common_dir: PathBuf = match read_regular_file(&common_file) {
        RegularFileRead::Bytes(bytes) => {
            let common_line: &[u8] = first_line(&bytes);
            match std::str::from_utf8(common_line) {
                Ok(spelled) => {
                    let spelled_common: PathBuf = PathBuf::from(spelled);
                    if spelled_common.is_absolute() {
                        spelled_common
                    } else {
                        git_dir.join(spelled_common)
                    }
                }
                Err(_) => git_dir,
            }
        }
        _ => git_dir,
    };
    // What: the tail expression returns the common directory's `info/exclude` path.
    // Why: That is the file Git and the `ignore` crate read for local exclude rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(commonDir, 'info/exclude');
    // ```
    return Some(common_dir.join("info").join("exclude"));
}

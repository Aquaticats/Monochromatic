//! What:
//! Small named reads of paths and text that the lean-folder tools share.
//! Why:
//! Each is a named function in place of a closure that captures nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const nameOf = (path: string): string => basename(path);
//! ```

/// Directory entries,
/// files,
/// paths,
/// and the descriptor a file is opened on.
use std::{
    fs::{
        self,
        DirEntry,
    },
    io::{
        self,
        Read,
    },
    os::fd::OwnedFd,
    path::Path,
};

/// The file type of an opened entry.
use rustix::fs::{
    FileType,
    Mode,
    OFlags,
    fstat,
    open,
};

/// What:
/// `pub fn name_of(path: &Path) -> String` is the final component of a path as text,
/// empty for a path with none.
/// Why:
/// Names are compared as text throughout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const nameOf = (path: string): string => basename(path);
/// ```
pub fn name_of(path: &Path) -> String {
    return match path.file_name() {
        Some(name) => name.to_string_lossy().to_string(),
        None => String::new(),
    };
}

/// What:
/// `pub fn extension_is(path: &Path, wanted: &str) -> bool` says whether a path ends in the extension.
/// Why:
/// The readers pick `*.json`,
/// `*.d` and source files by extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const extensionIs = (path: string, wanted: string): boolean => extname(path) === `.${wanted}`;
/// ```
pub fn extension_is(
    path: &Path,
    wanted: &str,
) -> bool {
    return match path.extension() {
        Some(extension) => extension == wanted,
        None => false,
    };
}

/// What:
/// `pub fn is_directory(entry: &DirEntry) -> bool` says whether a directory entry is a directory (a link is not).
/// Why:
/// Walks never follow links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const isDirectory = (entry: Dirent): boolean => entry.isDirectory();
/// ```
pub fn is_directory(entry: &DirEntry) -> bool {
    return match entry.file_type() {
        Ok(kind) => kind.is_dir(),
        Err(_) => false,
    };
}

/// What:
/// `pub fn read_small_text(path: &Path, limit: usize) -> std::io::Result<String>` is the text of a regular file at a path of at most
/// `limit` bytes,
/// opened so that nothing at the path can hold the caller,
/// and a link at the path is followed.
/// Why:
/// Every name these tools read is a name in a directory others can write:
/// the tool's own state directory,
/// or a build tree.
/// A pipe at one holds a plain read until a writer arrives,
/// a device never reaches its end,
/// and a symbolic link reads a file the caller never named.
/// The open never waits on a pipe,
/// the entry it opened must be a regular file,
/// and the read stops one byte past the limit,
/// so a file longer than any file of its kind is reported instead of read.
/// A ledger is read through a link it was given:
/// reading cannot change what the link names,
/// and the workspace it names is the guard a removal needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readSmallText = (path: string, limit: number): string => readFileSync(path, { flag: 'r' }).toString().slice(0, limit + 1);
/// ```
pub fn read_small_text(
    path: &Path,
    limit: usize,
) -> io::Result<String> {
    return read_small_text_opened(path, limit, true);
}

/// What:
/// `pub fn read_unlinked_small_text(path: &Path, limit: usize) -> std::io::Result<String>` is `read_small_text` with one difference:
/// a symbolic link at the path fails instead of being followed.
/// Why:
/// The record of this tool's own is never read out of a file another name holds:
/// its name is fixed inside the tool's state directory,
/// so a link there is not the tool's file,
/// and following it would take the positions from a file this tool never wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readUnlinkedSmallText = (path: string, limit: number): string => readFileSync(path, { flag: 'r', noFollow: true }).toString().slice(0, limit + 1);
/// ```
pub fn read_unlinked_small_text(
    path: &Path,
    limit: usize,
) -> io::Result<String> {
    return read_small_text_opened(path, limit, false);
}

/// What:
/// `pub fn read_regular_text(path: &Path) -> std::io::Result<String>` is all of a regular file at a path,
/// opened so that nothing at the path can hold the caller,
/// and a link at the path is followed.
/// Why:
/// The rule the readers here keep applies to every name these tools did not create themselves:
/// the open never waits on a pipe,
/// and the entry it opened must be a regular file.
/// This is that rule for a caller that wants the whole file:
/// a Git directory record,
/// a toolchain pin and a Cargo configuration are short files,
/// and a caller that cannot read one acts as it does on a missing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRegularText = (path: string): string => readFileSync(path, { flag: 'r' }).toString();
/// ```
pub fn read_regular_text(path: &Path) -> io::Result<String> {
    // What: `open_regular(path, true)` opens the path and follows a link, and answers a `File` only when what it reached is a
    // regular file; `?` hands any other answer to the caller.
    // Why: a pipe at a name someone else writes holds a plain read until a writer arrives, and a device never reaches its end.
    let mut file: fs::File = open_regular(path, true)?;
    // What: `text` is an empty growable UTF-8 buffer, which the read below fills.
    // Why: the caller wants the whole file, so there is no bound to stop at here.
    let mut text: String = String::new();
    // What: `read_to_string(&mut text)` reads the file to its end, and `?` hands a failure to the caller.
    // Why: the names this reads are records of a few lines, so their own end is the bound.
    file.read_to_string(&mut text)?;
    return Ok(text);
}

/// What:
/// `pub fn read_unlinked_regular_file(path: &Path) -> std::io::Result<String>` is the whole text of the regular file at a path,
/// and a symbolic link at the path fails instead of being followed.
/// Why:
/// One record of this tool's own is one line per mount point a pass has seen,
/// so it grows with the mount points a machine meets and no bound a reader could state is a bound on it:
/// a limit typed into the reader would be a number no measurement stands behind,
/// and a record refused for outgrowing it would withhold every absence it qualifies.
/// What it still refuses is what the bounded readers refuse:
/// a link is not the tool's file,
/// and a pipe,
/// a folder or a device at the name is not a record,
/// because the entry the open reached must be a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readUnlinkedRegularFile = (path: string): string => readFileSync(path, { flag: 'r', noFollow: true }).toString()
/// ```
pub fn read_unlinked_regular_file(path: &Path) -> io::Result<String> {
    // What: `open_regular(path, false)` opens the path with `O_NOFOLLOW` and answers a `File` only when what it reached is a
    // regular file; `?` hands any other answer to the caller.
    // Why: a link, a folder, a pipe and a device at the name are all states a later pass would meet the same way.
    let mut file: fs::File = open_regular(path, false)?;
    // What: `String::new()` is an empty growable UTF-8 buffer, borrowed mutably by the read below.
    // Why: the record's text is filled into it from the file's bytes.
    let mut text: String = String::new();
    // What: `read_to_string(&mut text)` reads the file to its end into that buffer, and `?` hands a failure to the caller.
    // Why: this is the one reader here that stops at the file's own end rather than at a bound.
    file.read_to_string(&mut text)?;
    return Ok(text);
}

/// What:
/// `pub fn read_small_bytes(path: &Path, limit: usize) -> std::io::Result<Vec<u8>>` is the first `limit` bytes of a regular file at a
/// path,
/// opened so that nothing at the path can hold the caller,
/// and a link at the path is followed.
/// Why:
/// A dependency-information file is read for its first few hundred bytes and may be megabytes long,
/// so the caller wants a prefix and not the whole file,
/// and a pipe or a device at its name must not hold the pass that reads it.
/// The bytes are returned as they are:
/// what a file names is read even when the file is not text this build can decode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readSmallBytes = (path: string, limit: number): Buffer => readFileSync(path, { flag: 'r' }).subarray(0, limit);
/// ```
pub fn read_small_bytes(
    path: &Path,
    limit: usize,
) -> io::Result<Vec<u8>> {
    let file: fs::File = open_regular(path, true)?;
    let mut bytes: Vec<u8> = Vec::new();
    file.take(u64::try_from(limit).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)?;
    return Ok(bytes);
}

/// What:
/// `pub fn read_unlinked_small_bytes(path: &Path, limit: usize) -> std::io::Result<Vec<u8>>` is `read_small_bytes` with one
/// difference:
/// a symbolic link at the path fails instead of being followed.
/// Why:
/// One question here is asked of the entry a directory holds at a name,
/// and a link at that name is not that entry:
/// the Cache Directory Tagging specification requires the tag to be an ordinary file,
/// and Cargo's own reader refuses a link before it opens anything.
/// A reader that followed one would answer the bytes of a file the directory does not hold at that name,
/// so a regular tag file replaced by a link between the entry's record and this read would be read through the link.
/// The bound and the refusal of a pipe,
/// a folder or a device are `read_small_bytes`'s own,
/// and the one flag that differs between them is the open's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readUnlinkedSmallBytes = (path: string, limit: number): Buffer => readFileSync(path, { flag: 'r', noFollow: true }).subarray(0, limit);
/// ```
pub fn read_unlinked_small_bytes(
    path: &Path,
    limit: usize,
) -> io::Result<Vec<u8>> {
    // What: `open_regular(path, false)` opens the path with `O_NOFOLLOW` and answers a `File` only when what it reached is a
    // regular file; `?` hands any other answer to the caller.
    // Why: a link at the name must come back as the failure its question answers "no tag" for, never as the bytes behind it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openRegular(path, false);
    // ```
    let file: fs::File = open_regular(path, false)?;
    // What: `bytes` is an empty growable buffer of bytes, which the read below fills.
    // Why: the bytes are returned as they are, even when the file is not text this build can decode.
    let mut bytes: Vec<u8> = Vec::new();
    // What: `file.take(u64::try_from(limit).unwrap_or(u64::MAX))` limits the read to at most `limit` bytes, and `read_to_end`
    // reads that many into the buffer; `?` hands a failure to the caller.
    // Why: the caller wants a prefix and not a file that may be megabytes long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.readSync(bytes, 0, limit, 0)
    // ```
    file.take(u64::try_from(limit).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)?;
    // What: `Ok(bytes)` is the success variant of the result, holding the bytes the read answered.
    // Why: the caller tells a link or a folder at the name from a file by the variant, and reads its prefix from this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return Ok(bytes);
}

/// What:
/// `pub fn open_regular(path: &Path, follow_links: bool) -> std::io::Result<fs::File>` is the open every reader here shares,
/// and the open a caller uses when it must hold a name rather than read it.
/// Why:
/// The readers differ in one flag and in how much they read,
/// and the flags of the open are read in one place.
/// A caller that takes a build lock on a name in a build tree opens it here too,
/// so the one rule covers both:
/// the open never waits for a writer,
/// and what it opened must be a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openRegular(path: string, followLinks: boolean): number
/// ```
pub fn open_regular(
    path: &Path,
    follow_links: bool,
) -> io::Result<fs::File> {
    let mut flags: OFlags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK;
    if !follow_links {
        flags |= OFlags::NOFOLLOW;
    }
    let opened: OwnedFd = open(path, flags, Mode::empty()).map_err(io::Error::from)?;
    let kind: FileType = FileType::from_raw_mode(fstat(&opened).map_err(io::Error::from)?.st_mode);
    if kind != FileType::RegularFile {
        return Err(io::Error::other("not a regular file"));
    }
    return Ok(fs::File::from(opened));
}

/// What:
/// `fn read_small_text_opened(path: &Path, limit: usize, follow_links: bool) -> std::io::Result<String>` is the text read both text readers
/// share.
/// Why:
/// The two differ in one flag,
/// and the length no file of its kind exceeds is checked in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSmallTextOpened(path: string, limit: number, followLinks: boolean): string
/// ```
fn read_small_text_opened(
    path: &Path,
    limit: usize,
    follow_links: bool,
) -> io::Result<String> {
    let file: fs::File = open_regular(path, follow_links)?;
    // What: `file.metadata()?.len()` is the file's own size, read from the descriptor the read is about to use.
    // Why: a file past the bound was answered with the bound alone, so a reader could not tell a record that outgrew the bound from a
    // file of another kind put at the name
    // (Medium 2 of the alpha.23 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const size = fstatSync(fd).size;
    // ```
    let size: u64 = file.metadata()?.len();
    if size > u64::try_from(limit).unwrap_or(u64::MAX) {
        return Err(io::Error::other(format!(
            "it is {size} bytes, and the most a file of its kind may be is {limit} bytes"
        )));
    }
    let mut text: String = String::new();
    file.take(u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1))
        .read_to_string(&mut text)?;
    // What: the length is checked again after the read, because a file that grew while it was read holds bytes past the bound.
    // Why: the size of a file is not a promise about how many bytes the read finds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text.length > limit) throw new Error(`it grew past the ${limit} bytes a file of its kind may be`);
    // ```
    if text.len() > limit {
        return Err(io::Error::other(format!(
            "it grew past the {limit} bytes a file of its kind may be"
        )));
    }
    return Ok(text);
}

/// What:
/// `pub fn all_hex(text: &str) -> bool` says whether every character is a hexadecimal digit.
/// Why:
/// Shard directories and unit hashes are hexadecimal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const allHex = (text: string): boolean => /^[0-9a-fA-F]*$/.test(text);
/// ```
pub fn all_hex(text: &str) -> bool {
    for character in text.chars() {
        if !character.is_ascii_hexdigit() {
            return false;
        }
    }
    return true;
}

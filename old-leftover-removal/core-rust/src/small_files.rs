//! Opening and reading a small record of a program's own without anything at its name holding the caller.

/// What:
/// `use std::fs;` imports the file system calls of the standard library.
/// Why:
/// An opened descriptor is handed on as a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::io;` imports the error type of input and output.
/// Why:
/// Every read here answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NodeJS.ErrnoException
/// ```
use std::io;

/// What:
/// `use std::io::Read;` imports the trait that gives a file its reading methods.
/// Why:
/// A bounded read is made with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readSync
/// ```
use std::io::Read;

/// What:
/// `use std::os::fd::OwnedFd;` imports a descriptor that closes itself.
/// Why:
/// The open answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a file handle
/// ```
use std::os::fd::OwnedFd;

/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// Every reader is lent a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::Path;

/// What:
/// `use rustix::fs::{FileType, Mode, OFlags, fstat, open};` imports the open and the question what kind of entry was opened.
/// Why:
/// The standard library cannot open with these flags and ask in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, constants, fstatSync } from 'node:fs';
/// ```
use rustix::fs::{
    FileType,
    Mode,
    OFlags,
    fstat,
    open,
};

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
pub fn read_small_text_opened(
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

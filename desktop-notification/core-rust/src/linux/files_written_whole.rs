//! A file that appears whole or not at all:
//! its text is written beside its place under a name of its own,
//! then renamed into the place,
//! Linux only.

/// The file and the folder calls.
/// What:
///     `std::fs` is the standard library's file module;
/// `fs::File` is an open file,
///     `Permissions` says who may read and write it.
/// Why:
///     The text is written and renamed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, rename, mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// The ways a file operation fails.
/// What:
///     `io` holds `io::Error` and `io::Result<T>`,
/// a `T` or that error.
///     `Write` is the trait that gives a file its `write_all`.
/// Why:
///     Each step can fail and the caller is told why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `NodeJS.ErrnoException`.
/// ```
use std::io::{
    self,
    Write,
};
/// The permission bits of Linux.
/// What:
///     `PermissionsExt` is a trait that adds `from_mode` to `Permissions`,
///     which takes the number `chmod` takes.
/// Why:
///     The person's file keeps the bits it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `chmod(path, 0o600)`.
/// ```
use std::os::unix::fs::PermissionsExt;
/// An owned and a borrowed path.
/// What:
///     `Path` borrows a path,
/// `PathBuf` owns one.
/// Why:
///     The record below keeps both of its paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A counter that threads share.
/// What:
///     `AtomicU32` is a whole number several threads may add to at once;
///     `Ordering` says how strictly the threads see each other's additions.
/// Why:
///     Two threads that write the same file at once each need a name of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let made = 0; // one thread, so nothing to share
/// ```
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};

/// What:
///     `static` is one value for the whole program.
///     `AtomicU32::new(0)` starts the count at zero.
/// Why:
///     It numbers the files this process writes beside their places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let made = 0;
/// ```
static MADE: AtomicU32 = AtomicU32::new(0);

/// What:
///     `Unfinished` is a text written beside its place and not yet there.
///     A `struct` is a record type.
/// Why:
///     The caller can find out that a folder takes a file before it does something else,
///     and put the file in place after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Unfinished = { temporary: string; target: string };
/// ```
pub(super) struct Unfinished {
    /// Where the text is now.
    temporary: PathBuf,
    /// Where it belongs.
    target: PathBuf,
}

/// Methods of `Unfinished`.
impl Unfinished {
    /// What:
    ///     Writes `contents` beside `target`,
    ///     making the folder if it is missing,
    ///     with the permission bits `mode`.
    ///     `&[u8]` is a borrowed list of bytes (`u8` is one byte,
    ///     0 to 255).
    ///     `io::Result<Unfinished>` is the record or an error.
    ///     With `durable` the bytes are on the disk before this returns.
    /// Why:
    ///     The rename that follows is one step,
    ///     so a reader sees the old file or the new one
    ///     and never part of one,
    ///     also when two programs write at once.
    ///     `durable` is asked for a file that nothing can make again:
    ///     without it a power loss soon after the rename could leave that file empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function writeBeside(target: string, contents: Uint8Array, mode: number, durable: boolean): Promise<Unfinished>
    /// ```
    pub(super) fn write(
        target: &Path,
        contents: &[u8],
        mode: u32,
        durable: bool,
    ) -> io::Result<Unfinished> {
        // What:     `.parent()` and `.file_name()` give the folder and the last name of a path, or nothing.
        //           `let (Some(a), Some(b)) = .. else` takes both values or leaves with an error.
        // Why:      The new file goes into the same folder, so the rename stays within one disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = dirname(target); const name = basename(target);
        // ```
        let (Some(folder), Some(name)) = (target.parent(), target.file_name()) else {
            // `io::Error::other` makes an error of a message of our own.
            return Err(io::Error::other(format!(
                "{} names no file in a folder",
                target.display()
            )));
        };
        // `?` hands an error to the caller and otherwise goes on.
        fs::create_dir_all(folder)?;
        // What:     `.to_string_lossy()` is the name as printable text. `fetch_add(1, ..)` adds one and
        //           gives the number before. The name begins with a dot and ends in `.unfinished`.
        // Why:      Nothing that lists `*.notifyrc` takes it for a channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const temporary = join(folder, `.${name}.${process.pid}.${made++}.unfinished`);
        // ```
        let temporary: PathBuf = folder.join(format!(
            ".{}.{}.{}.unfinished",
            name.to_string_lossy(),
            std::process::id(),
            MADE.fetch_add(1, Ordering::SeqCst),
        ));
        // What:     `create_new` makes the file and fails when one is there.
        // Why:      Nothing that is there is written through, a link included.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = await open(temporary, 'wx');
        // ```
        let mut file: fs::File = fs::File::create_new(&temporary)?;
        // From here on, leaving this function early removes the new file again (see `drop`).
        let unfinished = Unfinished {
            temporary,
            target: target.to_path_buf(),
        };
        file.set_permissions(fs::Permissions::from_mode(mode))?;
        file.write_all(contents)?;
        if durable {
            // `sync_data` is `fdatasync`: it returns once the bytes are on the disk.
            file.sync_data()?;
        }
        // `Ok` is the success case of `Result`.
        return Ok(unfinished);
    }

    /// Renames the file into its place,
    /// replacing what was there.
    pub(super) fn put_in_place(self) -> io::Result<()> {
        // `self` without `&` takes the record; it is dropped when this ends, and finds nothing to remove.
        return fs::rename(&self.temporary, &self.target);
    }
}

/// What:
///     `Drop` runs when a value goes out of scope,
///     as a `finally` block would.
/// Why:
///     A failure between the writing and the renaming leaves no file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { rmSync(this.temporary, { force: true }); }
/// ```
impl Drop for Unfinished {
    /// Removes the file that was not put in place.
    fn drop(&mut self) {
        // What:     `if let Err(error) = .. && ..` runs the block for a failure other than
        //           "there is no such file", which is the case after the rename.
        // Why:      A leftover that could not be removed is worth a line in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmSync(this.temporary); } catch (error) { if (error.code !== 'ENOENT') log.debug(error); }
        // ```
        if let Err(error) = fs::remove_file(&self.temporary)
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::debug!(%error, file = %self.temporary.display(), "an unfinished file could not be removed");
        }
    }
}

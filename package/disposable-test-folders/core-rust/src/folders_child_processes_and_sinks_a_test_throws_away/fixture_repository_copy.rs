//! What:
//!  The one way a control copies a fixture's Git repository:
//!  a walk that keeps every entry's bytes,
//!  permission bits,
//!  times and symbolic links,
//!  and that leaves out an entry which goes while the copy reads it instead of failing.
//! Why:
//!  `cp --archive` fails the whole copy on a file that is gone between the listing of its directory and its own read,
//!  and a fixture repository is copied while the fixture's own Git may still be finishing a run in it:
//!  `git commit` starts `git maintenance run --auto` in that repository
//! (`builtin/commit.c:1965` of Git 2.56.1),
//!  that run holds `<object database>/maintenance.lock` for its whole life
//! (`builtin/gc.c:1398` and `:1401` name the path and take the lock,
//!  and `:1434` rolls it back),
//!  so the lock comes and goes under a copy.
//!  Issue 6685 is that window met once:
//!  on a GitHub-hosted runner a control's copy failed with
//!  `cp: cannot stat '<fixture>/.git/objects/maintenance.lock': No such file or directory`,
//!  and passed in the next run.
//!  A fixture's repository is a scratch copy whose whole point is to be read while its own Git works in it,
//!  so an entry that goes is not an error of the copy,
//!  which is what this crate's own tree pass says as well
//! (`subvolume_sync_pass_state_and_checks.rs`'s `vanished_is_counted`).
//!  Both test targets include this file,
//!  because the copy is one behaviour and two copies could drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! copyAFixtureRepository(from, to); // a file listed and then gone is named and left out, never a failure
//! ```

/// What:
///  `CString` is a byte string with a terminating zero byte,
///  the one shape a C function takes text in;
///  its siblings are `String` (UTF-8 only) and `&[u8]` (which C cannot take).
/// Why:
///  A symbolic link's own path goes to `utimensat`,
///  and a path that is not UTF-8 must travel as its own bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no separate type: a string is a string
/// ```
use std::ffi::CString;

/// What:
///  `File` is an open file or directory this process holds,
///  `Metadata` is the answer one stat call gives about an entry:
///  its type,
///  its permission bits,
///  its times and its size,
///  and `FileType` is the part of that answer that says which of those it is.
/// Why:
///  The copy keeps its destination open while it writes and then hands the open handle to the two calls that give the
///  copy its mode and times,
///  and it reads the original's metadata before it opens anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const file = await open(path); const stats = await lstat(path); const kind = stats.isDirectory();
/// ```
use std::fs::{
    File,
    FileType,
    Metadata,
};

/// What:
///  `io` is the standard library's module of input and output,
///  and its `copy` moves every byte from one reader to one writer.
/// Why:
///  The bytes of each file come through it,
///  and its `ErrorKind::NotFound` is how the copy tells an entry that went from an entry it could not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await pipeline(readable, writable)
/// ```
use std::io;

/// What:
///  `OsStrExt` adds `as_bytes`,
///  which reads a path as the raw bytes the kernel takes;
///  its sibling is `to_str`,
///  which refuses bytes that are not UTF-8.
/// Why:
///  The path of a link goes to a C function as bytes,
///  so a fixture folder whose name is not UTF-8 still has its links copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(path) — Node's paths are byte strings too
/// ```
use std::os::unix::ffi::OsStrExt;

/// What:
///  `MetadataExt` adds `mode`,
///  `atime`,
///  `mtime` and their nanoseconds to `Metadata`;
///  `symlink` makes a symbolic link,
///  whose siblings are `hard_link` (a second name for one file) and `rename`.
/// Why:
///  `cp --archive` keeps a link as a link,
///  and the mode and the times are what Git compares when it decides whether a copied checkout is still clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await symlink(target, path); const mode = stats.mode; const times = [stats.atimeNs, stats.mtimeNs];
/// ```
use std::os::unix::fs::{
    MetadataExt,
    symlink,
};

/// What:
///  `AsRawFd` turns an open `File` into the number the kernel names it by,
///  which is the only thing `fchmod` and `futimens` take;
///  its sibling is `AsFd`,
///  which hands out a borrowed descriptor the standard library owns.
/// Why:
///  The copy sets the mode and the times on the descriptor it has just written,
///  so no other program can swap the path between the write and those calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const fd = fileHandle.fd;
/// ```
use std::os::unix::io::AsRawFd;

/// What:
///  `Path` is a borrowed file-system path (TS's `string` when it names a file),
///  and `PathBuf` is the owned form this code builds;
///  the siblings are `OsStr` for a bare name and `OsString` for an owned one.
/// Why:
///  The copy is given two borrowed paths and builds one owned path per entry it lists,
///  which is what the recursion hands on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A step a copy takes between listing a directory's entries and reading them,
///  handed the directory it has just listed.
/// Why:
///   A control of what a copy meets needs a point inside the copy where it can change the source,
///  and a clock is no such point:
///  the runner's failure was one listing that was already stale when the file it named was read.
///  No fixture copy passes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AfterAListing = (listed: string) => void;
/// ```
pub(crate) type AfterAListing<'a> = &'a mut dyn FnMut(&Path);

/// What:
///  Copy the repository at `from` to `to`,
///  keeping every entry's bytes,
///  permission bits,
///  times and symbolic links,
///  and leaving out an entry that goes before it is read.
/// Why:
///   The clean checkout a control compares against,
///  or the second copy of a fixture's repository,
///  has to be the repository the fixture's Git made.
///  `after_a_listing` is the only step a control adds,
///  and every fixture copy passes `None`.
/// # Panics
///  When an entry cannot be read or written for any reason but going away,
///  with the path it failed at and the operating system's words;
///  and when the source holds something that is not a file,
///  a directory or a symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyAFixtureRepository(repo, copy, undefined);
/// copyAFixtureRepository(repo, copy, (listed) => { /* a control acts here */ });
/// ```
pub fn copy_a_fixture_repository(
    from: &Path,
    to: &Path,
    after_a_listing: Option<AfterAListing<'_>>,
) {
    // The walk and the step a control installed travel together, because each nested copy borrows the step.
    let mut copy: TheCopy<'_> = TheCopy {
        after_a_listing,
    };
    copy.one_entry(from, to);
}

/// What:
///  The copy as it runs:
///  the step a control installed,
///  if any.
/// Why:
///  The step is a `FnMut` and each nested copy borrows it,
///  so it has to live in one place for the whole walk rather than in an argument of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheCopy { afterAListing?: (listed: string) => void; }
/// ```
struct TheCopy<'a> {
    /// The step between a listing and the reading of its entries,
    /// or nothing for a fixture copy.
    after_a_listing: Option<AfterAListing<'a>>,
}

impl TheCopy<'_> {
    /// What:
    ///  Copy one entry,
    ///  whatever it is,
    ///  and do nothing when it has gone.
    /// Why:
    ///  Every entry of the tree is decided here,
    ///  so one listing that went stale costs one entry and never the copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneEntry(from: string, to: string) { const stats = lstat(from); if (stats.isSymbolicLink()) oneLink(...); }
    /// ```
    fn one_entry(
        &mut self,
        from: &Path,
        to: &Path,
    ) {
        // The type and the metadata in one call that never follows a symbolic link, which is what a copy of a link needs.
        let original: Metadata = match std::fs::symlink_metadata(from) {
            Ok(found) => found,
            Err(error) if went(&error) => {
                return self.say_what_went(from);
            }
            Err(error) => {
                panic!("the copy of {from:?} could not read {to:?}'s own entry: {error}");
            }
        };
        let kind: FileType = original.file_type();
        if kind.is_symlink() {
            self.one_link(from, to, &original);
            return;
        }
        if kind.is_dir() {
            self.one_directory(from, to, &original);
            return;
        }
        if kind.is_file() {
            self.one_file(from, to, &original);
            return;
        }
        panic!(
            "the copy of {from:?} met an entry at {to:?} that is neither a file, a directory nor a symbolic link; a fixture repository holds no such entry and this copy cannot make one"
        );
    }

    /// What:
    ///  Copy one directory:
    ///  make the copy's own,
    ///  list the original's entries,
    ///  hand that listing to a control's step,
    ///  copy each entry,
    ///  and only then give the directory its mode and times.
    /// Why:
    ///  The listing is read before any entry is,
    ///  which is the window in which a file that goes is lost,
    ///  and writing the entries changes the directory's own times,
    ///  so those come last.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneDirectory(from, to, original) { mkdir(to); const names = readdir(from); step?.(from); for (const name of names) oneEntry(join(from,name), join(to,name)); attributes(to, original); }
    /// ```
    fn one_directory(
        &mut self,
        from: &Path,
        to: &Path,
        original: &Metadata,
    ) {
        if let Err(error) = std::fs::create_dir(to) {
            panic!("the copy of {from:?} could not make {to:?}: {error}");
        }
        let listing: std::fs::ReadDir = match std::fs::read_dir(from) {
            Ok(found) => found,
            Err(error) if went(&error) => {
                return self.say_what_went(from);
            }
            Err(error) => {
                panic!("the copy of {from:?} could not read its listing: {error}");
            }
        };
        // The names first, so a step is handed the listing as it was and the entries are read after that step has acted.
        let mut names: Vec<PathBuf> = Vec::new();
        for entry in listing {
            match entry {
                Ok(one) => names.push(one.file_name().into()),
                Err(error) if went(&error) => {
                    return self.say_what_went(from);
                }
                Err(error) => {
                    panic!("the copy of {from:?} could not read one name of its listing: {error}");
                }
            }
        }
        if let Some(step) = self.after_a_listing.as_mut() {
            step(from);
        }
        for name in names {
            // Each listed name is read after the listing, which is where an entry that went is met.
            self.one_entry(from.join(&name).as_path(), to.join(&name).as_path());
        }
        // The directory's own attributes last, because the entries written above moved its times.
        let made: File = match File::open(to) {
            Ok(found) => found,
            Err(error) => panic!("the copy of {from:?} could not reopen {to:?}: {error}"),
        };
        self.give_the_attributes_of(&made, original);
    }

    /// What:
    ///  Copy one file's bytes and then its permission bits and times.
    /// Why:
    ///  The bytes first and the attributes second,
    ///  because writing the bytes changes the times the copy is about to be given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneFile(from, to, original) { const source = open(from); const copy = create(to); pipeline(source, copy); fchmod(copy.fd, original.mode); futimens(copy.fd, original.times); }
    /// ```
    fn one_file(
        &mut self,
        from: &Path,
        to: &Path,
        original: &Metadata,
    ) {
        let mut source: File = match File::open(from) {
            Ok(found) => found,
            Err(error) if went(&error) => {
                return self.say_what_went(from);
            }
            Err(error) => {
                panic!("the copy of {from:?} could not open it: {error}");
            }
        };
        let mut copy: File = match File::create(to) {
            Ok(found) => found,
            Err(error) => panic!("the copy of {from:?} could not make {to:?}: {error}"),
        };
        if let Err(error) = io::copy(&mut source, &mut copy) {
            panic!("the copy of {from:?} could not write {to:?}: {error}");
        }
        self.give_the_attributes_of(&copy, original);
    }

    /// What:
    ///  Copy one symbolic link as a link,
    ///  pointing where the original points,
    ///  and then give it the original's times.
    /// Why:
    ///  A link keeps its own relative target,
    ///  so the copy resolves inside the copy;
    ///  and it has no permission bits of its own,
    ///  so only the calls on its own path apply.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneLink(from, to, original) { const target = readlink(from); symlink(target, to); lutimes(to, original.times); }
    /// ```
    fn one_link(
        &mut self,
        from: &Path,
        to: &Path,
        original: &Metadata,
    ) {
        // Where the original points, as the path it holds, never as the path that path resolves to.
        let target: PathBuf = match std::fs::read_link(from) {
            Ok(found) => found,
            Err(error) if went(&error) => {
                return self.say_what_went(from);
            }
            Err(error) => {
                panic!("the copy of {from:?} could not read the link: {error}");
            }
        };
        if let Err(error) = symlink(&target, to) {
            panic!("the copy of {from:?} could not make the link {to:?}: {error}");
        }
        // The link's own path as the bytes a C function takes; a path holds no zero byte, so this never fails.
        let name: CString = match CString::new(to.as_os_str().as_bytes()) {
            Ok(found) => found,
            Err(error) => panic!("the copy of {from:?} cannot address the link {to:?}: {error}"),
        };
        let times: [libc::timespec; 2] = times_of(original);
        // SAFETY: `name` is a zero-terminated path alive for the call and `times` holds two values alive for it;
        // `AT_SYMLINK_NOFOLLOW` makes the call act on the link itself.
        let outcome: libc::c_int = unsafe {
            libc::utimensat(
                libc::AT_FDCWD,
                name.as_ptr(),
                times.as_ptr(),
                libc::AT_SYMLINK_NOFOLLOW,
            )
        };
        if outcome != 0 {
            panic!(
                "the copy of {from:?} could not give the link {to:?} its times: {}",
                io::Error::last_os_error()
            );
        }
    }

    /// What:
    ///  Give the open copy the original's permission bits and then its times.
    /// Why:
    ///  The mode first,
    ///  because a mode that drops the write bit is the state the copy is finished in,
    ///  and the times last,
    ///  because changing the mode moves the change time and not the modification time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function attributes(copy: FileHandle, original: Stats) { fchmod(copy.fd, original.mode & 0o7777); futimens(copy.fd, original.times); }
    /// ```
    fn give_the_attributes_of(
        &self,
        copy: &File,
        original: &Metadata,
    ) {
        // SAFETY: `copy` is an open descriptor alive for the call, and the mode is one `fchmod` takes.
        let changed: libc::c_int = unsafe {
            libc::fchmod(
                copy.as_raw_fd(),
                (original.mode() & 0o7777) as libc::mode_t,
            )
        };
        if changed != 0 {
            panic!(
                "the copy could not take the permission bits {:o}: {}",
                original.mode() & 0o7777,
                io::Error::last_os_error()
            );
        }
        let times: [libc::timespec; 2] = times_of(original);
        // SAFETY: `copy` is an open descriptor alive for the call and `times` holds two values alive for it.
        let set: libc::c_int = unsafe { libc::futimens(copy.as_raw_fd(), times.as_ptr()) };
        if set != 0 {
            panic!(
                "the copy could not take its times: {}",
                io::Error::last_os_error()
            );
        }
    }

    /// What:
    ///  Say which entry the copy left out,
    ///  and go on.
    /// Why:
    ///  The copy that left it out still passes,
    ///  and a person reading the run's output has to be able to tell a copy that raced from one that did not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`a fixture copy left out ${from}: it went between the listing and the reading`);
    /// ```
    fn say_what_went(
        &self,
        from: &Path,
    ) {
        eprintln!(
            "a fixture copy left out {from:?}: it went between the listing of its directory and the reading of it"
        );
    }
}

/// What:
///  Whether a failed read found the entry gone rather than unreadable.
/// Why:
///  An entry removed after its directory was listed is not an error of the copy,
///  while every other failure (a permission,
///  a read error,
///  a full disk) is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const went = (error) => error?.code === 'ENOENT';
/// ```
fn went(error: &io::Error) -> bool {
    return error.kind() == io::ErrorKind::NotFound;
}

/// What:
///  The access and modification times of an entry,
///  to the nanosecond,
///  in the shape `futimens` and `utimensat` take.
/// Why:
///  Git compares a working tree's modification time against the one its index recorded,
///  so a copy whose times moved would read as edited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const times = [{ sec: stats.atimeSec, nsec: stats.atimeNs }, { sec: stats.mtimeSec, nsec: stats.mtimeNs }];
/// ```
fn times_of(original: &Metadata) -> [libc::timespec; 2] {
    return [
        libc::timespec {
            tv_sec: original.atime(),
            tv_nsec: original.atime_nsec(),
        },
        libc::timespec {
            tv_sec: original.mtime(),
            tv_nsec: original.mtime_nsec(),
        },
    ];
}

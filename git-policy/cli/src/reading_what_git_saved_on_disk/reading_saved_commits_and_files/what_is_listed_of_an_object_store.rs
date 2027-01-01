//! What:
//!  What the object reader has listed of one object store:
//!  its object directories,
//!  its packs,
//!  and how it lists them again when an object is in none of them.
//! Why:
//!  A pack that arrives after the listing (a `git repack`,
//!  the maintenance that runs after a commit,
//!  a fetch) holds objects
//!  that were loose a moment ago,
//!  so "not in the listed packs and not loose" is not yet "missing".
//!  Git answers the same way:
//!  a lookup that finds nothing reads the pack folder again and looks a second time
//!  (`odb.c`,
//!  `OBJECT_INFO_SECOND_READ`,
//!  and `odb/source-packed.c` of Git 2.56.1).
//!  Git does so for every object it does not find unless the caller says the answer may be rough (`OBJECT_INFO_QUICK`);
//!  this reader instead lists again only when a folder it listed,
//!  or a file naming further stores,
//!  has changed since its last look,
//!  so many missing objects cost one listing and a stat each.
//!  A change is told by the modification time,
//!  which the kernel takes from its timer tick,
//!  so two changes within one tick leave one time.
//!  A time that was still young when it was recorded is therefore not trusted,
//!  and the next missing object lists once more (`SETTLED_AFTER`).
//!  Git does the same with a file written in the instant of its index ("racily clean",
//!  `read-cache.c`,
//!  `is_racy_timestamp`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let listed = listNow(objects); // { roots, packs }
//! if (lookup(listed) === NOWHERE && lookAgain(listed)) lookup(listed);
//! ```

#![cfg(unix)]

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::Pack;
/// Import the positioned read of a pack's files.
/// What:
///     `read_at` reads exactly so many bytes of an open file from a position,
///     and answers nothing when it cannot.
/// Why:
///     Judging an index takes its first table only,
///     never the whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAt } from './reading_a_pack_file';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::read_at;
/// Import the open file.
/// What:
///     `File` is an open file of the standard library;
///     it closes itself when the variable goes away.
/// Why:
///     An index that failed to open as a pack is opened again to see why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::fs::File;
/// Import the kind of a failed file operation.
/// What:
///     `ErrorKind` names why an operation failed:
/// not found,
///     permission denied and so on.
/// Why:
///     An index that may not be opened is judged apart from one that failed for a passing reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `(error as NodeJS.ErrnoException).code === 'ENOENT'`
/// ```
use std::io::ErrorKind;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
/// Import a length of time.
/// What:
///     `Duration` is a span of time,
///     unlike `SystemTime`,
///     which is a moment.
/// Why:
///     The age a folder's time needs before it is trusted is a span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;
use std::time::SystemTime;

/// How many alternate object directories deep the reader follows `info/alternates`.
///  Exempt from a citation under `LQM` (class:
/// reader fallback):
/// a file,
/// chain or count past this bound makes the reader decline and real Git answer,
/// so a Git start is added and no result changes.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
///  open to the owner's veto.
const ALTERNATE_DEPTH_LIMIT: usize = 5;

/// The largest `info/alternates` file the reader looks at.
///  Exempt from a citation under `LQM` (class:
/// reader fallback):
/// a file,
/// chain or count past this bound makes the reader decline and real Git answer,
/// so a Git start is added and no result changes.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
///  open to the owner's veto.
const ALTERNATES_LIMIT: u64 = 1 << 20;

/// What:
///     How old the modification time of a listed place must be,
///     when it is recorded,
///     to tell a later change apart.
///     `Duration::from_millis(100)` is a span of 100 milliseconds.
/// Why:
///     A change within the same timer tick as the recorded one leaves the time as it was.
///     The longest tick Linux can be built with is 10 ms (`kernel/Kconfig.hz`:
///     100,
///     250,
///     300 or 1000 ticks a second),
///     and this is ten of them.
///     A larger value costs listings for a little longer after a change and changes no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLED_AFTER_MS = 100;
/// ```
const SETTLED_AFTER: Duration = Duration::from_millis(100);

/// The bytes of the table of counts an index starts with:
/// 256 numbers of four bytes.
const FANOUT_LENGTH: u64 = 256 * 4;

/// The bytes before that table in an index of version 2:
/// the signature and the version.
const VERSION_TWO_HEADER_LENGTH: u64 = 8;

#[cfg(test)]
thread_local! {
    /// How many pack folders the readers of this thread have listed,
    /// counted by the controls only.
    static PACK_FOLDER_LISTINGS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// How many packs the readers of this thread have tried to open,
    /// counted by the controls only.
    static PACK_OPENS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Counts one pack folder listed,
/// for the controls;
/// the release executable counts nothing.
#[cfg(test)]
fn note_pack_folder_listing() {
    PACK_FOLDER_LISTINGS.set(PACK_FOLDER_LISTINGS.get() + 1);
}

/// The release executable does not count listings.
#[cfg(not(test))]
fn note_pack_folder_listing() {}

/// Counts one pack opened,
/// for the controls;
/// the release executable counts nothing.
#[cfg(test)]
fn note_pack_open() {
    PACK_OPENS.set(PACK_OPENS.get() + 1);
}

/// The release executable does not count pack opens.
#[cfg(not(test))]
fn note_pack_open() {}

/// The pack folders the readers of this thread have listed so far.
#[cfg(test)]
pub(crate) fn pack_folder_listings() -> u64 {
    return PACK_FOLDER_LISTINGS.with(std::cell::Cell::get);
}

/// The packs the readers of this thread have tried to open so far.
#[cfg(test)]
pub(crate) fn pack_opens() -> u64 {
    return PACK_OPENS.with(std::cell::Cell::get);
}

/// What a look for an object decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Looked<T> = { nowhere: true } | { held: T | undefined };
/// ```
pub(crate) enum Looked<T> {
    /// A pack lists it or a loose file stands for it;
    /// the value is the answer,
    /// or nothing when it cannot be rebuilt.
    Held(Option<T>),
    /// No listed pack names it and no loose file stands for it.
    Nowhere,
}

/// What looking at the store again did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LookedAgain = 'listed-anew' | 'nothing-changed' | 'could-not-list';
/// ```
pub(crate) enum LookedAgain {
    /// The store was listed anew,
    /// so a second look can find more.
    ListedAnew,
    /// Nothing has changed since the last listing,
    /// so a second look would find what the first did.
    NothingChanged,
    /// The store could not be listed,
    /// so whether the object is there is not known.
    CouldNotList,
}

/// The modification times of the places a listing read,
/// in one order;
/// `None` for a place that is not there.
type Stamps = Vec<Option<SystemTime>>;

/// What the reader has listed of one store.
#[derive(Debug)]
pub(crate) struct Listed {
    /// The object directories,
    /// the repository's own first.
    pub(crate) roots: Vec<PathBuf>,
    /// Every pack opened so far,
    ///  by the path of its index.
    ///  A pack a repack removed stays:
    ///  its files are held open and its objects still read,
    ///  as Git keeps them.
    pub(crate) packs: Vec<(PathBuf, Rc<Pack>)>,
    /// How the places stood before the last listing a missing object asked for;
    /// `None` until one did,
    /// and when one of them had changed too shortly before it for its time to tell a later change.
    stamps: Option<Stamps>,
}

/// The extra object directories `objects/info/alternates` names;
/// `None` when the file cannot be read.
pub(crate) fn alternates_of(
    root: &Path,
    depth: usize,
    found: &mut Vec<PathBuf>,
) -> Option<()> {
    if depth > ALTERNATE_DEPTH_LIMIT {
        return None;
    }
    let file: PathBuf = root.join("info/alternates");
    // A bounded read of a regular file: a link, a pipe or a huge file is left to Git.
    let text: String = match read_regular_file(&file, ALTERNATES_LIMIT) {
        Ok(bytes) => String::from_utf8(bytes).ok()?,
        Err(ReadRefusal::Missing) => return Some(()),
        Err(_) => return None,
    };
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('"') || line.contains('\\') {
            return None;
        }
        let target: PathBuf = std::fs::canonicalize(root.join(line)).ok()?;
        if found.contains(&target) {
            continue;
        }
        found.push(target.clone());
        alternates_of(target.as_path(), depth + 1, found)?;
    }
    return Some(());
}

/// The object directory `own` and every one its alternates name.
fn roots_of(own: &Path) -> Option<Vec<PathBuf>> {
    let mut roots: Vec<PathBuf> = vec![own.to_path_buf()];
    alternates_of(own, 0, &mut roots)?;
    return Some(roots);
}

/// When the pack folder and the alternates file of each root were last changed.
fn stamps_of(roots: &[PathBuf]) -> Stamps {
    let mut stamps: Stamps = Vec::new();
    for root in roots {
        for place in ["pack", "info/alternates"] {
            let stamp: Option<SystemTime> = match std::fs::metadata(root.join(place)) {
                Ok(metadata) => metadata.modified().ok(),
                Err(_) => None,
            };
            stamps.push(stamp);
        }
    }
    return stamps;
}

/// What:
///     Whether a place was changed so shortly before `now` that another change could leave its time as it is.
///     `&[Option<SystemTime>]` lends the list of times;
///     `.iter().flatten()` walks the ones that are there and skips each `None`.
///     `duration_since` answers an error for a time ahead of `now`,
///     which counts as young too,
///     as Git counts it.
/// Why:
///     Such a time must not be what says "nothing has changed".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stamps.filter(Boolean).some((stamp) => now - stamp < SETTLED_AFTER_MS)
/// ```
fn any_is_young(
    stamps: &[Option<SystemTime>],
    now: SystemTime,
) -> bool {
    for stamp in stamps.iter().flatten() {
        // `match` takes the age out, or meets the error of a time ahead of `now`.
        match now.duration_since(*stamp) {
            Ok(age) if age >= SETTLED_AFTER => {}
            Ok(_) | Err(_) => return true,
        }
    }
    return false;
}

/// Opens every pack of `roots` that `packs` does not hold yet;
///  `None` for a folder or a pack this reader cannot read.
///  A pack that is listed and gone when it is opened was removed by a repack,
///  which wrote its objects elsewhere first,
///  so it is passed over:
///  the look a missing object asks for finds the new pack.
fn open_the_packs_not_held(
    roots: &[PathBuf],
    hash_length: usize,
    packs: &mut Vec<(PathBuf, Rc<Pack>)>,
) -> Option<()> {
    for root in roots {
        note_pack_folder_listing();
        let listing = match std::fs::read_dir(root.join("pack")) {
            Ok(listing) => listing,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        for entry in listing {
            let path: PathBuf = entry.ok()?.path();
            if path.extension() != Some(std::ffi::OsStr::new("idx")) || holds(packs, path.as_path())
            {
                continue;
            }
            open_one(path, hash_length, packs)?;
        }
    }
    return Some(());
}

/// Whether `packs` already holds the pack whose index is at `path`.
fn holds(
    packs: &[(PathBuf, Rc<Pack>)],
    path: &Path,
) -> bool {
    for (held, _) in packs {
        if held.as_path() == path {
            return true;
        }
    }
    return false;
}

/// What:
///     Opens the pack whose index is at `path` into `packs`.
///     A pack that is gone,
///     or whose index Git refuses too,
///     is passed over;
///     `None` when it is there and this reader cannot read what Git may.
/// Why:
///     A killed `git repack` leaves files such as `.tmp-<pid>-pack-<hash>.idx`,
///     and one broken neighbor must not take every other pack with it.
///     Git 2.56.1 does not look at the name:
///     every `.idx` of the pack folder is a pack (`odb/source-packed.c`,
///     `prepare_pack`):
///
///     ```c
///     if (strip_suffix_mem(full_name, &base_len, ".idx") &&
///         !(data->source->midx &&
///           midx_contains_pack(data->source->midx, file_name))) {
///     ```
///
///     It opens the index at the first lookup,
///     and one it cannot open holds nothing while the other packs are asked (`packfile.c`,
///     `find_pack_entry_one`,
///     after `open_pack_index` printed its `error:`):
///
///     ```c
///     if (!index) {
///         if (open_pack_index(p))
///             return 0;
///     }
///     ```
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openOne({ path, hashLength, packs }): true | undefined
/// ```
fn open_one(
    path: PathBuf,
    hash_length: usize,
    packs: &mut Vec<(PathBuf, Rc<Pack>)>,
) -> Option<()> {
    note_pack_open();
    match Pack::open(path.as_path(), hash_length) {
        Some(pack) => packs.push((path, Rc::new(pack))),
        None => {
            if is_there(path.with_extension("pack").as_path())
                && !git_refuses_the_index(path.as_path(), hash_length)
            {
                return None;
            }
        }
    }
    return Some(());
}

/// What:
///     Whether Git would refuse the index at `path` as well:
///     it cannot be opened,
///     or fails the checks of `check_packed_git_idx` and `load_idx` (`packfile.c` of Git 2.56.1):
///     too small,
///     a version other than 2 behind the signature,
///     counts that go down,
///     or a size its count does not allow.
/// Why:
///     This reader reads version 2 only,
///     while Git also reads version 1,
///     which has no signature.
///     Passing over a pack Git can read would call its objects missing,
///     so only a refused one is passed over.
///     A failure that may pass (too many open files) refuses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitRefusesTheIndex({ path, hashLength }): boolean
/// ```
fn git_refuses_the_index(
    path: &Path,
    hash_length: usize,
) -> bool {
    // `match` takes the open file out, or looks at why there is none; `matches!` asks "is it one of these?".
    let index: File = match File::open(path) {
        Ok(index) => index,
        Err(error) => {
            return matches!(
                error.kind(),
                ErrorKind::NotFound | ErrorKind::PermissionDenied
            );
        }
    };
    // `let ... else` takes the value out, or runs the block that leaves.
    let Ok(metadata) = index.metadata() else {
        return false;
    };
    let length: u64 = metadata.len();
    // `as u64` widens the length of a name to the type of file lengths.
    let trailer: u64 = 2 * hash_length as u64;
    if length < FANOUT_LENGTH + trailer {
        return true;
    }
    // `&index` lends the open file; the smallest index that got here holds these bytes.
    let Some(start) = read_at(
        &index,
        0,
        (VERSION_TWO_HEADER_LENGTH + FANOUT_LENGTH) as usize,
    ) else {
        return false;
    };
    // `b"\xfftOc"` is four bytes written as text; an index without them is of version 1.
    let signed: bool = start.starts_with(b"\xfftOc");
    // `start[4..8]` is the four bytes from the fifth: the version.
    if signed && start[4..8] != [0, 0, 0, 2] {
        return true;
    }
    let table: usize = if signed {
        VERSION_TWO_HEADER_LENGTH as usize
    } else {
        0
    };
    let mut count: u64 = 0;
    // `as_chunks::<4>().0` cuts the table into pieces of four bytes, one number each, highest byte first.
    for word in start[table..table + FANOUT_LENGTH as usize]
        .as_chunks::<4>()
        .0
    {
        let next: u64 = u64::from(u32::from_be_bytes(*word));
        if next < count {
            return true;
        }
        count = next;
    }
    if !signed {
        // Version 1: the table, a name and a four-byte offset for each object, and two checksums.
        return length != FANOUT_LENGTH + trailer + count * (hash_length as u64 + 4);
    }
    // Version 2: a name, a CRC and an offset for each object, and at most one eight-byte offset for each but one.
    let least: u64 =
        VERSION_TWO_HEADER_LENGTH + FANOUT_LENGTH + trailer + count * (hash_length as u64 + 8);
    // `saturating_sub` stops at zero where plain `-` would fail for an empty index.
    let most: u64 = least + count.saturating_sub(1) * 8;
    return length < least || length > most;
}

/// Whether something stands at `path`;
/// a look that fails for another reason than absence counts as standing.
pub(crate) fn is_there(path: &Path) -> bool {
    return match std::fs::symlink_metadata(path) {
        Ok(_) => true,
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    };
}

/// The object directories and packs of the store whose own directory is `own`,
/// as they stand now.
pub(crate) fn list_now(
    own: &Path,
    hash_length: usize,
) -> Option<Listed> {
    let roots: Vec<PathBuf> = roots_of(own)?;
    let mut packs: Vec<(PathBuf, Rc<Pack>)> = Vec::new();
    open_the_packs_not_held(roots.as_slice(), hash_length, &mut packs)?;
    return Some(Listed {
        roots,
        packs,
        stamps: None,
    });
}

impl Listed {
    /// What:
    ///  Lists the store again for an object that was found nowhere,
    ///  unless nothing has changed since the last such listing.
    /// Why:
    ///  The first missing object always lists:
    ///  the listing made when the reader was opened has no stamps to compare with,
    ///  so an ordinary read pays for none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookAgain(ownObjects, hashLength): LookedAgain
    /// ```
    pub(crate) fn look_again(
        &mut self,
        own: &Path,
        hash_length: usize,
    ) -> LookedAgain {
        if let Some(seen) = &self.stamps
            && *seen == stamps_of(self.roots.as_slice())
        {
            return LookedAgain::NothingChanged;
        }
        let Some(named) = roots_of(own) else {
            return LookedAgain::CouldNotList;
        };
        // The stamps are taken before the alternates are read again and the folders listed, so a change during either
        //  differs from them and is listed for by the next missing object.
        let stamps: Stamps = stamps_of(named.as_slice());
        // The clock is read before the folders are, so a time old enough now had its tick over before the listing.
        let young: bool = any_is_young(stamps.as_slice(), SystemTime::now());
        let Some(roots) = roots_of(own) else {
            return LookedAgain::CouldNotList;
        };
        if open_the_packs_not_held(roots.as_slice(), hash_length, &mut self.packs).is_none() {
            return LookedAgain::CouldNotList;
        }
        self.roots = roots;
        // `None` keeps nothing to compare with, so the next missing object lists again.
        self.stamps = if young { None } else { Some(stamps) };
        return LookedAgain::ListedAnew;
    }
}

#[cfg(test)]
#[path = "what_is_listed_of_an_object_store_tests.rs"]
mod tests;

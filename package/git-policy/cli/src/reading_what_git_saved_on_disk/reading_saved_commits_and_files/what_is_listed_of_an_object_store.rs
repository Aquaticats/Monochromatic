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
//!  so on a file system that stamps a change no finer than its timer tick,
//!  a pack
//!  that arrives within the tick of the listing that followed an earlier change is not seen until the folder changes again.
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
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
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
    /// `None` until one did.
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

/// Opens the pack whose index is at `path` into `packs`;
/// `None` when it is there and this reader cannot read it.
fn open_one(
    path: PathBuf,
    hash_length: usize,
    packs: &mut Vec<(PathBuf, Rc<Pack>)>,
) -> Option<()> {
    note_pack_open();
    match Pack::open(path.as_path(), hash_length) {
        Some(pack) => packs.push((path, Rc::new(pack))),
        None => {
            if is_there(path.as_path()) && is_there(path.with_extension("pack").as_path()) {
                return None;
            }
        }
    }
    return Some(());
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
        let Some(roots) = roots_of(own) else {
            return LookedAgain::CouldNotList;
        };
        if open_the_packs_not_held(roots.as_slice(), hash_length, &mut self.packs).is_none() {
            return LookedAgain::CouldNotList;
        }
        self.roots = roots;
        self.stamps = Some(stamps);
        return LookedAgain::ListedAnew;
    }
}

#[cfg(test)]
#[path = "what_is_listed_of_an_object_store_tests.rs"]
mod tests;

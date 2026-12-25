//! What:
//!  The object database of one repository read in process:
//! loose objects,
//! packs and alternates.
//! Why:
//!  A lookup that finds the object answers exactly what `git cat-file` would print for it;
//!  an object found nowhere is looked for a second time after the store was listed again
//! (`what_is_listed_of_an_object_store.rs`);
//!  a lookup that does not (missing,
//! corrupt,
//! too large,
//! replaced by a `refs/replace` ref,
//! in a shallow or grafted history,
//! kept in a ref store this reader does not scan) returns `None`,
//! and the caller asks Git,
//! which words the failure or fetches a promised object itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const odb = openObjectDatabase(commonDir, format); const object = odb.read(name); // undefined: ask Git
//! ```

#![cfg(unix)]

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::applying_a_git_delta::BaseByName;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    OBJECT_SIZE_LIMIT,
    RawObject,
    name_length,
    note_bytes_read,
    parse_loose,
    to_hex,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::Pack;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::what_is_listed_of_an_object_store::{
    Listed,
    Looked,
    LookedAgain,
    is_there,
    list_now,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::{
    refs_or_objects_are_elsewhere,
    the_repository_moved_its_refs_or_objects,
};
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// The largest `packed-refs` file the reader scans for replace refs.
///  Exempt from a citation under `LQM` (class:
/// reader fallback):
/// a file,
/// chain or count past this bound makes the reader decline and real Git answer,
/// so a Git start is added and no result changes.
/// Classed once in `doc/planning/cli-git-shipped-limits-audit.md`,
/// "Exempt limits";
/// the coordinator's pick under the owner's delegation,
///  open to the owner's veto.
const PACKED_REFS_LIMIT: u64 = 256 << 20;

#[cfg(test)]
thread_local! {
    /// How many loose paths the readers of this thread have looked at,
    /// counted by the controls only.
    /// It is per thread,
    /// so that a control which shows a packed object costs none cannot be disturbed by another test's reads.
    static LOOSE_LOOKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Counts one loose path looked at,
/// for the controls;
/// the release executable counts nothing.
#[cfg(test)]
fn note_loose_look() {
    LOOSE_LOOKS.set(LOOSE_LOOKS.get() + 1);
}

/// The release executable does not count loose looks.
#[cfg(not(test))]
fn note_loose_look() {}

/// The loose paths the readers of this thread have looked at so far.
#[cfg(test)]
pub(crate) fn loose_looks() -> u64 {
    return LOOSE_LOOKS.with(std::cell::Cell::get);
}

/// The loose directories and packs of a repository and its alternates.
#[derive(Debug)]
pub struct ObjectDatabase {
    /// The repository's own object directory,
    /// which the alternates are read from again.
    objects: PathBuf,
    /// The directories and packs as last listed.
    ///  A `RefCell` because a reader that only lends itself (`&self`) lists again when an object is nowhere.
    pub(crate) listed: RefCell<Listed>,
    /// The name the last lookup ended without finding anywhere,
    /// for the words of a refusal.
    missing: RefCell<Option<Vec<u8>>>,
    /// The object format,
    /// which fixes the name length.
    pub(crate) format: ObjectFormat,
}

/// Whether the repository changes what an object name means:
/// replace refs,
/// a shallow file,
/// or grafts.
///  The ref store is asked apart by `ObjectDatabase::open`,
///  because a caller that read the layout has already proved it.
fn objects_are_replaced(common_dir: &Path) -> bool {
    // `.is_some()` asks whether a reason was found; the reason's words are not needed here.
    return why_the_objects_are_replaced(common_dir).is_some();
}

/// What:
///  Which of the repository's own files changes what an object name means,
///  as a sentence,
///  or nothing.
///  `Option<String>` is "owned text or nothing".
/// Why:
///  A refusal has to say the one that applies:
///  "a layout the reader does not know" sent three sessions looking for five minutes
///  for a `shallow` file (issue 7298).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyTheObjectsAreReplaced(commonDir: string): string | undefined;
/// ```
pub(crate) fn why_the_objects_are_replaced(common_dir: &Path) -> Option<String> {
    let shallow: PathBuf = common_dir.join("shallow");
    if shallow.exists() {
        // What: `Some(..)` is the "present" case; `format!` builds an owned `String`; `.display()` prints a path.
        // Why:  The person needs the file and the command that ends the state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the repository is shallow (${shallow} ...)`;
        // ```
        return Some(format!(
            "the repository is shallow ({} cuts its history), so the object reader stands down; \
             `git fetch --unshallow` brings the whole history back",
            shallow.display()
        ));
    }
    let grafts: PathBuf = common_dir.join("info/grafts");
    if grafts.exists() {
        return Some(format!(
            "{} grafts other parents onto commits, so the object reader stands down",
            grafts.display()
        ));
    }
    let replace_dir: PathBuf = common_dir.join("refs/replace");
    if let Ok(mut entries) = std::fs::read_dir(&replace_dir)
        && entries.next().is_some()
    {
        return Some(format!(
            "{} holds replaced objects, so the object reader stands down",
            replace_dir.display()
        ));
    }
    let packed: PathBuf = common_dir.join("packed-refs");
    return match read_regular_file(packed.as_path(), PACKED_REFS_LIMIT) {
        Ok(bytes) => {
            let mut names_replace_refs: bool = false;
            for window in bytes.windows(b" refs/replace/".len()) {
                if window == b" refs/replace/" {
                    names_replace_refs = true;
                    break;
                }
            }
            // `.then(..)` answers `Some` of what the closure `||` builds when the flag is true, else `None`.
            names_replace_refs.then(|| {
                return format!(
                    "{} names replaced objects, so the object reader stands down",
                    packed.display()
                );
            })
        }
        Err(ReadRefusal::Missing) => None,
        // `Err(_)` is every other failure; `_` discards which one.
        Err(_) => Some(format!(
            "{} could not be read, so the object reader cannot tell whether objects are replaced",
            packed.display()
        )),
    };
}

/// What:
///  What to say when the database of a repository did not open.
/// Why:
///  The reason the repository's files give,
///  and where they give none (a format or a listing the reader cannot follow),
///  the general sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = whyTheObjectsAreReplaced(commonDir) ?? 'the object database has a layout the reader does not know';
/// ```
pub(crate) fn why_no_object_database(common_dir: &Path) -> String {
    // `.unwrap_or_else(..)` takes the text inside `Some`, or builds the fallback for `None`.
    return why_the_objects_are_replaced(common_dir).unwrap_or_else(|| {
        return String::from("the object database has a layout the reader does not know");
    });
}

/// What:
///  The objects of a repository whose ref store the caller has settled:
///  its own objects directory (or the one given) and the directories its `info/alternates` names,
///  with every pack of each.
/// Why:
///  `ObjectDatabase::open` settles the ref store first and a caller that read the layout has already done so,
///  and the listing below is the same work either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openTheObjects({ commonDir, objectsDir, format }): ObjectDatabase | undefined;
/// ```
fn open_the_objects(
    common_dir: &Path,
    objects_dir: Option<&Path>,
    format: ObjectFormat,
) -> Option<ObjectDatabase> {
    if objects_are_replaced(common_dir) {
        return None;
    }
    let objects: PathBuf = match objects_dir {
        Some(directory) => directory.to_path_buf(),
        None => common_dir.join("objects"),
    };
    let own: PathBuf = std::fs::canonicalize(objects).ok()?;
    let listed: Listed = list_now(own.as_path(), name_length(format))?;
    return Some(ObjectDatabase {
        objects: own,
        listed: RefCell::new(listed),
        missing: RefCell::new(None),
        format,
    });
}

/// What:
///  The base of a `REF_DELTA` found through the database,
/// one step deeper in the delta chain than the object that asked.
/// Why:
///   The depth counts the bases already followed through names so a cycle ends;
/// the database and the depth are the state the lookup needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BaseOneDeeper implements BaseByName { baseNamed(name) { return this.database.readAtDepth(name, this.depth + 1); } }
/// ```
pub(crate) struct BaseOneDeeper<'a> {
    /// The database that holds the base.
    pub(crate) database: &'a ObjectDatabase,
    /// How many bases were followed through names before this one.
    pub(crate) depth: usize,
}

impl BaseByName for BaseOneDeeper<'_> {
    fn base_named(
        &self,
        name: &[u8],
    ) -> Option<RawObject> {
        return self.database.read_at_depth(name, self.depth + 1);
    }
}

impl ObjectDatabase {
    /// What:
    ///  Open the database under `common_dir/objects` (or `objects_dir` when given) with its alternates;
    ///  `None` when anything makes object names mean more than the files say.
    /// Why:
    ///   Opening lists the pack indexes once;
    /// every later lookup reads only the few bytes it needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openObjectDatabase({ commonDir, objectsDir, format }): ObjectDatabase | undefined;
    /// ```
    pub fn open(
        common_dir: &Path,
        objects_dir: Option<&Path>,
        format: ObjectFormat,
    ) -> Option<ObjectDatabase> {
        if refs_or_objects_are_elsewhere(common_dir) {
            return None;
        }
        return open_the_objects(common_dir, objects_dir, format);
    }

    /// What:
    ///  The database of *this worktree's own* files,
    ///  asked by a proof that compares the index with the worktree and never asks what a command reads.
    /// Why:
    ///  A content proof reads the repository's own store,
    /// as `main`'s reader did,
    /// whatever store a command's environment names:
    ///  the files it judges are this worktree's own,
    /// and a store the environment moves is read by Git's own answers,
    ///  not by this one.
    ///  Every other decline stays,
    /// so a store the repository itself moved away still refuses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openObjectDatabaseOfTheRepositoryAlone({ commonDir, objectsDir, format }): ObjectDatabase | undefined;
    /// ```
    pub fn open_of_the_repository_alone(
        common_dir: &Path,
        objects_dir: Option<&Path>,
        format: ObjectFormat,
    ) -> Option<ObjectDatabase> {
        if the_repository_moved_its_refs_or_objects(common_dir) {
            return None;
        }
        return open_the_objects(common_dir, objects_dir, format);
    }

    /// What:
    ///  The same database for a repository whose layout the caller has already read,
    ///  so its ref store is not read a second time.
    /// Why:
    ///  `RepoLayout` exists only for a repository whose configuration names the files backend,
    ///  whose Git and common directories hold no `reftable` folder,
    ///  and whose environment sets no variable that can move an answer
    ///  (`repo_read_layout.rs`),
    ///  which is the proof `refs_or_objects_are_elsewhere` makes.
    ///  Reading the configuration again on every open cost about 7.5 microseconds of a 16.5 microsecond open
    ///  on the host measured on 2026-11-22 (`doc/object-database-and-a-reftable-ref-store.md`),
    ///  and the callers that already hold the layout paid it for nothing.
    ///  Replace refs and the shallow and graft files are still read here:
    ///  the layout does not look at them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openObjectDatabaseFromProof({ commonDir: layout.commonDir, objectsDir, format: layout.objectFormat }): ObjectDatabase | undefined;
    /// ```
    pub fn open_where_the_layout_proved_the_store(
        layout: &crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout,
        objects_dir: Option<&Path>,
    ) -> Option<ObjectDatabase> {
        // The layout proved the ref store when it was read, and a store moved under a command that holds the layout (a
        //  `git refs migrate` inside a forwarded `merge`, say) leaves that proof stale. The folder is asked again, which is
        //  the cheap half of what the proof skipped; the environment and the configuration are not, since the layout refused
        //  them by default-deny when it was read.
        if layout.git_dir.join("reftable").exists() || layout.common_dir.join("reftable").exists() {
            return None;
        }
        return open_the_objects(
            layout.common_dir.as_path(),
            objects_dir,
            layout.object_format,
        );
    }

    /// The object named `name`,
    /// or `None` when it is absent,
    /// unreadable or beyond the size limit.
    pub fn read(
        &self,
        name: &[u8],
    ) -> Option<RawObject> {
        self.forget_the_missing_name();
        return self.read_at_depth(name, 0);
    }

    /// How many pack entries this database has decoded so far,
    /// counting an entry each time its bytes are rebuilt.
    pub fn decoded_entries(&self) -> u64 {
        let mut decoded: u64 = 0;
        for (_, pack) in &self.listed.borrow().packs {
            decoded += pack.decoded_entries();
        }
        return decoded;
    }

    /// Whether the object named `name` is stored loose or in a pack,
    /// without reading it.
    pub fn contains(
        &self,
        name: &[u8],
    ) -> bool {
        if name.len() != name_length(self.format) {
            return false;
        }
        self.forget_the_missing_name();
        return self.looked_for(name, (), Self::stored).is_some();
    }

    /// Whether a listed pack or a loose file holds `name`.
    fn stored(
        &self,
        name: &[u8],
        // Nothing more is asked of a presence look; the shape is the one `looked_for` calls.
        (): (),
    ) -> Looked<()> {
        // Git searches the packs first and the loose files after, and so does this, for the same reason a read does:
        //  a loose path that is not there is a system call for every packed object (measured on 2026-11-09:
        //  1433 ref objects, all packed, spent about 4.3 ms of a 13.7 ms answer on these stats and gained nothing).
        if self.packed(name).is_some() {
            return Looked::Held(Some(()));
        }
        let hex: String = to_hex(name);
        for root in &self.listed.borrow().roots {
            note_loose_look();
            if root.join(&hex[..2]).join(&hex[2..]).is_file() {
                return Looked::Held(Some(()));
            }
        }
        return Looked::Nowhere;
    }

    /// The first listed pack that names `name`,
    ///  with the offset it answers.
    ///  The pack is handed out as a value of its own (`Rc`,
    ///  a counted reference),
    ///  so the list is not held while the entry is rebuilt:
    ///  a base found by name may list the store again.
    pub(crate) fn packed(
        &self,
        name: &[u8],
    ) -> Option<(Rc<Pack>, u64)> {
        for (_, pack) in &self.listed.borrow().packs {
            if let Some(offset) = pack.find(name) {
                return Some((Rc::clone(pack), offset));
            }
        }
        return None;
    }

    /// What:
    ///  Runs `look`,
    ///  and runs it once more when it found the object nowhere and the store has changed since it was last
    ///  listed for a missing object.
    /// Why:
    ///  Only after that second look is an object missing:
    ///  a repack between the listing and the read moves loose objects into a pack this reader has not listed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lookedFor(name, asked, look): T | undefined // look(this, name, asked)
    /// ```
    pub(crate) fn looked_for<T, Asked: Copy>(
        &self,
        name: &[u8],
        asked: Asked,
        look: fn(&Self, &[u8], Asked) -> Looked<T>,
    ) -> Option<T> {
        if let Looked::Held(answer) = look(self, name, asked) {
            return answer;
        }
        // The borrow ends with this statement, before the second look borrows the list again.
        let again: LookedAgain = self
            .listed
            .borrow_mut()
            .look_again(self.objects.as_path(), name_length(self.format));
        match again {
            LookedAgain::ListedAnew => {
                if let Looked::Held(answer) = look(self, name, asked) {
                    return answer;
                }
            }
            LookedAgain::NothingChanged => {}
            // Whether the object is there is not known, so no refusal calls it missing.
            LookedAgain::CouldNotList => return None,
        }
        *self.missing.borrow_mut() = Some(name.to_vec());
        return None;
    }

    /// Forgets the name an earlier lookup did not find,
    /// as a new question begins.
    pub(crate) fn forget_the_missing_name(&self) {
        *self.missing.borrow_mut() = None;
    }

    /// What:
    ///  The sentence of a refusal for `what`,
    ///  which could not be read:
    ///  it names the object the last lookup found nowhere.
    /// Why:
    ///  An object that is still missing after the second look may be damage,
    ///  and the person needs its name and the command
    ///  that checks the store.
    ///  A read that failed for another reason names no object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unreadableWords('the tree of HEAD'): string
    /// ```
    pub(crate) fn unreadable_words(
        &self,
        what: &str,
    ) -> String {
        return match self.missing.borrow().as_deref() {
            Some(name) => format!(
                "{what} is unreadable: object {} is in no pack and no loose file of the object store, also after a second look; this may be damage, and `git fsck` checks for it",
                to_hex(name)
            ),
            None => format!("{what} is unreadable"),
        };
    }

    /// The same read,
    /// counting the delta bases already followed through names so a cycle ends.
    fn read_at_depth(
        &self,
        name: &[u8],
        depth: usize,
    ) -> Option<RawObject> {
        if name.len() != name_length(self.format) || depth > 8 {
            return None;
        }
        return self.looked_for(name, depth, Self::read_as_listed);
    }

    /// The object as the listed packs and the loose files give it.
    fn read_as_listed(
        &self,
        name: &[u8],
        depth: usize,
    ) -> Looked<RawObject> {
        // Git searches the packs first and the loose files after, and so does this: nearly every object a commit reads is packed,
        //  and a look at a loose path that is not there is a system call for each of thousands of objects.
        // The pack follows a delta chain through this value, which carries the database and the depth so far.
        let by_name: BaseOneDeeper<'_> = BaseOneDeeper {
            database: self,
            depth,
        };
        let packed: Option<(Rc<Pack>, u64)> = self.packed(name);
        if let Some((pack, offset)) = &packed
            && let Some(found) = pack.read(*offset, &by_name, 0)
        {
            return Looked::Held(Some(found));
        }
        // A pack entry that cannot be rebuilt leaves the loose copy, if there is one, to answer.
        let hex: String = to_hex(name);
        // A base found by name may list the store again, which has ended above: nothing below asks for one.
        for root in &self.listed.borrow().roots {
            let path: PathBuf = root.join(&hex[..2]).join(&hex[2..]);
            note_loose_look();
            let Ok(metadata) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if !metadata.is_file() || metadata.len() > OBJECT_SIZE_LIMIT as u64 {
                return Looked::Held(None);
            }
            let bytes: Vec<u8> = match std::fs::read(&path) {
                Ok(bytes) => bytes,
                // Packed and removed between the two calls: the second look finds the pack.
                Err(_) if !is_there(&path) => continue,
                Err(_) => return Looked::Held(None),
            };
            note_bytes_read(bytes.len());
            return Looked::Held(parse_loose(bytes.as_slice()));
        }
        return match packed {
            Some(_) => Looked::Held(None),
            None => Looked::Nowhere,
        };
    }
}

#[cfg(test)]
#[path = "the_object_database_tests.rs"]
mod tests;

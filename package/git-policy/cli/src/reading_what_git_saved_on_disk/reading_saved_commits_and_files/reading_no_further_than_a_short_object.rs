//! What:
//!  Reading an object only when it is short:
//!  an object longer than a stated length is answered by its kind alone,
//!  from the header of its loose file,
//!  of its pack entry,
//!  or of its delta.
//! Why:
//!  A large file pointer is short,
//!  so whoever looks for pointers needs no byte of a long blob.
//!  Reading a long blob whole cost the push that looked for pointers:
//!  one that compresses past the inflater's input limit could not be read at all,
//!  and the push then ran `git-lfs` over the whole history.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = database.readNoLongerThan(name, 1023); // { whole: object } | { longer: kind } | undefined
//! ```

#![cfg(unix)]

/// The base of a `REF_DELTA` is looked up through the database.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::{
    BaseOneDeeper,
    ObjectDatabase,
};
/// The pack and the header of one of its entries.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::Pack;
/// What a look for an object decided,
/// and whether a file that could not be read is still there.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::what_is_listed_of_an_object_store::{
    Looked,
    is_there,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_entries_of_one_pack::{
    DELTA_DEPTH_LIMIT,
    EntryForm,
    PackEntry,
};
/// The shared pieces of the object formats:
/// kinds,
/// names and the zlib step.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    OBJECT_SIZE_LIMIT,
    ObjectKind,
    RawObject,
    inflate_start,
    loose_header,
    name_length,
    note_bytes_read,
    parse_loose,
    to_hex,
};
/// A file is opened and read without waiting for a writer of a named pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    open_regular_file,
    read_regular_file,
};
/// The first NUL ends a loose object's header.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::finding_bytes_in_a_slice::first_index_of_byte;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// Room for a loose object's header:
/// the longest kind word,
/// a space,
/// twenty digits and the NUL.
const LOOSE_HEADER_ROOM: usize = 32;

/// What:
///  What a bounded read found:
///  the object,
///  or only that it is longer than asked,
///  with its kind.
/// Why:
///   A long blob is an answer for the caller,
///  which is not the same as an object that could not be read (`None`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShortObject = { whole: RawObject } | { longer: ObjectKind };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ShortObject {
    /// No longer than asked,
    /// read and checked as [`ObjectDatabase::read`] does.
    Whole(RawObject),
    /// Longer than asked;
    /// only its headers were read.
    Longer(ObjectKind),
}

/// What:
///  The kind and length the loose file at `path` states,
///  inflating only its header.
/// Why:
///   The header is at the front of the stream,
///  so a long object costs one chunk of its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statedByLoose(path: string): [ObjectKind, number] | undefined;
/// ```
fn stated_by_loose(path: &Path) -> Option<(ObjectKind, usize)> {
    // `.ok()?` turns a file that cannot be opened into an early `None`. The opener never waits, as it would for a
    //  named pipe.
    let mut file: std::fs::File = open_regular_file(path).ok()?;
    let mut start: [u8; LOOSE_HEADER_ROOM] = [0; LOOSE_HEADER_ROOM];
    // `&mut file` lends the file to be read from; `&mut start` lends the buffer to be filled.
    let filled: usize = inflate_start(&mut file, &mut start)?;
    let end: usize = first_index_of_byte(&start[..filled], 0)?;
    return loose_header(&start[..end]);
}

impl ObjectDatabase {
    /// What:
    ///  The object named `name` when it is at most `most` bytes long;
    ///  only its kind when it is longer;
    ///  `None` when it is missing or what was read of it is damaged.
    ///  Packs are asked before loose files,
    ///  and a pack entry that cannot be answered leaves the loose copy to answer,
    ///  as [`ObjectDatabase::read`] does.
    /// Why:
    ///   A long object's content is not read,
    ///  so damage inside that content is not seen here;
    ///  Git meets it when it packs the object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readNoLongerThan(name: Uint8Array, most: number): ShortObject | undefined;
    /// ```
    pub(crate) fn read_no_longer_than(
        &self,
        name: &[u8],
        most: usize,
    ) -> Option<ShortObject> {
        if name.len() != name_length(self.format) {
            return None;
        }
        self.forget_the_missing_name();
        return self.looked_for(name, || return self.short_as_listed(name, most));
    }

    /// The bounded read of `name` as the listed packs and the loose files give it.
    fn short_as_listed(
        &self,
        name: &[u8],
        most: usize,
    ) -> Looked<ShortObject> {
        let packed: Option<(Rc<Pack>, u64)> = self.packed(name);
        // `if let Some(x) = ...` runs the block only when there is a value, and names it.
        if let Some((pack, offset)) = &packed
            && let Some(found) = self.short_from_pack(pack, *offset, most)
        {
            return Looked::Held(Some(found));
        }
        let hex: String = to_hex(name);
        for root in &self.listed.borrow().roots {
            // `&hex[..2]` borrows the first two characters, the folder's name.
            let path: PathBuf = root.join(&hex[..2]).join(&hex[2..]);
            // `let ... else` takes the value out, or runs the block that leaves this round of the loop.
            let Ok(metadata) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if !metadata.is_file() {
                return Looked::Held(None);
            }
            let Some((kind, length)) = stated_by_loose(&path) else {
                // Packed and removed between the two calls: the second look finds the pack.
                if is_there(&path) {
                    return Looked::Held(None);
                }
                continue;
            };
            if length > most {
                return Looked::Held(Some(ShortObject::Longer(kind)));
            }
            // The reader refuses a file above the limit.
            let bytes: Vec<u8> = match read_regular_file(&path, OBJECT_SIZE_LIMIT as u64) {
                Ok(bytes) => bytes,
                Err(ReadRefusal::Missing) => continue,
                Err(_) => return Looked::Held(None),
            };
            note_bytes_read(bytes.len());
            // `.map(...)` wraps the object when there is one and keeps `None` as it is.
            return Looked::Held(parse_loose(&bytes).map(ShortObject::Whole));
        }
        return match packed {
            Some(_) => Looked::Held(None),
            None => Looked::Nowhere,
        };
    }

    /// The bounded read of the entry at `offset` of `pack`:
    /// a whole entry states its length,
    /// a delta states its result's length in its first bytes.
    fn short_from_pack(
        &self,
        pack: &Pack,
        offset: u64,
        most: usize,
    ) -> Option<ShortObject> {
        let entry: PackEntry = pack.entry(offset)?;
        let length: usize = match entry.form {
            EntryForm::Whole(_) => entry.size,
            // `|` matches either kind of delta.
            EntryForm::DeltaOfTheEntryAt(_) | EntryForm::DeltaOfTheObject(_) => {
                pack.delta_result_length(entry.start)?
            }
        };
        if length > most {
            return Some(ShortObject::Longer(self.kind_under(pack, entry)?));
        }
        // What:     `BaseOneDeeper { ... }` is what the pack asks for a base it knows only by name.
        // Why:      A short object is rebuilt whole, as an unbounded read rebuilds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byName = new BaseOneDeeper(this, 0);
        // ```
        let by_name: BaseOneDeeper<'_> = BaseOneDeeper {
            database: self,
            depth: 0,
        };
        return pack.read(offset, &by_name, 0).map(ShortObject::Whole);
    }

    /// The kind of the object `entry` of `pack` holds:
    /// a delta has its base's kind,
    /// found by following headers only,
    /// to the same depth a rebuild follows.
    fn kind_under(
        &self,
        pack: &Pack,
        entry: PackEntry,
    ) -> Option<ObjectKind> {
        // The pack a base was found in by name is held here; `None` while the chain stays in `pack`.
        let mut other: Option<Rc<Pack>> = None;
        // `mut`: the variable is given the base's entry on every round.
        let mut current: PackEntry = entry;
        // `0..=N` counts from 0 to N, both included.
        for _ in 0..=DELTA_DEPTH_LIMIT {
            match current.form {
                EntryForm::Whole(kind) => return Some(kind),
                EntryForm::DeltaOfTheEntryAt(offset) => {
                    current = other.as_deref().unwrap_or(pack).entry(offset)?;
                }
                EntryForm::DeltaOfTheObject(name) => {
                    // Git completes every pack it keeps, so a base outside every pack is left to the caller's fallback.
                    let (found, offset): (Rc<Pack>, u64) = self.packed(&name)?;
                    current = found.entry(offset)?;
                    other = Some(found);
                }
            }
        }
        return None;
    }
}

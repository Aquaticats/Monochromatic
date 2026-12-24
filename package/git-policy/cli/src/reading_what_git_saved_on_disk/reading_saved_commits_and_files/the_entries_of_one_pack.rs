//! What:
//!  One pack's entries:
//!  the object stored at an offset,
//!  the base a `REF_DELTA` or an `OFS_DELTA` names,
//!  and the window each entry is inflated from.
//! Why:
//!  The pack's index says where an object starts (`repo_read_pack.rs`),
//!  and this file says what the bytes at that offset are.
//!  A delta chain is followed one entry at a time,
//!  and an entry decoded once is kept for the questions that follow.
//!  A delta this reader cannot trust
//!  (a chain deeper than the limit,
//! a bad delta) returns `None`,
//!  which sends the caller to Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const object = pack.read(offset, byName, depth); // undefined: start Git
//! ```

#![cfg(unix)]

use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::applying_a_git_delta::{
    BaseByName,
    apply_delta,
    delta_size,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    OBJECT_SIZE_LIMIT,
    ObjectKind,
    RawObject,
    inflate_exact,
    inflate_start,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::{
    CACHE_BYTE_LIMIT,
    Pack,
    read_at,
};

/// The deepest delta chain this reader follows.
pub(crate) const DELTA_DEPTH_LIMIT: usize = 100;

/// Room for the two lengths a delta begins with,
/// each a number of at most ten bytes.
const TWO_DELTA_LENGTHS_ROOM: usize = 20;

/// What:
///  What the object at an offset is made of.
///  An `enum` whose variants carry values is a TS union of tagged objects.
/// Why:
///   A whole object states its own kind;
///  a delta has the kind of its base,
///  found at an offset of the same pack or by name anywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryForm = { whole: ObjectKind } | { baseAt: number } | { baseNamed: Uint8Array };
/// ```
pub(crate) enum EntryForm {
    /// A whole object of this kind.
    Whole(ObjectKind),
    /// An `OFS_DELTA`:
    /// the base is the entry at this offset of the same pack.
    DeltaOfTheEntryAt(u64),
    /// A `REF_DELTA`:
    /// the base is the object of this name.
    DeltaOfTheObject(Vec<u8>),
}

/// What one entry's header says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackEntry = { form: EntryForm; size: number; start: number };
/// ```
pub(crate) struct PackEntry {
    /// Whole or delta.
    pub(crate) form: EntryForm,
    /// How long the entry's compressed stream inflates to:
    /// the object for a whole one,
    /// the delta's instructions for a delta.
    pub(crate) size: usize,
    /// Where the compressed stream begins in the pack file.
    pub(crate) start: u64,
}

/// A reading position in a pack file.
/// `'a` says the value borrows the file and cannot outlive it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackBytesFrom = { data: FileHandle; position: number };
/// ```
struct PackBytesFrom<'a> {
    /// The pack file,
    /// borrowed.
    data: &'a std::fs::File,
    /// The next byte to read.
    position: u64,
}

/// What:
///  `impl std::io::Read for` makes the position something bytes are read from.
///  `read_at` (from the trait `FileExt`) reads at a stated offset without moving the file's own position.
/// Why:
///   The pack file is shared with the other readers,
///  so its own position must stay where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// read(buffer: Uint8Array): number { const n = readSync(this.data, buffer, 0, buffer.length, this.position); this.position += n; return n; }
/// ```
impl std::io::Read for PackBytesFrom<'_> {
    /// Fill as much of `buffer` as the file gives from here,
    /// and move on by that much.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        // `?` returns the error to the caller at once.
        let read: usize =
            std::os::unix::fs::FileExt::read_at(self.data, buffer, self.position)?;
        self.position += read as u64;
        // `Ok(...)` is the success value of a result that could have been an error.
        return Ok(read);
    }
}

impl Pack {
    /// How many entries of this pack were decoded (inflated,
    /// with their delta applied) since it was opened.
    pub fn decoded_entries(&self) -> u64 {
        return self.decoded.get();
    }

    /// What:
    ///  Read the object stored at `offset`,
    /// resolving deltas;
    /// `by_name` finds the base of a `REF_DELTA`.
    /// Why:
    ///   A packed object is a base object or a delta over another entry of the pack or over any object by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(offset: number, byName: BaseByName, depth = 0): RawObject | undefined;
    /// ```
    pub fn read(
        &self,
        offset: u64,
        by_name: &dyn BaseByName,
        depth: usize,
    ) -> Option<RawObject> {
        if let Some(kept) = self.cache.borrow().get(&offset) {
            return Some(kept.clone());
        }
        let object: RawObject = self.decode(offset, by_name, depth)?;
        if self.cached_bytes.get() + object.bytes.len() <= CACHE_BYTE_LIMIT {
            self.cached_bytes
                .set(self.cached_bytes.get() + object.bytes.len());
            self.cache.borrow_mut().insert(offset, object.clone());
        }
        return Some(object);
    }

    /// What:
    ///  What the bytes at `offset` say about the entry there,
    ///  read without inflating anything:
    ///  whether it is a whole object or a delta over which base,
    ///  how long its compressed stream inflates to,
    ///  and where that stream begins.
    /// Why:
    ///   The rebuild and the question "how long is this object" both begin here,
    ///  so the header is read in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// entry(offset: number): PackEntry | undefined;
    /// ```
    pub(crate) fn entry(
        &self,
        offset: u64,
    ) -> Option<PackEntry> {
        if offset < 12 || offset >= self.data_length {
            return None;
        }
        // Room for the size and distance varints and, for a `REF_DELTA`, the base name that follows them.
        let head: Vec<u8> = read_at(
            &self.data,
            offset,
            (32 + self.hash_length).min((self.data_length - offset) as usize),
        )?;
        let mut cursor: usize = 0;
        let first: u8 = head[0];
        cursor += 1;
        let code: u8 = (first >> 4) & 7;
        let mut size: usize = usize::from(first & 15);
        let mut shift: u32 = 4;
        let mut byte: u8 = first;
        while byte & 0x80 != 0 {
            byte = *head.get(cursor)?;
            cursor += 1;
            size |= usize::from(byte & 0x7f).checked_shl(shift)?;
            shift += 7;
            if shift > 60 {
                return None;
            }
        }
        // The codes are the pack format's: four kinds of whole object and two kinds of delta.
        let form: EntryForm = match code {
            1 => EntryForm::Whole(ObjectKind::Commit),
            2 => EntryForm::Whole(ObjectKind::Tree),
            3 => EntryForm::Whole(ObjectKind::Blob),
            4 => EntryForm::Whole(ObjectKind::Tag),
            6 => {
                let mut c: u8 = *head.get(cursor)?;
                cursor += 1;
                let mut distance: u64 = u64::from(c & 0x7f);
                while c & 0x80 != 0 {
                    c = *head.get(cursor)?;
                    cursor += 1;
                    distance = distance.checked_add(1)?.checked_shl(7)? | u64::from(c & 0x7f);
                }
                EntryForm::DeltaOfTheEntryAt(offset.checked_sub(distance)?)
            }
            7 => {
                let name: &[u8] = head.get(cursor..cursor + self.hash_length)?;
                cursor += self.hash_length;
                // `.to_vec()` copies the borrowed bytes, so the value can outlive `head`.
                EntryForm::DeltaOfTheObject(name.to_vec())
            }
            _ => return None,
        };
        return Some(PackEntry {
            form,
            size,
            start: offset + cursor as u64,
        });
    }

    /// What:
    ///  The length of the object that the delta whose stream begins at `start` rebuilds.
    ///  A delta begins with two lengths,
    ///  its base's and its result's,
    ///  each at most ten bytes,
    ///  so only those bytes are inflated.
    /// Why:
    ///   A long result is known to be long without its base or its delta being read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deltaResultLength(start: number): number | undefined;
    /// ```
    pub(crate) fn delta_result_length(
        &self,
        start: u64,
    ) -> Option<usize> {
        // What:     `PackBytesFrom { ... }` is a reading position in the pack file, which `Read` can take bytes from.
        // Why:      The inflater takes only as many chunks as it needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = createReadStream(data, { start });
        // ```
        let mut source: PackBytesFrom<'_> = PackBytesFrom {
            data: &self.data,
            position: start,
        };
        let mut beginning: [u8; TWO_DELTA_LENGTHS_ROOM] = [0; TWO_DELTA_LENGTHS_ROOM];
        let filled: usize = inflate_start(&mut source, &mut beginning)?;
        let mut cursor: usize = 0;
        // The base's length is stepped over; the second one is the answer.
        delta_size(&beginning[..filled], &mut cursor)?;
        return delta_size(&beginning[..filled], &mut cursor);
    }

    /// The entry at `offset` rebuilt from the pack file,
    /// as `read` does it when the entry is not kept.
    fn decode(
        &self,
        offset: u64,
        by_name: &dyn BaseByName,
        depth: usize,
    ) -> Option<RawObject> {
        if depth > DELTA_DEPTH_LIMIT {
            return None;
        }
        self.decoded.set(self.decoded.get() + 1);
        #[cfg(test)]
        crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_a_pack_file::DECODED_TOTAL
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let entry: PackEntry = self.entry(offset)?;
        // `match` takes the variant apart and names what each one carries.
        match entry.form {
            EntryForm::Whole(kind) => return self.base_object(kind, entry.start, entry.size),
            EntryForm::DeltaOfTheEntryAt(base_offset) => {
                let base: RawObject = self.read(base_offset, by_name, depth + 1)?;
                return self.apply(base, entry.start, entry.size);
            }
            EntryForm::DeltaOfTheObject(name) => {
                let base: RawObject = by_name.base_named(&name)?;
                return self.apply(base, entry.start, entry.size);
            }
        }
    }

    /// Inflate the stream at `start` that must be `size` bytes.
    fn inflated(
        &self,
        start: u64,
        size: usize,
    ) -> Option<Vec<u8>> {
        // The size comes from the pack; it is checked before any window is allocated for it.
        if size > OBJECT_SIZE_LIMIT {
            return None;
        }
        let remaining: u64 = self
            .data_length
            .checked_sub(start)?
            .checked_sub(self.hash_length as u64)?;
        for slack in [size / 4 + 4096, size * 2 + 65536] {
            let want: usize = usize::try_from(remaining).ok()?.min(size + slack);
            let window: Vec<u8> = read_at(&self.data, start, want)?;
            if let Some(found) = inflate_exact(window.as_slice(), size) {
                return Some(found);
            }
            if want as u64 == remaining {
                break;
            }
        }
        return None;
    }

    /// A non-delta entry.
    fn base_object(
        &self,
        kind: ObjectKind,
        start: u64,
        size: usize,
    ) -> Option<RawObject> {
        return Some(RawObject {
            kind,
            bytes: self.inflated(start, size)?,
        });
    }

    /// A delta entry over `base`.
    fn apply(
        &self,
        base: RawObject,
        start: u64,
        delta_length: usize,
    ) -> Option<RawObject> {
        let delta: Vec<u8> = self.inflated(start, delta_length)?;
        return Some(RawObject {
            kind: base.kind,
            bytes: apply_delta(base.bytes.as_slice(), delta.as_slice())?,
        });
    }
}

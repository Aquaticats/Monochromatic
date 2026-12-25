//! Values kept by path in little memory,
//! one value for each path.
//!
//! A path kept inside each cell of a standard map takes its own bytes and a second list of them on the heap.
//! Here a folder's part of a path is kept once for all its files,
//! the file's part once in one block of bytes,
//! the values in a list beside them,
//! and the table that finds a path holds four bytes a cell.
//! A path is bytes here,
//! cut after its last `/`;
//! a caller that takes paths spelled in more than one way spells them one way before it asks.

//! Its files in dependency order:
//! `block_spans`,
//! `places_by_hash`,
//! `names`,
//! `folders`,
//! `path_hashing`.

/// Where a run of bytes lies in a block of bytes.
mod block_spans;
/// The table that finds a place by its key's hash.
mod places_by_hash;
/// The files' parts of the paths,
/// in blocks of bytes.
mod names;
/// The folders' parts of the paths,
/// each kept once.
mod folders;
/// Cutting a path into its folder and file parts,
/// and hashing one path.
mod path_hashing;

/// Import the span a run of bytes lies at and the 32-bit narrowing.
/// What:
///     `Span` says where a run of bytes starts and how long it is,
///     and `narrow` turns a length into its 32 bits.
/// Why:
///     A slot keeps its name's span and turns a place and a count into 32-bit fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Span, narrow } from "./block_spans";
/// ```
use self::block_spans::{
    Span,
    narrow,
};
/// Import the table that finds a place by its key's hash and its empty-cell mark.
/// What:
///     `PlacesByHash` holds places only,
///     no keys;
///     `EMPTY` is the value of a cell that holds no place.
/// Why:
///     Paths are kept once,
///     here,
///     and the callers read `EMPTY` to skip empty old cells after a growth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EMPTY, PlacesByHash } from "./places_by_hash";
/// ```
use self::places_by_hash::{
    EMPTY,
    PlacesByHash,
};
/// Import the files' parts of the paths,
/// kept in blocks of bytes.
/// What:
///     `Names` adds a file's part and answers the span it lies at.
/// Why:
///     A file's part is stored once in one block of bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Names } from "./names";
/// ```
use self::names::Names;
/// Import the folders' parts of the paths,
/// each kept once.
/// What:
///     `Folders` adds a folder's part and finds a known one by its bytes.
/// Why:
///     Files of one folder share that folder's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Folders } from "./folders";
/// ```
use self::folders::Folders;
/// Import cutting and hashing a path.
/// What:
///     `cut` splits a path at its last `/`,
///     `hash_of_parts` hashes the two parts,
///     and `hash_of_place` hashes the key at one place of the map.
/// Why:
///     A path is hashed without joining its parts,
///     and a moved place's hash is handed to the table as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cut, hash_of_parts, hash_of_place } from "./path_hashing";
/// ```
use self::path_hashing::{
    cut,
    hash_of_parts,
    hash_of_place,
};
/// Import the standard library's randomly seeded hasher factory.
/// What:
///     `RandomState` makes hashers seeded differently in each process,
///     as `HashMap` does.
/// Why:
///     A hostile facts file cannot pick paths that all land in one cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into Map, so there is nothing to import.
/// ```
use std::collections::hash_map::RandomState;

/// How many values one chunk of the list holds.
/// The list grows by a chunk,
/// so filling it never holds the old and the new list of values at once.
const CHUNK: usize = 4096;

/// One stored value,
/// which folder its path lies in,
/// and where its file's part of the path lies.
/// What:
///     `<V>` is a type the caller chooses,
///     like `<V>` in TS.
///     `Copy` on the derive holds only when `V` is copied by value,
///     as a number is.
/// Why:
///     A removal moves the last slot into the hole by copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Slot<V> = { value: V; folder: number; name: Span };
/// ```
#[derive(Clone, Copy)]
struct Slot<V> {
    /// Everything but the path.
    value: V,
    /// Place of the folder's part in `Folders::spans`.
    folder: u32,
    /// The file's part in `ValuesByPath::names`.
    name: Span,
}

/// Values by path,
/// found by path or by place.
/// Places run from zero to `len() - 1` and stay until a path is removed.
/// The bytes of a removed path's name stay until the whole list is dropped.
/// What:
///     `pub struct ValuesByPath<V>` is a map from a path's bytes to a `V`.
///     Its sibling `HashMap<PathBuf, V>` keeps a whole path inside every cell.
/// Why:
///     A library has a million paths,
///     most of them sharing their folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ValuesByPath<V> { /* a Map<string, V> with the strings stored once */ }
/// ```
#[derive(Clone)]
pub struct ValuesByPath<V> {
    /// Seeds of the two tables' hashes.
    seeds: RandomState,
    /// The values,
    /// in chunks of `CHUNK`.
    chunks: Vec<Vec<Slot<V>>>,
    /// The folders' parts.
    folders: Folders,
    /// The files' parts,
    /// in blocks,
    /// so a long list leaves no half of a block unused.
    names: Names,
    /// Finds a value's place by its path.
    by_path: PlacesByHash,
    /// Paths held.
    count: usize,
    /// Paths removed since the map was made,
    /// whose name bytes are still in the block.
    removed: usize,
}

/// An empty map,
/// for any value type.
/// What:
///     `impl<V> Default` is written by hand because `#[derive(Default)]` would also ask that `V` has a default.
/// Why:
///     An empty map holds no value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new ValuesByPath<V>()
/// ```
impl<V> Default for ValuesByPath<V> {
    /// Nothing stored and nothing allocated.
    fn default() -> ValuesByPath<V> {
        // What:     `Vec::new()`, `default()`, and `RandomState::new()` make empty lists, empty tables, and fresh seeds.
        // Why:      Nothing is stored yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ValuesByPath();
        // ```
        return ValuesByPath {
            seeds: RandomState::new(),
            chunks: Vec::new(),
            folders: Folders::default(),
            names: Names::default(),
            by_path: PlacesByHash::default(),
            count: 0,
            removed: 0,
        };
    }
}

/// What a map prints in a log:
/// its size only,
/// never a million paths.
impl<V> std::fmt::Debug for ValuesByPath<V> {
    /// Writes the count of paths.
    /// What:
    ///     `&mut std::fmt::Formatter<'_>` lends the text being built;
    ///     `'_` leaves to Rust how long the loan lasts.
    /// Why:
    ///     Types that hold this map print themselves with `{:?}`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string
    /// ```
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(out, "ValuesByPath({} paths)", self.count);
    }
}

/// Two maps are equal when they hold the same paths with equal values,
/// wherever each keeps them.
/// What:
///     `<V: Copy + PartialEq>` asks that values can be copied and compared.
/// Why:
///     A type that holds this map can then compare itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// equals(other: ValuesByPath<V>): boolean
/// ```
impl<V: Copy + PartialEq> PartialEq for ValuesByPath<V> {
    /// Looks every path of one map up in the other.
    fn eq(
        &self,
        other: &ValuesByPath<V>,
    ) -> bool {
        if self.count != other.count {
            return false;
        }
        // One buffer serves every path.
        let mut path: Vec<u8> = Vec::new();
        for place in 0..self.count {
            self.path_into(place, &mut path);
            // `Some(..)` is the found value to compare with.
            if other.get(&path) != Some(self.value(place)) {
                return false;
            }
        }
        return true;
    }
}

/// The map's operations.
/// What:
///     `<V: Copy>` accepts only value types that are copied by value.
/// Why:
///     A removal copies the last slot into the hole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of class ValuesByPath<V>
/// ```
impl<V: Copy> ValuesByPath<V> {
    /// How many paths are held.
    pub fn len(&self) -> usize {
        return self.count;
    }

    /// Whether no path is held.
    pub fn is_empty(&self) -> bool {
        return self.count == 0;
    }

    /// Whether paths were removed,
    /// so a map made anew would be smaller.
    pub fn has_removed(&self) -> bool {
        return self.removed > 0;
    }

    /// The slot at a place.
    fn slot(
        &self,
        place: usize,
    ) -> &Slot<V> {
        return &self.chunks[place / CHUNK][place % CHUNK];
    }

    /// The value at a place.
    pub fn value(
        &self,
        place: usize,
    ) -> &V {
        return &self.slot(place).value;
    }

    /// The place of a path,
    /// or nothing.
    pub fn find(
        &self,
        path: &[u8],
    ) -> Option<usize> {
        // What:     `let (folder, name) = ...` takes the two returned values apart.
        // Why:      Stored paths are compared part by part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [folder, name] = cut(path);
        // ```
        let (folder, name) = cut(path);
        return self.find_parts(folder, name, hash_of_parts(&self.seeds, folder, name));
    }

    /// The place of a path given as its two parts and their hash,
    /// or nothing.
    fn find_parts(
        &self,
        folder: &[u8],
        name: &[u8],
        hash: u64,
    ) -> Option<usize> {
        // What:     `for place in ...` visits each place the table's walk over this hash gives.
        // Why:      Only the caller knows the key at a place, so it compares here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const place of byPath.walk(hash)) {
        //   const slot = this.slot(place);
        //   if (names.bytes(slot.name) === name && folders.part(slot.folder) === folder) return place;
        // }
        // return undefined;
        // ```
        for place in self.by_path.walk(hash) {
            let slot: &Slot<V> = self.slot(place as usize);
            if self.names.bytes(slot.name) == name && self.folders.part(slot.folder) == folder {
                // `Some(...)` is the found place.
                return Some(place as usize);
            }
        }
        // Nothing holds the key.
        return None;
    }

    /// Writes the path at a place into a buffer the caller reuses.
    pub fn path_into(
        &self,
        place: usize,
        buffer: &mut Vec<u8>,
    ) {
        let slot: &Slot<V> = self.slot(place);
        buffer.clear();
        buffer.extend_from_slice(self.folders.part(slot.folder));
        buffer.extend_from_slice(self.names.bytes(slot.name));
    }

    /// The path at a place,
    /// as bytes of its own.
    pub fn path(
        &self,
        place: usize,
    ) -> Vec<u8> {
        let slot: &Slot<V> = self.slot(place);
        // What:     `concat()` joins the two borrowed parts into one new `Vec<u8>`, sized exactly.
        // Why:      The caller keeps the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Uint8Array([...folder, ...name]);
        // ```
        return [self.folders.part(slot.folder), self.names.bytes(slot.name)].concat();
    }

    /// The value of a path,
    /// or nothing.
    pub fn get(
        &self,
        path: &[u8],
    ) -> Option<&V> {
        // `?` leaves with "nothing" for a path that is not held.
        let place: usize = self.find(path)?;
        // `Some(...)` is the "found" case.
        return Some(self.value(place));
    }

    /// Stores a value for a path,
    /// over the one it has or as a new path.
    /// Says whether the path was already held.
    pub fn insert(
        &mut self,
        path: &[u8],
        value: V,
    ) -> bool {
        // The hash is made once, for the search and for the adding.
        let (folder, name) = cut(path);
        let hash: u64 = hash_of_parts(&self.seeds, folder, name);
        // A known path keeps its place and its name bytes.
        if let Some(place) = self.find_parts(folder, name, hash) {
            self.chunks[place / CHUNK][place % CHUNK].value = value;
            return true;
        }
        let folder_place: u32 = self.folders.place_of(&self.seeds, folder);
        let name_span: Span = self.names.added(name);
        if self.count % CHUNK == 0 {
            self.chunks.push(Vec::new());
        }
        let place: u32 = narrow(self.count);
        self.chunks[self.count / CHUNK].push(Slot { value, folder: folder_place, name: name_span });
        self.count += 1;
        // What:     Name the fields apart, as in `Folders::place_of`.
        // Why:      The table changes while the loop reads the slots and names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { seeds, chunks, folders, names, byPath } = this;
        // const old = byPath.growIfDue();
        // if (old) for (const moved of old) if (moved !== EMPTY) byPath.putHeld(moved, hashOfPlace(seeds, chunks, folders, names, moved));
        // byPath.insert(place, hash);
        // ```
        let ValuesByPath { seeds, chunks, folders, names, by_path, .. } = self;
        if let Some(old) = by_path.grown_if_due() {
            for moved in old {
                if moved != EMPTY {
                    by_path.put_held(moved, hash_of_place(seeds, chunks, folders, names, moved));
                }
            }
        }
        by_path.insert(place, hash);
        return false;
    }

    /// Removes a path.
    /// The last value moves into its place.
    /// Says whether there was one.
    pub fn remove(
        &mut self,
        path: &[u8],
    ) -> bool {
        // What:     `let Some(x) = ... else { return false; };` binds the found value or leaves the function.
        // Why:      An unknown path has nothing to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (place === undefined) return false;
        // ```
        let Some(place) = self.find(path) else {
            return false;
        };
        let last: usize = self.count - 1;
        let (folder, name) = cut(path);
        let hash: u64 = hash_of_parts(&self.seeds, folder, name);
        let ValuesByPath { seeds, chunks, folders, names, by_path, .. } = self;
        // What:     `while let Some(moved) = ...` loops over the places the hole's walk visits,
        //           stopping when none is left;
        //           `settle` gets each place's hash as a value.
        // Why:      Only the caller knows the key at each moved place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hole = byPath.removing(place, hash);
        // while (true) { const moved = hole.place(); if (moved === undefined) break; hole.settle(hashOfPlace(seeds, chunks, folders, names, moved)); }
        // hole.close();
        // ```
        let mut hole = by_path.removing(narrow(place), hash);
        while let Some(moved) = hole.place() {
            hole.settle(hash_of_place(seeds, chunks, folders, names, moved));
        }
        hole.close();
        if place != last {
            let moved_hash: u64 = hash_of_place(seeds, chunks, folders, names, narrow(last));
            by_path.rename(narrow(last), narrow(place), moved_hash);
            chunks[place / CHUNK][place % CHUNK] = chunks[last / CHUNK][last % CHUNK];
        }
        // What:     `pop()` drops the last element of the last chunk.
        // Why:      The list is one shorter, and an emptied chunk goes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chunks.at(-1).pop();
        // ```
        chunks[last / CHUNK].pop();
        if last % CHUNK == 0 {
            chunks.pop();
        }
        self.count -= 1;
        self.removed += 1;
        return true;
    }
}

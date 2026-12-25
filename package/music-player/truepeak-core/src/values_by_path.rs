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

/// The table that finds a place by its key's hash.
mod places_by_hash;

/// Import the table that finds a place by its key's hash and its empty-cell mark.
/// What:
///     `PlacesByHash` holds places only,
///     no keys;
///     `EMPTY` is the value of a cell that holds no place.
/// Why:
///     Paths and folders are kept once,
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
/// Import the hashing interfaces.
/// What:
///     `BuildHasher` makes a hasher,
///     and `Hasher` takes bytes and gives the hash.
/// Why:
///     A path is hashed from its two parts without joining them first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into Map, so there is nothing to import.
/// ```
use std::hash::{BuildHasher, Hasher};

/// How many values one chunk of the list holds.
/// The list grows by a chunk,
/// so filling it never holds the old and the new list of values at once.
const CHUNK: usize = 4096;

/// Where a run of bytes starts in a block and how long it is,
/// both as 32-bit numbers.
#[derive(Clone, Copy)]
struct Span {
    /// First byte.
    start: u32,
    /// Count of bytes.
    length: u32,
}

/// Converts a place or length to the 32 bits it is stored in.
fn narrow(value: usize) -> u32 {
    // What:     `u32::try_from` fails when the number does not fit, and `expect` stops the program with these words.
    // Why:      A list of four billion paths or four gigabytes of names does not fit any device this runs on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value > 0xffffffff) throw new Error(...); return value;
    // ```
    return u32::try_from(value).expect("the paths of one list stay below 32 bits of places and name bytes");
}

/// The bytes a span names in a block.
fn bytes_of(
    block: &[u8],
    span: Span,
) -> &[u8] {
    // What:     `&block[a..b]` lends the bytes from `a` up to `b` without copying them.
    // Why:      A name is read where it lies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return block.subarray(start, start + length);
    // ```
    return &block[span.start as usize..span.start as usize + span.length as usize];
}

/// Adds bytes at the end of a block and says where they lie.
fn added(
    block: &mut Vec<u8>,
    bytes: &[u8],
) -> Span {
    let span: Span = Span { start: narrow(block.len()), length: narrow(bytes.len()) };
    // Copies the bytes onto the end of the block.
    block.extend_from_slice(bytes);
    return span;
}

/// How many bytes one block of names holds,
/// a power of two so that a name's place splits into its block and its offset.
const NAME_BLOCK: usize = 1 << 16;

/// The files' parts of the paths,
/// in blocks of `NAME_BLOCK` bytes.
/// One growing block would copy all of itself each time it filled,
/// and keep up to half of itself empty.
/// A span's `start` holds the block's number times `NAME_BLOCK` plus the offset in it,
/// and no name lies in two blocks.
/// What:
///     `Vec<Vec<u8>>` is a list of byte lists.
/// Why:
///     Only the last one has room left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Names { blocks: Uint8Array[] }
/// ```
#[derive(Clone, Default)]
struct Names {
    /// The blocks,
    /// filled in order.
    blocks: Vec<Vec<u8>>,
}

/// Adding and reading names.
impl Names {
    /// Adds a name and says where it lies.
    fn added(
        &mut self,
        name: &[u8],
    ) -> Span {
        // What:     `match self.blocks.last()` takes the last block, or nothing when there is none.
        // Why:      A name that does not fit the last block starts the next one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tooLong = !last || last.length + name.length > NAME_BLOCK;
        // ```
        let too_long: bool = match self.blocks.last() {
            Some(block) => block.len() + name.len() > NAME_BLOCK,
            None => true,
        };
        if too_long {
            // The first block grows as it fills, so a short list takes little; the next ones are made whole.
            let room: usize = if self.blocks.is_empty() { 0 } else { NAME_BLOCK };
            self.blocks.push(Vec::with_capacity(room));
        }
        let number: usize = self.blocks.len() - 1;
        // `&mut` lends the last block for writing.
        let block: &mut Vec<u8> = &mut self.blocks[number];
        let span: Span = Span { start: narrow(number * NAME_BLOCK + block.len()), length: narrow(name.len()) };
        block.extend_from_slice(name);
        return span;
    }

    /// The bytes a span names.
    fn bytes(
        &self,
        span: Span,
    ) -> &[u8] {
        // `/` and `%` take the block's number and the offset back apart.
        let start: usize = span.start as usize % NAME_BLOCK;
        return &self.blocks[span.start as usize / NAME_BLOCK][start..start + span.length as usize];
    }
}

/// Cuts a path after its last `/` into the folder's part and the file's part,
/// which joined are the path again.
fn cut(path: &[u8]) -> (&[u8], &[u8]) {
    // What:     `path.iter().rev().enumerate()` walks the bytes from the end,
    //           giving each byte and how far it lies from the end;
    //           `b'/'` is the byte value of the slash.
    // Why:      Files of one folder share everything up to the last `/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // for (let back = 0; back < path.length; back += 1) {
    //   if (path[path.length - 1 - back] === 0x2f) { at = path.length - back; break; }
    // }
    // return [path.subarray(0, at), path.subarray(at)];
    // ```
    let mut at: usize = 0;
    for (back, byte) in path.iter().rev().enumerate() {
        if *byte == b'/' {
            at = path.len() - back;
            break;
        }
    }
    return path.split_at(at);
}

/// The hash of a path given as its two parts.
/// Every caller cuts with `cut`,
/// so one path is always hashed the same way.
fn hash_of_parts(
    seeds: &RandomState,
    folder: &[u8],
    name: &[u8],
) -> u64 {
    // What:     `build_hasher()` makes one seeded hasher; `write` feeds it and `finish` reads the hash.
    // Why:      The folder's length goes in too, so the two parts cannot be moved across the cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash(folder, folder.length, name);
    // ```
    let mut hasher = seeds.build_hasher();
    hasher.write(folder);
    hasher.write_usize(folder.len());
    hasher.write(name);
    return hasher.finish();
}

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

/// The folders' parts of the paths,
/// each kept once.
#[derive(Clone, Default)]
struct Folders {
    /// All folder parts,
    /// one after another.
    bytes: Vec<u8>,
    /// Where each folder part lies.
    spans: Vec<Span>,
    /// Finds a folder's place by its bytes.
    by_hash: PlacesByHash,
}

/// The folder operations.
impl Folders {
    /// The bytes of the folder at a place.
    fn part(
        &self,
        place: u32,
    ) -> &[u8] {
        return bytes_of(&self.bytes, self.spans[place as usize]);
    }

    /// The place of a folder's part,
    /// added when it is new.
    fn place_of(
        &mut self,
        seeds: &RandomState,
        folder: &[u8],
    ) -> u32 {
        // Files come folder by folder, so the folder added last is most often the one.
        // What:     `if let Some(span) = self.spans.last()` runs the block only when a folder was added before;
        //           `*span` copies the borrowed span out.
        // Why:      The common case is answered before the table is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = spans.at(-1); if (last && bytesOf(bytes, last) === folder) return spans.length - 1;
        // ```
        if let Some(span) = self.spans.last() {
            if bytes_of(&self.bytes, *span) == folder {
                return narrow(self.spans.len() - 1);
            }
        }
        let hash: u64 = seeds.hash_one(folder);
        // What:     `for place in ...` visits each place the table's walk over this hash gives.
        // Why:      A known folder is returned as soon as its bytes match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const place of byHash.walk(hash)) if (part(place) === folder) return place;
        // ```
        for place in self.by_hash.walk(hash) {
            if self.part(place) == folder {
                return place;
            }
        }
        let place: u32 = narrow(self.spans.len());
        let span: Span = added(&mut self.bytes, folder);
        self.spans.push(span);
        // What:     `let Folders { .. } = self;` names the fields apart.
        // Why:      The table is changed while the loop reads the other two, which Rust allows only field by field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { bytes, spans, byHash } = this;
        // const old = byHash.growIfDue();
        // if (old) for (const moved of old) if (moved !== EMPTY) byHash.putHeld(moved, hashOne(bytesOf(bytes, spans[moved])));
        // byHash.insert(place, hash);
        // ```
        let Folders { bytes, spans, by_hash } = self;
        if let Some(old) = by_hash.grown_if_due() {
            for moved in old {
                if moved != EMPTY {
                    by_hash.put_held(moved, seeds.hash_one(bytes_of(bytes, spans[moved as usize])));
                }
            }
        }
        by_hash.insert(place, hash);
        return place;
    }
}

/// The hash of the key at a place in the table,
/// given the fields that hold it.
/// What:
///     `chunks` holds the slots,
///     `folders` and `names` the path's two parts,
///     `at` the place,
///     and `seeds` the hashing seed;
///     `<V>` is the caller's value type,
///     like `<V>` in TS.
/// Why:
///     A caller that moves places in the table hands each place's hash as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashOfPlace(seeds, chunks, folders, names, at): bigint
/// ```
fn hash_of_place<V>(
    seeds: &RandomState,
    chunks: &[Vec<Slot<V>>],
    folders: &Folders,
    names: &Names,
    at: u32,
) -> u64 {
    // `&chunks[..][..]` lends the slot at that place.
    let slot: &Slot<V> = &chunks[at as usize / CHUNK][at as usize % CHUNK];
    return hash_of_parts(seeds, folders.part(slot.folder), names.bytes(slot.name));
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

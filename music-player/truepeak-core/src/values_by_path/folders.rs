//! The folders' parts of the paths,
//! each kept once,
//! and the table that finds one by its bytes.

/// Import the table that finds a folder's place by its hash and the trait that lends a place's hash.
/// What:
///     `PlacesByHash` holds places only,
///     no keys,
///     and `HashOfPlace` is what its owner implements to give the hash of the key at a place.
/// Why:
///     Folders are kept once here,
///     and the table asks this list for old places' hashes when it grows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HashOfPlace, PlacesByHash } from "./places_by_hash";
/// ```
use super::places_by_hash::{
    HashOfPlace,
    PlacesByHash,
};
/// Import the span a folder lies at and the helpers that read and add its bytes.
/// What:
///     `Span` says where a run of bytes starts and how long it is,
///     `added` copies bytes onto a block and answers their span,
///     `bytes_of` lends those bytes,
///     and `narrow` turns a length into its 32 bits.
/// Why:
///     A folder's bytes sit in one block,
///     and a place is looked up by the span kept beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Span, added, bytes_of, narrow } from "./values_by_path";
/// ```
use super::{
    Span,
    added,
    bytes_of,
    narrow,
};
/// Import the standard library's randomly seeded hasher factory.
/// What:
///     `RandomState` makes hashers seeded differently in each process,
///     as `HashMap` does.
/// Why:
///     A hostile facts file cannot pick folders that all land in one cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into Map, so there is nothing to import.
/// ```
use std::collections::hash_map::RandomState;
/// Import the hasher factory interface.
/// What:
///     `BuildHasher` makes a hasher.
/// Why:
///     `hash_one` hashes a folder's bytes with the map's seeded hasher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into Map, so there is nothing to import.
/// ```
use std::hash::BuildHasher;

/// What:
///     `pub(super) struct HashOfFolders<'a>` lends the fields that hold folder parts,
///     so the table can hash the key at a place while it grows.
///     `'a` is how long it lends those fields;
///     its sibling is a closure over the same three fields.
/// Why:
///     The table keeps places only and asks for the hash of each old place it moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HashOfFolders { constructor(private seeds: RandomState, private bytes: Uint8Array, private spans: Span[]) {} }
/// ```
pub(super) struct HashOfFolders<'a> {
    /// The hashing seed of the folders' table.
    seeds: &'a RandomState,
    /// All folder parts,
    /// one after another.
    bytes: &'a [u8],
    /// Where each folder part lies.
    spans: &'a [Span],
}

/// What:
///     `impl HashOfPlace for HashOfFolders<'_>` hashes the folder bytes at one place.
/// Why:
///     Growing the table needs the hash of the key at every old place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements HashOfPlace
/// ```
impl HashOfPlace for HashOfFolders<'_> {
    /// What:
    ///     `hash_of_place` hashes the bytes of the folder at `place`,
    ///     with the map's seeded hasher.
    /// Why:
    ///     The hasher must be the one the folders' table was filled with.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hashOfPlace(place: number): bigint
    /// ```
    fn hash_of_place(
        &self,
        place: u32,
    ) -> u64 {
        return self
            .seeds
            .hash_one(bytes_of(self.bytes, self.spans[place as usize]));
    }
}

/// The folders' parts of the paths,
/// each kept once.
/// What:
///     `struct Folders` holds all folder bytes,
///     the span of each folder in them,
///     and the table that finds a span by the bytes' hash;
///     `Vec<u8>` is a growable byte buffer and `Vec<Span>` a growable list of spans.
/// Why:
///     A library keeps many files in the same folder,
///     so a folder's bytes are stored once for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Folders { bytes: Uint8Array; spans: Span[]; byHash: PlacesByHash; }
/// ```
#[derive(Clone, Default)]
pub(super) struct Folders {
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
    pub(super) fn part(
        &self,
        place: u32,
    ) -> &[u8] {
        return bytes_of(&self.bytes, self.spans[place as usize]);
    }

    /// The place of a folder's part,
    /// added when it is new.
    pub(super) fn place_of(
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
        if let Some(span) = self.spans.last()
            && bytes_of(&self.bytes, *span) == folder
        {
            return narrow(self.spans.len() - 1);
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
        // Why:      The table is changed while `keys` lends the other two fields, which Rust allows only field by field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { bytes, spans, byHash } = this;
        // byHash.insert(place, hash, new HashOfFolders(seeds, bytes, spans));
        // ```
        let Folders {
            bytes,
            spans,
            by_hash,
        } = self;
        let keys: HashOfFolders<'_> = HashOfFolders {
            seeds,
            bytes,
            spans,
        };
        by_hash.insert(place, hash, &keys);
        return place;
    }
}

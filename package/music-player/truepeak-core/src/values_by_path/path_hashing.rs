//! Cutting a path into its folder and file parts,
//! and hashing one path in either form it is asked for.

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
use std::hash::{
    BuildHasher,
    Hasher,
};

/// Import the stored slot and the lists that hold a path's two parts.
/// What:
///     `Slot` is one stored value with its folder place and name span,
///     `Folders` keeps folder parts,
///     `Names` keeps file parts,
///     and `CHUNK` is how many slots one chunk of the values holds.
/// Why:
///     Hashing the key at a place reads the slot and then the folder and name bytes it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Slot, Folders, Names, CHUNK } from "./values_by_path";
/// ```
use super::{
    CHUNK,
    Folders,
    Names,
    Slot,
};

/// Cuts a path after its last `/` into the folder's part and the file's part,
/// which joined are the path again.
pub(super) fn cut(path: &[u8]) -> (&[u8], &[u8]) {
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
pub(super) fn hash_of_parts(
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
pub(super) fn hash_of_place<V>(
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

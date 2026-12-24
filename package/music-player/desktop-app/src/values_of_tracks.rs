//! What is known of each track,
//! by its path,
//! in little memory:
//! the controller's facts and the window's measures are kept here.
//!
//! A `HashMap<PathBuf, V>` keeps each whole path on the heap and a header of it in every cell,
//! which at a million tracks was more than the values themselves.
//! `truepeak_core::values_by_path` keeps each folder once.

/// Import the text that is borrowed or owned.
/// What:
///     `Component` is one step of a path:
///     a drive prefix,
///     the root,
///     or a name.
/// Why:
///     A key is made from the steps,
///     so that two spellings of one path are one key,
///     as they are one `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from "node:path";
/// ```
use std::path::Component;
/// Import the borrowed path.
/// What:
///     `Path` is a view of a path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Asking about a track only reads its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::path::Path;
/// Import the map that keeps each path once.
/// What:
///     `ValuesByPath` maps a path's bytes to a value.
/// Why:
///     It holds the values here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ValuesByPath } from "truepeak-core/values_by_path";
/// ```
use truepeak_core::values_by_path::ValuesByPath;

/// A value with a smaller form to be kept in.
/// What:
///     A `trait` is an interface.
///     `type Packed: Copy;` is a type each implementation names,
///     which is copied by value.
/// Why:
///     `Option<f64>` takes sixteen bytes;
///     with one bit for "present" it takes eight,
///     a million times over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface KeptInLittle<V, Packed> { packed(value: V): Packed; unpacked(packed: Packed): V; }
/// ```
pub trait KeptInLittle: Copy {
    /// The smaller form.
    type Packed: Copy;
    /// The smaller form of this value.
    fn packed(self) -> Self::Packed;
    /// The value again.
    fn unpacked(packed: Self::Packed) -> Self;
}

/// The two halves of a number's sixty four bits,
/// low half first.
/// Two 32-bit numbers may start at any multiple of four bytes,
/// where one `f64` must start at a multiple of eight and pads the record.
pub(crate) fn halves_of(value: f64) -> [u32; 2] {
    // What:     `to_bits()` reads the number's bits as a `u64`; `as u32` keeps the low half.
    // Why:      The bits come back unchanged, whatever the number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = new BigUint64Array(new Float64Array([value]).buffer)[0];
    // ```
    let bits: u64 = value.to_bits();
    return [bits as u32, (bits >> 32) as u32];
}

/// The number whose halves these are.
pub(crate) fn number_of(halves: [u32; 2]) -> f64 {
    // `u64::from` widens without loss, `<<` moves the high half up, and `|` joins them.
    return f64::from_bits(u64::from(halves[0]) | (u64::from(halves[1]) << 32));
}

/// The bytes a path is kept and found under:
/// its steps joined with `/`.
/// Two paths that are equal as `PathBuf`s,
/// such as with a doubled separator,
/// or with either separator on Windows,
/// give the same bytes.
fn key_of(path: &Path) -> Vec<u8> {
    // `with_capacity` reserves what the path takes, which the key never exceeds.
    let mut key: Vec<u8> = Vec::with_capacity(path.as_os_str().len());
    let mut after_name: bool = false;
    // What:     `components()` walks the path's steps.
    // Why:      The walk drops what `PathBuf` equality ignores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const step of path.split(sep).filter(Boolean)) {}
    // ```
    for step in path.components() {
        if step == Component::RootDir {
            key.push(b'/');
            after_name = false;
            continue;
        }
        if after_name {
            key.push(b'/');
        }
        // `as_encoded_bytes()` lends the step's bytes as the system wrote them.
        key.extend_from_slice(step.as_os_str().as_encoded_bytes());
        // A drive prefix is followed by the root or a name without a separator of its own.
        after_name = !matches!(step, Component::Prefix(_));
    }
    return key;
}

/// One value for each track path.
/// What:
///     `<V: KeptInLittle>` accepts value types that name a smaller form;
///     the map holds that form.
/// Why:
///     Callers put values in and get values back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ValuesOfTracks<V> { private kept = new ValuesByPath<Packed>(); }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ValuesOfTracks<V: KeptInLittle> {
    /// The smaller forms,
    /// by the path's key.
    kept: ValuesByPath<V::Packed>,
}

/// An empty map.
impl<V: KeptInLittle> Default for ValuesOfTracks<V> {
    /// Nothing is known yet,
    /// and nothing is allocated.
    fn default() -> ValuesOfTracks<V> {
        return ValuesOfTracks { kept: ValuesByPath::default() };
    }
}

/// Asking and telling.
impl<V: KeptInLittle> ValuesOfTracks<V> {
    /// How many tracks have a value.
    #[must_use]
    pub fn len(&self) -> usize {
        return self.kept.len();
    }

    /// Whether no track has a value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        return self.kept.is_empty();
    }

    /// The value of a track,
    /// or nothing.
    #[must_use]
    pub fn get(
        &self,
        path: &Path,
    ) -> Option<V> {
        // What:     `?` leaves with "nothing" for an unknown path; `*` copies the found form out.
        // Why:      The caller keeps the value while the map changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packed = kept.get(keyOf(path)); if (packed === undefined) return undefined;
        // ```
        let packed: V::Packed = *self.kept.get(&key_of(path))?;
        // `Some(...)` is the "found" case.
        return Some(V::unpacked(packed));
    }

    /// Stores a track's value over any it had.
    pub fn insert(
        &mut self,
        path: &Path,
        value: V,
    ) {
        // Whether the path was held already is of no use here.
        self.kept.insert(&key_of(path), value.packed());
    }

    /// Forgets a track's value.
    pub fn remove(
        &mut self,
        path: &Path,
    ) {
        // Whether there was one is of no use here.
        self.kept.remove(&key_of(path));
    }
}

/// The bytes a track takes,
/// and the values that come back.
#[cfg(test)]
#[path = "values_of_tracks_tests.rs"]
mod tests;

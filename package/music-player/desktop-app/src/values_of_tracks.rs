//! What is known of each track,
//! by its path,
//! in little memory:
//! the controller's facts and the window's measures are kept here.
//!
//! A `HashMap<PathBuf, V>` keeps each whole path on the heap and a header of it in every cell,
//! which at a million tracks was more than the values themselves.
//! `truepeak_core::values_by_path` keeps each folder once.

/// Import the bytes that are borrowed or owned.
/// What:
///     `Cow` holds either a borrowed value or an owned one.
/// Why:
///     A key is mostly the path's own bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::borrow::Cow;
/// Import the step of a path.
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
/// Import the kinds of a Windows path prefix.
/// What:
///     `Prefix` says whether a path starts with a drive,
///     a share or a device,
///     and gives its parts.
/// Why:
///     A key spells each prefix one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prefix = { kind: "disk" | "share" | "device" };
/// ```
use std::path::Prefix;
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

/// The path's own bytes,
/// when they are already what `spelled_anew` would make of them,
/// as the paths of a walked folder are.
/// Copying and walking a path costs more than looking it up,
/// which a row and a press do.
/// On Windows this is never tried:
/// its paths have `\` between steps and the key has `/`.
fn plain_bytes(path: &Path) -> Option<&[u8]> {
    if cfg!(windows) {
        return None;
    }
    let bytes: &[u8] = path.as_os_str().as_encoded_bytes();
    let mut step_start: usize = 0;
    // One pass looks at each step between separators; only a step that equality ignores matters.
    for (at, byte) in bytes.iter().enumerate() {
        if *byte == b'/' {
            // `&bytes[a..b]` lends the bytes of one step.
            let step: &[u8] = &bytes[step_start..at];
            // An empty step is a doubled separator, except before the root.
            if (step.is_empty() && at != 0) || step == b"." {
                return None;
            }
            step_start = at + 1;
        }
    }
    let last: &[u8] = &bytes[step_start..];
    if last == b"." || (last.is_empty() && bytes.len() > 1) {
        return None;
    }
    // `Some(..)` is the "yes, these bytes" case.
    return Some(bytes);
}

/// The bytes a path is kept and found under.
/// What:
///     `Cow<'_, [u8]>` is bytes that are either borrowed from the path (`'_`) or owned.
/// Why:
///     Nearly every path is used as it is,
///     and only another spelling is copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyOf = (path: string): string => isPlain(path) ? path : spelledAnew(path);
/// ```
fn key_of(path: &Path) -> Cow<'_, [u8]> {
    if let Some(bytes) = plain_bytes(path) {
        // `Cow::Borrowed` lends the path's own bytes.
        return Cow::Borrowed(bytes);
    }
    // `Cow::Owned` holds bytes made here.
    return Cow::Owned(spelled_anew(path));
}

/// Adds a Windows drive or share prefix to a key,
/// in one spelling for each prefix that `PathBuf` equality tells apart:
/// the drive letter as the standard library reads it,
/// in capitals,
/// and `\` in front of and inside a share,
/// whichever slash the path was written with.
/// What:
///     `Prefix` is the parsed prefix,
///     one variant for each kind:
///     a drive,
///     a share,
///     a device,
///     or the long-path form of each.
/// Why:
///     The prefix's own bytes keep the letter's case and the slashes as written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushPrefix(key: number[], prefix: Prefix): void {}
/// ```
fn push_prefix(
    key: &mut Vec<u8>,
    prefix: Prefix<'_>,
) {
    // What:     `match` takes the variant apart; `br"..."` is a byte string in which `\` stands for itself.
    // Why:      Each kind keeps a start of its own, so two kinds never give one key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (prefix.kind) { case "disk": key.push(prefix.letter, ":"); break; }
    // ```
    match prefix {
        Prefix::Disk(letter) => key.extend_from_slice(&[letter, b':']),
        Prefix::VerbatimDisk(letter) => {
            key.extend_from_slice(br"\\?\");
            key.extend_from_slice(&[letter, b':']);
        }
        Prefix::UNC(server, share) => {
            key.extend_from_slice(br"\\");
            key.extend_from_slice(server.as_encoded_bytes());
            key.push(b'\\');
            key.extend_from_slice(share.as_encoded_bytes());
        }
        Prefix::VerbatimUNC(server, share) => {
            key.extend_from_slice(br"\\?\UNC\");
            key.extend_from_slice(server.as_encoded_bytes());
            key.push(b'\\');
            key.extend_from_slice(share.as_encoded_bytes());
        }
        Prefix::DeviceNS(device) => {
            key.extend_from_slice(br"\\.\");
            key.extend_from_slice(device.as_encoded_bytes());
        }
        Prefix::Verbatim(name) => {
            key.extend_from_slice(br"\\?\");
            key.extend_from_slice(name.as_encoded_bytes());
        }
    }
}

/// The bytes of a path that is spelled in another way:
/// its steps joined with `/`.
/// Two paths that are equal as `PathBuf`s,
/// such as with a doubled separator,
/// or with either separator on Windows,
/// give the same bytes.
fn spelled_anew(path: &Path) -> Vec<u8> {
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
        // `if let` runs the block for a drive or share prefix only, which stands first.
        if let Component::Prefix(prefix) = step {
            push_prefix(&mut key, prefix.kind());
            continue;
        }
        if after_name {
            key.push(b'/');
        }
        // `as_encoded_bytes()` lends the step's bytes as the system wrote them.
        key.extend_from_slice(step.as_os_str().as_encoded_bytes());
        after_name = true;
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
        return ValuesOfTracks {
            kept: ValuesByPath::default(),
        };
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

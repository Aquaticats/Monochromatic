//! What:
//!  Where each value and key of a config file sits,
//! looked up by JSON pointer.
//! Why:
//!  The decoder reads a plain `serde_json::Value`,
//! which has forgotten line and column;
//!  this table remembers them so every decode message can say `file:line:col` beside its pointer.
//!  Lookups cost the pointer's length,
//! so reporting many problems stays linear in the config.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ConfigLocations { valueAt(pointer: string): Location | undefined; keyAt(pointer: string): Location | undefined }
//! ```

/// What:
///  Imports `Diagnostic` from `crate::diagnostic`.
/// Why:
///  A malformed pointer is reported with the same positioned error shape as every other config problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Diagnostic } from './diagnostic';
/// ```
use crate::diagnostic::Diagnostic;
/// What:
///  Imports `HashMap` from `std::collections`.
///  `HashMap<K, V>` is a key-to-value table (TS:
/// `Map<K, V>`;
/// sibling `BTreeMap` keeps keys sorted).
/// Why:
///  Finding an object member by key must not scan every sibling,
/// or a config with many keys would cost quadratic time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map is global in TS
/// ```
use std::collections::HashMap;

/// What:
///  A one-based line and column in the config file.
/// Why:
///  People read `file:line:col`;
/// offsets are not what an editor jumps to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Location = { line: number; column: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Location {
    /// Line,
    /// counting from 1.
    pub line: usize,
    /// Column in Unicode scalar values,
    /// counting from 1.
    pub column: usize,
}

/// What:
///  Where one node of the config sits,
/// and where its children sit.
///  `Vec<LocationNode>` is a growable list of owned nodes (TS:
/// `LocationNode[]`);
///  `Option<HashMap<..>>` is `Some` only for objects.
/// Why:
///  The tree has the same shape as the JSON value,
/// so a pointer's segments walk it directly.
///  Arrays are reached by index;
/// objects through `by_key`,
/// which holds each key's index in `items`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LocationNode = { value: Location; key?: Location; items: LocationNode[]; byKey?: Map<string, number> };
/// ```
#[derive(Clone, Debug)]
pub struct LocationNode {
    /// Where this value starts.
    pub value: Location,
    /// Where this value's own key starts,
    /// when the value is an object member.
    pub key: Option<Location>,
    /// Array elements or object member values,
    /// in source order.
    pub items: Vec<LocationNode>,
    /// For an object,
    /// each key's index into `items`;
    /// `None` for arrays and scalars.
    pub by_key: Option<HashMap<String, usize>>,
}

/// What:
///  The location table of one parsed config.
/// Why:
///  The decoder's `Reader` borrows it to turn a pointer into a position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConfigLocations = { root: LocationNode };
/// ```
#[derive(Clone, Debug)]
pub struct ConfigLocations {
    /// The document root.
    pub root: LocationNode,
}

/// What:
///  Escape one object key or array index for use as a JSON pointer segment (RFC 6901).
///  `~` becomes `~0` and `/` becomes `~1`.
/// Why:
///  A key that contains a slash would otherwise read as two segments and point at the wrong node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerSegment(key: string): string { return key.replaceAll('~', '~0').replaceAll('/', '~1'); }
/// ```
pub fn pointer_segment(key: &str) -> String {
    return key.replace('~', "~0").replace('/', "~1");
}

/// What:
///  Undo [`pointer_segment`] for one segment.
/// Why:
///  Lookups compare against the keys as written in the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescapeSegment(segment: string): string { return segment.replaceAll('~1', '/').replaceAll('~0', '~'); }
/// ```
fn unescape_segment(segment: &str) -> String {
    return segment.replace("~1", "/").replace("~0", "~");
}

/// What:
///  Step from a node to one child.
/// Why:
///  An object is stepped into by key and an array by index,
/// and the walk below should not care which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LocationNode { child(segment: string): LocationNode | undefined }
/// ```
impl LocationNode {
    /// What:
    ///  The child named by one unescaped pointer segment:
    /// the member with that key for an object,
    /// the element at that index for an array,
    /// nothing for a scalar or a segment that does not resolve.
    ///  It returns a `pointer-invalid` error for an array segment that is not a canonical index,
    /// such as one with a leading zero.
    /// Why:
    ///  Lookup costs one table probe,
    /// so a config with many keys is not scanned member by member,
    /// and a malformed array index cannot silently resolve as another element.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// child(segment: string): LocationNode | undefined | never
    /// ```
    fn child(
        &self,
        segment: &str,
    ) -> Result<Option<&LocationNode>, Diagnostic> {
        if let Some(by_key) = &self.by_key {
            let index = match by_key.get(segment) {
                Some(index) => index,
                None => return Ok(None),
            };
            return Ok(self.items.get(*index));
        }
        // What:
        //  Reject `01` and every other non-canonical array index before parsing it as a number.
        // Why:
        //  `usize::parse` would read `01` as index 1, while RFC 6901 allows only `0` or a number with no leading zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (segment.length > 1 && segment.startsWith('0')) throw pointerInvalid(segment);
        // ```
        if segment.len() > 1 && segment.starts_with('0') {
            let message = format!(
                "JSON pointer array index {segment:?} has a leading zero; RFC 6901 allows 0 or a number without a leading zero"
            );
            return Err(Diagnostic::new("pointer-invalid", &message));
        }
        let index = match segment.parse::<usize>() {
            Ok(index) => index,
            Err(_) => {
                let message = format!(
                    "JSON pointer array index {segment:?} is not a non-negative integer without a leading zero"
                );
                return Err(Diagnostic::new("pointer-invalid", &message));
            }
        };
        return Ok(self.items.get(index));
    }
}

/// What:
///  The lookups.
/// Why:
///  A pointer that no longer resolves (a key that is missing from the file) still has a useful position:
///  the deepest ancestor that does exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConfigLocations { valueAt(pointer: string): Location | undefined }
/// ```
impl ConfigLocations {
    /// What:
    ///  Walk a pointer from the root and return the node it reaches,
    /// or the deepest node it did reach.
    ///  The pair's boolean says whether the whole pointer resolved,
    /// and a pointer without its leading slash or with a malformed array index is an error.
    /// Why:
    ///  Both lookups below share the walk;
    /// the boolean keeps "this exact node" apart from "the nearest ancestor",
    /// and the error stops a malformed pointer from being read as another pointer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walk(pointer: string): [LocationNode, boolean] // throws on malformed pointer
    /// ```
    fn walk(
        &self,
        pointer: &str,
    ) -> Result<(&LocationNode, bool), Diagnostic> {
        if !pointer.is_empty() && !pointer.starts_with('/') {
            let message = format!("JSON pointer {pointer:?} must be empty or start with '/'");
            return Err(Diagnostic::new("pointer-invalid", &message));
        }
        let mut node = &self.root;
        if pointer.is_empty() {
            return Ok((node, true));
        }
        for raw in pointer.split('/').skip(1) {
            let segment = unescape_segment(raw);
            let Some(found) = node.child(&segment)? else {
                return Ok((node, false));
            };
            node = found;
        }
        return Ok((node, true));
    }

    /// What:
    ///  The position where the value at `pointer` starts,
    ///  or where its nearest existing ancestor starts when the pointer names something absent;
    ///  a malformed pointer is an error.
    /// Why:
    ///  A "missing required key" message should point at the object that lacks it,
    /// while a malformed pointer must not be answered with a position for a different node.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// valueAt(pointer: string): Location // throws on malformed pointer
    /// ```
    pub fn value_at(
        &self,
        pointer: &str,
    ) -> Result<Location, Diagnostic> {
        return Ok(self.walk(pointer)?.0.value);
    }

    /// What:
    ///  The position of the key of the member at `pointer`;
    ///  falls back to [`ConfigLocations::value_at`] when the member is absent or has no key (the root,
    /// an array element),
    ///  and a malformed pointer is an error.
    /// Why:
    ///  An "unknown key" message should point at the key the person typed,
    /// while a malformed pointer must not be answered with a position for a different key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keyAt(pointer: string): Location // throws on malformed pointer
    /// ```
    pub fn key_at(
        &self,
        pointer: &str,
    ) -> Result<Location, Diagnostic> {
        let (node, exact) = self.walk(pointer)?;
        if exact && let Some(key) = node.key {
            return Ok(key);
        }
        return Ok(node.value);
    }
}

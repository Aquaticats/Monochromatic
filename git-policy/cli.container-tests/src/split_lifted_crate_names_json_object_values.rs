//! What:
//!  JavaScript `Object` shape and value-order rules over the document-ordered JSON tree.
//! Why:
//!  The lifted libraries file is read by `memberOf` and `Object.values`,
//!  which accept arrays as objects,
//!  keep the last duplicate member,
//!  order integer-like keys first in numeric order and then other keys in insertion order.
//!  The shared `the-crate-split-rounds-left-data-shapes.ts` helpers are not ported yet,
//!  so this is the typed integration point for that behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! isAnObject(value); memberOf({ holder, name }); Object.values(member);
//! ```

/// Import the order-preserving JSON tree.
use crate::crate_loop_json_order::OrderedJson;

/// What:
///  Whether a JSON value is an object as JavaScript's `isAnObject` guard asks.
/// Why:
///  Arrays and objects pass the guard,
///  while null and scalars do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'object' && value !== null
/// ```
pub fn is_an_object(value: &OrderedJson) -> bool {
    return matches!(value, OrderedJson::Object(_) | OrderedJson::Array(_));
}

/// The array index an object key spells,
/// or None for any other key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = Number(key);
/// Number.isInteger(index) && index >= 0 && index <= 4294967294 && String(index) === key ? index : undefined;
/// ```
fn array_index_of(key: &str) -> Option<u64> {
    if key.is_empty() {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    // The numeric value read so far.
    let mut value: u64 = 0;
    for character in key.chars() {
        if !character.is_ascii_digit() {
            return None;
        }
        let digit: u64 = (character as u64) - ('0' as u64);
        let shifted: u64 = value.checked_mul(10)?;
        let next: u64 = shifted.checked_add(digit)?;
        if next > 4_294_967_294 {
            return None;
        }
        value = next;
    }
    return Some(value);
}

/// What:
///  The entries `Object.entries` yields on a JavaScript object or array.
/// Why:
///  Duplicate JSON keys keep their first position and last value,
///  integer-like keys come first in numeric order,
///  and every other key keeps insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(value)
/// ```
pub fn js_entries_of(value: &OrderedJson) -> Vec<(String, OrderedJson)> {
    return match value {
        OrderedJson::Array(items) => items
            .iter()
            .enumerate()
            .map(|(at, item)| return (at.to_string(), item.clone()))
            .collect(),
        OrderedJson::Object(members) => {
            // Each key once, at its first position, with its last parsed value.
            let mut ordered: Vec<(String, OrderedJson)> = Vec::new();
            for (key, held) in members {
                let existing = ordered
                    .iter_mut()
                    .find(|one| return one.0.as_str() == key.as_str());
                match existing {
                    Some(entry) => entry.1 = held.clone(),
                    None => ordered.push((key.clone(), held.clone())),
                }
            }
            // Integer-like keys and every other key kept apart for their order.
            let mut indices: Vec<(u64, String, OrderedJson)> = Vec::new();
            let mut others: Vec<(String, OrderedJson)> = Vec::new();
            for (key, held) in ordered {
                match array_index_of(key.as_str()) {
                    Some(number) => indices.push((number, key, held)),
                    None => others.push((key, held)),
                }
            }
            indices.sort_by_key(|one| return one.0);
            // The integer-like keys first in numeric order, then the rest.
            let mut entries: Vec<(String, OrderedJson)> = Vec::new();
            for (_, key, held) in indices {
                entries.push((key, held));
            }
            for (key, held) in others {
                entries.push((key, held));
            }
            return entries;
        }
        _ => Vec::new(),
    };
}

/// What:
///  The strings one named member holds,
///  read through `memberOf` and `Object.values`.
/// Why:
///  `memberOf` accepts the member only when it is an object or array,
///  and non-string values are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textsIn({ holder, name }) {
///   const { member } = memberOf({ holder, name });
///   if (member === undefined) return [];
///   return Object.values(member).filter((value) => typeof value === 'string');
/// }
/// ```
pub fn texts_in(
    holder: &OrderedJson,
    name: &str,
) -> Vec<String> {
    // The strings found so far.
    let mut texts: Vec<String> = Vec::new();
    // The named member, when the holder holds one.
    let mut found: Option<OrderedJson> = None;
    for (key, value) in js_entries_of(holder) {
        if key == name {
            found = Some(value);
            break;
        }
    }
    let member = match found {
        Some(held) if is_an_object(&held) => held,
        _ => return texts,
    };
    for (_, value) in js_entries_of(&member) {
        if let Some(text) = value.as_str() {
            texts.push(text.to_string());
        }
    }
    return texts;
}

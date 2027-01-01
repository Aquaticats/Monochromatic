//! Collation key shared by the folder rail and Search.
//!
//! What:
//! `collation_key` writes the ICU4X root-order sort key at primary strength as a string whose
//! byte order is the ICU4X sort-key byte order.
//! Why:
//! the folder rail and Search order names the same way,
//! and one ICU4X root order replaces the hand-written lowercase,
//! NFD and mark-dropping approximation.

/// What:
///     `crate::root_order_collator_data::RootOrderCollatorData` is the baked provider that holds
///     only the ICU4X collation root order and its NFD normalizer tables.
/// Why:
///     The root-only build turns off `icu_collator`'s bundled data,
///     so the collator reads its data from this provider instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RootOrderCollatorData } from "./root_order_collator_data";
/// ```
use crate::root_order_collator_data::RootOrderCollatorData;

/// What:
///     `icu_collator::Collator` is ICU4X's collator over Unicode Collation Algorithm root data.
///     It builds its sort key for one input string and holds the collation state.
/// Why:
///     `collation_key` needs one collator construction per call;
///     the type's `try_new_unstable` reads the root order from our provider,
///     and `write_sort_key_to` writes the key that orders names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Collator } from "icu_collator";
/// ```
use icu_collator::Collator;

/// What:
///     `icu_collator::CollatorPreferences` is the locale and collation-preference input to a collator;
///     `Default` selects the root locale with no tailoring.
/// Why:
///     The shared order is the root order with no locale tailoring,
///     so the preference value stays the default rather than following a system locale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const preferences = CollatorPreferences.default();
/// ```
use icu_collator::CollatorPreferences;

/// What:
///     `icu_collator::options::CollatorOptions` is the collator's behavior switches;
///     its `strength` field selects how many collation levels the sort key contains.
/// Why:
///     The shared key is built once with the primary level selected,
///     and the options value carries that choice into `Collator::try_new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = new CollatorOptions();
/// ```
use icu_collator::options::CollatorOptions;

/// What:
///     `icu_collator::options::Strength` is the collation-level enum;
///     `Primary` compares base letters only,
///     ignoring accents and case,
///     like the Kotlin root collator at PRIMARY.
/// Why:
///     The tie order compares primary weights only,
///     so accented and unaccented letters tie and the remaining order is the ICU4X root primary order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const strength = Strength.Primary;
/// ```
use icu_collator::options::Strength;

/// What:
///      `pub(crate) fn name_collator() -> Collator`.
///  The one collator of the shared order:
///      ICU4X root order at primary strength.
/// Why:
///       Search compares names with it,
///  and `collation_key` writes keys with it,
///  so the two cannot order names differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameCollator = () => new Intl.Collator('und', { sensitivity: 'base' });
/// ```
pub(crate) fn name_collator() -> Collator {
    // What:     `let mut options: CollatorOptions = CollatorOptions::default();`.
    //           `CollatorOptions::default()` makes a default options value; the explicit type
    //           names the ICU4X options struct (siblings are the prefs and collator types).
    // Why:      The strength assignment below mutates this owned options value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options: CollatorOptions = CollatorOptions.default();
    // ```
    let mut options: CollatorOptions = CollatorOptions::default();
    // What:     `options.strength = Some(Strength::Primary);`. `Some(...)` wraps the primary
    //           strength in the optional field type so it is explicitly set.
    // Why:      The shared tie order compares primary weights only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // options.strength = Strength.Primary;
    // ```
    options.strength = Some(Strength::Primary);
    // What:     `return match Collator::try_new_unstable(...) { ... };`.
    //           `Collator::try_new_unstable` builds the root collator from the baked provider
    //           `&RootOrderCollatorData`; `&` lends the provider for the construction call, and
    //           the `match` extracts the `Ok` collator or panics with the `Err` value.
    // Why:      Compilation has no bundled collator data here, and construction only fails when
    //           the baked root data is incomplete, which is a build defect rather than an input
    //           problem, so the function cannot proceed without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collator = Collator.tryNewUnstable(rootOrderProvider, CollatorPreferences.default(), options);
    // ```
    return match Collator::try_new_unstable(
        &RootOrderCollatorData,
        CollatorPreferences::default(),
        options,
    ) {
        // What:     `Ok(collator) => collator`. Success arm: unwrap the constructed collator.
        // Why:      The caller needs the collator to write the key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // success: use the collator
        // ```
        Ok(collator) => collator,
        // What:     `Err(error) => panic!(...)`. Failure arm: abort with the data error.
        // Why:      Root baked data cannot be missing in this build, so this is unreachable
        //           unless the build is broken; hiding it would silently misorder names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error("ICU4X root collator data is missing: " + error);
        // ```
        Err(error) => panic!("ICU4X root collator data is missing: {error:?}"),
    };
}

/// What:
///      `pub fn collation_key(text: &str) -> String`.
///  Returns the ICU4X root-order primary sort key of `text`,
///      encoded so Rust's string ordering matches the sort key's byte ordering.
/// Why:
///       Stands in for the Kotlin `Collator` at PRIMARY strength with canonical decomposition and
///  gives the folder rail,
///      the folder index and Search one fixed ICU4X root order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const collationKey = (text: string) => encodeKey(rootCollator().sortKey(text));
/// ```
pub fn collation_key(text: &str) -> String {
    // Build the collator the key is written with.
    let collator = name_collator();
    // What:     `let borrowed = collator.as_borrowed();`. Turns the owned collator into a
    //           borrowed view that exposes `write_sort_key_to`.
    // Why:      The owned collator owns its data payloads; the borrowed view is what writes keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const borrowed = collator.asBorrowed();
    // ```
    let borrowed = collator.as_borrowed();
    // What:     `let mut sort_key: Vec<u8> = Vec::new();`. `Vec<u8>` is an owned growable byte
    //           buffer (siblings are `&[u8]` and `[u8; N]`); `Vec::new()` starts it empty.
    // Why:      `write_sort_key_to` appends the primary sort-key bytes to a mutable sink we own.
    // Gotcha:   `Vec<u8>` not `String`: sort-key bytes are arbitrary bytes, not UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sortKey: number[] = [];
    // ```
    let mut sort_key: Vec<u8> = Vec::new();
    // What:     `if let Err(error) = collator.write_sort_key_to(text, &mut sort_key)`.
    //           Writes the sort key into the buffer; `&mut sort_key` lends the buffer mutably
    //           for the call, and `if let Err` catches the sink error.
    // Why:      A `Vec<u8>` sink cannot run out of space, so the error path is a build defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { collator.writeSortKeyTo(text, sortKey); } catch (error) { throw error; }
    // ```
    if let Err(error) = borrowed.write_sort_key_to(text, &mut sort_key) {
        // What:     `panic!(...)`. Abort with the sort-key write error.
        // Why:      Losing the key would silently change the name order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error("ICU4X sort key failed: " + error);
        // ```
        panic!("ICU4X sort key failed: {error:?}");
    }
    // What:     `let mut key: String = String::with_capacity(sort_key.len());`.
    //           `String` is an owned UTF-8 buffer (sibling `&str` is borrowed); it starts with
    //           room for one encoded character per key byte.
    // Why:      The public key type is `String`, and each byte is mapped to one character so
    //           string comparison follows the sort key's byte order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key: string = "";
    // ```
    let mut key: String = String::with_capacity(sort_key.len());
    // What:     `for byte in sort_key`. Moves the `Vec<u8>` into a by-value loop over each byte.
    // Why:      Each sort-key byte is encoded into the key string in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of sortKey) { /* append */ }
    // ```
    for byte in sort_key {
        // What:     `key.push(char::from(byte));`. `char::from(u8)` maps 0..=255 to Unicode
        //           scalar values U+0000..U+00FF, and `push` appends that character.
        // Why:      UTF-8 encoding of these scalar values preserves byte order, so comparing
        //           two keys with `str::cmp` equals comparing their sort-key bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // key += String.fromCharCode(byte);
        // ```
        key.push(char::from(byte));
    }
    // What:     `return key;`. Hands the encoded key back to the caller.
    // Why:      Ordering callers compare these keys directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return key;
    // ```
    return key;
}

/// What:
///      `#[cfg(test)] #[path = "folder_rail_tests.rs"] mod tests;` declares the key-order tests.
/// Why:
///       the tests live in a sidecar file so this module stays under its code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests are in folder_rail_tests.rs
/// ```
#[cfg(test)]
#[path = "folder_rail_tests.rs"]
mod tests;

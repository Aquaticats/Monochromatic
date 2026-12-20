//! A small exported bridge that keeps the shared Search collation key linked into the Android native library.
//!
//! What:
//! `musicplayer_native_collation_key_length` takes one Unicode code point,
//! builds its displayed name string,
//! asks the shared `search_core` crate for that name's ICU4X root-order key and returns the key's length.
//! Why:
//! This round prices the ICU4X collator inside the Android release build;
//! the Kotlin Search still uses its platform collator until step 7 calls the shared key,
//! so this exported entry gives the linker a real reference to `search_core::folder_rail::collation_key`.

/// What:
///     `use search_core::folder_rail::collation_key;` brings the shared ICU4X root-order
///     collation key function into this module.
/// Why:
///     The exported probe calls the one shared ordering key so the Android library links the
///     same ICU4X collator and data the desktop app uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collationKey } from "search_core/folder_rail";
/// ```
use search_core::folder_rail::collation_key;

// What:     `#[unsafe(no_mangle)]` keeps the exported symbol name exactly as written, so an
//           external caller can find it by that name.
// Why:      The probe is an exported C ABI entry; name mangling would hide it from the caller.
//
// In TS you'd write (pseudocode):
// ```ts
// // export keeps the function name
// ```
#[unsafe(no_mangle)]
/// What:
///      `pub extern "C" fn musicplayer_native_collation_key_length(codepoint: u32) -> usize`.
///  Takes one Unicode code point as a number,
///      turns the invalid case into the replacement character,
///      builds a one-character displayed name and returns the length of the ICU4X
///  root-order key for that generated name.
/// Why:
///       The Android release build links the shared collation key through this export,
///      and a caller supplies its own generated code point so no real library name is stored here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function musicplayerNativeCollationKeyLength(codepoint: number): number {
///   const character = String.fromCodePoint(codepoint);
///   return collationKey(character).length;
/// }
/// ```
pub extern "C" fn musicplayer_native_collation_key_length(codepoint: u32) -> usize {
    // What:     `let character: char = char::from_u32(codepoint).unwrap_or('\u{fffd}');`.
    //           `char::from_u32` returns an `Option<char>`; `.unwrap_or('\u{fffd}')` yields
    //           the replacement character when `codepoint` is not a Unicode scalar value.
    // Why:      Every `u32` from a caller must become some character so the probe cannot fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const character = codePointToCharOrReplacement(codepoint);
    // ```
    let character: char = char::from_u32(codepoint).unwrap_or('\u{fffd}');
    // What:     `let name: String = character.to_string();`. `.to_string()` allocates an owned
    //           UTF-8 string containing the one character.
    // Why:      `collation_key` takes a string slice, and converting once keeps the temporary
    //           string alive for the call below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: string = String.fromCodePoint(character);
    // ```
    let name: String = character.to_string();
    // What:     `let key: String = collation_key(&name);`. `&name` borrows the name text
    //           read-only for the shared key function, which returns the ICU4X key string.
    // Why:      This call is the real reference that pulls the ICU4X collator into the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key: string = collationKey(name);
    // ```
    let key: String = collation_key(&name);
    // What:     `return key.len();`. Returns the key's byte length as `usize` (the pointer-size
    //           unsigned integer; siblings are `u32` and `u64`).
    // Why:      The caller only needs a value derived from the key, and `usize` is the length
    //           type `len` already yields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return key.length;
    // ```
    return key.len();
}

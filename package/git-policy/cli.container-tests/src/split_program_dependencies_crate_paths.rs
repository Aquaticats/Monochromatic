//! What:
//!  The crate paths a Rust file writes and the lifted crate map the manifest
//!  reader uses.
//! Why:
//!  Every search for a crate path asks one predicate that honors the word
//!  boundary before the crate name,
//!  and the library spelling and manifest path helpers already exist under the
//!  lifted crate names group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { writtenCratePathOf, writtenCratePathOfALibrary, writesCratePath, libraryCratesOf } from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';
//! ```

/// Import the shared name-character predicate.
use crate::crate_loop_source_characters::is_name_code;
/// Import the existing library crate name helper reused by the map.
use crate::split_lifted_crate_names_library_names::library_crate_name_of;
/// Import the existing library crate path helper reused by the path writer.
use crate::split_lifted_crate_names_library_names::crate_path_of;
/// Import the insertion-ordered map matching TypeScript `Map` order.
use crate::source_move_allow_collections::OrderedStringMap;

/// What:
///  The crate path a Rust file writes for one crate name.
/// Why:
///  A hyphenated crate name is written with underscores and followed by two
///  colons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenCratePathOf({ crate }): string {
///   return `${crate.split('-').join('_')}::`;
/// }
/// ```
pub fn written_crate_path_of(crate_name: &str) -> String {
    // The crate name with every hyphen spelled as an underscore.
    let written: String = crate_name.replace('-', "_");
    return format!("{written}::");
}

/// What:
///  The crate path a Rust file writes for one lifted library.
/// Why:
///  The lifted library's package name adds the repository prefix before the
///  same hyphen-to-underscore spelling,
///  and the existing lifted-crate helper already owns that conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenCratePathOfALibrary({ library }): string {
///   return writtenCratePathOf({ crate: `${PACKAGE_NAME_PREFIX}${library}` });
/// }
/// ```
pub fn written_crate_path_of_a_library(library: &str) -> String {
    return crate_path_of(library);
}

/// What:
///  Whether one file's code names a crate by its written path,
///  with no name character before the crate's name.
/// Why:
///  A plain substring search would count `path_bytes::` as a use of `bytes`,
///  `hyper_rustls::` as a use of `rustls` and
///  `policy_forbidden_strings::` as a use of `forbidden_strings`.
///  A path after two colons still counts because a colon is no name
///  character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writesCratePath({ code, path }): boolean {
///   for (let at = code.indexOf(path); at >= 0; at = code.indexOf(path, at + path.length)) {
///     if (at === 0) return true;
///     if (!isNameCode(codeAt({ text: code, at: at - 1 }))) return true;
///   }
///   return false;
/// }
/// ```
pub fn writes_crate_path(
    code: &str,
    path: &str,
) -> bool {
    // An empty path matches at the start of every text, as JavaScript's `indexOf` does.
    if path.is_empty() {
        return true;
    }
    // Where the next search of the code starts.
    let mut from: usize = 0;
    while from <= code.len() {
        // Where this occurrence of the path begins, when one stands at or after `from`.
        let found: usize = match code[from..].find(path) {
            Some(offset) => from + offset,
            None => break,
        };
        // A path at the start of the code has no character before it.
        if found == 0 {
            return true;
        }
        // The character immediately before the path in this text.
        let before = code[..found].chars().next_back();
        match before {
            Some(character) => {
                if !is_name_code(character as u32) {
                    return true;
                }
            }
            None => return true,
        }
        from = found + path.len();
    }
    return false;
}

/// What:
///  The crate name of each lifted library mapped to its library job name,
///  in lift order.
/// Why:
///  A dependency line is written under the crate name,
///  and the library it belongs to is read from one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryCratesOf({ lifted }): ReadonlyMap<string, string> {
///   return new Map(lifted.map((library) => [`${PACKAGE_NAME_PREFIX}${library}`, library]));
/// }
/// ```
pub fn library_crates_of(lifted: &[String]) -> OrderedStringMap<String> {
    // Each lifted library's crate name mapped to the library job name.
    let mut crates: OrderedStringMap<String> = OrderedStringMap::new();
    for library in lifted {
        crates.insert(
            library_crate_name_of(library.as_str()),
            library.clone(),
        );
    }
    return crates;
}

//! What:
//!  The reason sentence and done verdict of round five.
//! Why:
//!  The printed line names every count and beginning,
//!  the two places library files may stand in and the first forbidden entries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const reason = libraryFiles.length === 0 ? ... : ...;
//! ```

/// Import count readout and total helpers.
use crate::split_library_code_uses::{
    counted_by,
    total_of,
};
/// Import the found record.
use crate::split_round_five_found::RoundFiveFound;
/// Import the first few names formatter.
use crate::split_syntax_in_code_lines::first_few;

/// What:
///  The two places a library file may stand in,
///  as the reason sentence names them.
/// Why:
///  Every reason ends by naming where the reading looked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_PLACES = `${PACKAGE_FOLDER}/src or in a lifted library's package under package/<job>/${CORE_RUST_FOLDER}/src`;
/// ```
pub const SOURCE_PLACES: &str =
    "package/git-policy/cli/src or in a lifted library's package under package/<job>/core-rust/src";

/// What:
///  The sentence that states the stand-alone fact no file reading proves.
/// Why:
///  Every round five reason says the build and lint of a lifted package are unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREAD_STAND_ALONE = 'it does not read whether a lifted package builds without the program';
/// ```
pub const UNREAD_STAND_ALONE: &str =
    "it does not read whether a lifted package builds without the program";

/// What:
///  The reason sentence one found record prints.
/// Why:
///  The sentence reports the count of library files,
///  each use and beginning,
///  the brace list total and the first forbidden entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reasonOf(found): string {
///   const forbidden = [...found.program, ...found.below, ...found.unplaced];
///   const first = forbidden.length === 0 ? '' : `; first: ${firstFew(forbidden)}`;
///   if (found.libraryFiles.length === 0)
///     return `no library file stands in ${SOURCE_PLACES}, so no use of a library file was counted${first}; ${UNREAD_STAND_ALONE}`;
///   return `${totalOf(found.uses.all)} paths in library files (${countedBy(found.uses.all)}), ...${first}; ${UNREAD_STAND_ALONE}`;
/// }
/// ```
pub fn reason_of(found: &RoundFiveFound) -> String {
    // Every forbidden entry in the order the sentence prints them.
    let forbidden: Vec<String> = found.forbidden();
    // The first forbidden clause,
    // empty when no forbidden entry stands.
    let first: String = if forbidden.is_empty() {
        String::new()
    } else {
        format!("; first: {}", first_few(forbidden.as_slice()))
    };
    if found.library_files.is_empty() {
        return format!(
            "no library file stands in {SOURCE_PLACES}, so no use of a library file was counted{first}; {UNREAD_STAND_ALONE}"
        );
    }
    // How many paths were read at all.
    let all: usize = total_of(&found.uses.all);
    // How many paths were entries of a brace list.
    let brace: usize = total_of(&found.uses.brace);
    // How many paths name the program.
    let program: usize = total_of(&found.uses.program);
    // How many paths name a library below the file's own.
    let below: usize = total_of(&found.uses.below);
    // How many paths cannot be placed.
    let unplaced: usize = total_of(&found.uses.unplaced);
    // How many paths name a library above the file's own.
    let above: usize = total_of(&found.uses.above);
    // How many paths name the file's own crate.
    let own: usize = total_of(&found.uses.own);
    return format!(
        "{all} paths in library files ({}), of which {brace} are entries of a brace list: {program} name the program ({}), {below} name a library the order puts below their own ({}), and {unplaced} cannot be placed ({}); {above} name a library the order puts above their own, which the plan lets a library use ({}), and {own} name the file's own crate, which is not counted ({}); the reading looked in {SOURCE_PLACES}{first}; {UNREAD_STAND_ALONE}",
        counted_by(&found.uses.all),
        counted_by(&found.uses.program),
        counted_by(&found.uses.below),
        counted_by(&found.uses.unplaced),
        counted_by(&found.uses.above),
        counted_by(&found.uses.own),
    );
}

/// What:
///  Whether round five reads the tree done.
/// Why:
///  Done requires at least one library file and no forbidden entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = found.libraryFiles.length > 0 && forbidden.length === 0;
/// ```
pub fn done_of(found: &RoundFiveFound) -> bool {
    return !found.library_files.is_empty() && found.forbidden().is_empty();
}

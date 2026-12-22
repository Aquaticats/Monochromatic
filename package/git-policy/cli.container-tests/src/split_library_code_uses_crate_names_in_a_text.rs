//! What:
//!  The paths one text writes by a split crate's own name,
//!  including each entry of a brace list as its own path.
//! Why:
//!  A lifted library's file names another crate by that crate's written name,
//!  and a path word counts only where no name touches it and a brace follows a separator.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-crate-names-in-a-text.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { cratePathsIn } from './the-crate-split-rounds-left-crate-names-in-a-text.ts';
//! ```

/// Import the shared non-code pieces of a text.
/// What:
///     `non_code_pieces_in` and `NonCodePiece` give the literal and comment bounds the brace-list
///     reader consults.
/// Why:
///     A brace list opened inside a comment must end with that comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nonCodePiecesIn, type NonCodePiece } from './the-crate-split-rounds-left-comments-of-a-text.ts';
/// ```
use crate::source_placement_code_regions::{
    NonCodePiece,
    non_code_pieces_in,
};
/// Import the crate-name spelling helper.
/// What:
///     `written_name_of` turns a plan crate name into the underscore spelling a Rust path uses.
/// Why:
///     Every scanned crate is matched by that spelling rather than its hyphenated plan name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenNameOf } from './the-crate-split-rounds-left-library-uses.ts';
/// ```
use crate::split_library_code_uses_library_uses::written_name_of;
/// Import the path character constants and name-run helpers.
/// What:
///     `NAME_SEPARATOR` is `::`,
///     `BRACE_OPEN` is `{`,
///     `is_name_character_at_byte` tests one byte as a Rust name character,
///     `names_from_bytes` reads a name run and
///     `NamesFrom` carries the run's names and end.
/// Why:
///     The reader reuses the path-token scanner rather than copying its character rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BRACE_OPEN, NAME_SEPARATOR, namesFrom } from './the-crate-split-rounds-left-path-characters.ts';
/// ```
use crate::split_rust_path_tokens_characters::{
    BRACE_OPEN,
    NAME_SEPARATOR,
    NamesFrom,
    is_name_character_at_byte,
    names_from_bytes,
};
/// Import the brace-list reader and its result record.
/// What:
///     `brace_list_from_bytes` reads one list from its opening brace at a byte place and
///     `BraceRead` holds each entry and the list's end.
/// Why:
///     Every brace-list entry is a crate path of its own,
///     so the existing list reader supplies the entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { braceListFrom, type BraceRead } from './the-crate-split-rounds-left-entries-in-a-brace-list.ts';
/// ```
use crate::split_rust_path_tokens_entries::{
    BraceRead,
    brace_list_from_bytes,
};
/// Import the serde traits for fixture records.
/// What:
///     `Serialize` and `Deserialize` let the public path record round-trip through JSON.
/// Why:
///     The captured corpus compares this record shape with the TypeScript answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateNamePath = { crate: string; written: string; inBraceList: boolean };
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// One path a text writes by a crate's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateNamePath = {
///   readonly crate: string;
///   readonly written: string;
///   readonly inBraceList: boolean;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrateNamePath {
    /// The plan's crate name the path begins with.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The written path from the crate's spelling to its last name.
    pub written: String,
    /// Whether the path was written as one entry of a brace list.
    pub in_brace_list: bool,
}

/// One crate of the split and the name a Rust file writes it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Spelling = { readonly crate: string; readonly name: string };
/// ```
struct Spelling {
    /// The plan's crate name.
    crate_name: String,
    /// The underscore spelling the Rust text writes.
    name: String,
}

/// What one crate-name beginning wrote and where the reading goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneCratePathRead = { readonly paths: readonly CrateNamePath[]; readonly end: number };
/// ```
struct OneCratePathRead {
    /// The paths this one beginning writes.
    paths: Vec<CrateNamePath>,
    /// The byte place after the reading.
    end: usize,
}

/// Join a crate spelling,
/// the path's own segments and one entry's names into one written path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [spelling.name, ...segments, ...names].join(NAME_SEPARATOR);
/// ```
fn joined_path(
    spelling: &Spelling,
    segments: &[String],
    names: &[String],
) -> String {
    // The names of the written path in order.
    let mut parts: Vec<String> = Vec::with_capacity(1 + segments.len() + names.len());
    parts.push(spelling.name.clone());
    parts.extend(segments.iter().cloned());
    parts.extend(names.iter().cloned());
    return parts.join(NAME_SEPARATOR);
}

/// The paths one crate-name beginning writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onePathOfACrateName({ text, at, spelling }): OneCratePathRead
/// ```
fn one_path_of_a_crate_name(
    text: &str,
    at: usize,
    spelling: &Spelling,
    pieces: &[NonCodePiece],
) -> OneCratePathRead {
    // The names written after the crate's own name up to a possible list.
    let run: NamesFrom = names_from_bytes(text, at);
    // The path's own names, which every run after the crate spelling carries.
    let segments: &[String] = if run.segments.len() > 1 {
        &run.segments[1..]
    } else {
        &[]
    };
    // The text's bytes for checking the brace and its preceding separator.
    let bytes: &[u8] = text.as_bytes();
    // Whether a use-list brace stands immediately after a separator.
    let after: Option<&u8> = bytes.get(run.end);
    let before: Option<&u8> = if run.end > 0 {
        bytes.get(run.end - 1)
    } else {
        None
    };
    let opens_a_list: bool = after == Some(&(BRACE_OPEN as u8)) && before == Some(&(b':'));
    if !opens_a_list {
        return OneCratePathRead {
            paths: vec![CrateNamePath {
                crate_name: spelling.crate_name.clone(),
                written: joined_path(spelling, segments, &[]),
                in_brace_list: false,
            }],
            end: run.end,
        };
    }
    // The entries of the brace list this path opens.
    let list: BraceRead = brace_list_from_bytes(text, run.end, pieces);
    // Every entry becomes a path under the crate's written name.
    let mut paths: Vec<CrateNamePath> = Vec::new();
    for names in list.entries {
        paths.push(CrateNamePath {
            crate_name: spelling.crate_name.clone(),
            written: joined_path(spelling, segments, &names),
            in_brace_list: true,
        });
    }
    return OneCratePathRead {
        paths,
        end: list.end,
    };
}

/// Whether the byte before one place may stand in a Rust name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchesName({ text, at }): boolean {
///   return at > 0 && isNameCharacter({ line: text, index: at - 1 });
/// }
/// ```
fn touches_name(
    text: &str,
    at: usize,
) -> bool {
    if at == 0 {
        return false;
    }
    return is_name_character_at_byte(text, at - 1);
}

/// Whether one crate's written name and its separator stand at one byte place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.startsWith(`${spelling.name}${NAME_SEPARATOR}`, at);
/// ```
fn spelling_starts_at(
    text: &str,
    at: usize,
    spelling: &Spelling,
) -> bool {
    // The text's bytes from the asked place.
    let tail: &[u8] = match text.as_bytes().get(at..) {
        Some(found) => found,
        None => return false,
    };
    // The written crate name's bytes.
    let name: &[u8] = spelling.name.as_bytes();
    if !tail.starts_with(name) {
        return false;
    }
    return tail[name.len()..].starts_with(NAME_SEPARATOR.as_bytes());
}

/// The paths one text writes by a crate's own name,
/// each brace-list entry a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cratePathsIn({ text, crates }): readonly CrateNamePath[]
/// ```
pub fn crate_paths_in(
    text: &str,
    crates: &[String],
) -> Vec<CrateNamePath> {
    // Every crate with the spelling its Rust paths use.
    let spelled: Vec<Spelling> = crates
        .iter()
        .map(|crate_name| {
            return Spelling {
                crate_name: crate_name.clone(),
                name: written_name_of(crate_name.as_str()),
            };
        })
        .collect();
    // Every literal and comment of the text, read once for the lists.
    let pieces: Vec<NonCodePiece> = non_code_pieces_in(text);
    // The paths found so far.
    let mut paths: Vec<CrateNamePath> = Vec::new();
    // The byte place before which a read list already covered the text.
    let mut skip_until: usize = 0;
    // The byte place the scan has reached.
    let mut at: usize = 0;
    while at < text.len() {
        if at < skip_until {
            at += 1;
            continue;
        }
        if touches_name(text, at) {
            at += 1;
            continue;
        }
        // The crate spelling that starts at this place, when one does.
        let found: Option<&Spelling> = spelled
            .iter()
            .find(|one| return spelling_starts_at(text, at, one));
        if let Some(spelling) = found {
            // The paths this one crate-name beginning writes.
            let read: OneCratePathRead =
                one_path_of_a_crate_name(text, at, spelling, pieces.as_slice());
            paths.extend(read.paths);
            skip_until = read.end;
        }
        at += 1;
    }
    return paths;
}

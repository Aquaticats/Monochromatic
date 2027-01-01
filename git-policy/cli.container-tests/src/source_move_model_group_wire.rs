//! What:
//!  The JSON wire shape of the group record inside the mover's report records.
//! Why:
//!  The mover's records embed the group record,
//!  and the existing group-record type carries no serialization of its own,
//!  so one helper writes the same snake_case fields the captured group file holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.stringify({ shelves, libraries, rows }) with Maps turned into plain objects.
//! ```

/// Import serialization traits and state.
use serde::Serialize;
/// What:
///  `Serializer` is the trait that writes one value of a type into serde's output.
///  Its sibling `Serialize` on the record says what to write rather than where to write it.
/// Why:
///  the custom serialiser below writes the group record's maps as plain JSON objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (serializer) => serializer.serialize(plainObject);
/// ```
use serde::ser::Serializer;

/// Import the group record's typed pieces.
use crate::source_placement_group_record::Library;
/// What:
///  `Shelf` is one shelf of the group record,
///  with its kind and its children.
///  Its sibling `TargetRow` is one target folder's row rather than a shelf.
/// Why:
///  the group record's serialiser writes each shelf in the form the group file spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shelf: Shelf = { kind, name, ... };
/// ```
use crate::source_placement_group_record::Shelf;
/// What:
///  `ShelfKind` says whether a shelf is a group of folders or an entry of one folder.
///  Its sibling `Shelf` is the whole shelf the kind is part of.
/// Why:
///  the serialiser writes the kind by its own word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind: ShelfKind = shelf.kind;
/// ```
use crate::source_placement_group_record::ShelfKind;
/// What:
///  `TargetRow` is one target folder's row in the group file.
///  Its sibling `Shelf` is one shelf above those rows.
/// Why:
///  the serialiser writes each row as the group file spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row: TargetRow = { folder, ... };
/// ```
use crate::source_placement_group_record::TargetRow;
/// What:
///  `TheGroupOfEachTargetFolder` is the recorded group of every target folder a move writes to.
///  Its sibling `Shelf` and `TargetRow` are the pieces it is made of.
/// Why:
///  `serialize_group` serialises that one record for the report records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(group);
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import sorted maps for deterministic output keys.
use std::collections::BTreeMap;

/// One shelf written as the group file spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shelf = { kind: 'group' | 'entry'; purpose: string; children: string[] };
/// ```
#[derive(Serialize)]
struct ShelfWire<'a> {
    /// The shelf kind word.
    kind: &'a str,
    /// The shelf purpose sentence.
    purpose: &'a str,
    /// The folder names the shelf holds.
    children: &'a [String],
}

/// One library written as the group file spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Library = { spelled_as: string; stands: string; holds_target_folders: boolean };
/// ```
#[derive(Serialize)]
struct LibraryWire<'a> {
    /// The library's spelled folder name.
    spelled_as: &'a str,
    /// Whether the library is lifted or folded.
    stands: &'a str,
    /// Whether the data places target folders under the library.
    holds_target_folders: bool,
}

/// One target-folder row written as the group file spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetRow = { crate: string; folder: string; stands_under: string; why: string; what_it_holds?: string };
/// ```
#[derive(Serialize)]
struct TargetRowWire<'a> {
    /// The crate name the row belongs to.
    #[serde(rename = "crate")]
    crate_name: &'a str,
    /// The target folder's own name.
    folder: &'a str,
    /// The shelf the folder stands under.
    stands_under: &'a str,
    /// The sentence saying why the folder stands there.
    why: &'a str,
    /// The optional sentence saying what the folder holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    what_it_holds: Option<&'a str>,
}

/// One group record written with its three maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheGroupOfEachTargetFolder = { shelves: Map<string, Shelf>; libraries: Map<string, Library>; rows: Map<string, TargetRow> };
/// ```
#[derive(Serialize)]
struct GroupWire<'a> {
    /// Each shelf keyed by its name.
    shelves: BTreeMap<&'a str, ShelfWire<'a>>,
    /// Each library keyed by its crate name.
    libraries: BTreeMap<&'a str, LibraryWire<'a>>,
    /// Each target-folder row keyed by `crate/folder`.
    rows: BTreeMap<&'a str, TargetRowWire<'a>>,
}

/// The word the group file gives a shelf kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shelf.kind;
/// ```
fn shelf_kind_word(kind: &ShelfKind) -> &'static str {
    return match kind {
        ShelfKind::Group => "group",
        ShelfKind::Entry => "entry",
    };
}

/// Turn one shelf into its wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ kind: shelf.kind, purpose: shelf.purpose, children: [...shelf.children] });
/// ```
fn shelf_wire(shelf: &Shelf) -> ShelfWire<'_> {
    return ShelfWire {
        kind: shelf_kind_word(&shelf.kind),
        purpose: shelf.purpose.as_str(),
        children: shelf.children.as_slice(),
    };
}

/// Turn one library into its wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ spelled_as: library.spelledAs, stands: library.stands, holds_target_folders: library.holdsTargetFolders });
/// ```
fn library_wire(library: &Library) -> LibraryWire<'_> {
    return LibraryWire {
        spelled_as: library.spelled_as.as_str(),
        stands: library.stands.as_str(),
        holds_target_folders: library.holds_target_folders,
    };
}

/// Turn one target-folder row into its wire shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ crate: row.crate, folder: row.folder, stands_under: row.standsUnder, why: row.why, what_it_holds: row.whatItHolds });
/// ```
fn row_wire(row: &TargetRow) -> TargetRowWire<'_> {
    return TargetRowWire {
        crate_name: row.crate_name.as_str(),
        folder: row.folder.as_str(),
        stands_under: row.stands_under.as_str(),
        why: row.why.as_str(),
        what_it_holds: row.what_it_holds.as_deref(),
    };
}

/// What:
///  Serialize one group record as the object its JSON file holds.
/// Why:
///  Report records embed the group record and must emit its snake_case keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serializer.serializeStruct({ shelves, libraries, rows });
/// ```
pub fn serialize_group<S>(
    group: &TheGroupOfEachTargetFolder,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    // Each shelf converted to its wire shape before the map is written.
    let mut shelves: BTreeMap<&str, ShelfWire<'_>> = BTreeMap::new();
    for (name, shelf) in &group.shelves {
        shelves.insert(name.as_str(), shelf_wire(shelf));
    }
    // Each library converted to its wire shape before the map is written.
    let mut libraries: BTreeMap<&str, LibraryWire<'_>> = BTreeMap::new();
    for (name, library) in &group.libraries {
        libraries.insert(name.as_str(), library_wire(library));
    }
    // Each row converted to its wire shape before the map is written.
    let mut rows: BTreeMap<&str, TargetRowWire<'_>> = BTreeMap::new();
    for (key, row) in &group.rows {
        rows.insert(key.as_str(), row_wire(row));
    }
    // The one object holding the three maps.
    let wire: GroupWire<'_> = GroupWire {
        shelves,
        libraries,
        rows,
    };
    return wire.serialize(serializer);
}

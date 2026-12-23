//! What:
//!  The placement of one source folder,
//!  read from the planning data,
//!  decided rows,
//!  libraries list and target tree records.
//! Why:
//!  A dry run answers the same placements and refusals a real run does,
//!  and every single-item row is proved against the files where its module stands.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-reading-the-placement.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readLayout, readPlacement, readPlacementWith, refuseRowsThatPlaceNothing } from './native-source-folder-move-reading-the-placement.ts';
//! ```

/// Import the placement records,
/// answer and refusal.
use crate::source_placement::PlacementAnswer;
use crate::source_placement::PlacementData;
use crate::source_placement::PlacementRow;
/// Import the boundary traits and layout record.
use crate::source_move_model_boundaries::MoveTargetChecks;
use crate::source_move_model_boundaries::ReadsTheSourceLayout;
use crate::source_move_model_boundaries::SourceLayoutFacts;
use crate::source_move_model_boundaries::SourceLayoutRecord;
/// Import the constants and error types.
use crate::source_move_model_constants::THE_REMOVED_ITEM_MARKER;
use crate::source_move_model_error::SourceFolderMoveRefusalError;
use crate::source_move_model_error::SourceMoveError;
use crate::source_move_model_error::SourceMoveFailure;
/// Import the Node path join and placement phases.
use crate::source_move_model_node_paths::node_join;
use crate::source_placement_placing_a_folders_files::PlaceSourceFilesInput;
use crate::source_placement_placing_a_folders_files::place_source_files;
use crate::source_placement_reading_the_decided_rows::read_every_decided_row;
use crate::source_placement_reading_the_group_record::read_group_record;
use crate::source_placement_reading_the_planning_data::read_placement_data;
use crate::source_placement_reading_the_source_tree::read_source_files;
use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import group record and sorted maps.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
use std::collections::BTreeMap;
use std::path::Path;

/// The inputs of the full placement reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadPlacementInput = { crateRoot; sourceFolder; dataPath; decidedPath; liftsPath?; groupPath? };
/// ```
pub struct ReadPlacementInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// The source folder's path under `src/`.
    pub source_folder: &'a str,
    /// The planning data's file.
    pub data_path: &'a str,
    /// The folder of decided rows.
    pub decided_path: &'a str,
    /// The libraries file,
    /// when the caller names one.
    pub lifts_path: Option<&'a str>,
    /// The group record file,
    /// when the caller names one.
    pub group_path: Option<&'a str>,
}

/// The inputs of the placement reader from already-read layout and group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadPlacementWithInput = { crateRoot; sourceFolder; dataPath; decidedPath; layout; group };
/// ```
pub struct ReadPlacementWithInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// The source folder's path under `src/`.
    pub source_folder: &'a str,
    /// The planning data's file.
    pub data_path: &'a str,
    /// The folder of decided rows.
    pub decided_path: &'a str,
    /// The crate's own source layout.
    pub layout: &'a SourceLayoutRecord,
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
}

/// What:
///  Reads one source folder's placement with the two collisions a move refuses.
/// Why:
///  A dry run answers the same placements and refusals a real run does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlacement(input: ReadPlacementInput): Promise<PlacementAnswer>
/// ```
pub fn read_placement(
    input: &ReadPlacementInput<'_>,
    layout_reader: &dyn ReadsTheSourceLayout,
    target_checks: &dyn MoveTargetChecks,
) -> Result<PlacementAnswer, SourceMoveError> {
    // The crate's own source layout.
    let layout: SourceLayoutRecord = read_layout(
        input.crate_root,
        input.data_path,
        input.lifts_path,
        layout_reader,
    )?;
    // The group record from the named path or its default.
    let group: TheGroupOfEachTargetFolder = read_group(input.crate_root, input.group_path)?;
    return read_placement_with(
        &ReadPlacementWithInput {
            crate_root: input.crate_root,
            source_folder: input.source_folder,
            data_path: input.data_path,
            decided_path: input.decided_path,
            layout: &layout,
            group: &group,
        },
        target_checks,
    );
}

/// What:
///  Reads the record of the group file from the named path or the default.
/// Why:
///  Every placement read takes the same group record the path rules read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGroup({ crateRoot, groupPath }: { crateRoot: string; groupPath?: string }): Promise<TheGroupOfEachTargetFolder>
/// ```
pub fn read_group(
    crate_root: &str,
    group_path: Option<&str>,
) -> Result<TheGroupOfEachTargetFolder, SourceMoveError> {
    // The group file path the caller named or the one beside the crate's rows.
    let path: String = match group_path {
        Some(named) => named.to_string(),
        None => node_join(&[
            crate_root,
            "layout-placement",
            "the-group-of-each-target-folder.json",
        ]),
    };
    return Ok(read_group_record(Path::new(path.as_str()))?);
}

/// What:
///  Reads the program crate,
///  source root and edition through the layout seam.
/// Why:
///  The default libraries file stands beside the crate's placement rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLayout({ crateRoot, dataPath, liftsPath }: { crateRoot: string; dataPath: string; liftsPath?: string }): Promise<SourceLayout>
/// ```
pub fn read_layout(
    crate_root: &str,
    data_path: &str,
    lifts_path: Option<&str>,
    layout_reader: &dyn ReadsTheSourceLayout,
) -> Result<SourceLayoutRecord, SourceMoveFailure> {
    // The libraries file path the caller named or the default beside the rows.
    let default_lifts: String = node_join(&[
        crate_root,
        "layout-placement",
        "the-libraries-the-split-lifts.json",
    ]);
    let chosen: &str = match lifts_path {
        Some(named) => named,
        None => default_lifts.as_str(),
    };
    return layout_reader.read_source_layout(
        Path::new(crate_root),
        Path::new(data_path),
        Path::new(chosen),
    );
}

/// What:
///  Reads one source folder's placement with the layout and group already read.
/// Why:
///  The placement reader proves single-item rows and refuses collisions before answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlacementWith(input: ReadPlacementWithInput): Promise<PlacementAnswer>
/// ```
pub fn read_placement_with(
    input: &ReadPlacementWithInput<'_>,
    target_checks: &dyn MoveTargetChecks,
) -> Result<PlacementAnswer, SourceMoveError> {
    // The planning data that places every file of the folder.
    let data: PlacementData = read_placement_data(Path::new(input.data_path))?;
    // Every decided row of the placement records.
    let decided: BTreeMap<String, PlacementRow> =
        read_every_decided_row(Path::new(input.decided_path))?;
    // The folder's own files and the declarations they hold.
    let read = read_source_files(Path::new(input.crate_root), input.source_folder)?;
    refuse_rows_that_place_nothing(input.crate_root, &data, input.layout.source_folder())?;
    // What the data places the folder's files as, before any collision is refused.
    let answer: PlacementAnswer = place_source_files(&PlaceSourceFilesInput {
        program_crate: input.layout.program_crate(),
        source_folder: input.layout.source_folder(),
        data: &data,
        decided: &decided,
        folder: input.source_folder,
        files: read.files.as_slice(),
        declarations: &read.declarations,
        group: input.group,
    })?;
    target_checks.refuse_collisions(Path::new(input.crate_root), &answer)?;
    // The refusal an index the move retires still owes a child folder.
    let standing: String = target_checks
        .retired_index_whose_child_still_stands(Path::new(input.crate_root), &answer)?;
    if !standing.is_empty() {
        return Err(SourceFolderMoveRefusalError::new(standing).into());
    }
    return Ok(answer);
}

/// What:
///  Refuses a row naming one item of a module no file of the crate declares it in.
/// Why:
///  A stale single-item row would silently place nothing while a folder reported moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseRowsThatPlaceNothing({ crateRoot, data, sourceRoot }: ...): Promise<void>
/// ```
pub fn refuse_rows_that_place_nothing(
    crate_root: &str,
    data: &PlacementData,
    source_root: &str,
) -> Result<(), SourceMoveError> {
    // Every source file of the crate under `src/`, as crate-root paths.
    let mut files: Vec<String> = Vec::new();
    let source_root_path = Path::new(crate_root).join("src");
    for path in source_tree_files(source_root_path.as_path())? {
        let text: String = path.to_string_lossy().into_owned();
        if !text.ends_with(".rs") {
            continue;
        }
        // The path below `src/` the fixture walk carries.
        let below: String = match path.strip_prefix(source_root_path.as_path()) {
            Ok(rest) => rest.to_string_lossy().replace('\\', "/"),
            Err(_) => text.clone(),
        };
        files.push(format!("src/{below}"));
    }
    // Each row that places nothing, in the data's own key order.
    let mut findings: Vec<String> = Vec::new();
    for (key, target) in &data.item_placements {
        if target == THE_REMOVED_ITEM_MARKER {
            continue;
        }
        let parsed: Option<(String, String)> = parse_single_item_key(key.as_str());
        let (module, item): (String, String) = match parsed {
            Some(found) => found,
            None => continue,
        };
        // The files the module could stand in.
        let module_file: String = format!("/{module}.rs");
        let module_index: String = format!("/{module}/mod.rs");
        let root_prefix: String = if source_root.is_empty() {
            String::new()
        } else {
            format!("{source_root}/")
        };
        let root_file: String = format!("src/{root_prefix}{module}.rs");
        let candidates: Vec<String> = files
            .iter()
            .filter(|path| {
                return path.ends_with(module_file.as_str())
                    || path.ends_with(module_index.as_str())
                    || *path == &root_file;
            })
            .cloned()
            .collect();
        if candidates.is_empty() {
            findings.push(format!(
                "'{key}' names the module '{module}', and this crate holds no file of that module: the row places nothing"
            ));
            continue;
        }
        // The last candidate looked at, which a refusal names.
        let mut looked: String = String::new();
        let mut found: bool = false;
        for path in &candidates {
            looked = path.clone();
            // The candidate's text, read to ask whether it declares the item.
            let text: String = std::fs::read_to_string(
                Path::new(crate_root).join(path.as_str()),
            )?;
            if declares_item(text.as_str(), item.as_str()) {
                found = true;
                break;
            }
        }
        if !found {
            findings.push(format!(
                "'{key}' names '{item}' in the module '{module}', and '{looked}' declares no such item: the row places nothing"
            ));
        }
    }
    if findings.is_empty() {
        return Ok(());
    }
    return Err(SourceFolderMoveRefusalError::new(findings.join("\n")).into());
}

/// Parse `<module>::<item>` where the module has no colon and the item is an identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^(?<module>[^:]+)::(?<item>[A-Za-z_][A-Za-z0-9_]*)$/u.exec(key);
/// ```
fn parse_single_item_key(key: &str) -> Option<(String, String)> {
    // Where the double colon separator stands.
    let separator: usize = key.find("::")?;
    // The module text before the separator.
    let module: &str = &key[..separator];
    if module.is_empty() || module.contains(':') {
        return None;
    }
    // The item text after the separator.
    let item: &str = &key[separator + 2..];
    let mut characters = item.chars();
    let first: char = characters.next()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    for character in characters {
        let allowed: bool = character.is_ascii_alphanumeric() || character == '_';
        if !allowed {
            return None;
        }
    }
    return Some((module.to_string(), item.to_string()));
}

/// Whether one character is an ASCII word character for the declaration scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_]/.test(character);
/// ```
fn is_word_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_';
}

/// Whether a source text declares an item after one of the nine keywords.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /\b(?:fn|struct|enum|trait|type|const|static|union|mod)\s+ITEM\b/u.test(text);
/// ```
fn declares_item(
    text: &str,
    item: &str,
) -> bool {
    // The declaration keywords a single-item row can name.
    let keywords: [&str; 9] = [
        "fn", "struct", "enum", "trait", "type", "const", "static", "union", "mod",
    ];
    for keyword in keywords {
        // The keyword followed by at least one JavaScript whitespace.
        let pattern: String = format!("{keyword}");
        let mut from: usize = 0;
        while let Some(offset) = text[from..].find(pattern.as_str()) {
            let start: usize = from + offset;
            from = start + pattern.len();
            // Whether the keyword begins at a word boundary.
            let before_ok: bool = match text[..start].chars().next_back() {
                Some(previous) => !is_word_character(previous),
                None => true,
            };
            if !before_ok {
                continue;
            }
            // The whitespace run after the keyword.
            let after_keyword: &str = &text[from..];
            let mut whitespace_end: usize = 0;
            for (index, character) in after_keyword.char_indices() {
                if is_js_whitespace(character) {
                    whitespace_end = index + character.len_utf8();
                } else {
                    break;
                }
            }
            if whitespace_end == 0 {
                continue;
            }
            let after_space: &str = &after_keyword[whitespace_end..];
            if !after_space.starts_with(item) {
                continue;
            }
            let item_end: usize = item.len();
            let next_ok: bool = match after_space[item_end..].chars().next() {
                Some(next) => !is_word_character(next),
                None => true,
            };
            if next_ok {
                return true;
            }
        }
    }
    return false;
}

/// Whether one character is ECMAScript whitespace for the declaration scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /\s/u.test(character);
/// ```
fn is_js_whitespace(character: char) -> bool {
    // ECMAScript whitespace includes the byte order mark and excludes U+0085.
    return matches!(
        character,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    );
}

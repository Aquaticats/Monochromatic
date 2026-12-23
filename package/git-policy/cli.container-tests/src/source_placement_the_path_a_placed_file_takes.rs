//! What:
//!  The path one placed row takes under `src/`,
//!  and its shelf and module path.
//! Why:
//!  A group folder takes its shelf folder,
//!  an entry folder stands directly in the source root,
//!  and a lifted library takes its spelled folder.
//!  A crate or target folder the group record leaves out is refused by a named sentence.
//!  Captured from `native-source-folder-placement-the-path-a-placed-file-takes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { targetFolderPath, targetOf, targetPath, wholePathOfRow } from './native-source-folder-placement-the-path-a-placed-file-takes.ts';
//! ```

/// Import the placement records and group record types.
use crate::source_placement::{
    FilePlacement,
    PlacementRow,
    SourceFile,
};
/// Import the group record and its shelf kinds.
///
/// What:
///     `TheGroupOfEachTargetFolder` is the parsed group file,
///     and `ShelfKind` says whether a shelf is a group of folders or an entry of one folder;
///     its sibling the raw group text would make each reader parse the shelves again.
/// Why:
///     a placed file takes its shelf folder according to the shelf's kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheGroupOfEachTargetFolder, ShelfKind } from './source-placement-group-record.ts';
/// ```
use crate::source_placement_group_record::{
    ShelfKind,
    TheGroupOfEachTargetFolder,
};

/// The path of one file or folder under the crate's `src/`,
/// with the source root in front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function underSourceRoot({ sourceFolder, path }: { sourceFolder: string; path: string }): string {
///   return sourceFolder === '' ? path : `${sourceFolder}/${path}`;
/// }
/// ```
pub fn under_source_root(
    source_folder: &str,
    path: &str,
) -> String {
    if source_folder.is_empty() {
        return path.to_string();
    }
    return format!("{source_folder}/{path}");
}

/// The path a placed file takes under `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetPath({ sourceFolder, shelf, folder, file }: { sourceFolder: string; shelf?: string; folder: string; file: string }): string
/// ```
pub fn target_path(
    source_folder: &str,
    shelf: Option<&str>,
    folder: &str,
    file: &str,
) -> String {
    // The path below the source root, adding the shelf folder when present.
    let path: String = match shelf {
        Some(shelf_name) => format!("{shelf_name}/{folder}/{file}.rs"),
        None => format!("{folder}/{file}.rs"),
    };
    return under_source_root(source_folder, &path);
}

/// The whole path of one row's file and its shelf,
/// or the sentence refusing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholePathOfRow({ row, group, programCrate, sourceFolder, source }: ...): { path: string; shelf?: string } | { refusal: string }
/// ```
pub fn whole_path_of_row(
    row: &PlacementRow,
    group: &TheGroupOfEachTargetFolder,
    program_crate: &str,
    source_folder: &str,
    source: &str,
) -> Result<(String, Option<String>), String> {
    // The row's key in the group file.
    let key: String = format!("{}/{}", row.crate_name, row.folder);
    // The crate's own row in the group file, when held.
    let library = group.libraries.get(&row.crate_name);
    if row.crate_name != program_crate && library.is_none() {
        return Err(format!(
            "'{source}' places into crate '{}', which neither layout-placement/the-libraries-the-split-lifts.json nor layout-placement/the-group-of-each-target-folder.json names: the data places no file under a crate name nothing holds",
            row.crate_name
        ));
    }
    if row.folder.is_empty() {
        if row.crate_name != program_crate {
            return Err(format!(
                "'{source}' places into the root of crate '{}', and this tool places only the program crate's root files: a library's root file follows its lift",
                row.crate_name
            ));
        }
        return Ok((format!("{}.rs", row.file), None));
    }
    // The target folder's path, shelf and missing piece.
    let folder = target_folder_path(group, &row.crate_name, &row.folder, source_folder);
    if let Some(missing) = folder.missing {
        if missing == "folder" {
            return Err(format!(
                "'{source}' places into '{key}', which layout-placement/the-group-of-each-target-folder.json does not hold as a target folder: the move writes no path for a folder the data gives no shelf"
            ));
        }
        return Err(format!(
            "'{source}' places into '{key}', whose shelf '{}' neither the group file's shelves nor its libraries hold: the move writes no path for a level nothing names",
            folder.path
        ));
    }
    return Ok((format!("{}/{}.rs", folder.path, row.file), folder.shelf));
}

/// The path one target folder has after the move and the shelf its module paths take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetFolderPath({ group, crate, folder, sourceFolder }: ...): { path: string; shelf?: string; missing?: 'folder' | 'shelf' }
/// ```
pub fn target_folder_path(
    group: &TheGroupOfEachTargetFolder,
    crate_name: &str,
    folder: &str,
    source_folder: &str,
) -> TargetFolderPath {
    // The crate's own row in the group file.
    let library = group.libraries.get(crate_name);
    // A lifted library's own spelled folder, when lifted.
    let lifted: Option<String> = match library {
        Some(entry) if entry.stands == "lifted" => Some(entry.spelled_as.clone()),
        _ => None,
    };
    // The shelf the target folder stands under.
    let shelf: Option<String> = match &lifted {
        Some(spelled) => Some(spelled.clone()),
        None => group
            .rows
            .get(&format!("{crate_name}/{folder}"))
            .map(|row| return row.stands_under.clone()),
    };
    let shelf_name: String = match shelf {
        Some(found) => found,
        None => {
            return TargetFolderPath {
                path: String::new(),
                shelf: None,
                missing: Some("folder"),
            };
        }
    };
    if let Some(lifted_name) = lifted {
        return TargetFolderPath {
            path: under_source_root(source_folder, &format!("{lifted_name}/{folder}")),
            shelf: Some(lifted_name),
            missing: None,
        };
    }
    // The kind the shelf's own row gives.
    let kind_found: Option<&ShelfKind> = group
        .shelves
        .get(&shelf_name)
        .map(|entry| return &entry.kind);
    let kind: &ShelfKind = match kind_found {
        Some(found) => found,
        None => {
            return TargetFolderPath {
                path: shelf_name.clone(),
                shelf: Some(shelf_name),
                missing: Some("shelf"),
            };
        }
    };
    if *kind == ShelfKind::Entry {
        return TargetFolderPath {
            path: under_source_root(source_folder, folder),
            shelf: None,
            missing: None,
        };
    }
    return TargetFolderPath {
        path: under_source_root(source_folder, &format!("{shelf_name}/{folder}")),
        shelf: Some(shelf_name),
        missing: None,
    };
}

/// The path,
/// shelf and missing piece of one target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TargetFolderPath = { path: string; shelf?: string; missing?: 'folder' | 'shelf' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetFolderPath {
    /// The folder's path under `src/`.
    pub path: String,
    /// The shelf the folder stands under,
    /// when it has one.
    pub shelf: Option<String>,
    /// Whether the group file holds no target row or no shelf row.
    pub missing: Option<&'static str>,
}

/// One file's placement built from its row and the group file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetOf({ file, row, rule, group, programCrate, sourceFolder }: ...): FilePlacement | string
/// ```
pub fn target_of(
    file: &SourceFile,
    row: &PlacementRow,
    rule: &str,
    group: &TheGroupOfEachTargetFolder,
    program_crate: &str,
    source_folder: &str,
) -> Result<FilePlacement, String> {
    // The row's whole path and shelf, or the refusal sentence.
    let (path, shelf) =
        whole_path_of_row(row, group, program_crate, source_folder, &file.path)?;
    // The module path segments the crate path writes after the move.
    let module_path: String = if row.folder.is_empty() {
        String::new()
    } else {
        match &shelf {
            Some(shelf_name) => format!("{shelf_name}::{}", row.folder),
            None => row.folder.clone(),
        }
    };
    return Ok(FilePlacement {
        source: file.path.clone(),
        module: file.module.clone(),
        target: path,
        target_module: row.file.clone(),
        target_folder: row.folder.clone(),
        module_path,
        shelf: shelf.clone(),
        crate_name: row.crate_name.clone(),
        rule: rule.to_string(),
    });
}

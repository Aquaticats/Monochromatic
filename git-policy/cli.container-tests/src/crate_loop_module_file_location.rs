//! What:
//!  Where one `mod` declaration's file stands by the compiler's lookup:
//!  an attribute's own path,
//!  or the folder the declaring file keeps its children in.
//! Why:
//!  A `#[path]` declaration names a file whose module name is the declared one,
//!  a folder index keeps its children beside it,
//!  and a file that matches two files or none answers nothing rather than a guess.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-module-file-location.ts
//! ```

/// Import the declaration reader's record type.
use crate::crate_loop_module_declarations::Declaration;
/// Import the ordered file-path set type.
use std::collections::BTreeSet;

/// What:
///  `RUST_ENDING` is `.rs`,
///  the ending every Rust source file carries.
/// Why:
///  `stem_of` strips it and `locate` appends it when it looks up a declaration's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_ENDING = '.rs';
/// ```
const RUST_ENDING: &str = ".rs";
/// What:
///  `FOLDER_INDEX_NAME` is `mod`,
///  the file name inside a folder that owns its children.
/// Why:
///  `locate` looks for `name/mod.rs` when a declaration's module is a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_INDEX_NAME = 'mod';
/// ```
const FOLDER_INDEX_NAME: &str = "mod";

/// What:
///  answer the folder part of a slash-separated path under the source folder,
///  or the empty string when the file stands at the top.
/// Why:
///  `locate` joins a `#[path]` attribute and a module's file names onto that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// file.includes('/') ? file.slice(0, file.lastIndexOf('/')) : '';
/// ```
fn parent_of(file: &str) -> String {
    let cut: usize = match file.rfind('/') {
        Some(index) => index,
        None => return String::new(),
    };
    return file[..cut].to_string();
}

/// What:
///  answer the last path component without its folder and without the `.rs` ending.
/// Why:
///  `locate` uses it to find the folder a file keeps its children in when the file owns no folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// file.split('/').at(-1).replace(/\.rs$/, '');
/// ```
fn stem_of(file: &str) -> String {
    let start: usize = match file.rfind('/') {
        Some(index) => index + 1,
        None => 0,
    };
    let name: &str = &file[start..];
    if let Some(stem) = name.strip_suffix(RUST_ENDING) {
        return stem.to_string();
    }
    return name.to_string();
}

/// Join a folder and a path inside it,
/// folding `.` and `..` away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// joinNames({ folder, part });
/// ```
pub fn join_names(
    folder: &str,
    part: &str,
) -> String {
    let mut names: Vec<String> = Vec::new();
    let mut pieces: Vec<&str> = folder.split('/').collect();
    pieces.extend(part.split('/'));
    for piece in pieces {
        if piece.is_empty() || piece == "." {
            continue;
        }
        if piece == ".." {
            names.pop();
            continue;
        }
        names.push(piece.to_string());
    }
    return names.join("/");
}

/// The place one declaration puts a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Located = { path?: string; ownsFolder: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Located {
    /// The placed file's path under the source folder,
    /// absent when no file matched or two files matched at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Whether the placed file keeps its own children beside it,
    /// as a `mod.rs` or a `#[path]` target does and a plain `name.rs` does not.
    pub owns_folder: bool,
}

/// The file a `mod` declaration names by the compiler's own lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// locate({ declaration, file, ownsFolder, known });
/// ```
pub fn locate(
    declaration: &Declaration,
    file: &str,
    owns_folder: bool,
    known: &BTreeSet<String>,
) -> Located {
    let folder: String = parent_of(file);
    if let Some(path_attribute) = &declaration.path_attribute {
        let target: String = join_names(&folder, path_attribute);
        if known.contains(&target) {
            return Located {
                path: Some(target),
                owns_folder: true,
            };
        }
        return Located {
            path: None,
            owns_folder: false,
        };
    }
    let module_folder: String = if owns_folder {
        folder
    } else {
        join_names(&folder, &stem_of(file))
    };
    let plain: String = join_names(
        &module_folder,
        &format!("{}{RUST_ENDING}", declaration.name),
    );
    let nested: String = join_names(
        &module_folder,
        &format!("{}/{FOLDER_INDEX_NAME}{RUST_ENDING}", declaration.name),
    );
    if known.contains(&plain) && known.contains(&nested) {
        return Located {
            path: None,
            owns_folder: false,
        };
    }
    if known.contains(&plain) {
        return Located {
            path: Some(plain),
            owns_folder: false,
        };
    }
    if known.contains(&nested) {
        return Located {
            path: Some(nested),
            owns_folder: true,
        };
    }
    return Located {
        path: None,
        owns_folder: false,
    };
}

/// The path of a file under the crate's source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// underSource({ sourceFolder, file });
/// ```
pub fn under_source(
    source_folder: &str,
    file: &str,
) -> String {
    let prefix: String = format!("{source_folder}/");
    if let Some(rest) = file.strip_prefix(&prefix) {
        return rest.to_string();
    }
    return file.to_string();
}

//! What:
//!  The files a move reads for rewriting,
//!  the entries a level take moves up,
//!  and the source text reading of one crate.
//! Why:
//!  The walk enters each real folder once and never descends a link,
//!  and the rewrite reads the crate's sources,
//!  its ledgers and its release documents in the same order the TypeScript returns.
//!  Captured from `native-source-folder-move-the-files-a-move-rewrites.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { filesToRewrite, levelMoves, everyEntryUnder, isATestFile, productionTextOf } from './native-source-folder-move-the-files-a-move-rewrites.ts';
//! ```

/// Import missing-path error classification.
use crate::source_move_path_file_reading::is_missing_path_error;
/// Import the mover's own file-name constants.
use crate::source_move_path_types::{
    MovedPath,
    SourceMovePathError,
    THE_FILE_KEYED_MOVERS_TEST_FILE,
    THIS_TOOLS_OWN_FILE_STEM,
};
/// Import the shared source-tree file walk.
use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import UTF-16 ordering for JavaScript's default sort.
use monochromatic_javascript_text::javascript_order as compare_utf16;
/// Import filesystem entry types and paths.
use std::fs;
/// Import the borrowed path type.
use std::path::Path;
/// Import the owned path type.
use std::path::PathBuf;

/// What:
///  `HARNESS_FOLDERS` names the folders under the crate whose TypeScript and manifests name the crate's sources.
///  Its sibling `beside_the_crate` names folders a caller hands in from outside the crate.
/// Why:
///  a move rewrites the paths those folders name as it moves the crate's sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HARNESS_FOLDERS = ['bin', 'e2e'];
/// ```
const HARNESS_FOLDERS: [&str; 2] = ["bin", "e2e"];

/// What:
///  `a_folder_stands_at` answers whether a folder stands at one path,
///  and answers false rather than an error when the kernel says the path is missing.
/// Why:
///  a missing harness folder is simply left out of the rewrite list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return statSync(path).isDirectory(); } catch (error) { if (error.code === 'ENOENT') return false; throw error; }
/// ```
fn a_folder_stands_at(path: &Path) -> Result<bool, std::io::Error> {
    return match fs::metadata(path) {
        Ok(found) => Ok(found.is_dir()),
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(false);
            }
            return Err(error);
        }
    };
}

/// What:
///  `path_text` spells one path as the string the captured TypeScript paths hold,
///  with backslashes turned into forward slashes.
/// Why:
///  a rewrite's from and to words are compared as forward-slash text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.replaceAll('\\', '/');
/// ```
fn path_text(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "/");
}

/// What:
///  `harness_files_of` lists the files one harness folder holds that a move reads:
///  its TypeScript and manifest files,
///  and the release documents of `e2e`.
/// Why:
///  a harness folder that stands is rewritten with the crate's own files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = await sourceTreeFiles({ folder: join(crateRoot, folder) }); return files.filter((p) => p.endsWith('.ts') || p.endsWith('.toml') || (folder === 'e2e' && p.endsWith('.md')));
/// ```
fn harness_files_of(
    crate_root: &Path,
    folder: &str,
) -> Result<Vec<String>, std::io::Error> {
    let root: PathBuf = crate_root.join(folder);
    if !a_folder_stands_at(&root)? {
        return Ok(Vec::new());
    }
    let files: Vec<String> = source_tree_files(&root)?
        .iter()
        .map(|path| return path_text(path))
        .collect();
    return Ok(files
        .into_iter()
        .filter(|path| {
            return path.ends_with(".ts")
                || path.ends_with(".toml")
                || (folder == "e2e" && path.ends_with(".md"));
        })
        .collect());
}

/// What:
///  `source_files_of` lists the TypeScript and manifest files of one folder beside the crate.
///  Its sibling `harness_files_of` reads the crate's own two harness folders.
/// Why:
///  a caller's folders beside the crate name the crate's sources in those file kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = await sourceTreeFiles({ folder: root }); return files.filter((p) => p.endsWith('.ts') || p.endsWith('.toml'));
/// ```
fn source_files_of(root: &Path) -> Result<Vec<String>, std::io::Error> {
    if !a_folder_stands_at(root)? {
        return Ok(Vec::new());
    }
    let files: Vec<String> = source_tree_files(root)?
        .iter()
        .map(|path| return path_text(path))
        .collect();
    return Ok(files
        .into_iter()
        .filter(|path| return path.ends_with(".ts") || path.ends_with(".toml"))
        .collect());
}

/// Every entry below one folder,
/// files,
/// links and the rest alike,
/// each once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// everyEntryUnder({ folder, below });
/// ```
pub fn every_entry_under(
    folder: &Path,
    below: &str,
) -> Result<Vec<String>, std::io::Error> {
    let entries = fs::read_dir(folder)?;
    let mut nested: Vec<Vec<String>> = Vec::new();
    for entry_result in entries {
        let entry = entry_result?;
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let path: String = if below.is_empty() {
            name.clone()
        } else {
            format!("{below}/{name}")
        };
        let file_type = entry.file_type()?;
        if !file_type.is_dir() {
            nested.push(vec![path]);
            continue;
        }
        nested.push(every_entry_under(&folder.join(&name), &path)?);
    }
    let mut flat: Vec<String> = nested.into_iter().flatten().collect();
    flat.sort_by(|left, right| return compare_utf16(left, right));
    return Ok(flat);
}

/// Every entry under the source root's folder that this move does not place,
/// with the path it moves to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// levelMoves({ crateRoot, sourceRoot, taken });
/// ```
pub fn level_moves(
    crate_root: &Path,
    source_root: &str,
    taken: &[String],
) -> Result<Vec<MovedPath>, std::io::Error> {
    let folder: PathBuf = crate_root.join("src").join(source_root);
    let entries: Vec<String> = every_entry_under(&folder, "")?;
    let mut moved: Vec<MovedPath> = Vec::new();
    for path in entries {
        let from: String = format!("src/{source_root}/{path}");
        if taken.contains(&from) {
            continue;
        }
        moved.push(MovedPath {
            from,
            to: format!("src/{path}"),
        });
    }
    return Ok(moved);
}

// The inputs one rewrite's file list takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesToRewriteInput = { crateRoot: string; besideTheCrate?: readonly string[] };
/// ```
pub struct FilesToRewriteInput<'a> {
    /// The crate's own root,
    /// from which its sources,
    /// ledgers and release documents are read.
    pub crate_root: &'a Path,
    /// The folders beside the crate whose TypeScript names the crate's sources,
    /// read in the order a caller hands them in.
    pub beside_the_crate: &'a [PathBuf],
}

/// Every file the rewrite reads:
/// the crate's sources and ledgers,
/// its release documents,
/// and the TypeScript and manifest paths of the folders that name sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// filesToRewrite({ crateRoot, besideTheCrate });
/// ```
pub fn files_to_rewrite(input: &FilesToRewriteInput<'_>) -> Result<Vec<String>, std::io::Error> {
    let own_root: PathBuf = input.crate_root.join("src");
    let mut every_path: Vec<String> = Vec::new();
    for path in source_tree_files(&own_root)? {
        let text: String = path_text(&path);
        if text.ends_with("items_nameable_from_outside_release.txt") {
            continue;
        }
        if text.ends_with(".json") {
            if !text.contains("/word_merge_corpus/") {
                every_path.push(text);
            }
            continue;
        }
        if text.ends_with(".rs") || text.ends_with(".txt") {
            every_path.push(text);
        }
    }
    every_path.push(path_text(&input.crate_root.join("BUILD")));
    for folder in HARNESS_FOLDERS {
        every_path.extend(harness_files_of(input.crate_root, folder)?);
    }
    for beside in input.beside_the_crate {
        every_path.extend(source_files_of(beside)?);
    }
    for name in [
        "clippy.toml",
        "DESIGN.md",
        "native-test-base.Containerfile",
        "README.md",
        "SPEC.md",
        "Cargo.toml",
    ] {
        every_path.push(path_text(&input.crate_root.join(name)));
    }
    every_path.push(path_text(
        &input
            .crate_root
            .join("layout-allow-list")
            .join("file-rule.txt"),
    ));
    let mut each_once: Vec<String> = Vec::new();
    for path in every_path {
        if !each_once.contains(&path) {
            each_once.push(path);
        }
    }
    let own_stem_path: String =
        path_text(&input.crate_root.join("bin").join(THIS_TOOLS_OWN_FILE_STEM));
    let file_keyed_test_path: String = path_text(
        &input
            .crate_root
            .join("bin")
            .join(THE_FILE_KEYED_MOVERS_TEST_FILE),
    );
    return Ok(each_once
        .into_iter()
        .filter(|path| {
            let own_tool: bool = path.starts_with(&own_stem_path) && path.ends_with(".ts");
            return !(own_tool || path == &file_keyed_test_path);
        })
        .collect());
}

/// Every source file's text one crate's root holds,
/// keyed by its path under the crate's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sourceTextsOf({ crateRoot });
/// ```
pub fn source_texts_of(crate_root: &Path) -> Result<Vec<(String, String)>, SourceMovePathError> {
    let source_root: PathBuf = crate_root.join("src");
    let paths: Vec<PathBuf> = source_tree_files(&source_root)?
        .into_iter()
        .filter(|path| return path_text(path).ends_with(".rs"))
        .collect();
    let mut texts: Vec<(String, String)> = Vec::new();
    for path in paths {
        let text: String = fs::read_to_string(&path)?;
        let relative: String = match path.strip_prefix(&source_root) {
            Ok(rest) => path_text(rest),
            Err(_) => path_text(&path),
        };
        texts.push((format!("src/{relative}"), text));
    }
    return Ok(texts);
}

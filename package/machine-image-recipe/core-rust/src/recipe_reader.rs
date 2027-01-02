//! What:
//!     The public reader:
//!     a folder with `recipe.json` or one script becomes a checked recipe and digest.
//! Why:
//!     A caller hands one path and one name and gets the files,
//!     system,
//!     base,
//!     script and digest,
//!     or a refusal naming the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recipe-reader.ts
//! export function readRecipe(path: string, name: string, system?: string): Recipe
//! ```

/// What:
///     `digest_of` names the files,
///     system and base by one digest.
/// Why:
///     The returned recipe carries that digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { digest_of } from './digest.ts';
/// ```
use crate::digest::digest_of;
/// What:
///     `read_folder_files` reads every folder file once.
/// Why:
///     A folder recipe's files and digest come from that one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_folder_files } from './folder_files.ts';
/// ```
use crate::folder_files::read_folder_files;
/// What:
///     `Target` and `targets_of` check `recipe.json` and list its targets.
/// Why:
///     The reader chooses one checked target from the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target, targets_of } from './manifest.ts';
/// ```
use crate::manifest::{
    Target,
    targets_of,
};
/// What:
///     `read_regular_file` reads a single script once.
/// Why:
///     A single script is a recipe with one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_regular_file } from './reading_one_file.ts';
/// ```
use crate::reading_one_file::read_regular_file;
/// What:
///     `RecipeFile` is one file of the returned recipe.
/// Why:
///     The returned recipe holds every file and its digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecipeFile } from './recipe_file.ts';
/// ```
use crate::recipe_file::RecipeFile;
/// What:
///     `RecipeRefusal` is the error a wrong recipe answers.
/// Why:
///     One error type reaches a caller with the sentence that names the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecipeRefusal } from './refusal.ts';
/// ```
use crate::refusal::RecipeRefusal;
/// What:
///     `System` is the chosen system and `name_refusal` checks the caller's name.
/// Why:
///     Both the manifest and a single script need a known system word and a usable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { System, name_refusal } from './system.ts';
/// ```
use crate::system::{
    System,
    name_refusal,
};
/// What:
///     `fs::symlink_metadata` asks the path's own type without following a link,
///     and `ErrorKind::NotFound` tells a missing path from an unreadable one.
/// Why:
///     A missing path and a link are each refused with a sentence naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `ErrorKind` names the not-found failure of the path check.
/// Why:
///     A missing recipe says "missing" rather than an operating system error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;
/// What:
///     `Path` borrows the handed path.
///     Its sibling `PathBuf` owns one,
///     which the reader does not keep.
/// Why:
///     Every check names the path the caller handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string.
/// ```
use std::path::Path;

/// What:
///     The shape of the handed path.
/// Why:
///     One path is either a folder recipe or a single script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'folder' | 'script';
/// ```
enum PathKind {
    /// A folder holding `recipe.json`.
    Folder,
    /// One `.sh` or `.ps1` script.
    Script,
}

/// What:
///     `struct Recipe` is one checked recipe.
///     The sibling of `RecipeFile`,
///     which holds one file of it.
/// Why:
///     A bake needs the chosen target,
///     every file and the digest that names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recipe = { name: string; system: System; base: string; script: string; digest: string; files: RecipeFile[] };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct Recipe {
    /// The caller's usable name for this recipe.
    pub name: String,
    /// The system the chosen target prepares.
    pub system: System,
    /// The base image or template name the chosen target starts from.
    pub base: String,
    /// Relative path of the chosen target's script.
    pub script: String,
    /// Lower-case hexadecimal digest of what a machine would run.
    pub digest: String,
    /// Every file of the recipe,
    /// sorted by path.
    pub files: Vec<RecipeFile>,
}

/// What:
///     `fn path_kind` asks whether the handed path is a folder or a regular file,
///     refusing a missing path,
///     a link or a special file.
/// Why:
///     The two recipe shapes are dispatched from this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathKind(path: string): PathKind
/// ```
fn path_kind(recipe_path: &Path) -> Result<PathKind, RecipeRefusal> {
    let metadata = match fs::symlink_metadata(recipe_path) {
        Ok(metadata) => metadata,
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Err(RecipeRefusal::new(format!(
                    "{} is missing",
                    recipe_path.display()
                )));
            }
            return Err(RecipeRefusal::new(format!(
                "{}: cannot be read: {error}",
                recipe_path.display()
            )));
        }
    };
    let file_type = metadata.file_type();
    if file_type.is_symlink() {
        return Err(RecipeRefusal::new(format!(
            "{} is a link; a recipe holds no links",
            recipe_path.display()
        )));
    }
    if file_type.is_dir() {
        return Ok(PathKind::Folder);
    }
    if file_type.is_file() {
        return Ok(PathKind::Script);
    }
    return Err(RecipeRefusal::new(format!(
        "{} is not a regular file or a folder",
        recipe_path.display()
    )));
}

/// What:
///     `fn choose_target` picks the chosen system's target from a folder's checked targets.
/// Why:
///     One bake prepares one system,
///     so a folder with several needs a choice and a folder with none cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseTarget(manifestPath: string, targets: Target[], systemWord?: string): Target
/// ```
fn choose_target(
    manifest_path: &Path,
    targets: Vec<Target>,
    system_word: Option<&str>,
) -> Result<Target, RecipeRefusal> {
    if targets.is_empty() {
        return Err(RecipeRefusal::new(format!(
            "{} names no system",
            manifest_path.display()
        )));
    }
    if let Some(word) = system_word {
        let Some(system) = System::of_word(word) else {
            return Err(RecipeRefusal::new(format!(
                "{}: unknown system \"{word}\"",
                manifest_path.display()
            )));
        };
        for target in targets {
            if target.system == system {
                return Ok(target);
            }
        }
        return Err(RecipeRefusal::new(format!(
            "{} names no target for system \"{word}\"",
            manifest_path.display()
        )));
    }
    if targets.len() > 1 {
        let mut words: Vec<&str> = Vec::new();
        for target in &targets {
            words.push(target.system.word());
        }
        return Err(RecipeRefusal::new(format!(
            "{} names several systems ({}); choose one with --system",
            manifest_path.display(),
            words.join(", ")
        )));
    }
    let mut only = targets;
    let Some(target) = only.pop() else {
        return Err(RecipeRefusal::new(format!(
            "{} names no system",
            manifest_path.display()
        )));
    };
    return Ok(target);
}

/// What:
///     `fn read_folder_recipe` reads a folder's files once,
///     checks `recipe.json`,
///     chooses a target and digests the folder.
/// Why:
///     A folder recipe is one folder with one manifest and its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFolderRecipe(folder: string, name: string, systemWord?: string): Recipe
/// ```
fn read_folder_recipe(
    folder: &Path,
    name: String,
    system_word: Option<&str>,
) -> Result<Recipe, RecipeRefusal> {
    let manifest_path = folder.join("recipe.json");
    let file_map = read_folder_files(folder)?;
    let Some(manifest_file) = file_map.get("recipe.json") else {
        return Err(RecipeRefusal::new(format!(
            "{} is missing",
            manifest_path.display()
        )));
    };
    let targets = targets_of(
        manifest_path.as_path(),
        manifest_file.bytes.as_slice(),
        &file_map,
    )?;
    let target: Target = choose_target(manifest_path.as_path(), targets, system_word)?;
    let files: Vec<RecipeFile> = file_map.into_values().collect();
    let digest = digest_of(target.system, target.base.as_str(), files.as_slice());
    return Ok(Recipe {
        name,
        system: target.system,
        base: target.base,
        script: target.script,
        digest,
        files,
    });
}

/// What:
///     `fn read_script_recipe` reads one `.sh` or `.ps1` script as a one-file recipe.
/// Why:
///     A single script is shorthand for a folder with one target whose system its extension picks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readScriptRecipe(script: string, name: string, systemWord?: string): Recipe
/// ```
fn read_script_recipe(
    script_path: &Path,
    name: String,
    system_word: Option<&str>,
) -> Result<Recipe, RecipeRefusal> {
    let extension: &str = match script_path.extension() {
        Some(value) => match value.to_str() {
            Some(text) => text,
            None => {
                return Err(RecipeRefusal::new(format!(
                    "{}: a recipe script must end in .sh or .ps1",
                    script_path.display()
                )));
            }
        },
        None => {
            return Err(RecipeRefusal::new(format!(
                "{}: a recipe script must end in .sh or .ps1",
                script_path.display()
            )));
        }
    };
    let is_shell: bool = extension == "sh";
    if !is_shell && extension != "ps1" {
        return Err(RecipeRefusal::new(format!(
            "{}: a recipe script must end in .sh or .ps1",
            script_path.display()
        )));
    }
    let target_system: System = match system_word {
        Some(word) => {
            let Some(system) = System::of_word(word) else {
                return Err(RecipeRefusal::new(format!(
                    "{}: unknown system \"{word}\"",
                    script_path.display()
                )));
            };
            let fits: bool = if is_shell {
                system != System::Windows
            } else {
                system == System::Windows
            };
            if !fits {
                return Err(RecipeRefusal::new(format!(
                    "{}: a .{extension} script cannot run on {}",
                    script_path.display(),
                    system.word()
                )));
            }
            system
        }
        None => {
            if is_shell {
                System::Ubuntu
            } else {
                System::Windows
            }
        }
    };
    let relative: String = match script_path.file_name() {
        Some(file_name) => match file_name.to_str() {
            Some(text) => text.to_owned(),
            None => {
                return Err(RecipeRefusal::new(format!(
                    "{}: the file name is not UTF-8",
                    script_path.display()
                )));
            }
        },
        None => {
            return Err(RecipeRefusal::new(format!(
                "{}: the file name is not UTF-8",
                script_path.display()
            )));
        }
    };
    let script: String = relative.clone();
    let file = read_regular_file(script_path, relative, 0)?;
    if file.bytes.is_empty() {
        return Err(RecipeRefusal::new(format!(
            "{} is an empty script",
            script_path.display()
        )));
    }
    let base = target_system.word().to_owned();
    let files = vec![file];
    let digest = digest_of(target_system, base.as_str(), files.as_slice());
    return Ok(Recipe {
        name,
        system: target_system,
        base,
        script,
        digest,
        files,
    });
}

/// What:
///     `fn read_recipe` reads one recipe folder or script,
///     checks its name and content,
///     and answers the chosen target,
///     files and digest.
///     The sibling of `path_kind`,
///     which decides its two shapes.
/// Why:
///     This is the crate's one entry point for a caller that hands in a recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecipe(recipePath: string, name: string, system?: string): Recipe
/// ```
pub fn read_recipe(
    recipe_path: &Path,
    name: &str,
    system: Option<&str>,
) -> Result<Recipe, RecipeRefusal> {
    if let Some(refusal) = name_refusal(recipe_path, name) {
        return Err(refusal);
    }
    let kind: PathKind = path_kind(recipe_path)?;
    let owned_name = name.to_owned();
    return match kind {
        PathKind::Folder => read_folder_recipe(recipe_path, owned_name, system),
        PathKind::Script => read_script_recipe(recipe_path, owned_name, system),
    };
}

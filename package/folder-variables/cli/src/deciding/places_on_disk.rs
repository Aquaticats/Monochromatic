//! What:
//! Finds the project's file and the person's allowed file,
//! and their real folders.
//! Why:
//! The nearest file from the current folder upwards counts,
//! and a folder pattern is matched against the real folder that holds it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { realpathSync } from 'node:fs';
//! import { dirname, join } from 'node:path';
//! ```

/// Import the environment variables of this process.
/// What:
/// `std::env::var_os` reads one named variable as an operating-system text.
/// Why:
/// `HOME` and `XDG_CONFIG_HOME` name the allowed file and the folder that `~` stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.HOME and process.env.XDG_CONFIG_HOME
/// ```
use std::env;

/// Import filesystem canonicalization.
/// What:
/// `fs::canonicalize` resolves every link in a path to its real path.
/// Why:
/// A link into an allowed folder must not make a project elsewhere count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path types.
/// What:
/// `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
/// The project file is found by walking its ancestors and returned to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the check for a regular file.
/// What:
/// `is_a_file` asks the filesystem whether a path is a file.
/// Why:
/// Only a regular file named `.folder-variables.jsonc` is a project's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAFile } from '../reading_the_texts/reading_a_file_with_its_path';
/// ```
use crate::reading_the_texts::reading_a_file_with_its_path::is_a_file;

/// The name of a project's file in its folder.
pub const PROJECT_FILE_NAME: &str = ".folder-variables.jsonc";

/// What:
/// The person's home folder as a text,
/// when `HOME` names one.
/// Why:
/// `~` in a folder pattern stands for this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const homeFolder = (): string | undefined => process.env.HOME;
/// ```
pub fn home_folder() -> Option<String> {
    return env::var("HOME").ok().filter(|home| return !home.is_empty());
}

/// What:
/// The real path of the person's home folder.
/// Why:
/// Project folders are matched by their real path,
/// so the home folder must be real too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realHome = (home: string): string => { try { return realpathSync(home); } catch { return home; } };
/// ```
pub fn real_home(home: &str) -> String {
    return match fs::canonicalize(home) {
        Ok(real) => real.display().to_string(),
        Err(_) => home.to_owned(),
    };
}

/// What:
/// The path of the person's allowed file.
/// Why:
/// It is `~/.config/folder-variables/allowed.jsonc`,
/// or under `XDG_CONFIG_HOME` when that is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowedFile = (home: string): string => join(process.env.XDG_CONFIG_HOME || join(home, '.config'), 'folder-variables', 'allowed.jsonc');
/// ```
pub fn allowed_file_path(home: &str) -> PathBuf {
    let config_home: String = match env::var("XDG_CONFIG_HOME") {
        Ok(value) if !value.is_empty() => value,
        _ => Path::new(home).join(".config").display().to_string(),
    };
    return Path::new(&config_home)
        .join("folder-variables")
        .join("allowed.jsonc");
}

/// What:
/// Finds the nearest `.folder-variables.jsonc` from a folder upwards.
/// Why:
/// Only the nearest file counts,
/// so a worktree has its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findProjectFile(start: string): string | undefined {
///   for (let dir = start; ; dir = dirname(dir)) {
///     const file = join(dir, PROJECT_FILE_NAME);
///     if (isAFile(file)) return file;
///     if (dir === dirname(dir)) return undefined;
///   }
/// }
/// ```
pub fn find_project_file(start: &Path) -> Option<PathBuf> {
    let mut folder: PathBuf = start.to_path_buf();
    loop {
        let candidate: PathBuf = folder.join(PROJECT_FILE_NAME);
        if is_a_file(&candidate) {
            return Some(candidate);
        }
        let parent = folder.parent()?;
        if parent == folder {
            return None;
        }
        folder = parent.to_path_buf();
    }
}

/// What:
/// The real path of the folder that holds a file.
/// Why:
/// A folder pattern fits the real path,
/// so a link inside an allowed folder does not count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realFolderOf = (file: string): string => realpathSync(dirname(file));
/// ```
pub fn real_folder_of_file(file: &Path) -> String {
    let Some(parent) = file.parent() else {
        return String::new();
    };
    return match fs::canonicalize(parent) {
        Ok(real) => real.display().to_string(),
        Err(_) => parent.display().to_string(),
    };
}

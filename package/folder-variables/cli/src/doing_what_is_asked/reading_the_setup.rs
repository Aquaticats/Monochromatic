//! What:
//! Loads the allowed file and the nearest project file for the current folder.
//! Why:
//! Apply and doctor read the same two files through the same checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const load = (start: string) => ({ allowed: loadAllowed(), project: loadProject(start) });
//! ```

/// Import the path types.
/// What:
/// `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
/// The setup keeps the file paths where the mistakes are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the reading of a file with its path.
/// What:
/// `read_placed` returns the placed tree,
/// `Missing`,
/// or a problem with the path and line.
/// Why:
/// Both files go through the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadOutcome, read_placed } from '../reading_the_texts/reading_a_file_with_its_path';
/// ```
use crate::reading_the_texts::reading_a_file_with_its_path::{
    ReadOutcome,
    read_placed,
};

/// Import the allowed file reader.
/// What:
/// `CheckedAllowed` and `read_allowed` turn the allowed tree into entries and findings.
/// Why:
/// Apply needs the entries and doctor needs mistakes and warnings as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckedAllowed, read_allowed } from '../reading_the_texts/the_allowed_file';
/// ```
use crate::reading_the_texts::the_allowed_file::{
    CheckedAllowed,
    read_allowed,
};

/// Import the project file reader.
/// What:
/// `ProjectReading` and `read_project` turn the project tree into variables and mistakes.
/// Why:
/// Both commands report the same project mistakes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProjectReading, read_project } from '../reading_the_texts/the_projects_file';
/// ```
use crate::reading_the_texts::the_projects_file::{
    ProjectReading,
    read_project,
};

/// Import the path helpers.
/// What:
/// `allowed_file_path`,
/// `find_project_file`,
/// `real_folder_of_file` and `real_home` find the places.
/// Why:
/// The real folder is matched against folder patterns and shown in suggested lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allowed_file_path, find_project_file, real_folder_of_file, real_home } from '../deciding/places_on_disk';
/// ```
use crate::deciding::places_on_disk::{
    allowed_file_path,
    find_project_file,
    real_folder_of_file,
    real_home,
};

/// What:
/// What loading the allowed file found.
/// Why:
/// The missing file,
/// a problem and the checked entries mean different things to the two commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedLoad = { path: PathBuf | undefined; missing: boolean; problem: string | undefined; checked: CheckedAllowed; homeReal: string };
/// ```
#[derive(Clone, Debug, Default)]
pub struct AllowedLoad {
    /// Where the allowed file was expected,
    /// when `HOME` is set.
    pub path: Option<PathBuf>,
    /// Whether there is no file at that path.
    pub missing: bool,
    /// Why the file cannot be read or is not JSONC.
    pub problem: Option<String>,
    /// The checked entries and findings.
    pub checked: CheckedAllowed,
    /// The real path of the person's home folder.
    pub home_real: String,
}

/// What:
/// Loads the person's allowed file.
/// Why:
/// A missing file and an unreadable file are told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadAllowed(home: string | undefined): AllowedLoad
/// ```
pub fn load_allowed(home: Option<&str>) -> AllowedLoad {
    let Some(home_text) = home else {
        return AllowedLoad::default();
    };
    let path: PathBuf = allowed_file_path(home_text);
    let home_real: String = real_home(home_text);
    return match read_placed(&path) {
        ReadOutcome::Missing => AllowedLoad {
            path: Some(path),
            missing: true,
            problem: None,
            checked: CheckedAllowed::default(),
            home_real,
        },
        ReadOutcome::Problem {
            problem,
        } => AllowedLoad {
            path: Some(path),
            missing: false,
            problem: Some(problem.line),
            checked: CheckedAllowed::default(),
            home_real,
        },
        ReadOutcome::Read {
            tree,
        } => {
            let checked: CheckedAllowed = read_allowed(&tree, &home_real);
            AllowedLoad {
                path: Some(path),
                missing: false,
                problem: None,
                checked,
                home_real,
            }
        }
    };
}

/// What:
/// What loading the nearest project file found.
/// Why:
/// A missing project file is normal,
/// while a broken one is a mistake with its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProjectLoad = { file: PathBuf | undefined; realFolder: string; problem: string | undefined; reading: ProjectReading };
/// ```
#[derive(Clone, Debug, Default)]
pub struct ProjectLoad {
    /// The nearest project file,
    /// when there is one.
    pub file: Option<PathBuf>,
    /// The real path of the folder that holds that file.
    pub real_folder: String,
    /// Why the file cannot be read or is not JSONC.
    pub problem: Option<String>,
    /// The variables and mistakes of the file.
    pub reading: ProjectReading,
}

/// What:
/// Loads the nearest project file from a folder upwards.
/// Why:
/// Only the nearest file counts,
/// and its folder is resolved through links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadProject(start: string): ProjectLoad
/// ```
pub fn load_project(start: &Path) -> ProjectLoad {
    let Some(file) = find_project_file(start) else {
        return ProjectLoad::default();
    };
    let real_folder: String = real_folder_of_file(&file);
    return match read_placed(&file) {
        ReadOutcome::Missing => ProjectLoad {
            file: Some(file),
            real_folder,
            problem: None,
            reading: ProjectReading::default(),
        },
        ReadOutcome::Problem {
            problem,
        } => ProjectLoad {
            file: Some(file),
            real_folder,
            problem: Some(problem.line),
            reading: ProjectReading::default(),
        },
        ReadOutcome::Read {
            tree,
        } => {
            let reading: ProjectReading = read_project(&tree);
            ProjectLoad {
                file: Some(file),
                real_folder,
                problem: None,
                reading,
            }
        }
    };
}

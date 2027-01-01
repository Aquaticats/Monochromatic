//! What:
//!  Every lifted library whose package stands,
//!  with the two layout allow lists it owes.
//! Why:
//!  Rounds 3 and 9 read the allow lists beside every standing lifted crate,
//!  in the plan's lift order,
//!  and a folder no manifest declares is no package a lift has left behind.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-allow-lists-of-the-lifted-packages.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! standingLiftedPackagesOf({ root })
//! ```

/// Import the allow-list folder and file constants.
use crate::source_layout_layout_block::{
    ALLOW_LIST_FOLDER,
    FILE_RULE_LIST_FILE,
    FOLDER_RULE_LIST_FILE,
};
/// Import the refusal type.
use crate::split_lifted_crate_names_error::LiftedCrateNamesError;
/// Import the library package folder helper.
use crate::split_lifted_crate_names_library_names::library_package_folder_of;
/// Import the lifted libraries reader.
use crate::split_lifted_crate_names_lifted_libraries::lifted_libraries_reading_of;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// The manifest every Cargo package publishes itself with.
const MANIFEST_FILE: &str = "Cargo.toml";

/// What:
///  One standing lifted package and the two allow lists beside its crate.
/// Why:
///  Either layout rule reads the same packages once and uses the paths it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandingLiftedPackage = { library: string; fileRuleAllowList: string; folderRuleAllowList: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingLiftedPackage {
    /// The library's job name,
    /// which gives its package folder and crate name.
    pub library: String,
    /// Absolute path of the file-order rule's allow list of that package.
    pub file_rule_allow_list: PathBuf,
    /// Absolute path of the folder-uses rule's allow list of that package.
    pub folder_rule_allow_list: PathBuf,
}

/// What:
///  The standing lifted packages and why no library is known when the plan's list cannot be used.
/// Why:
///  A line that could not learn which packages to read has not read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandingLiftedPackagesReading = { packages: StandingLiftedPackage[]; problem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingLiftedPackagesReading {
    /// One reading per standing package,
    /// in the plan's lift order.
    pub packages: Vec<StandingLiftedPackage>,
    /// Why no lifted library is known,
    /// absent when the decision was read.
    pub problem: Option<String>,
}

/// Whether a manifest stands at a path and declares a package.
fn manifest_stands(path: &Path) -> Result<bool, LiftedCrateNamesError> {
    // Whether a regular file stands at the manifest path.
    let there = match std::fs::metadata(path) {
        Ok(metadata) => metadata.is_file(),
        Err(_) => false,
    };
    if !there {
        return Ok(false);
    }
    // The manifest's whole text.
    let text: String = match std::fs::read_to_string(path) {
        Ok(found) => found,
        Err(error) => {
            return Err(LiftedCrateNamesError::new(format!(
                "{}: {error}",
                path.display()
            )));
        }
    };
    return Ok(text.contains("[package]"));
}

/// What:
///  Read every standing lifted package and its two allow lists.
/// Why:
///  A package is there only when a manifest declares `[package]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await standingLiftedPackagesOf({ root })
/// ```
pub fn standing_lifted_packages_of(
    root: &Path
) -> Result<StandingLiftedPackagesReading, LiftedCrateNamesError> {
    // The plan's lifted libraries and its refusal when the list cannot be used.
    let reading = lifted_libraries_reading_of(root);
    // The standing packages found so far, in lift order.
    let mut packages: Vec<StandingLiftedPackage> = Vec::new();
    for library in &reading.lifted {
        // The folder this library's crate would stand in.
        let package_folder: PathBuf = library_package_folder_of(root, library.as_str());
        // The manifest this library would publish itself with.
        let manifest_path: PathBuf = package_folder.join(MANIFEST_FILE);
        let stands: bool = manifest_stands(manifest_path.as_path())?;
        if !stands {
            continue;
        }
        packages.push(StandingLiftedPackage {
            library: library.clone(),
            file_rule_allow_list: package_folder
                .join(ALLOW_LIST_FOLDER)
                .join(FILE_RULE_LIST_FILE),
            folder_rule_allow_list: package_folder
                .join(ALLOW_LIST_FOLDER)
                .join(FOLDER_RULE_LIST_FILE),
        });
    }
    return Ok(StandingLiftedPackagesReading {
        packages,
        problem: reading.problem,
    });
}

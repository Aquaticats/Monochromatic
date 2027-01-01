//! What:
//! `chromapm forget <folder>`:
//! drops one folder's entry from the record of folders chromapm installed for,
//! and removes a gone folder's private allowance files.
//! Why:
//! The wrapper calls it when it removes a worktree,
//! so a removed folder needs no evidence from the file system and leaves no allowance behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-forget-verb.ts
//! export function forgetVerb(matches: ParsedArgs, start: string, home: string, env: EnvMap): number
//! ```

/// Imports `ArgMatches` from `clap`.
use clap::ArgMatches;
/// Imports the path type.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the failure type.
use super::super::error::ToolchainError;
/// Imports the folder record removal and the gone folder's physical path.
use super::super::installed_folders::{
    forget_folder,
    physical_folder_path,
};
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    tool_state_dir,
};
/// Imports the clean-up of a gone folder's private allowance.
use super::super::the_lists_a_person_allowed::remove_allowance_of_a_folder_that_is_gone;
/// Imports where the allowed copies stand.
use super::super::where_a_persons_allowances_stand::allowed_lists_root;
/// Imports the error printer and the starting directory.
use super::what_every_verb_prints::{
    report,
    start_directory,
};

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Runs `chromapm forget <folder>` and answers its exit code.
/// Why:
/// The record is the account's one record,
/// so the verb needs only the home and the environment,
/// not a checkout scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forgetVerb(matches: ArgMatches, home: string, env: EnvMap): number {
///   const folder = resolve(Path(matches.value('folder')), startDirectory())
///   const stateDir = toolStateDir(env, home)
///   const forgot = forgetFolder(stateDir, folder)
///   reportLine(forgot ? `chromapm forget: forgot ${folder}` : `chromapm forget: ${folder} was not recorded`)
///   return 0
/// }
/// ```
pub(super) fn forget_verb(
    matches: &ArgMatches,
    home: &Path,
    env: &EnvMap,
) -> i32 {
    let folder_text: String = match matches.get_one::<String>("folder") {
        Some(text) => text.clone(),
        None => {
            return report(&ToolchainError::config(
                "chromapm forget: a folder is required".to_string(),
            ));
        }
    };
    let given: PathBuf = PathBuf::from(&folder_text);
    let folder: PathBuf = if given.is_absolute() {
        given
    } else {
        start_directory().join(given)
    };
    // What: removes the gone folder's allowance files when the folder is not there.
    // Why: a deleted folder leaves its allowed copy and borrowed record in the state folder otherwise,
    //  while a standing folder keeps its allowance as it did before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowanceRemoved = !folderIsDirectory(folder)
    //   && removeAllowanceOfAFolderThatIsGone(allowedListsRoot(env, home), physicalFolderPath(folder))
    // ```
    let allowance_removed: bool = !folder.is_dir()
        && remove_allowance_of_a_folder_that_is_gone(
            &allowed_lists_root(env, home),
            &physical_folder_path(&folder),
            true,
        );
    // What: the end of the printed line.
    // Why: a folder with no record can still lose its allowance, and the line must say that something went.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ending = allowanceRemoved ? '; removed its allowance' : ''
    // ```
    let ending: &str = if allowance_removed {
        "; removed its allowance"
    } else {
        ""
    };
    let state_dir: PathBuf = tool_state_dir(env, home);
    return match forget_folder(&state_dir, &folder) {
        Ok(true) => {
            crate::notices::report_line(&format!(
                "chromapm forget: forgot {}{ending}",
                shown_in_a_sentence(&folder)
            ));
            0
        }
        Ok(false) => {
            crate::notices::report_line(&format!(
                "chromapm forget: {} was not recorded{ending}",
                shown_in_a_sentence(&folder)
            ));
            0
        }
        Err(error) => report(&error),
    };
}

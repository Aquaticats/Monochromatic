//! What:
//! `chromapm forget <folder>`:
//! drops one folder's entry from the record of folders chromapm installed for.
//! Why:
//! The wrapper calls it when it removes a worktree,
//! so a removed folder needs no evidence from the file system and no person has to clean the record.
//! It uses no network and deletes no file outside the record.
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
/// Imports the folder record removal.
use super::super::installed_folders::forget_folder;
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    tool_state_dir,
};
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
    let state_dir: PathBuf = tool_state_dir(env, home);
    return match forget_folder(&state_dir, &folder) {
        Ok(true) => {
            crate::notices::report_line(&format!(
                "chromapm forget: forgot {}",
                shown_in_a_sentence(&folder)
            ));
            0
        }
        Ok(false) => {
            crate::notices::report_line(&format!(
                "chromapm forget: {} was not recorded",
                shown_in_a_sentence(&folder)
            ));
            0
        }
        Err(error) => report(&error),
    };
}

//! What:
//! Reads the Terraform workspace the way Starship 1.28.0's Terraform module reads it:
//! `TF_WORKSPACE` first as it stands,
//! then the `environment` file under `TF_DATA_DIR` or the working folder's `.terraform` folder,
//! with a missing environment file giving `default` and any other read failure giving nothing.
//! Why:
//! The default Terraform text needs no command at all,
//! as the design and the evidence record state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheTerraformWorkspace(folder: string, machine: MachineThePromptRunsOn): string | undefined;
//! ```

/// Import the error kind for a missing file.
/// What:
/// `ErrorKind` classifies input/output errors,
/// and `NotFound` names a path that does not exist.
/// Why:
/// A missing environment file gives `default`,
/// while permission denied or a folder gives no workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Node errors carry `code: 'ENOENT'`.
/// ```
use std::io::ErrorKind;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path that belongs to someone else;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in,
/// and the data directory is put together and joined with the environment file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the bounded file reader.
/// What:
/// `read_a_file_with_starships_bounds` reads one file with Starship's open and size precautions.
/// Why:
/// The workspace file is read with the same precautions as every file this piece opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAFileWithStarshipsBounds } from './reading_a_file_with_starships_bounds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::read_a_file_with_starships_bounds;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot.
/// Why:
/// `TF_WORKSPACE` and `TF_DATA_DIR` are read from the snapshot,
/// never from this process's real environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// The environment variable that sets the workspace outright,
/// from Starship v1.28.0 `src/modules/terraform.rs:72-75`.
/// Why:
/// A set value wins even over the data directory's environment file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TF_WORKSPACE_VARIABLE = 'TF_WORKSPACE';
/// ```
const TF_WORKSPACE_VARIABLE: &str = "TF_WORKSPACE";

/// What:
/// The environment variable that selects the data directory,
/// from Starship v1.28.0 `src/modules/terraform.rs:78-81`.
/// Why:
/// A set value replaces the working folder's `.terraform` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TF_DATA_DIR_VARIABLE = 'TF_DATA_DIR';
/// ```
const TF_DATA_DIR_VARIABLE: &str = "TF_DATA_DIR";

/// What:
/// The workspace name a missing environment file stands for,
/// from Starship v1.28.0 `src/modules/terraform.rs:82-86`.
/// Why:
/// Terraform's default workspace is named `default`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_WORKSPACE = 'default';
/// ```
const DEFAULT_WORKSPACE: &str = "default";

/// What:
/// The data folder name under the working folder when `TF_DATA_DIR` is unset,
/// from Starship v1.28.0 `src/modules/terraform.rs:80-81`.
/// Why:
/// Terraform keeps its per-folder data in `.terraform`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_DATA_DIRECTORY_NAME = '.terraform';
/// ```
const DEFAULT_DATA_DIRECTORY_NAME: &str = ".terraform";

/// What:
/// The file inside the data directory that names the selected workspace,
/// from Starship v1.28.0 `src/modules/terraform.rs:82-86`.
/// Why:
/// Starship reads its contents verbatim as the workspace name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENVIRONMENT_FILE_NAME = 'environment';
/// ```
const ENVIRONMENT_FILE_NAME: &str = "environment";

/// What:
/// Reads the Terraform workspace without running any command.
/// `Option<String>` is either the owned workspace text or nothing;
/// its siblings are `Result<String, Error>` for a failure with a reason,
/// and a plain `String` that cannot say "no workspace".
/// Why:
/// The default Terraform format shows only the workspace,
/// so the worker must be able to read it with no child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheTerraformWorkspace(folder: string, machine: MachineThePromptRunsOn): string | undefined
/// ```
pub fn read_the_terraform_workspace(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> Option<String> {
    // What:
    // `machine.variable_text(TF_WORKSPACE_VARIABLE)` borrows the snapshot's value as `Option<&str>`.
    // Why:
    // Starship returns `TF_WORKSPACE` as it stands,
    // including an empty value, before looking at any file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workspaceOverride = machine.environment.get('TF_WORKSPACE');
    // if (workspaceOverride !== undefined) return workspaceOverride;
    // ```
    if let Some(workspace_override) = machine.variable_text(TF_WORKSPACE_VARIABLE) {
        return Some(workspace_override.to_string());
    }
    // What:
    // The `match` reads `TF_DATA_DIR` from the snapshot:
    // a present value becomes its path,
    // joined to the working folder when relative,
    // while an absent value becomes the working folder's `.terraform` folder.
    // Why:
    // A worker may run outside the shell's folder,
    // so a relative data directory resolves against the working folder the prompt shows,
    // as Starship's relative path resolves against its process folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let dataDirectory = join(working_folder, '.terraform');
    // if (tfDataDir !== undefined) {
    //   const configured = tfDataDir;
    //   dataDirectory = isAbsolute(configured) ? configured : join(working_folder, configured);
    // }
    // ```
    let data_directory: PathBuf = match machine.variable_text(TF_DATA_DIR_VARIABLE) {
        Some(configured_text) => {
            let configured_path = PathBuf::from(configured_text);
            if configured_path.is_absolute() {
                configured_path
            } else {
                working_folder.join(configured_path)
            }
        }
        None => working_folder.join(DEFAULT_DATA_DIRECTORY_NAME),
    };
    // What:
    // `.join(ENVIRONMENT_FILE_NAME)` builds the environment file path,
    // and `read_a_file_with_starships_bounds` returns the text or an error.
    // Why:
    // Only the error kind tells a missing file from an unreadable one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readFileSync(join(dataDirectory, 'environment'), 'utf8'); } catch (error) { ... }
    // ```
    let environment_path = data_directory.join(ENVIRONMENT_FILE_NAME);
    return match read_a_file_with_starships_bounds(&environment_path) {
        // What:
        // `Ok(contents)` returns the file's text verbatim,
        // including any whitespace it holds.
        // Why:
        // Starship uses the environment file's contents as they are.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return contents;
        // ```
        Ok(contents) => Some(contents),
        // What:
        // `Err(error)` with `error.kind() == ErrorKind::NotFound` returns the default workspace name.
        // Why:
        // A folder with `.terraform` but no environment file is on the default workspace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return 'default';
        // ```
        Err(error) if error.kind() == ErrorKind::NotFound => Some(DEFAULT_WORKSPACE.to_string()),
        // What:
        // Any other error gives `None`.
        // Why:
        // Starship gives no workspace when the file cannot be read for another reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        Err(_other_error) => None,
    };
}

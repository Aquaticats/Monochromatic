//! What:
//!  Lookup of the repository's settings file name for the gate image.
//! Why:
//!  The wrapper reads the current settings name when it exists and the earlier name in a
//!  repository that was not renamed yet;
//!  the gate image copies whichever file the repository holds beside `clippy.toml`.
//!  A permission or non-directory error is reported rather than mistaken for absence.
//!  Captured from `package/git-policy/cli/bin/native-test-settings-file.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { repositorySettingsFileName } from './native-test-settings-file.ts';
//! ```

/// Import the base-image repository root helper for the default lookup.
use crate::container_image_base_image_constants::repository_root;
/// Import filesystem metadata errors.
use std::io;
/// Import path types for the lookup root.
use std::path::Path;

/// Settings file name of the current program.
pub const CURRENT_SETTINGS_FILE: &str = "monochromatic-git-policy-cli.config.jsonc";
/// Settings file name an earlier release of the program read.
pub const EARLIER_SETTINGS_FILE: &str = "cli-git.config.jsonc";

/// Report whether a path exists,
/// treating only a missing path as absence.
fn file_exists(path: &Path) -> io::Result<bool> {
    match std::fs::metadata(path) {
        Ok(_) => return Ok(true),
        Err(error) => {
            if error.raw_os_error() == Some(2) {
                return Ok(false);
            }
            return Err(error);
        }
    }
}

/// Find the repository's settings file name under one root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repositorySettingsFileName({ root }: { root: string }): Promise<string> {
///   if (await fileExists(join(root, CURRENT_SETTINGS_FILE))) return CURRENT_SETTINGS_FILE;
///   if (await fileExists(join(root, EARLIER_SETTINGS_FILE))) return EARLIER_SETTINGS_FILE;
///   return CURRENT_SETTINGS_FILE;
/// }
/// ```
pub fn repository_settings_file_name_of(root: &Path) -> io::Result<String> {
    if file_exists(&root.join(CURRENT_SETTINGS_FILE))? {
        return Ok(CURRENT_SETTINGS_FILE.to_string());
    }
    if file_exists(&root.join(EARLIER_SETTINGS_FILE))? {
        return Ok(EARLIER_SETTINGS_FILE.to_string());
    }
    return Ok(CURRENT_SETTINGS_FILE.to_string());
}

/// Find the repository's settings file name under the repository root.
pub fn repository_settings_file_name() -> io::Result<String> {
    return repository_settings_file_name_of(&repository_root());
}

/// Sidecar tests for the settings-file lookup.
#[cfg(test)]
#[path = "container_image_settings_file_tests.rs"]
mod tests;

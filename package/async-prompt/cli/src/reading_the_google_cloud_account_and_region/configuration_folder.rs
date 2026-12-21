//! What:
//! Finds the folder that holds `gcloud`'s configurations,
//! the way `gcloud`'s `_GetGlobalConfigDir` finds it.
//! Why:
//! `CLOUDSDK_CONFIG`,
//! the home folder and the Windows `APPDATA` rule all change which files are read,
//! and the record names each one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function configurationFolder(environment: GoogleCloudEnvironment): string | undefined;
//! ```

/// Import the owned path type.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a path type of its own because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The folder is put together here and handed to the caller to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
/// A snapshot of the environment values this reading follows.
/// Why:
/// The folder depends on the platform and four variables read from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudEnvironment } from './environment.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// What:
/// Import the operating system choice.
/// Why:
/// The configuration folder follows a different rule on Unix and on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OperatingSystem } from '../knowing_the_operating_system/operating_system.ts';
/// ```
use crate::knowing_the_operating_system::operating_system::OperatingSystem;

/// What:
/// The configuration folder name under `~/.config`,
/// `APPDATA` or `SystemDrive`.
/// It is the literal `gcloud` from the installed Cloud SDK's `config.py:232` (`_CLOUDSDK_GLOBAL_CONFIG_DIR_NAME`).
/// Why:
/// All three default folder rules end with the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_FOLDER_NAME = 'gcloud';
/// ```
const GCLOUD_FOLDER_NAME: &str = "gcloud";

/// What:
/// The folder under `HOME` that holds user configuration on non-Windows systems.
/// It is the literal `.config` from the installed Cloud SDK's `config.py:247`.
/// Why:
/// The non-Windows default folder is `$HOME/.config/gcloud`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIG_FOLDER_NAME = '.config';
/// ```
const CONFIG_FOLDER_NAME: &str = ".config";

/// What:
/// The drive letter and colon Windows uses when `SystemDrive` is not set.
/// It is the default `C:` from the installed Cloud SDK's `config.py:253`.
/// Why:
/// The record names `%SystemDrive%\gcloud` even when the variable is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SYSTEM_DRIVE = 'C:';
/// ```
const DEFAULT_SYSTEM_DRIVE: &str = "C:";

/// What:
/// Resolves the folder that holds `gcloud`'s configurations.
/// `Option<PathBuf>` is a path that may be unknown;
/// its siblings are `Result<PathBuf, Error>` for a failure with a reason
/// and a plain `PathBuf` for a path that always exists.
/// Why:
/// A nonempty `CLOUDSDK_CONFIG` wins;
/// otherwise the platform's own default is used,
/// and without the value that default needs there is no folder to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationFolder(environment: GoogleCloudEnvironment): string | undefined
/// ```
pub fn configuration_folder(environment: &GoogleCloudEnvironment) -> Option<PathBuf> {
    // What:
    // `if let Some(configured)` tests the optional value while borrowing it with `&`,
    // and `&& !configured.is_empty()` adds the second condition in the same chain.
    // The borrow is concept-introducing: `&environment.cloudsdk_config` lends the field
    // instead of taking ownership out of `environment`.
    // Why:
    // A variable that is present and nonempty names the folder itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configured = environment.cloudsdkConfig;
    // if (configured !== undefined && configured !== '') {
    //   return configured;
    // }
    // ```
    if let Some(configured) = &environment.cloudsdk_config
        && !configured.is_empty()
    {
        // What:
        // `Some(PathBuf::from(configured))` wraps the configured text in the present variant.
        // `PathBuf::from` makes an owned path from the text;
        // its sibling `Path::new` would only borrow a slice.
        // Why:
        // `gcloud` treats a nonempty `CLOUDSDK_CONFIG` as the folder, while an empty variable is unset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return configured;
        // ```
        return Some(PathBuf::from(configured));
    }
    return default_configuration_folder(environment);
}

/// What:
/// Builds the folder `gcloud` uses when `CLOUDSDK_CONFIG` names none.
/// `Option<PathBuf>` is used because a non-Windows system without a home folder has none to build;
/// a plain `PathBuf` would force a guess,
/// and `Result` would call an absent home an error.
/// Why:
/// The platform rule is kept apart from the override so each branch reads plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultConfigurationFolder(environment: GoogleCloudEnvironment): string | undefined
/// ```
fn default_configuration_folder(environment: &GoogleCloudEnvironment) -> Option<PathBuf> {
    // What:
    // `match` takes the `OperatingSystem` enum apart into its `Unix` and `Windows` variants.
    // Why:
    // The two systems read their default folder from different variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (environment.operatingSystem) {
    //   case 'windows': ...
    //   case 'unix': ...
    // }
    // ```
    match environment.operating_system {
        OperatingSystem::Windows => {
            // What:
            // `if let Some(appdata) = &environment.appdata && !appdata.is_empty()` tests the optional
            // `APPDATA` text while lending it and requires it to be nonempty.
            // Why:
            // On Windows a nonempty `APPDATA` names the folder's parent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const appdata = environment.appdata;
            // if (appdata !== undefined && appdata !== '') return joinWindows(appdata, 'gcloud');
            // ```
            if let Some(appdata) = &environment.appdata
                && !appdata.is_empty()
            {
                return Some(windows_path_join(appdata, GCLOUD_FOLDER_NAME));
            }
            // What:
            // `as_deref()` turns `Option<String>` into `Option<&str>` without copying the text,
            // and `.unwrap_or(DEFAULT_SYSTEM_DRIVE)` takes the text out or substitutes the constant.
            // `&str` borrows the constant or the field; its sibling `String` would allocate.
            // Why:
            // Python's `os.environ.get('SystemDrive', 'C:')` keeps a present empty value
            // and substitutes `C:` only when the variable is absent; `as_deref` preserves that.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const drive: string = environment.systemDrive ?? 'C:';
            // ```
            let drive: &str = environment
                .system_drive
                .as_deref()
                .unwrap_or(DEFAULT_SYSTEM_DRIVE);
            return Some(windows_path_join(drive, GCLOUD_FOLDER_NAME));
        }
        OperatingSystem::Unix => {
            // What:
            // `as_deref()` borrows the optional text as `Option<&str>` without copying.
            // The `?` takes the home text out of a present option
            // and ends this function with `None` when `HOME` is missing.
            // `&str` borrows the text; its sibling `String` would copy it.
            // Why:
            // The non-Windows default folder is built under the user's home;
            // without the variable there is no folder this piece can name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const home = environment.home;
            // if (home === undefined) return undefined;
            // ```
            let home: &str = environment.home.as_deref()?;
            if home.is_empty() {
                // The design does not state an empty `HOME`.
                // Treating it as no folder is this piece's narrowest choice;
                // Python's `expanduser` would build a relative `.config/gcloud` path.
                return None;
            }
            // What:
            // `.join` adds one path component at a time and puts the platform separator in.
            // `PathBuf` is returned owned because the caller keeps it.
            // Why:
            // The non-Windows rule is `$HOME/.config/gcloud`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return join(home, '.config', 'gcloud');
            // ```
            return Some(
                PathBuf::from(home)
                    .join(CONFIG_FOLDER_NAME)
                    .join(GCLOUD_FOLDER_NAME),
            );
        }
    }
}

/// What:
/// Joins two Windows path pieces with a backslash,
/// the way Python's `os.path.join` does on Windows.
/// `PathBuf` owns the joined text;
/// its sibling `Path` is borrowed,
/// and `String` would lose the path type's methods.
/// Why:
/// Tests run on Linux,
/// so the Windows branch builds its Windows spelling itself,
/// instead of letting Linux's `/` separator join the pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsPathJoin(base: string, child: string): string {
///   return `${base.replace(/[\\/]+$/, '')}\\${child}`;
/// }
/// ```
fn windows_path_join(
    base: &str,
    child: &str,
) -> PathBuf {
    // What:
    // `trim_end_matches(['\\', '/'])` removes trailing Windows or Unix separators from the borrowed text.
    // The first argument is a two-character pattern, not a regular expression.
    // Why:
    // A base already ending in a separator must not gain a second one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed: string = base.replace(/[\\/]+$/, '');
    // ```
    let trimmed: &str = base.trim_end_matches(['\\', '/']);
    // What:
    // `format!("{trimmed}\\{child}")` builds an owned `String` with a literal backslash between the pieces.
    // `PathBuf::from` then wraps that text as a path.
    // Why:
    // On Windows `C:` becomes `C:\gcloud`,
    // and an `APPDATA` folder becomes `<appdata>\gcloud`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${trimmed}\\${child}`;
    // ```
    return PathBuf::from(format!("{trimmed}\\{child}"));
}

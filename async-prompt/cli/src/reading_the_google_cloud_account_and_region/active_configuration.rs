//! What:
//! Finds the active `gcloud` configuration and which properties text applies to it:
//! the configuration's own file,
//! a legacy `properties` file migrated into the default configuration,
//! or no configuration values at all.
//! Why:
//! `gcloud` resolves the active name from an environment variable,
//! then `active_config`,
//! validates a name written in the file,
//! falls back to `default` when none is named,
//! and has no properties file for `NONE`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ActiveConfiguration =
//!   | { kind: 'no properties' }
//!   | { kind: 'file'; path: string }
//!   | { kind: 'migrated'; text: string };
//! function activeConfiguration(folder: string, environment: GoogleCloudEnvironment): ActiveConfiguration;
//! ```

/// Import the file reading function.
/// What:
/// `fs` is the standard library's file module;
/// `fs::read_to_string` reads a whole file as owned text and returns an error as a value instead of throwing.
/// Why:
/// Both `active_config` and the legacy `properties` file are read as whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the error kind for "no such file".
/// What:
/// `ErrorKind` is the standard library's classification of an input/output error;
/// `NotFound` is its name for a path that does not exist.
/// Why:
/// A missing `active_config` makes `gcloud` create/use the default configuration,
/// while any other unreadable file leaves no configuration values to report.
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
/// The configuration folder is lent in,
/// and the properties file path is returned owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function activeConfiguration(folder: string, environment: GoogleCloudEnvironment): ActiveConfiguration;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the environment snapshot.
/// What:
/// `GoogleCloudEnvironment` holds the named environment variables.
/// Its sibling types in that module are the platform enum and its process reader.
/// Why:
/// Only `CLOUDSDK_ACTIVE_CONFIG_NAME` is read here,
/// from the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GoogleCloudEnvironment } from './environment.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::environment::GoogleCloudEnvironment;

/// What:
/// The file that stores the active configuration's name,
/// the literal `active_config` from the installed Cloud SDK's `config.py:417`.
/// Why:
/// It is the fallback when `CLOUDSDK_ACTIVE_CONFIG_NAME` is unset or empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACTIVE_CONFIG_FILE_NAME = 'active_config';
/// ```
const ACTIVE_CONFIG_FILE_NAME: &str = "active_config";

/// What:
/// The folder under the configuration folder that holds named configuration files,
/// the literal `configurations` from the installed Cloud SDK's `config.py:430`.
/// Why:
/// Each named configuration is a file inside it named `config_<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIGURATIONS_FOLDER_NAME = 'configurations';
/// ```
const CONFIGURATIONS_FOLDER_NAME: &str = "configurations";

/// What:
/// The prefix before a configuration's name in its file name,
/// the literal `config_` from the installed Cloud SDK's `named_configs.py:36`.
/// Why:
/// The active configuration's properties live at `configurations/config_<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIGURATION_FILE_PREFIX = 'config_';
/// ```
const CONFIGURATION_FILE_PREFIX: &str = "config_";

/// What:
/// The configuration name `gcloud` creates when none is named,
/// the literal `default` from the installed Cloud SDK's `named_configs.py:33`.
/// Why:
/// A missing `active_config` and no environment name resolve to this configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CONFIG_NAME = 'default';
/// ```
const DEFAULT_CONFIG_NAME: &str = "default";

/// What:
/// The reserved configuration name that has no properties file,
/// the literal `NONE` from the installed Cloud SDK's `named_configs.py:30`.
/// Why:
/// `gcloud` reads no configuration file for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NONE_CONFIG_NAME = 'NONE';
/// ```
const NONE_CONFIG_NAME: &str = "NONE";

/// What:
/// The legacy user properties file that `gcloud` migrates into the default configuration,
/// the literal `properties` from the installed Cloud SDK's `config.py:265`.
/// Why:
/// When no configuration is named,
/// gcloud reads this file's values as the default configuration's values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_PROPERTIES_FILE_NAME = 'properties';
/// ```
const LEGACY_PROPERTIES_FILE_NAME: &str = "properties";

/// What:
/// The header `gcloud` writes into a legacy properties file once it has migrated it,
/// copied from the installed Cloud SDK's `named_configs.py:649-653`.
/// Why:
/// `gcloud` ignores a legacy file starting with this header,
/// so a second migration cannot happen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEGACY_DEPRECATION_PREFIX =
///   '# This properties file has been superseded by named configurations.\n# Editing it will have no effect.\n\n';
/// ```
const LEGACY_DEPRECATION_PREFIX: &str = "# This properties file has been superseded by named configurations.\n# Editing it will have no effect.\n\n";

/// What:
/// Where the active configuration's properties come from.
/// `PathBuf` in `PropertiesFile` owns the file path,
/// its sibling `&Path` could not be returned past the local folder;
/// `String` in `MigratedProperties` owns the legacy text,
/// its sibling `&str` could not outlive the file read.
/// Why:
/// The three cases are kept apart so the caller reads a file,
/// parses migrated text,
/// or reads no configuration properties at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActiveConfiguration =
///   | { kind: 'no properties' }
///   | { kind: 'file'; path: string }
///   | { kind: 'migrated'; text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActiveConfiguration {
    /// What:
    /// No configuration properties file applies:
    /// the name is `NONE`,
    /// or an invalid environment name was refused.
    /// Why:
    /// The caller contributes no active-configuration values in this case;
    /// the installation-wide properties file is still read,
    /// as `gcloud` loads it for every name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'no properties' };
    /// ```
    NoProperties,
    /// What:
    /// The properties are read from this configuration file.
    /// Why:
    /// This is the ordinary case for a named configuration or `default`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'file'; path: string };
    /// ```
    PropertiesFile {
        /// What:
        /// `path` is the configuration file to read.
        /// `PathBuf` owns the path;
        /// its sibling `&Path` could not be returned past the local folder.
        /// Why:
        /// The caller reads this file through the shared properties reader.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// path: string;
        /// ```
        path: PathBuf,
    },
    /// What:
    /// The properties are the legacy file's text,
    /// as `gcloud` would have written it into the default configuration before reading it.
    /// Why:
    /// Reading the prompt must not write files,
    /// so the migrated text is parsed directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'migrated'; text: string };
    /// ```
    MigratedProperties {
        /// What:
        /// `text` is the legacy properties file's whole contents.
        /// `String` owns the text;
        /// its sibling `&str` could not be returned past the file read.
        /// Why:
        /// The caller parses this text as the default configuration's properties.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// text: string;
        /// ```
        text: String,
    },
}

/// What:
/// Resolves the active configuration and where its properties come from.
/// `ActiveConfiguration` is the three-case result above,
/// whose siblings are the cases themselves rather than another type.
/// Why:
/// The property reading then follows the same name,
/// validation and fallback order `gcloud` uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activeConfiguration(folder: string, environment: GoogleCloudEnvironment): ActiveConfiguration
/// ```
pub fn active_configuration(
    configuration_folder: &Path,
    environment: &GoogleCloudEnvironment,
) -> ActiveConfiguration {
    // What:
    // `as_deref()` borrows the optional variable text as `Option<&str>`;
    // `if let Some(name) = ... && !name.is_empty()` tests it while borrowing from `environment`
    // and requires a nonempty value in the same chain.
    // Why:
    // A nonempty `CLOUDSDK_ACTIVE_CONFIG_NAME` is the first name `gcloud` checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromEnvironment = environment.cloudsdkActiveConfigName;
    // if (fromEnvironment !== undefined && fromEnvironment !== '') {
    //   if (name === 'NONE') return { kind: 'no properties' };
    //   if (!isValidConfigurationName(name)) return { kind: 'no properties' };
    //   return { kind: 'file', path: propertiesPath(folder, name) };
    // }
    // ```
    if let Some(name_from_environment) = environment.cloudsdk_active_config_name.as_deref()
        && !name_from_environment.is_empty()
    {
        // What:
        // The name is compared with `NONE` first, then checked against the pattern.
        // Why:
        // `NONE` has no file, and a name `gcloud` would refuse is not used to build a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name === 'NONE') return { kind: 'no properties' };
        // if (!isValidConfigurationName(name)) return { kind: 'no properties' };
        // return { kind: 'file', path: propertiesPath(folder, name) };
        // ```
        if name_from_environment == NONE_CONFIG_NAME {
            return ActiveConfiguration::NoProperties;
        }
        if !is_valid_configuration_name(name_from_environment) {
            return ActiveConfiguration::NoProperties;
        }
        return ActiveConfiguration::PropertiesFile {
            path: configured_properties_path(configuration_folder, name_from_environment),
        };
    }
    // What:
    // `configuration_folder.join(ACTIVE_CONFIG_FILE_NAME)` makes the owned path of `active_config`.
    // Why:
    // It is the fallback source of the active configuration name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const activeConfigPath = join(configurationFolder, 'active_config');
    // ```
    let active_config_path: PathBuf = configuration_folder.join(ACTIVE_CONFIG_FILE_NAME);
    // What:
    // `fs::read_to_string` returns `Result<String, io::Error>`;
    // the `match` handles readable text, a missing file and any other read failure separately.
    // Why:
    // `gcloud` reads the whole file as the name,
    // including any trailing newline, and treats a missing file as no name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let contents: string;
    // try {
    //   contents = readFileSync(activeConfigPath, 'utf8');
    // } catch (error) {
    //   if (error.code === 'ENOENT') return defaultWithLegacy(configurationFolder);
    //   return { kind: 'no properties' };
    // }
    // ```
    let contents: String = match fs::read_to_string(&active_config_path) {
        Ok(contents) => contents,
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return default_configuration_with_legacy(configuration_folder);
            }
            return ActiveConfiguration::NoProperties;
        }
    };
    if contents.is_empty() {
        // An existing empty `active_config` names no configuration,
        // but gcloud's creation step sees that the file exists and does not migrate the legacy file.
        return default_configuration_without_legacy(configuration_folder);
    }
    if !is_valid_configuration_name(&contents) {
        // Gcloud removes an invalid `active_config` and falls back to the default configuration.
        // This prompter reads files and never removes one.
        return default_configuration_with_legacy(configuration_folder);
    }
    if contents == NONE_CONFIG_NAME {
        return ActiveConfiguration::NoProperties;
    }
    // What:
    // `&contents` borrows the validated name into `configured_properties_path`,
    // and `ActiveConfiguration::PropertiesFile(...)` wraps the returned path as present.
    // Why:
    // A valid name selects `configurations/config_<name>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'file', path: propertiesPath(configurationFolder, contents) };
    // ```
    return ActiveConfiguration::PropertiesFile {
        path: configured_properties_path(configuration_folder, &contents),
    };
}

/// What:
/// Builds the path of a named configuration's properties file.
/// `PathBuf` is owned because the caller returns it;
/// its sibling `Path` borrows,
/// and `String` would lose path joining.
/// Why:
/// Every configuration file shares one naming rule under `configurations`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configuredPropertiesPath(folder: string, name: string): string
/// ```
fn configured_properties_path(
    configuration_folder: &Path,
    name: &str,
) -> PathBuf {
    // What:
    // `format!` builds the owned file name `config_<name>`.
    // Why:
    // The prefix and name together are the file name `gcloud` uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `config_${name}`;
    // ```
    let file_name: String = format!("{CONFIGURATION_FILE_PREFIX}{name}");
    return configuration_folder
        .join(CONFIGURATIONS_FOLDER_NAME)
        .join(file_name);
}

/// What:
/// Gives the default configuration's file path without looking for a legacy properties file.
/// `ActiveConfiguration` is the result enum above.
/// Why:
/// An existing empty `active_config` makes `gcloud` use `default` without migrating the legacy file.
/// A missing `active_config` with no legacy file also reads this path if the file exists;
/// `gcloud`'s forced creation would overwrite it with an empty default,
/// but this prompt only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultConfigurationWithoutLegacy(folder: string): ActiveConfiguration
/// ```
fn default_configuration_without_legacy(configuration_folder: &Path) -> ActiveConfiguration {
    // What:
    // `ActiveConfiguration::PropertiesFile(...)` wraps the owned default file path.
    // Why:
    // `configurations/config_default` is the default configuration's file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'file', path: propertiesPath(folder, 'default') };
    // ```
    return ActiveConfiguration::PropertiesFile {
        path: configured_properties_path(configuration_folder, DEFAULT_CONFIG_NAME),
    };
}

/// What:
/// Gives the default configuration,
/// using a legacy `properties` file's text when `gcloud` would migrate it.
/// `ActiveConfiguration` is the result enum above.
/// Why:
/// With no named configuration,
/// `gcloud` migrates legacy properties into `default` before reading it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultConfigurationWithLegacy(folder: string): ActiveConfiguration
/// ```
fn default_configuration_with_legacy(configuration_folder: &Path) -> ActiveConfiguration {
    // What:
    // `configuration_folder.join(LEGACY_PROPERTIES_FILE_NAME)` builds the legacy file's path.
    // Why:
    // `gcloud` looks for `properties` directly in the configuration folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const legacyPath = join(configurationFolder, 'properties');
    // ```
    let legacy_path: PathBuf = configuration_folder.join(LEGACY_PROPERTIES_FILE_NAME);
    // What:
    // `if let Some(legacy_text)` tests the optional migrated text while owning it.
    // Why:
    // A legacy file that exists and is not yet deprecated supplies the default configuration's values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const legacy = legacyPropertiesText(legacyPath);
    // if (legacy !== undefined) return { kind: 'migrated', text: legacy };
    // ```
    if let Some(legacy_text) = legacy_properties_text(&legacy_path) {
        return ActiveConfiguration::MigratedProperties {
            text: legacy_text,
        };
    }
    return default_configuration_without_legacy(configuration_folder);
}

/// What:
/// Reads a legacy properties file when `gcloud` would migrate it.
/// `Option<String>` is the text when migration applies;
/// its siblings are `Result<String, Error>` for a failure with a reason
/// and a plain `String` when text always exists;
/// the inner `String` owns the file text,
/// unlike a borrowed `&str`.
/// Why:
/// A missing,
/// unreadable or already-deprecated legacy file contributes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function legacyPropertiesText(path: string): string | undefined
/// ```
fn legacy_properties_text(path: &Path) -> Option<String> {
    // What:
    // `fs::read_to_string` returns `Result<String, io::Error>`;
    // `match` keeps the text or returns `None` for any read failure.
    // Why:
    // A legacy file that cannot be read is treated like one that is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let contents: string;
    // try { contents = readFileSync(path, 'utf8'); } catch { return undefined; }
    // ```
    let contents: String = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(_) => return None,
    };
    if contents.starts_with(LEGACY_DEPRECATION_PREFIX) {
        return None;
    }
    // What:
    // `Some(contents)` moves the owned text into the present variant.
    // Why:
    // The caller parses this text as the default configuration's properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return contents;
    // ```
    return Some(contents);
}

/// What:
/// Says whether a configuration name is one `gcloud` accepts for an active configuration.
/// Why:
/// Names start with a lowercase letter and hold only lowercase letters,
/// digits and hyphens,
/// the reserved `NONE` is accepted,
/// and Python's `$` lets one trailing newline pass while the newline stays part of the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isValidConfigurationName(name: string): boolean
/// ```
pub fn is_valid_configuration_name(name: &str) -> bool {
    if name == NONE_CONFIG_NAME {
        return true;
    }
    // What:
    // `strip_suffix('\n')` borrows the name without one trailing newline, or `unwrap_or(name)` keeps it whole.
    // Why:
    // `gcloud` checks the name with Python's `^[a-z][-a-z0-9]*$`;
    // Python's `$` also matches just before a single trailing newline, which stays in the returned name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const core = name.endsWith('\n') ? name.slice(0, -1) : name;
    // ```
    let without_one_trailing_newline: &str = name.strip_suffix('\n').unwrap_or(name);
    // What:
    // `.chars()` walks the borrowed name one Unicode character at a time,
    // and `.next()` takes the first as an `Option<char>`.
    // `let Some(first_character) = ... else { return false; }` rejects an empty name.
    // Why:
    // The first character must be a lowercase ASCII letter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = core[0];
    // if (first === undefined) return false;
    // ```
    let mut characters = without_one_trailing_newline.chars();
    let Some(first_character) = characters.next() else {
        return false;
    };
    if !first_character.is_ascii_lowercase() {
        return false;
    }
    // What:
    // `for character in characters` walks the remaining characters without allocating a list.
    // Why:
    // Every later character must be a lowercase letter, a digit or a hyphen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of core.slice(1)) {
    //   if (!/[a-z0-9-]/.test(character)) return false;
    // }
    // ```
    for character in characters {
        // What:
        // `||` combines the three allowed character classes into one `bool` binding.
        // Why:
        // The name pattern `[-a-z0-9]*` allows exactly these after the first letter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const allowed = /[a-z]/.test(character) || /[0-9]/.test(character) || character === '-';
        // ```
        let allowed: bool =
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-';
        if !allowed {
            return false;
        }
    }
    return true;
}

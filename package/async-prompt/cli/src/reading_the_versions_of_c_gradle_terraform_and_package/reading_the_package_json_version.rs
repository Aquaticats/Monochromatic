//! What:
//! Reads a package version from `package.json` the way Starship 1.28.0's package module does:
//! skipping a file marked `private: true` unless `display_private` is on,
//! skipping the text `"null"`,
//! reading the string `version`,
//!
//! and replacing a development or semantic placeholder version with `semantic`.
//! Why:
//! `package.json` is the most common manifest in this repository,
//! and Starship's special placeholder rule changes what it prints for unpublished packages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readThePackageJsonVersion(folder: string, displayPrivate: boolean): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in to the current-folder file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the JSON parser.
/// What:
/// `serde_json` is the Rust ecosystem's JSON library;
/// `Value` is a parsed JSON value of any shape.
/// Why:
/// `package.json` is strict JSON and its fields are read from this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JSON.parse returns a value.
/// ```
use serde_json::Value;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads `package.json` through `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readACurrentFolderFile } from './reading_a_current_folder_file.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;

/// Import the shared version cleaner and formatter.
/// What:
/// `clean_a_package_version` removes quotes,
/// trims whitespace and strips a leading `v`,
/// and `starship_package_version` adds Starship's default leading `v`.
/// Why:
/// Starship formats `package.json`'s raw version with the shared package formatter before its placeholder check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanAPackageVersion, starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The manifest name Starship reads for a Node package,
/// from Starship v1.28.0 `src/modules/package.rs:51`.
/// Why:
/// The file is looked up by this exact direct name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_JSON_FILE_NAME = 'package.json';
/// ```
const PACKAGE_JSON_FILE_NAME: &str = "package.json";

/// What:
/// The literal version text Starship skips as absent,
/// from Starship v1.28.0 `src/modules/package.rs:58-60`.
/// Why:
/// Some generators write the string `"null"` as a placeholder,
/// and Starship treats it as no version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NULL_VERSION_TEXT = 'null';
/// ```
const NULL_VERSION_TEXT: &str = "null";

/// What:
/// The formatted version Starship replaces with `semantic`,
/// from Starship v1.28.0 `src/modules/package.rs:65-68`.
/// Why:
/// A package at `0.0.0-development` is unpublished and Starship shows `semantic`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEVELOPMENT_VERSION = 'v0.0.0-development';
/// ```
const DEVELOPMENT_VERSION: &str = "v0.0.0-development";

/// What:
/// The prefix of the other formatted version Starship replaces with `semantic`,
/// from Starship v1.28.0 `src/modules/package.rs:65-68`.
/// Why:
/// A package at `0.0.0-semantic...` is unpublished and Starship shows `semantic`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEMANTIC_PLACEHOLDER_PREFIX = 'v0.0.0-semantic';
/// ```
const SEMANTIC_PLACEHOLDER_PREFIX: &str = "v0.0.0-semantic";

/// What:
/// The word Starship shows instead of a development or semantic placeholder version,
/// from Starship v1.28.0 `src/modules/package.rs:66-67`.
/// Why:
/// The display layer receives this word as the package's version value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEMANTIC_TEXT = 'semantic';
/// ```
const SEMANTIC_TEXT: &str = "semantic";

/// What:
/// Reads the version from `package.json` in the working folder.
/// Why:
/// This is the Node package getter Starship tries after the Nimble getter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readThePackageJsonVersion(folder: string, displayPrivate: boolean): string | undefined
/// ```
pub fn read_the_package_json_version(
    working_folder: &Path,
    display_private: bool,
) -> Option<String> {
    // What:
    // The current-folder reader returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("package.json")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, PACKAGE_JSON_FILE_NAME);
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, PACKAGE_JSON_FILE_NAME)?;
    // What:
    // `serde_json::from_str::<Value>(&file_contents)` parses strict JSON;
    // `.ok()` turns the result into `Option`, and `?` returns `None` for malformed JSON.
    // Why:
    // Starship uses `serde_json` for `package.json`, not its JSONC parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let packageJson;
    // try { packageJson = JSON.parse(fileContents); } catch { return undefined; }
    // ```
    let package_json: Value = serde_json::from_str(&file_contents).ok()?;
    // What:
    // `.get("private").and_then(Value::as_bool)` gives `Some(true)` only for a JSON boolean true.
    // Why:
    // Starship skips a private package unless the person turned `display_private` on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!displayPrivate && packageJson.private === true) return undefined;
    // ```
    let package_is_private: bool =
        package_json.get("private").and_then(Value::as_bool) == Some(true);
    if !display_private && package_is_private {
        return None;
    }
    // What:
    // `.get("version")?.as_str()?` takes the version only when it is a JSON string.
    // Why:
    // A missing or non-string version gives no package version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = packageJson.version;
    // if (typeof rawVersion !== 'string') return undefined;
    // ```
    let raw_version: &str = package_json.get("version")?.as_str()?;
    if raw_version == NULL_VERSION_TEXT {
        return None;
    }
    // What:
    // `starship_package_version(raw_version)` returns the cleaned text with Starship's default leading `v`.
    // Why:
    // Starship's placeholder check runs on the formatted version text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const formattedVersion = starshipPackageVersion(rawVersion);
    // ```
    let formatted_version: String = starship_package_version(raw_version);
    if formatted_version == DEVELOPMENT_VERSION
        || formatted_version.starts_with(SEMANTIC_PLACEHOLDER_PREFIX)
    {
        // What:
        // `Some(SEMANTIC_TEXT.to_string())` wraps an owned copy of the word `semantic`.
        // Why:
        // Starship shows `semantic` for either placeholder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'semantic';
        // ```
        return Some(SEMANTIC_TEXT.to_string());
    }
    // What:
    // `Some(formatted_version)` wraps the formatted text as present.
    // Why:
    // The caller receives the package's ordinary version as Starship shows it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return formattedVersion;
    // ```
    return Some(formatted_version);
}

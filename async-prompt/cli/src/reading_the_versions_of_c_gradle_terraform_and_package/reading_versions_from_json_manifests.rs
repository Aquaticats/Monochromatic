//! What:
//! Reads package versions from `composer.json` and `vpkg.json`,
//! taking the string `version` field of each.
//! Why:
//! Both files are strict JSON manifests in Starship 1.28.0's ordered package getters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheComposerVersion(folder: string): string | undefined;
//! function readTheVpkgVersion(folder: string): string | undefined;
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
/// Both manifests are strict JSON and their `version` field is read from this value.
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
/// Starship reads both manifests through `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readACurrentFolderFile } from './reading_a_current_folder_file.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;

/// Import the shared version cleaner.
/// What:
/// `clean_a_package_version` removes quotes,
/// trims whitespace and strips a leading `v`.
/// Why:
/// Both raw versions pass through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The manifest name for PHP Composer packages,
/// from Starship v1.28.0 `src/modules/package.rs:194`.
/// Why:
/// The file is looked up by this exact direct name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPOSER_JSON_FILE_NAME = 'composer.json';
/// ```
const COMPOSER_JSON_FILE_NAME: &str = "composer.json";

/// What:
/// The manifest name for the vpkg JSON package format,
/// from Starship v1.28.0 `src/modules/package.rs:285`.
/// Why:
/// The file is looked up by this exact direct name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VPKG_JSON_FILE_NAME = 'vpkg.json';
/// ```
const VPKG_JSON_FILE_NAME: &str = "vpkg.json";

/// What:
/// Reads the string `version` of one strict JSON manifest directly in the working folder.
/// Why:
/// `composer.json` and `vpkg.json` share this exact reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readJsonVersionField(folder: string, fileName: string): string | undefined
/// ```
fn read_json_version_field(
    working_folder: &Path,
    file_name: &str,
) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, fileName);
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_current_folder_file(working_folder, file_name)?;
    // What:
    // `serde_json::from_str::<Value>(&file_contents)` parses strict JSON;
    // `.ok()` turns it into `Option`, and `?` returns `None` for malformed JSON.
    // Why:
    // A malformed manifest gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let document;
    // try { document = JSON.parse(fileContents); } catch { return undefined; }
    // ```
    let document: Value = serde_json::from_str(&file_contents).ok()?;
    // What:
    // `.get("version")?.as_str()?` takes the version only when it is a JSON string.
    // Why:
    // A missing or non-string version gives no package version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = document.version;
    // if (typeof rawVersion !== 'string') return undefined;
    // ```
    let raw_version: &str = document.get("version")?.as_str()?;
    // What:
    // `starship_package_version(raw_version)` returns the cleaned owned text,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(rawVersion);
    // ```
    return Some(starship_package_version(raw_version));
}

/// What:
/// Reads the version from `composer.json`.
/// Why:
/// This getter sits after `setup.cfg` and before the Gradle manifests in Starship's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheComposerVersion(folder: string): string | undefined
/// ```
pub fn read_the_composer_version(working_folder: &Path) -> Option<String> {
    // What:
    // The shared JSON reader gets the manifest name and returns the cleaned version or nothing.
    // Why:
    // `composer.json` holds its version under that one key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readJsonVersionField(working_folder, 'composer.json');
    // ```
    return read_json_version_field(working_folder, COMPOSER_JSON_FILE_NAME);
}

/// What:
/// Reads the version from `vpkg.json`.
/// Why:
/// This getter sits after `v.mod` and before `build.sbt` in Starship's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheVpkgVersion(folder: string): string | undefined
/// ```
pub fn read_the_vpkg_version(working_folder: &Path) -> Option<String> {
    // What:
    // The shared JSON reader gets the manifest name and returns the cleaned version or nothing.
    // Why:
    // `vpkg.json` holds its version under that one key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readJsonVersionField(working_folder, 'vpkg.json');
    // ```
    return read_json_version_field(working_folder, VPKG_JSON_FILE_NAME);
}

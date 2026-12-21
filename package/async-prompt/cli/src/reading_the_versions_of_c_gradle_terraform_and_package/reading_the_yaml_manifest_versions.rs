//! What:
//! Reads the first document's `version` string from each YAML package manifest Starship 1.28.0 reads:
//! `Chart.yaml`,
//! `shard.yml`,
//! `daml.yaml`,
//! `pubspec.yaml` and `galaxy.yml`.
//! Why:
//! All five are read by the same first-document `version` key,
//! and sharing one reader keeps their behaviour identical.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readYamlManifestVersion(folder: string, fileName: string): string | undefined;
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

/// Import the YAML loader.
/// What:
/// `yaml-rust2` is the maintained fork of the Rust YAML library;
/// `YamlLoader::load_from_str` parses a text into its documents as generic values.
/// Why:
/// Starship v1.28.0 parses each of these YAML manifests with this library and reads `version` from the first document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No YAML parser is built in; a YAML library parses the text.
/// ```
use yaml_rust2::YamlLoader;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads all five manifests through `read_file_from_pwd`.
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
/// The YAML version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// Every YAML manifest name Starship's package module reads,
/// from Starship v1.28.0 `src/modules/package.rs:209-215`,
/// `:362-369`,
/// `:371-378`,
/// `:380-387` and `:396-402`.
/// Why:
/// Each name shares the one reader below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const YAML_MANIFEST_FILE_NAMES = ['Chart.yaml', 'shard.yml', 'daml.yaml', 'pubspec.yaml', 'galaxy.yml'];
/// ```
pub const YAML_MANIFEST_FILE_NAMES: [&str; 5] = [
    "Chart.yaml",
    "shard.yml",
    "daml.yaml",
    "pubspec.yaml",
    "galaxy.yml",
];

/// What:
/// Reads the `version` string from the first YAML document of one named manifest.
/// Why:
/// All five YAML getters in Starship's package module do exactly this with their own file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readYamlManifestVersion(folder: string, fileName: string): string | undefined
/// ```
pub fn read_yaml_manifest_version(
    working_folder: &Path,
    file_name: &str,
) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd(file_name)?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, file_name);
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_current_folder_file(working_folder, file_name)?;
    // What:
    // `YamlLoader::load_from_str(&file_contents)` parses the YAML into a list of documents;
    // `.ok()` turns the result into `Option`, and `?` returns `None` for malformed YAML.
    // Why:
    // A malformed manifest gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let documents;
    // try { documents = parseYaml(fileContents); } catch { return undefined; }
    // ```
    let documents = YamlLoader::load_from_str(&file_contents).ok()?;
    // What:
    // `.first()` lends the first document as `Option<&Yaml>`;
    // `?` returns `None` for an empty file.
    // Why:
    // Starship reads only the first YAML document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstDocument = documents[0];
    // if (firstDocument === undefined) return undefined;
    // ```
    let first_document = documents.first()?;
    // What:
    // `["version"]` indexes a YAML mapping by that key,
    // and `.as_str()` gives `Option<&str>`; `?` returns `None` when the key is missing or not a string.
    // Why:
    // Starship requires a string `version` in that document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = firstDocument.version;
    // if (typeof rawVersion !== 'string') return undefined;
    // ```
    let raw_version: &str = first_document["version"].as_str()?;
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

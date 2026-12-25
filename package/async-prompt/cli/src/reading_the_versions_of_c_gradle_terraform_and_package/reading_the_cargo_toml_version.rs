//! What:
//! Reads a package version from `Cargo.toml` the way Starship 1.28.0's package module does:
//! `[package].version`,
//! or `[package].version.workspace = true` with the workspace package version from the current file or the first ancestor `Cargo.toml` that can be read,
//! or a workspace file's own `[workspace.package].version`.
//! Why:
//! A workspace member names its version only in its root manifest,
//! and the ancestor file is the first one that can be read,
//! as Starship's code notes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheCargoTomlVersion(folder: string): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in and its ancestors are walked for a workspace manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the TOML parser.
/// What:
/// `toml` is the Rust ecosystem's TOML library;
/// `Table` is one parsed TOML table whose keys map to `Value`s.
/// Why:
/// `Cargo.toml` is TOML,
/// and the reader asks for its `package` and `workspace` tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml';
/// ```
use toml::Table;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads `Cargo.toml` through `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readACurrentFolderFile } from './reading_a_current_folder_file.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;

/// Import the bounded ancestor file reader.
/// What:
/// `read_a_file` reads one whole file with Starship's precautions or gives nothing.
/// Why:
/// Starship reads an ancestor `Cargo.toml` with `utils::read_file`,
/// not through the folder scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAFile } from './reading_a_file_with_starships_bounds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::read_a_file;

/// Import the shared version cleaner.
/// What:
/// `clean_a_package_version` removes quotes,
/// trims whitespace and strips a leading `v`.
/// Why:
/// Every package manifest's raw version passes through Starship's shared formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The manifest name Starship looks for in the working folder and its ancestors,
/// from Starship v1.28.0 `src/modules/package.rs:300`.
/// Why:
/// Both the direct read and the ancestor search look for this same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_TOML_FILE_NAME = 'Cargo.toml';
/// ```
const CARGO_TOML_FILE_NAME: &str = "Cargo.toml";

/// What:
/// Reads the package version from `Cargo.toml` in the working folder.
/// `Option<String>` is either the owned cleaned version or nothing;
/// its siblings are `Result<String, Error>` for a failure with a reason,
/// and a plain `String` that cannot say "no version".
/// Why:
/// `Cargo.toml` is the first manifest Starship's package getter tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheCargoTomlVersion(folder: string): string | undefined
/// ```
pub fn read_the_cargo_toml_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when `Cargo.toml` is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("Cargo.toml")?` gives no version without a readable file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, CARGO_TOML_FILE_NAME);
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_current_folder_file(working_folder, CARGO_TOML_FILE_NAME)?;
    // What:
    // `toml::from_str` parses the text into a `Table`,
    // returning `Result<Table, _>`;
    // `.ok()` turns it into `Option`, and `?` returns `None` for malformed TOML.
    // Why:
    // A manifest that does not parse gives no version and lets Starship try the next manifest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cargoToml;
    // try { cargoToml = parse(fileContents); } catch { return undefined; }
    // ```
    let cargo_toml: Table = toml::from_str(&file_contents).ok()?;
    // What:
    // `.get("package")` then `.and_then(|package| package.get("version"))` lends the `package.version` value when present.
    // Why:
    // A package version can be a plain string or a table holding `workspace = true`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageVersion = cargoToml.package?.version;
    // ```
    let package_version = cargo_toml
        .get("package")
        .and_then(|package| return package.get("version"));
    // What:
    // The outer `if let` first handles a plain string version;
    // otherwise the inner expression reads `version.workspace` as a boolean and compares it with `Some(true)`.
    // Why:
    // Only `workspace = true` sends the lookup to the workspace package version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rawVersion;
    // const plain = packageVersion?.asString();
    // if (plain !== undefined) rawVersion = plain;
    // else if (packageVersion?.get('workspace')?.asBoolean() === true) { ... }
    // else { ... }
    // ```
    let raw_version: String =
        if let Some(plain_version) = package_version.and_then(toml::Value::as_str) {
            plain_version.to_string()
        } else {
            let uses_workspace_version: bool = package_version
                .and_then(|version| return version.get("workspace"))
                .and_then(toml::Value::as_bool)
                == Some(true);
            if uses_workspace_version {
                // What:
                // `contains_key("workspace")` says whether this same file also holds a workspace table.
                // Why:
                // Starship uses the current file as the workspace root when it has one,
                // and otherwise chooses the first readable ancestor `Cargo.toml`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (cargoToml.workspace !== undefined) {
                // ```
                if cargo_toml.contains_key("workspace") {
                    // What:
                    // The `?` chain walks `workspace`, `package` and `version` tables and takes the version text,
                    // then `.to_string()` owns a copy.
                    // Why:
                    // The current file names the workspace version directly.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return cargoToml.workspace?.package?.version?.asString();
                    // ```
                    let version_text = cargo_toml
                        .get("workspace")?
                        .get("package")?
                        .get("version")?
                        .as_str()?;
                    version_text.to_string()
                } else {
                    // What:
                    // `.ancestors().skip(1)` walks the folders above the working folder,
                    // and `.find_map(|path| read_a_file(&path.join(CARGO_TOML_FILE_NAME)))` takes the first readable `Cargo.toml`.
                    // Why:
                    // Starship assumes the workspace root is the first ancestor with a readable manifest.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const ancestorContents = ancestors(workingFolder).slice(1).map(dir => tryRead(join(dir, 'Cargo.toml'))).find(x => x !== undefined);
                    // ```
                    let ancestor_contents: String =
                        working_folder.ancestors().skip(1).find_map(|directory| {
                            return read_a_file(&directory.join(CARGO_TOML_FILE_NAME));
                        })?;
                    // What:
                    // `toml::from_str(&ancestor_contents).ok()?` parses the first readable ancestor;
                    // a parse failure ends the lookup rather than trying a higher folder.
                    // Why:
                    // Starship stops at the first readable file even when it is not the workspace root.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const workspaceToml = parseOk(ancestorContents);
                    // if (workspaceToml === undefined) return undefined;
                    // ```
                    let workspace_toml: Table = toml::from_str(&ancestor_contents).ok()?;
                    // What:
                    // The `?` chain takes `[workspace.package].version` as text.
                    // Why:
                    // That is the version a member's `workspace = true` names.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const version = workspaceToml.workspace?.package?.version?.asString();
                    // ```
                    let version_text = workspace_toml
                        .get("workspace")?
                        .get("package")?
                        .get("version")?
                        .as_str()?;
                    version_text.to_string()
                }
            } else {
                // What:
                // The `?` chain reads `[workspace.package].version` from the working folder's own file.
                // Why:
                // A workspace root manifest names its members' shared version in that table.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const version = cargoToml.workspace?.package?.version?.asString();
                // ```
                let version_text = cargo_toml
                    .get("workspace")?
                    .get("package")?
                    .get("version")?
                    .as_str()?;
                version_text.to_string()
            }
        };
    // What:
    // `starship_package_version(&raw_version)` returns the owned cleaned version,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller gets the value Starship's shared formatter would print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(rawVersion);
    // ```
    return Some(starship_package_version(&raw_version));
}

//! What:
//! Reads a Python package version from `pyproject.toml` the way Starship 1.28.0's package module does:
//! the PEP 621 static `[project].version`,
//! or a PEP 621 dynamic version read from a hatchling path file's `__version__` or `VERSION` assignment,
//! or the Poetry `[tool.poetry].version`.
//! Why:
//! Starship 1.28.0 handles hatchling dynamic versions and notes that Flit,
//! PDM and Setuptools are not handled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readThePyprojectTomlVersion(folder: string): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder and the hatchling version file path are joined and read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the pattern matching library.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself;
/// `Regex` is one compiled pattern.
/// Why:
/// Starship finds the hatchling version assignment with one regular expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: const pattern = /.../u;
/// ```
use regex::Regex;

/// Import the TOML parser.
/// What:
/// `toml` is the Rust ecosystem's TOML library;
/// `Table` is one parsed TOML table whose keys map to `Value`s.
/// Why:
/// `pyproject.toml` is TOML and the reader looks through its `project` and `tool` tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml';
/// ```
use toml::Table;

/// Import the general version parser.
/// What:
/// `versions` is a library that parses loose version strings;
/// `Version::new` accepts a version in its common forms and returns `None` for text that is not one.
/// Its sibling `semver` is stricter about the Semantic Versioning grammar.
/// Why:
/// Starship v1.28.0 `src/modules/package.rs:111` filters a hatchling path file's version through `versions::Version::new`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Version } from 'versions';
/// ```
use versions::Version;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads `pyproject.toml` through `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readACurrentFolderFile } from './reading_a_current_folder_file.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;

/// Import the bounded file reader.
/// What:
/// `read_a_file` reads one whole file with Starship's precautions or gives nothing.
/// Why:
/// Starship reads the hatchling path file with `read_file(context.current_dir.join(path))`,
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
/// The chosen raw version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The manifest name Starship reads for a Python package,
/// from Starship v1.28.0 `src/modules/package.rs:94`.
/// Why:
/// The file is looked up by this exact direct name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PYPROJECT_TOML_FILE_NAME = 'pyproject.toml';
/// ```
const PYPROJECT_TOML_FILE_NAME: &str = "pyproject.toml";

/// What:
/// The pattern that finds a hatchling version assignment,
/// from Starship v1.28.0 `src/modules/package.rs:109`.
/// Why:
/// Both `__version__` and `VERSION` assignments with either quote style match,
/// and the second capture is the version text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HATCHLING_VERSION_PATTERN = /(__version__|VERSION)\s*=\s*["']([^"']+)["']/;
/// ```
const HATCHLING_VERSION_PATTERN: &str = r#"(__version__|VERSION)\s*=\s*["']([^"']+)["']"#;

/// What:
/// The pattern's capture index for the version text.
/// Why:
/// Group one is the variable name and group two is the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HATCHLING_VERSION_CAPTURE_INDEX = 2;
/// ```
const HATCHLING_VERSION_CAPTURE_INDEX: usize = 2;

/// What:
/// The Poetry version,
/// when `[tool.poetry].version` is a string.
/// Why:
/// Starship falls back to this value when PEP 621 gives none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getPoetryVersion(pyproject: object): string | undefined
/// ```
fn get_poetry_version(pyproject: &Table) -> Option<String> {
    // What:
    // The `?` chain walks `tool`, `poetry` and `version`, then `.as_str()` requires a string;
    // `.map(std::borrow::ToOwned::to_owned)` copies it into an owned `String`.
    // Why:
    // The value must outlive the parsed table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pyproject.tool?.poetry?.version;
    // ```
    return pyproject
        .get("tool")?
        .get("poetry")?
        .get("version")?
        .as_str()
        .map(std::borrow::ToOwned::to_owned);
}

/// What:
/// Reads a version out of one hatchling path file and keeps it only when `versions::Version` parses it.
/// Why:
/// Starship filters the assignment's value through that parser,
/// so a placeholder like `__version__ = "unset"` gives no version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHatchlingVersionFile(folder: string, relativePath: string): string | undefined
/// ```
fn parse_hatchling_version_file(
    working_folder: &Path,
    relative_path: &str,
) -> Option<String> {
    // What:
    // `.join(relative_path)` builds the path,
    // and `read_a_file` returns `Option<String>`;
    // `?` returns `None` when the file cannot be read.
    // Why:
    // Starship's `read_file(context.current_dir.join(path)).ok()?` gives no version without a readable file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = tryRead(join(working_folder, relativePath));
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_file(&working_folder.join(relative_path))?;
    // What:
    // `Regex::new(HATCHLING_VERSION_PATTERN)` compiles the fixed pattern into a `Result`;
    // `.ok()` turns it into `Option`, and `?` returns `None` if compilation fails.
    // Why:
    // The pattern is constant,
    // and a failure gives no version instead of a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(HATCHLING_VERSION_PATTERN, 'u');
    // ```
    let pattern = Regex::new(HATCHLING_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&file_contents)` returns `Option<Captures>`,
    // and `?` returns `None` when the assignment is absent.
    // Why:
    // No assignment means no version in this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captures = pattern.exec(fileContents);
    // if (captures === null) return undefined;
    // ```
    let captures = pattern.captures(&file_contents)?;
    // What:
    // `.get(HATCHLING_VERSION_CAPTURE_INDEX)` lends the second group's match,
    // `.as_str()` borrows its text;
    // `?` returns `None` when that group did not match.
    // Why:
    // The second group is the version text Starship reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = captures[2];
    // if (version === undefined) return undefined;
    // ```
    let matched_version = captures.get(HATCHLING_VERSION_CAPTURE_INDEX)?;
    let version_text: &str = matched_version.as_str();
    // What:
    // `Version::new(version_text)?` returns `None` from this function when the text is not a version.
    // Why:
    // Starship keeps the value only when this parser accepts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Version.new(versionText) === undefined) return undefined;
    // ```
    Version::new(version_text)?;
    // What:
    // `.to_string()` copies the borrowed text into an owned `String`,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller keeps the version after the file contents are dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return versionText;
    // ```
    return Some(version_text.to_string());
}

/// What:
/// Reads a PEP 621 dynamic version through the hatchling path when `[project].dynamic` names `version`.
/// Why:
/// A dynamic version tells Starship to read the value from the path hatchling names,
/// and nothing when that path is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHatchlingDynamicVersion(folder: string, pyproject: object): string | undefined
/// ```
fn parse_hatchling_dynamic_version(
    working_folder: &Path,
    pyproject: &Table,
) -> Option<String> {
    // What:
    // The `?` chain walks `tool`, `hatch`, `version` and `path`, then `.as_str()` requires a string.
    // Why:
    // Starship reads the hatchling version path from that table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionPath = pyproject.tool?.hatch?.version?.path;
    // if (typeof versionPath !== 'string') return undefined;
    // ```
    let relative_path: &str = pyproject
        .get("tool")?
        .get("hatch")?
        .get("version")?
        .get("path")?
        .as_str()?;
    // What:
    // `parse_hatchling_version_file` reads and filters the file's version.
    // Why:
    // The path is relative to the working folder,
    // and the version must pass the general version parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseHatchlingVersionFile(working_folder, versionPath);
    // ```
    return parse_hatchling_version_file(working_folder, relative_path);
}

/// What:
/// Reads the PEP 621 dynamic version when `[project].dynamic` is an array holding the string `version`.
/// Why:
/// Starship treats `dynamic = ["version"]` as the trigger to read the hatchling path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getPep621DynamicVersion(folder: string, pyproject: object): string | undefined
/// ```
fn get_pep621_dynamic_version(
    working_folder: &Path,
    pyproject: &Table,
) -> Option<String> {
    // What:
    // `.get("project")?` lends the project table,
    // `.get("dynamic")?` lends its dynamic value,
    // and `.as_array()?` requires an array.
    // Why:
    // Only an array can name the dynamic fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dynamic = pyproject.project?.dynamic;
    // if (!Array.isArray(dynamic)) return undefined;
    // ```
    let dynamic_entries = pyproject
        .get("project")?
        .get("dynamic")?
        .as_array()?;
    // What:
    // `.iter().any(|entry| entry.as_str() == Some("version"))` asks whether any entry is the string `version`.
    // Why:
    // Starship checks this exact word among the dynamic fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!dynamic.some(entry => entry === 'version')) return undefined;
    // ```
    let names_version: bool = dynamic_entries
        .iter()
        .any(|entry| return entry.as_str() == Some("version"));
    if !names_version {
        return None;
    }
    // What:
    // `parse_hatchling_dynamic_version` reads the path's version.
    // Why:
    // This is the one dynamic-version source Starship implements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseHatchlingDynamicVersion(working_folder, pyproject);
    // ```
    return parse_hatchling_dynamic_version(working_folder, pyproject);
}

/// What:
/// Reads the PEP 621 static version when `[project].version` is a string.
/// Why:
/// A static version wins over the dynamic and Poetry sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getPep621StaticVersion(pyproject: object): string | undefined
/// ```
fn get_pep621_static_version(pyproject: &Table) -> Option<String> {
    // What:
    // The `?` chain takes `[project].version` as text and copies it with `.map(ToOwned::to_owned)`.
    // Why:
    // The value must outlive the parsed table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pyproject.project?.version;
    // ```
    return pyproject
        .get("project")?
        .get("version")?
        .as_str()
        .map(std::borrow::ToOwned::to_owned);
}

/// What:
/// Reads the PEP 621 version,
/// static first and dynamic second.
/// Why:
/// Starship tries the static value and falls back to the dynamic one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getPep621Version(folder: string, pyproject: object): string | undefined
/// ```
fn get_pep621_version(
    working_folder: &Path,
    pyproject: &Table,
) -> Option<String> {
    // What:
    // `.or_else(|| get_pep621_dynamic_version(working_folder, pyproject))` runs the closure only when the static form gave `None`.
    // Why:
    // The order matches Starship's static-then-dynamic choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return getPep621StaticVersion(pyproject) ?? getPep621DynamicVersion(working_folder, pyproject);
    // ```
    return get_pep621_static_version(pyproject)
        .or_else(|| return get_pep621_dynamic_version(working_folder, pyproject));
}

/// What:
/// Reads the Python package version from `pyproject.toml` in the working folder.
/// Why:
/// This is the getter Starship tries after the Deno and JSR manifests and before `setup.cfg`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readThePyprojectTomlVersion(folder: string): string | undefined
/// ```
pub fn read_the_pyproject_toml_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("pyproject.toml")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, PYPROJECT_TOML_FILE_NAME);
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, PYPROJECT_TOML_FILE_NAME)?;
    // What:
    // `toml::from_str` parses the text into a `Table`,
    // `.ok()` turns it into `Option`, and `?` returns `None` for malformed TOML.
    // Why:
    // A malformed manifest gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pyproject;
    // try { pyproject = parse(fileContents); } catch { return undefined; }
    // ```
    let pyproject: Table = toml::from_str(&file_contents).ok()?;
    // What:
    // `.or_else(|| get_poetry_version(&pyproject))` takes the PEP 621 version or falls back to Poetry's version.
    // Why:
    // Starship tries PEP 621 first and Poetry second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = getPep621Version(working_folder, pyproject) ?? getPoetryVersion(pyproject);
    // ```
    let raw_version: String = get_pep621_version(working_folder, &pyproject)
        .or_else(|| return get_poetry_version(&pyproject))?;
    // What:
    // `starship_package_version(&raw_version)` returns the cleaned owned text,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller gets the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(rawVersion);
    // ```
    return Some(starship_package_version(&raw_version));
}

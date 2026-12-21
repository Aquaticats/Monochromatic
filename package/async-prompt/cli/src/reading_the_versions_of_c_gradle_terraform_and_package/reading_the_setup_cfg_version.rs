//! What:
//! Reads a Python package version from `setup.cfg`'s `[metadata] version`,
//! ignoring a value that starts with `attr:` or `file:`.
//! Why:
//! Starship 1.28.0 reads that section with its INI parser and refuses the two dynamic-version markers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheSetupCfgVersion(folder: string): string | undefined;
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

/// Import the INI parser.
/// What:
/// `rust-ini` is the Rust ecosystem's INI file library,
/// imported under its library name `ini`;
/// `Ini` is one parsed INI document.
/// Why:
/// Starship parses `setup.cfg` with this crate and reads a section key from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No INI parser is built in; an INI line parser is hand-written in TS.
/// ```
use ini::Ini;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads `setup.cfg` through `read_file_from_pwd`.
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
/// The INI value passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The manifest name Starship reads for a Python package's setup metadata,
/// from Starship v1.28.0 `src/modules/package.rs:164`.
/// Why:
/// The file is looked up by this exact direct name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETUP_CFG_FILE_NAME = 'setup.cfg';
/// ```
const SETUP_CFG_FILE_NAME: &str = "setup.cfg";

/// What:
/// The INI section that holds the package metadata,
/// from Starship v1.28.0 `src/modules/package.rs:166-170`.
/// Why:
/// Starship reads `version` only from the `metadata` section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const METADATA_SECTION = 'metadata';
/// ```
const METADATA_SECTION: &str = "metadata";

/// What:
/// The INI key that holds the version,
/// from Starship v1.28.0 `src/modules/package.rs:166-170`.
/// Why:
/// Starship reads this exact key from the `metadata` section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VERSION_KEY = 'version';
/// ```
const VERSION_KEY: &str = "version";

/// What:
/// The prefix of a version read from a module attribute,
/// from Starship v1.28.0 `src/modules/package.rs:169`.
/// Why:
/// Starship ignores a value starting with this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATTR_PREFIX = 'attr:';
/// ```
const ATTR_PREFIX: &str = "attr:";

/// What:
/// The prefix of a version read from a file,
/// from Starship v1.28.0 `src/modules/package.rs:169`.
/// Why:
/// Starship ignores a value starting with this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_PREFIX = 'file:';
/// ```
const FILE_PREFIX: &str = "file:";

/// What:
/// Reads the version from `setup.cfg` in the working folder.
/// Why:
/// This getter sits after `pyproject.toml` and before `composer.json` in Starship's package order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheSetupCfgVersion(folder: string): string | undefined
/// ```
pub fn read_the_setup_cfg_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("setup.cfg")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, SETUP_CFG_FILE_NAME);
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, SETUP_CFG_FILE_NAME)?;
    // What:
    // `Ini::load_from_str(&file_contents)` parses INI into `Result<Ini, _>`;
    // `.ok()` turns it into `Option`, and `?` returns `None` for malformed INI.
    // Why:
    // A malformed file gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let document;
    // try { document = parseIni(fileContents); } catch { return undefined; }
    // ```
    let document: Ini = Ini::load_from_str(&file_contents).ok()?;
    // What:
    // `document.get_from(Some(METADATA_SECTION), VERSION_KEY)` returns `Option<&str>`.
    // Why:
    // Starship requires both the section and the key to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = document.getFrom('metadata', 'version');
    // if (rawVersion === undefined) return undefined;
    // ```
    let raw_version: &str = document.get_from(Some(METADATA_SECTION), VERSION_KEY)?;
    if raw_version.starts_with(ATTR_PREFIX) || raw_version.starts_with(FILE_PREFIX) {
        return None;
    }
    // What:
    // `starship_package_version(raw_version)` returns the cleaned owned text,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller gets the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(rawVersion);
    // ```
    return Some(starship_package_version(raw_version));
}

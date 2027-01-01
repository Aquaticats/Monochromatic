//! What:
//! Reads a package version from `deno.json`,
//! `deno.jsonc`,
//! `jsr.json` or `jsr.jsonc`,
//! taking the first readable file's string `version`,
//! with JSONC accepted in the two `.jsonc` names.
//! Why:
//! Starship 1.28.0 checks those four names in that order,
//! using strict JSON for `.json` and a JSONC parser for `.jsonc`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheDenoOrJsrVersion(folder: string): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in to each manifest read.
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
/// The two `.json` names are strict JSON and their `version` field is read from this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JSON.parse returns a value.
/// ```
use serde_json::Value;

/// Import the repository's JSONC parser.
/// What:
/// `monochromatic_jsonc_edit` is this repository's JSONC library;
/// `parse_jsonc_as` reads JSONC text into any deserializable type.
/// Why:
/// The repository already ships this JSONC reader beside its configuration code,
/// and Starship accepts comments and trailing commas in `.jsonc` files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsoncAs } from '@monochromatic-dev/jsonc-edit';
/// ```
use monochromatic_jsonc_edit::parse_jsonc_as;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads each of the four names through `read_file_from_pwd`.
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
/// The JSON version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The four manifest names Starship tries in order,
/// from Starship v1.28.0 `src/modules/package.rs:75`.
/// Why:
/// The first name whose file can be read supplies the version,
/// and a missing or unreadable file moves to the next name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DENO_AND_JSR_FILE_NAMES = ['deno.json', 'deno.jsonc', 'jsr.json', 'jsr.jsonc'];
/// ```
const DENO_AND_JSR_FILE_NAMES: [&str; 4] = ["deno.json", "deno.jsonc", "jsr.json", "jsr.jsonc"];

/// What:
/// The suffix that selects the JSONC parser,
/// from Starship v1.28.0 `src/modules/package.rs:81-85`.
/// Why:
/// Starship parses a `.jsonc` name as JSONC and every other name as strict JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JSONC_FILE_SUFFIX = '.jsonc';
/// ```
const JSONC_FILE_SUFFIX: &str = ".jsonc";

/// What:
/// Reads a version from the first readable one of the four Deno and JSR manifests.
/// Why:
/// This getter sits after `package.json` and before `pyproject.toml` in Starship's package order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheDenoOrJsrVersion(folder: string): string | undefined
/// ```
pub fn read_the_deno_or_jsr_version(working_folder: &Path) -> Option<String> {
    // What:
    // `.iter().find_map(|file_name| { ... })` walks the four names and returns the first `Some` pair;
    // inside the closure `?` returns `None` from that closure when a file is absent or unreadable,
    // letting the walk try the next name.
    // `*file_name` copies the borrowed name as a `&str` formed from the array element.
    // Why:
    // Starship's `find_map` over the names chooses the first readable file,
    // even when its contents later fail to parse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = DENO_AND_JSR_FILE_NAMES.map(name => [name, tryRead(name)]).find(([, text]) => text !== undefined);
    // if (chosen === undefined) return undefined;
    // ```
    let (file_name, file_contents): (&str, String) =
        DENO_AND_JSR_FILE_NAMES.iter().find_map(|file_name| {
            let contents = read_a_current_folder_file(working_folder, file_name)?;
            return Some((*file_name, contents));
        })?;
    // What:
    // `.ends_with(JSONC_FILE_SUFFIX)` tests whether the chosen name ends with `.jsonc`.
    // Why:
    // The two JSONC names use the JSONC parser and the two JSON names use strict JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const jsonContent = file_name.endsWith('.jsonc') ? parseJsonc(fileContents) : JSON.parse(fileContents);
    // ```
    let json_content: Value = if file_name.ends_with(JSONC_FILE_SUFFIX) {
        // What:
        // `parse_jsonc_as::<Value>(&file_contents)` parses JSONC into a JSON value;
        // `.ok()` turns the result into `Option`, and `?` returns `None` for malformed JSONC.
        // Why:
        // A malformed chosen file gives no version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parseJsoncOk(fileContents);
        // ```
        parse_jsonc_as::<Value>(&file_contents).ok()?
    } else {
        // What:
        // `serde_json::from_str::<Value>(&file_contents).ok()?` parses strict JSON or returns `None`.
        // Why:
        // Starship's JSON parser rejects comments in a `.json` name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parseJsonOk(fileContents);
        // ```
        serde_json::from_str(&file_contents).ok()?
    };
    // What:
    // `.get("version")?.as_str()?` takes the version only when it is a JSON string.
    // Why:
    // A missing or non-string version gives no package version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = jsonContent.version;
    // if (typeof rawVersion !== 'string') return undefined;
    // ```
    let raw_version: &str = json_content.get("version")?.as_str()?;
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

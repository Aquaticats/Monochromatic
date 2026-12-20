//! What:
//! Parses a Cloud SDK properties file for the two values this piece reports:
//! `[core] account` and `[compute] region`.
//! Why:
//! `gcloud` reads these files with Python's `configparser`,
//! and the record's cases only need plain section and key lines;
//! a missing or unreadable file contributes no properties.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GoogleCloudProperties = { account?: string; region?: string };
//! function parseProperties(text: string): GoogleCloudProperties;
//! ```

/// Import the file reading function.
/// What:
/// `fs` is the standard library's file module;
/// `fs::read_to_string` reads a whole file as owned text and returns an error as a value instead of throwing.
/// Why:
/// Each properties file is read whole here and parsed into the two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Reading a file only looks at its path,
/// so it is enough to be lent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function readPropertiesFile(path: string): GoogleCloudProperties;
/// ```
use std::path::Path;

/// What:
/// The two property values this piece keeps from a properties file.
/// `Option<String>` is the family of a maybe-missing owned text value;
/// its siblings are `Result<String, Error>` for a failure with a reason
/// and a plain `String` for a value that always exists.
/// Why:
/// The account and region are all this piece reports,
/// so unknown sections and keys are left out while parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GoogleCloudProperties = { account?: string; region?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GoogleCloudProperties {
    /// What:
    /// The value of `[core] account`,
    /// or `None` when the file does not set it.
    /// `Option<String>` beats `Result` because an absent property is ordinary,
    /// and beats `String` because absence must be representable;
    /// the inner `String` owns the parsed text,
    /// unlike a borrowed `&str`.
    /// Why:
    /// An empty value is kept as `Some("")` so it can hide a value from an earlier file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// account?: string;
    /// ```
    pub account: Option<String>,
    /// What:
    /// The value of `[compute] region`,
    /// or `None` when the file does not set it.
    /// `Option<String>` beats `Result` because an absent property is ordinary,
    /// and beats `String` because absence must be representable;
    /// the inner `String` owns the parsed text,
    /// unlike a borrowed `&str`.
    /// Why:
    /// An empty value is kept as `Some("")` so it can hide a value from an earlier file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// region?: string;
    /// ```
    pub region: Option<String>,
}

/// What:
/// The `[core]` section name as the properties files write it.
/// Why:
/// The account property is looked for in this section only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECTION_CORE = 'core';
/// ```
const SECTION_CORE: &str = "core";

/// What:
/// The `[compute]` section name as the properties files write it.
/// Why:
/// The region property is looked for in this section only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECTION_COMPUTE = 'compute';
/// ```
const SECTION_COMPUTE: &str = "compute";

/// What:
/// The property name that holds the account in `[core]`.
/// Why:
/// This is the name `gcloud` resolves from `CLOUDSDK_CORE_ACCOUNT` and the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROPERTY_ACCOUNT = 'account';
/// ```
const PROPERTY_ACCOUNT: &str = "account";

/// What:
/// The property name that holds the region in `[compute]`.
/// Why:
/// This is the name `gcloud` resolves from `CLOUDSDK_COMPUTE_REGION` and the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROPERTY_REGION = 'region';
/// ```
const PROPERTY_REGION: &str = "region";

/// What:
/// Reads one properties file into its account and region values.
/// `GoogleCloudProperties` is the record of those two optional values.
/// Why:
/// A missing or unreadable file yields nothing to hide behind:
/// the caller merges it as empty properties and the prompt shows no value from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPropertiesFile(path: string): GoogleCloudProperties
/// ```
pub fn read_properties_file(path: &Path) -> GoogleCloudProperties {
    // What:
    // `fs::read_to_string(path)` returns `Result<String, io::Error>`.
    // The `match` takes the text from `Ok`;
    // `Err(_)` discards the reason with `_` and leaves an empty record.
    // Why:
    // A prompt cannot show a file error in this piece,
    // and an unreadable file must contribute no account or region.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = readFileSync(path, 'utf8'); } catch { return {}; }
    // ```
    let text: String = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return GoogleCloudProperties::default(),
    };
    return parse_properties(&text);
}

/// What:
/// Reads the plain section and `key = value` lines of a properties file into `GoogleCloudProperties`.
/// Why:
/// The record leaves malformed files and `%` interpolation untested;
/// this keeps section names exactly and option names in lowercase as `configparser` does,
/// and keeps values as text without interpolation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseProperties(text: string): GoogleCloudProperties
/// ```
pub fn parse_properties(text: &str) -> GoogleCloudProperties {
    // What:
    // `GoogleCloudProperties::default()` builds one with both fields `None`.
    // `mut` says the local binding may be changed as lines are read.
    // Why:
    // Each matching line updates one of the two values, and an absent one stays `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const properties: GoogleCloudProperties = {};
    // ```
    let mut properties: GoogleCloudProperties = GoogleCloudProperties::default();
    // What:
    // `Option<String>` holds the current `[section]` name once a header is seen.
    // `Option` beats `String` because lines before the first section have no section;
    // the inner `String` owns the header text, unlike a borrowed `&str`.
    // `None` starts the parse with no section.
    // Why:
    // A key belongs to the section most recently named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let currentSection: string | undefined = undefined;
    // ```
    let mut current_section: Option<String> = None;
    // What:
    // `text.lines()` walks the text one line at a time without allocating a list.
    // Why:
    // Properties files are line oriented.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const rawLine of text.split(/\r?\n/)) {
    // ```
    for raw_line in text.lines() {
        // What:
        // `.trim()` lends a slice with surrounding whitespace removed.
        // `&str` borrows from the line; its sibling `String` would allocate a copy.
        // Why:
        // Indentation and trailing spaces around keys and values are ignored by `configparser`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line: string = rawLine.trim();
        // ```
        let line: &str = raw_line.trim();
        // What:
        // `||` short-circuits: a blank line or a line starting with `#` or `;` is skipped.
        // `starts_with` checks a borrowed pattern without copying.
        // Why:
        // Python's `configparser` treats those as blank lines and full-line comments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line === '' || line.startsWith('#') || line.startsWith(';')) continue;
        // ```
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        // What:
        // `strip_prefix('[')` borrows the line after its opening bracket,
        // `strip_suffix(']')` removes the closing bracket and borrows the section name,
        // and `&&` chains both optional tests in one `if let`.
        // Why:
        // A bracketed line names the section that following keys belong to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.startsWith('[')) {
        //   const rest = line.slice(1);
        //   if (rest.endsWith(']')) { currentSection = rest.slice(0, -1); continue; }
        // }
        // ```
        if let Some(without_opening_bracket) = line.strip_prefix('[')
            && let Some(section_name) = without_opening_bracket.strip_suffix(']')
        {
            // `.to_string()` copies the borrowed section name into an owned `String`
            // that `current_section` can keep after this line ends.
            // Why:
            // The header's text outlives the line iteration step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // currentSection = sectionName;
            // ```
            current_section = Some(section_name.to_string());
            continue;
        }
        // What:
        // `find(['=', ':'])` returns the byte position of the first `=` or `:` as an `Option<usize>`.
        // `let Some(separator_position) = ... else { continue; }` extracts that position
        // or skips a line with no key-value separator.
        // `usize` is the unsigned type wide enough to index text on this platform;
        // its siblings `u32` and `u64` would need conversion to index a slice.
        // Why:
        // Both delimiters separate a key from its value in Python's `configparser`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const separatorIndex = Math.min(...['=', ':'].map((d) => line.indexOf(d)).filter((i) => i >= 0));
        // if (!Number.isFinite(separatorIndex)) continue;
        // ```
        let Some(separator_position) = line.find(['=', ':']) else {
            continue;
        };
        // What:
        // `&line[..separator_position]` borrows the key part using Rust's range index syntax.
        // `.trim()` removes spaces around the key and `.to_ascii_lowercase()` copies it lowercased.
        // Why:
        // `configparser` lowercases option names by default, so `[core] Account` means the same key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key: string = line.slice(0, separatorIndex).trim().toLowerCase();
        // ```
        let key: String = line[..separator_position].trim().to_ascii_lowercase();
        // What:
        // `&line[separator_position + 1..]` borrows the value part after the one-character separator.
        // `.trim()` removes surrounding spaces and `.to_string()` copies it into an owned `String`.
        // Why:
        // A present property keeps its value even when the value is empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value: string = line.slice(separatorIndex + 1).trim();
        // ```
        let value: String = line[separator_position + 1..].trim().to_string();
        // What:
        // `as_deref()` borrows the optional section text as `Option<&str>`,
        // and `match` compares it with the two guarded section arms and the catch-all below.
        // Each `if key == ...` before `=>` is a match guard that also requires the key name.
        // Why:
        // Only the core account and compute region are kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (currentSection) {
        //   case 'core': if (key === 'account') properties.account = value; break;
        //   case 'compute': if (key === 'region') properties.region = value; break;
        //   default: break;
        // }
        // ```
        match current_section.as_deref() {
            Some(SECTION_CORE) if key == PROPERTY_ACCOUNT => {
                // `Some(value)` moves the owned value into the present variant of the option.
                // Why:
                // A property line was found in the file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // properties.account = value;
                // ```
                properties.account = Some(value);
            }
            Some(SECTION_COMPUTE) if key == PROPERTY_REGION => {
                // `Some(value)` moves the owned value into the present variant of the option.
                // Why:
                // A property line was found in the file.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // properties.region = value;
                // ```
                properties.region = Some(value);
            }
            _ => {}
        }
    }
    return properties;
}

//! What:
//!     Reads and checks `duplicate-prose.config.jsonc` at the repository root.
//! Why:
//!     The settings file holds the Git-style path patterns left out of the scan
//!     and the pairs of files that must never be compared with each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // loadSettings(): Settings; validatePairs(settings, trackedPaths)
//! ```

/// Import the gitignore matcher the repository uses for Git-style path patterns.
/// What:
///     `ignore::gitignore` compiles `.gitignore` syntax into a matcher,
///     and `Gitignore`,
///     `GitignoreBuilder` and `Match` are its matcher,
///     builder and result types.
///     Its sibling `globset` reads a richer glob grammar without gitignore's negation and directory rules.
/// Why:
///     Patterns in this file are documented as Git-style patterns,
///     so their meaning comes from the same matcher family the linter uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gitignore, GitignoreBuilder, type Match } from 'ignore';
/// ```
use ignore::{
    Match,
    gitignore::{
        Gitignore,
        GitignoreBuilder,
    },
};
/// Import the JSONC reader that keeps comments and reads into typed values.
/// What:
///     `monochromatic_jsonc_edit::parse_jsonc_as` reads a JSONC text with comments,
///     trailing commas and typed fields into a Rust type through `serde`.
///     Its sibling `serde_json::from_str` rejects comments,
///     which this settings file uses for every reason.
/// Why:
///     The settings file is JSONC so each pattern and pair can carry its reason in a comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsoncAs } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::parse_jsonc_as;
/// Import the derive that reads a Rust struct from JSONC object fields.
/// What:
///     `Deserialize` is the trait behind the derive that maps object keys to struct fields;
///     its sibling `Serialize` does the reverse and is not needed for reading settings.
/// Why:
///     The settings fields have fixed names and unknown keys should be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in via the JSONC reader's object shape checks.
/// ```
use serde::Deserialize;
/// Import the set that keeps tracked paths and seen pairs unique.
/// What:
///     `BTreeSet` is a sorted set of owned or borrowed values;
///     its siblings are `HashSet`,
/// which is unordered,
/// and `Vec`,
/// which keeps duplicates.
/// Why:
///     Tracked path lookup needs no duplicates and deterministic error messages need sorted iteration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set<string>.
/// ```
use std::collections::BTreeSet;
/// Import the file system call that reads the settings text.
/// What:
///     `std::fs` is the standard library's file system module,
///     and `read_to_string` reads one whole UTF-8 text file.
///     Its sibling `read` returns bytes for binary files.
/// Why:
///     The settings file is small UTF-8 JSONC text read once before any passage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed path type for the checkout root.
/// What:
///     `std::path::Path` is a borrowed file system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The settings loader receives the checkout root from the caller instead of assuming the current folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::Path;

/// Import the Markdown path check from the tracked-file module.
/// What:
///     `is_markdown_path` answers whether a repository-relative path names a Markdown file,
///     and `crate::` starts a path at this crate's root.
/// Why:
///     A never-compared pair must name two Markdown files the scan can actually compare later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMarkdownPath } from './tracked_files.ts';
/// ```
use crate::tracked_files::is_markdown_path;

/// What:
///     The settings file's repository-relative name.
///     Its sibling is an absolute path,
///     which would fail when the checkout moves.
/// Why:
///     Every error message names this file,
///     and the program reads it at the checkout root found from any starting folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS_FILE = 'duplicate-prose.config.jsonc';
/// ```
pub(crate) const SETTINGS_FILE: &str = "duplicate-prose.config.jsonc";

/// What:
///     The settings file as written,
///     before its patterns are compiled.
/// Why:
///     `serde` reads these two fields from JSONC and refuses a misspelled key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawSettings = { excludedPatterns: string[]; neverComparedPairs: [string, string][] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawSettings {
    /// Git-style patterns of paths whose Markdown is left out of the scan.
    #[serde(default)]
    excluded_patterns: Vec<String>,
    /// Pairs of tracked Markdown paths that must never be compared with each other.
    #[serde(default)]
    never_compared_pairs: Vec<[String; 2]>,
}

/// What:
///     The compiled excluded-path matcher.
///     Its sibling is the raw pattern list,
///     which would compile a pattern for every file.
/// Why:
///     Compiling once lets every tracked path be tested with one matcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PathPatterns { matches(path: string): boolean }
/// ```
#[derive(Debug)]
pub(crate) struct PathPatterns {
    /// The compiled Git-style matcher over forward-slash repository paths.
    matcher: Gitignore,
}

/// What:
///     Build and query one Git-style pattern list.
/// Why:
///     A directory pattern excludes its children even when a later rule names a child,
///     so each path component is checked from the top down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PathPatterns.new(patterns)
/// ```
impl PathPatterns {
    /// What:
    ///     Compiles pattern strings in authored order into one matcher.
    /// Why:
    ///     An invalid pattern must stop the run and name the settings file before any passage prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(patterns: readonly string[]): PathPatterns // throws on a bad pattern
    /// ```
    pub(crate) fn new(patterns: &[String]) -> Result<PathPatterns, String> {
        // `GitignoreBuilder::new("")` keeps candidate paths exactly as given,
        // because they are already relative to the repository root.
        let mut builder: GitignoreBuilder = GitignoreBuilder::new("");
        // `enumerate` gives each pattern's position for an error that names the entry.
        for (index, pattern) in patterns.iter().enumerate() {
            // `add_line(None, ...)` compiles one gitignore line and reports its syntax error.
            if let Err(error) = builder.add_line(None, pattern.as_str()) {
                return Err(format!(
                    "{SETTINGS_FILE}: excludedPatterns[{index}] ({pattern:?}) cannot be compiled: {error}; fix the pattern and run duplicate-prose again"
                ));
            }
        }
        // `build` finishes the matcher or reports a combined compile error.
        match builder.build() {
            Ok(matcher) => {
                return Ok(PathPatterns {
                    matcher,
                });
            }
            Err(error) => {
                return Err(format!(
                    "{SETTINGS_FILE}: excludedPatterns cannot be compiled: {error}; fix the patterns and run duplicate-prose again"
                ));
            }
        }
    }

    /// What:
    ///     Says whether one repository-relative path is excluded by a pattern.
    /// Why:
    ///     Gitignore rules excluding a parent directory stay in force for every child,
    ///     and negation patterns only re-include a path when no parent is excluded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matches(path: string): boolean {
    ///   let prefix = '';
    ///   for (const part of path.split('/')) { ... }
    /// }
    /// ```
    pub(crate) fn matches(
        &self,
        repo_relative_path: &str,
    ) -> bool {
        // `String::new()` starts an empty prefix built one component at a time.
        let mut prefix: String = String::new();
        // `split('/').peekable()` yields path components while letting us see whether a next one exists.
        let mut components = repo_relative_path.split('/').peekable();
        while let Some(component) = components.next() {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(component);
            // The last component is the file itself; every earlier prefix is a directory.
            let is_file: bool = components.peek().is_none();
            // `matched` returns the last matching rule for this prefix.
            let outcome: Match<&ignore::gitignore::Glob> =
                self.matcher.matched(prefix.as_str(), !is_file);
            if is_file {
                return outcome.is_ignore();
            }
            if outcome.is_ignore() {
                return true;
            }
        }
        return false;
    }
}

/// What:
///     The checked settings the command uses for one run.
///     Its sibling is `RawSettings`,
///     whose pattern strings are not yet compiled and whose pairs are not checked.
/// Why:
///     Later steps need the checked pairs,
///     and the scan needs a matcher that cannot fail halfway through a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Settings { patterns: PathPatterns; neverComparedPairs: [string, string][] }
/// ```
#[derive(Debug)]
pub(crate) struct Settings {
    /// The compiled excluded-path matcher.
    patterns: PathPatterns,
    /// The checked pairs of files that are never compared with each other.
    pub(crate) never_compared_pairs: Vec<[String; 2]>,
}

/// What:
///     Reads,
///     compiles and returns the settings file at the checkout root.
/// Why:
///     Every command starts with one settings check that names the file and what to do on any failure,
///     and the root path lets that check work from any folder inside the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadSettings(root: string): Settings // throws a message naming the file and the fix
/// ```
pub(crate) fn load(root: &Path) -> Result<Settings, String> {
    // `root.join` builds the settings file path at the checkout root instead of the current folder.
    let settings_path = root.join(SETTINGS_FILE);
    // `read_to_string` reads the settings file at that root path.
    let text: String = fs::read_to_string(&settings_path).map_err(|error| {
        return format!(
            "{SETTINGS_FILE}: cannot read the settings file: {error}; create {SETTINGS_FILE} with excludedPatterns and neverComparedPairs at the repository root and check that it is readable, then run duplicate-prose again"
        );
    })?;
    return from_text(text.as_str());
}

/// What:
///     Reads settings from text already in memory.
/// Why:
///     Unit tests give exact JSONC text without creating a fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settingsFromText(text: string): Settings
/// ```
pub(crate) fn from_text(text: &str) -> Result<Settings, String> {
    // `parse_jsonc_as` reads comments and trailing commas and checks unknown field names.
    let raw: RawSettings = parse_jsonc_as(text).map_err(|error| {
        return format!(
            "{SETTINGS_FILE}: cannot read settings: {error}; fix the JSONC syntax, excludedPatterns or neverComparedPairs, then run duplicate-prose again"
        );
    })?;
    let patterns: PathPatterns = PathPatterns::new(raw.excluded_patterns.as_slice())?;
    return Ok(Settings {
        patterns,
        never_compared_pairs: raw.never_compared_pairs,
    });
}

/// What:
///     Lists the tracked Markdown files that one name of a pair stands for:
///     the file itself,
///     or everything below a name that ends in `/`.
/// Why:
///     The translations of a website fill whole folders,
///     and naming every two of their pages would go stale with each new page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markdownFilesUnder(name: string, trackedPaths: ReadonlySet<string>): string[]
/// ```
fn markdown_files_under(
    name: &str,
    tracked_paths: &BTreeSet<&str>,
) -> Vec<String> {
    if !name.ends_with('/') {
        return vec![name.to_string()];
    }
    let mut files: Vec<String> = Vec::new();
    for path in tracked_paths.iter() {
        if path.starts_with(name) && is_markdown_path(path) {
            files.push(path.to_string());
        }
    }
    return files;
}

/// What:
///     Turns the checked pairs of the settings into pairs of single files.
/// Why:
///     The comparison asks for two files whether they belong together,
///     so folders are spelled out once,
///     right after the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pairsOfFiles(pairs: [string, string][], trackedPaths: ReadonlySet<string>): [string, string][]
/// ```
pub(crate) fn pairs_of_files(
    pairs: &[[String; 2]],
    tracked_paths: &BTreeSet<&str>,
) -> Vec<[String; 2]> {
    let mut file_pairs: Vec<[String; 2]> = Vec::new();
    for [first, second] in pairs.iter() {
        let second_files: Vec<String> = markdown_files_under(second, tracked_paths);
        for first_file in markdown_files_under(first, tracked_paths) {
            for second_file in second_files.iter() {
                // One folder can lie inside the other, and a file is no pair with itself.
                if first_file != *second_file {
                    // `.clone()` copies the names, because each file stands in many pairs.
                    file_pairs.push([first_file.clone(), second_file.clone()]);
                }
            }
        }
    }
    return file_pairs;
}

/// What:
///     Checks the never-compared pairs against the files Git tracks.
/// Why:
///     A later comparison skips these pairs,
///     so each pair must name two distinct tracked Markdown files,
///     or folders that hold some,
///     and appear once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validatePairs(settings: Settings, trackedPaths: ReadonlySet<string>): void
/// ```
pub(crate) fn validate_pairs(
    pairs: &[[String; 2]],
    tracked_paths: &BTreeSet<&str>,
) -> Result<(), String> {
    // `BTreeSet::new()` remembers each unordered pair already seen.
    let mut seen_pairs: BTreeSet<(String, String)> = BTreeSet::new();
    // `enumerate` gives the pair's position for the error message.
    for (index, pair) in pairs.iter().enumerate() {
        let [first, second] = pair;
        if first == second {
            return Err(format!(
                "{SETTINGS_FILE}: neverComparedPairs[{index}] names {first:?} twice; name two different tracked Markdown files or remove the pair, then run duplicate-prose again"
            ));
        }
        for path in [first, second] {
            if path.ends_with('/') {
                if markdown_files_under(path, tracked_paths).is_empty() {
                    return Err(format!(
                        "{SETTINGS_FILE}: neverComparedPairs[{index}] names the folder {path:?}, which holds no Markdown file Git tracks; correct the folder or remove the pair, then run duplicate-prose again"
                    ));
                }
                continue;
            }
            if !tracked_paths.contains(path.as_str()) {
                return Err(format!(
                    "{SETTINGS_FILE}: neverComparedPairs[{index}] names {path:?}, which is not a file Git tracks; use its repository-relative path without ./ or remove the pair, then run duplicate-prose again"
                ));
            }
            if !is_markdown_path(path) {
                return Err(format!(
                    "{SETTINGS_FILE}: neverComparedPairs[{index}] names {path:?}, which is not Markdown; name two tracked Markdown files or remove the pair, then run duplicate-prose again"
                ));
            }
        }
        // Sort the two paths so a pair written in either order counts as the same pair.
        let ordered: (String, String) = if first < second {
            (first.clone(), second.clone())
        } else {
            (second.clone(), first.clone())
        };
        if !seen_pairs.insert(ordered) {
            return Err(format!(
                "{SETTINGS_FILE}: neverComparedPairs[{index}] repeats a pair; keep one copy and run duplicate-prose again"
            ));
        }
    }
    return Ok(());
}

/// What:
///     Whether the excluded patterns leave one path out of the scan.
/// Why:
///     The listing asks once per tracked Markdown path,
///     and this keeps the pattern field private to the settings module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExcluded(settings: Settings, path: string): boolean
/// ```
pub(crate) fn is_excluded(
    settings: &Settings,
    repo_relative_path: &str,
) -> bool {
    return settings.patterns.matches(repo_relative_path);
}

/// What:
///     The unit controls of settings reading and pattern matching.
/// Why:
///     They check broken files,
///     bad patterns and pair validation without a Git fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // settings.test.ts
/// ```
#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;

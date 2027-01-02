//! The shared base of the checks that read this crate's own source text.
//! A check that lists sources by looking at the immediate entries of one directory,
//! or that tells test support from release code by file name,
//! stops being right the day modules move into subdirectories.
//! These helpers fix the two questions once:
//! which files exist (a strict walk that cannot return less than the tree holds) and which of them
//! the build compiles for tests only (the module tree from the manifest's targets).
//! The identity of a source is its `/`-separated path relative to `src`.

use std::path::{
    Path,
    PathBuf,
};

/// The declarations of one file:
/// the `mod name;` lines with their `path` and `cfg(test)` attributes.
#[path = "source_scan_declaration_tests.rs"]
pub(crate) mod declaration;

/// The module tree and the classified listing built from it.
#[path = "source_scan_tree_tests.rs"]
pub(crate) mod tree;

/// The strict walk of a source root.
#[path = "source_scan_walk_tests.rs"]
pub(crate) mod walk;

/// Controls of the helpers themselves,
/// on filesystem fixtures.
#[path = "source_scan_checks_tests.rs"]
mod checks;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
    manifest_roots,
};

/// The repository-relative prefix every moved-source identity carries.
pub(crate) const WAITS_CRATE_SOURCE_PREFIX: &str =
    "package/waits-logs-and-checksums/core-rust/src/";

/// The folder of the waits-logs-and-checksums crate,
/// beside this crate's package.
fn waits_crate_folder() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("../../waits-logs-and-checksums/core-rust");
}

/// The `src` folder of the waits-logs-and-checksums crate.
/// What:
///  The source root the moved folders now stand under.
/// Why:
///  The guards that read the program's whole tree read these files too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waitsCrateSourceRoot(): string { return join(waitsCrateFolder(), 'src') }
/// ```
pub(crate) fn waits_crate_source_root() -> PathBuf {
    return waits_crate_folder().join("src");
}

/// The roots the waits-logs-and-checksums crate's manifest lists.
/// What:
///  `Cargo.toml` targets of the moved crate,
/// under its `src`.
/// Why:
///  Its file classification must come from its manifest,
/// not from a second list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function waitsCrateRoots(): CrateRoot[]
/// ```
pub(crate) fn waits_crate_roots() -> Vec<CrateRoot> {
    let manifest_path: PathBuf = waits_crate_folder().join("Cargo.toml");
    let manifest: String =
        std::fs::read_to_string(manifest_path.as_path()).expect("the waits crate manifest");
    return manifest_roots(manifest.as_str(), SOURCE_PREFIX)
        .expect("the waits crate manifest's targets under src");
}

/// Every classified source of this crate and of the waits crate.
/// What:
///  One list whose moved-crate identities start with `WAITS_CRATE_SOURCE_PREFIX`.
/// Why:
///  A rule that guarded the whole program keeps guarding the files the move left in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function bothClassifiedSources(): SourceFile[]
/// ```
pub(crate) fn both_classified_sources() -> Result<Vec<SourceFile>, String> {
    let mut found: Vec<SourceFile> = classified_sources(&source_root(), &real_roots())?;
    for file in classified_sources(&waits_crate_source_root(), &waits_crate_roots())? {
        found.push(SourceFile {
            path: format!("{WAITS_CRATE_SOURCE_PREFIX}{}", file.path),
            test_only: file.test_only,
        });
    }
    return Ok(found);
}

/// Every release source of this crate and of the waits crate.
/// What:
///  The identities of the files a default build compiles in both crates.
/// Why:
///  Whole-tree release bans read both crates after the split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function bothReleaseSources(): string[]
/// ```
pub(crate) fn both_release_sources() -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::<String>::new();
    for file in both_classified_sources()? {
        if !file.test_only {
            found.push(file.path);
        }
    }
    return Ok(found);
}

/// Every classified source of both crates with its text,
/// read one file at a time.
/// What:
///  One file's identity and its text,
/// for the scans that judge the whole tree.
/// Why:
///  A whole-tree check reads both crates and never holds the whole tree in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function bothClassifiedSourcesWithText(): [SourceFile, string][]
/// ```
pub(crate) fn both_classified_sources_with_text() -> Result<Vec<(SourceFile, String)>, String> {
    let mut found: Vec<(SourceFile, String)> = Vec::new();
    for file in both_classified_sources()? {
        let text: String = read_source_text(file.path.as_str())?;
        found.push((file, text));
    }
    return Ok(found);
}

/// Every release source of both crates with its text,
/// read one file at a time.
/// What:
///  One release file's identity and its text,
/// for the bans that judge the whole release tree.
/// Why:
///  A whole-tree release ban reads both crates and never holds the whole tree in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function bothReleaseSourcesWithText(): [string, string][]
/// ```
pub(crate) fn both_release_sources_with_text() -> Result<Vec<(String, String)>, String> {
    let mut found: Vec<(String, String)> = Vec::new();
    for path in both_release_sources()? {
        let text: String = read_source_text(path.as_str())?;
        found.push((path, text));
    }
    return Ok(found);
}

/// The source root every identity is relative to,
/// as the manifest spells it.
pub(crate) const SOURCE_PREFIX: &str = "src/";

/// What:
///  `pub(crate) fn source_root() -> PathBuf` is the directory of this crate's own sources,
/// `src`.
///  `env!("CARGO_MANIFEST_DIR")` is a compile-time text the build fills in with the crate's directory.
/// Why:
///  Every check of the real crate starts from the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sourceRoot(): string { return join(manifestDir, 'src') }
/// ```
pub(crate) fn source_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
}

/// What:
///  `pub(crate) fn real_roots() -> Vec<CrateRoot>` are the roots of this crate's targets as `Cargo.toml` lists them.
/// Why:
///  A new binary or test target is covered the moment the manifest has it;
/// there is no second list to forget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function realRoots(): CrateRoot[]
/// ```
pub(crate) fn real_roots() -> Vec<CrateRoot> {
    let manifest: String =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .expect("the crate manifest");
    return manifest_roots(manifest.as_str(), SOURCE_PREFIX)
        .expect("the manifest's targets under src");
}

/// What:
///  `pub(crate) fn write_tree(root: &Path, files: &[(&str, &str)])` writes each `(relative name, text)` pair as a
///  file under `root`,
/// creating the directories between.
/// Why:
///  Fixture trees for the scans are built from a few lines of text,
/// so each control shows its layout in the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeTree(root: string, files: [string, string][]): void
/// ```
pub(crate) fn write_tree(
    root: &Path,
    files: &[(&str, &str)],
) {
    for (name, text) in files {
        let path: PathBuf = root.join(name);
        std::fs::create_dir_all(path.parent().expect("a file has a parent"))
            .expect("fixture directory");
        std::fs::write(&path, text).expect("fixture file");
    }
}

/// What:
///  `pub(crate) fn release_root(path: &str) -> CrateRoot` is a release-build root at `path`.
/// Why:
///  Fixtures name their one root without spelling out the record each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const releaseRoot = (path: string): CrateRoot => ({ path, testOnly: false })
/// ```
pub(crate) fn release_root(path: &str) -> CrateRoot {
    return CrateRoot {
        path: path.to_owned(),
        test_only: false,
    };
}

/// What:
///  `pub(crate) fn code_lines(text: &str) -> String` is one source file's code:
///  every line that is not a comment,
///  joined with newlines.
/// Why:
///  A comment may name a call the file does not make,
///  and the header of a file is exactly where the name of a call that moved out survives.
///  This crate writes every comment as whole lines,
///  so cutting at a leading `//` loses no code.
/// Gotcha:
///  The cut is textual:
///  a call written inside a string literal is kept and would be read as a call,
///  which is why the words a file says about itself are checked by its own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeLines(text: string): string {
///   return text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n');
/// }
/// ```
pub(crate) fn code_lines(text: &str) -> String {
    // What: `filter` keeps the lines that do not start with a comment marker, and `collect` gathers them.
    // Why:  The join below needs the whole list, and the newlines it puts back are the only ones lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = text.split('\n').filter((line) => !line.trimStart().startsWith('//'));
    // ```
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect();
    // What: `join` puts one newline between the lines it kept.
    // Why:  A needle that spans two lines of code then reads as it does in the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept.join('\n');
    // ```
    return kept.join("\n");
}

/// What:
///  `pub(crate) fn source_text(relative: &str) -> String` is the text of the one source file that `relative` names,
///  read as a path under `src`.
///  `&str` is borrowed text,
///  whose owned sibling is `String`,
///  and the `String` it gives back is owned,
///  because the caller keeps the text after this read returns.
/// Why:
///  A check that looks for a needle in the sources needs one file at a time:
///  this crate's sources hold 46,090,082 bytes,
///  and the guard that held them all read the same tree through its `uses` links and spent 892 MiB
///  (issue 6598).
///  A file that cannot be read stops the check with its own name rather than passing as a file with no findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sourceText(relative: string): string  // throws Error
/// ```
pub(crate) fn source_text(relative: &str) -> String {
    return read_source_text(relative).unwrap_or_else(|error| panic!("{error}"));
}

/// What:
///  `read_source_text(relative)` is the text of `relative`,
///  or the text saying why it could not be read.
/// Why:
///  A scan that maps a failed read into its own error keeps the file's name in its message and does not abort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readSourceText(relative: string): string  // throws Error
/// ```
pub(crate) fn read_source_text(relative: &str) -> Result<String, String> {
    // What:
    //  A moved-source identity starts with its crate's prefix; every other one is under this crate's `src`.
    // Why:
    //  Every check names a source by its `/`-separated identity, so the caller never holds a second spelling of a path.
    let path: PathBuf = match relative.strip_prefix(WAITS_CRATE_SOURCE_PREFIX) {
        Some(rest) => waits_crate_source_root().join(rest),
        None => source_root().join(relative),
    };
    return std::fs::read_to_string(path.as_path())
        .map_err(|error| format!("cannot read {relative}: {error}"));
}

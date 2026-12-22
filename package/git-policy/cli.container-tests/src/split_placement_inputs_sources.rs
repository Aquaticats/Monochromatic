//! What:
//!  The reads every predicate of the crate split's rounds stands on:
//!  the walk of the crate's sources and the small questions asked of one file
//!  or one folder.
//! Why:
//!  A reading never walks the tree twice;
//!  the walk is taken once by
//!  `read_crate_sources`,
//!  and a predicate is handed the text it needs.
//!  The source walk is the existing no-link `source_tree_files` port,
//!  and a file read decodes invalid UTF-8 with the replacement character the way
//!  Node's utf8 reader does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-sources.ts
//! ```

/// Re-export the existing source-tree walk.
/// What:
///  Every regular file below one folder,
/// each visited once and never through a
///  link,
/// sorted by path text.
/// Why:
///  The source-placement port already owns the exact no-link walk that
///  TypeScript `sourceTreeFiles` describes;
/// reusing it keeps both ports from
///  descending `uses/` symlinks twice.
pub use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import the typed read refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the source records and package folder constant.
use crate::split_placement_inputs_reading::{
    CrateSources,
    PACKAGE_FOLDER,
    ReadingContext,
};
/// Import the ordered text map key type through `CrateSources`;
/// `BTreeMap` is used directly when building the map below.
use std::collections::BTreeMap;
/// Import borrowed and owned path types.
/// `Path` is the borrowed view for inputs,
/// and `PathBuf` owns paths kept in
/// the source record and error.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The subfolder of a crate that holds its sources.
/// Why:
///  Every path a round names inside a crate starts with it,
///  and the walk and
///  the lifted-library reading spell it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FOLDER = 'src';
/// ```
pub const SOURCE_FOLDER: &str = "src";

//region The walk of the crate's sources

/// What:
///  Read every file of the program crate's source tree once and hold the Rust
///  sources' text.
/// Why:
///  The walk enters each folder once and never descends a `uses/` link,
///  because a recursive read reaches one file once per chain of links above it.
///  Reading every source together gives the rounds one shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readCrateSources(context): Promise<CrateSources> {
///   const sourceRoot = sourceRootOf(context);
///   const files = await sourceTreeFiles({ root: sourceRoot });
///   const sources = files.filter((file) => file.endsWith('.rs'));
///   const read = await Promise.all(sources.map(async (source) => ({
///     source, text: await readText({ path: source }),
///   })));
///   return { files, sources, texts: new Map(read.map((one) => [one.source, one.text])) };
/// }
/// ```
pub fn read_crate_sources(
    context: &ReadingContext
) -> Result<CrateSources, SplitPlacementInputsError> {
    // The folder holding the program crate's sources.
    let source_root: PathBuf = source_root_of(context);
    // Everything under that folder, links not descended.
    let files: Vec<PathBuf> = match source_tree_files(&source_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(SplitPlacementInputsError::read(&source_root, &error));
        }
    };
    // The Rust sources among the files and their texts.
    let mut sources: Vec<PathBuf> = Vec::new();
    let mut texts: BTreeMap<PathBuf, String> = BTreeMap::new();
    for file in &files {
        let path_text: String = file.to_string_lossy().into_owned();
        if !path_text.ends_with(".rs") {
            continue;
        }
        let text: String = read_text(file)?;
        sources.push(file.clone());
        let _ = texts.insert(file.clone(), text);
    }
    return Ok(CrateSources {
        files,
        sources,
        texts,
    });
}

/// What:
///  The folder the program crate's sources sit in.
/// Why:
///  Every path the command names inside a crate starts with it,
///  so resolving it once keeps callers from spelling the package folder separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceRootOf(context): string {
///   return join(context.root, PACKAGE_FOLDER, SOURCE_FOLDER);
/// }
/// ```
pub fn source_root_of(context: &ReadingContext) -> PathBuf {
    return context.root.join(PACKAGE_FOLDER).join(SOURCE_FOLDER);
}

//endregion The walk of the crate's sources

//region One file or one folder, asked about

/// What:
///  Read one file of the tree as text.
/// Why:
///  A missing or unreadable file is reported with the path and I/O kind so the
///  predicate can name it as its tool failure.
///  Invalid UTF-8 bytes become U+FFFD replacement characters as Node's
///  `readFile(path, 'utf8')` decodes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readText({ path }): Promise<string> {
///   return await readFile(path, 'utf8');
/// }
/// ```
pub fn read_text(path: &Path) -> Result<String, SplitPlacementInputsError> {
    // The file's bytes, refused with its path when the kernel or file system
    // rejects the read.
    let bytes: Vec<u8> = match std::fs::read(path) {
        Ok(found) => found,
        Err(error) => {
            return Err(SplitPlacementInputsError::read(path, &error));
        }
    };
    // The UTF-8 text with replacement characters for invalid bytes.
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return Ok(text);
}

/// What:
///  Whether a regular file stands at the path.
/// Why:
///  A missing path,
///  a parent that is missing and a path this account may not
///  read all answer false:
///  a predicate that asks names a file whose absence is
///  the round's finding,
///  not a failure to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function exists({ path }): Promise<boolean> {
///   const [answered] = await Promise.allSettled([stat(path)]);
///   return answered.status === 'fulfilled' && answered.value.isFile();
/// }
/// ```
pub fn exists(path: &Path) -> bool {
    // `metadata` follows symbolic links like Node's `stat`; any error means
    // the path is not a readable regular file.
    let metadata = match std::fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return false,
    };
    return metadata.is_file();
}

/// What:
///  Whether a folder stands at the path.
/// Why:
///  The decided-row reader treats a missing or non-folder path as an empty
///  set,
///  so this question must answer false rather than fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isDirectory({ path }): Promise<boolean> {
///   const [answered] = await Promise.allSettled([stat(path)]);
///   return answered.status === 'fulfilled' && answered.value.isDirectory();
/// }
/// ```
pub fn is_directory(path: &Path) -> bool {
    // `metadata` follows symbolic links like Node's `stat`.
    let metadata = match std::fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return false,
    };
    return metadata.is_dir();
}

/// What:
///  Whether a library stands:
///  its manifest is a file that declares a package.
/// Why:
///  A `Cargo.toml` that declares no `[package]` is not a library the split
///  lifted,
///  so the reading asks for the substring rather than the name alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function manifestStands({ path }): Promise<boolean> {
///   if (!await exists({ path })) return false;
///   return (await readText({ path })).includes('[package]');
/// }
/// ```
pub fn manifest_stands(path: &Path) -> Result<bool, SplitPlacementInputsError> {
    if !exists(path) {
        return Ok(false);
    }
    // The manifest's text, which a read failure still propagates.
    let text: String = read_text(path)?;
    return Ok(text.contains("[package]"));
}

//endregion One file or one folder, asked about

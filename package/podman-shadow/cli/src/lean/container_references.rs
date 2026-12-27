//! What:
//! The words of the repository's current sources that can name a container image or a volume:
//! every run of file-name-like characters in the build files,
//! scripts and source of the checkout.
//! Why:
//! The owner asked to keep every image "no current image tag of this repository names"
//! and (by the same rule) every volume a current task names.
//! A tag the sources spell out (`localhost/monochromatic/ide:latest`) is current;
//! a tag a script builds from a template (`localhost/git-policy-native-test:${tag}`) names no tag.
//! The scan reads text only,
//! skips dependency and build directories,
//! and stops at its deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collectReferences(root: string, deadline: Deadline): Set<string>
//! ```

/// Files and sets.
use std::{
    collections::HashSet,
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Imports the deadline from another module of this crate.
use monochromatic_old_leftover_removal::deadline::Deadline;

/// Directory names the scan never enters.
const SKIPPED_DIRECTORIES: [&str; 9] = [
    "node_modules",
    "target",
    ".git",
    "dist",
    ".claude",
    ".cache",
    "doc",
    ".pnpm-store",
    "LICENSES",
];

/// File extensions the scan reads.
const READ_EXTENSIONS: [&str; 6] = ["toml", "ts", "rs", "sh", "yml", "yaml"];

/// The largest file the scan reads.
const LARGEST_FILE_BYTES: u64 = 512 * 1024;

/// What:
/// `fn reads(path: &Path) -> bool` says whether a file is one the scan reads:
/// a Containerfile,
/// a BUILD file or a file with a source extension.
/// Why:
/// Documentation and lockfiles name old tags and are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = (path: string): boolean
/// ```
fn reads(path: &Path) -> bool {
    // What: `path.file_name()` is the last part of the path or nothing; `.map(..)` turns it into text and `.unwrap_or_default()`
    // answers empty text for a path with none.
    // Why: the names are compared as text.
    let name: String = path
        .file_name()
        .map(|last| return last.to_string_lossy().to_string())
        .unwrap_or_default();
    if name.starts_with("Containerfile") || name.starts_with("Dockerfile") || name == "BUILD" {
        return true;
    }
    for known in READ_EXTENSIONS {
        if path
            .extension()
            .is_some_and(|extension| return extension == known)
        {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn flush_run(run: &mut String, words: &mut HashSet<String>)` adds a finished run of word characters to the set and clears it.
/// Why:
/// A run that ends at a colon is a template (`repo:${tag}`):
/// it names no tag,
/// so it adds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushRun(run: { text: string }, words: Set<string>): void
/// ```
fn flush_run(
    run: &mut String,
    words: &mut HashSet<String>,
) {
    let templated: bool = run.ends_with(':');
    let trimmed: &str = run.trim_matches(['.', ':', '-', '/']);
    if trimmed.len() > 2 && !templated {
        words.insert(trimmed.to_string());
        for part in trimmed.split(':') {
            if part.len() > 2 {
                words.insert(part.trim_matches(['.', '-', '/']).to_string());
            }
        }
    }
    run.clear();
}

/// What:
/// `pub fn words_of(text: &str, words: &mut HashSet<String>)` adds every run of `[A-Za-z0-9._/:@-]` in the text to the set,
/// and the parts of each run split at colons.
/// Why:
/// `localhost/x:tag` is one word,
/// and `ide-cargo:/cargo` yields `ide-cargo` for volume names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function wordsOf(text: string, words: Set<string>): void
/// ```
pub fn words_of(
    text: &str,
    words: &mut HashSet<String>,
) {
    let mut current: String = String::new();
    for character in text.chars() {
        if character.is_ascii_alphanumeric() || "._/:@-".contains(character) {
            current.push(character);
        } else {
            flush_run(&mut current, words);
        }
    }
    flush_run(&mut current, words);
}

/// What:
/// `fn read_text_of_reference_file(path: &Path) -> Result<Option<String>, String>` reads one source file's text,
/// with `None` meaning the file is no longer there,
/// and bytes that are not UTF-8 replaced rather than refused.
/// Why:
/// One reader says what happens to a file that is not UTF-8,
/// vanished or cannot be read,
/// so the scan and its tests agree;
/// a file that vanished after the listing is no longer there,
/// while anything else unreadable keeps every named image and volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTextOfReferenceFile(path: string): string | undefined {
///   try { return new TextDecoder('utf-8').decode(readFileSync(path)); } catch (e) { if (e.code === 'ENOENT') return undefined; throw e; }
/// }
/// ```
fn read_text_of_reference_file(path: &Path) -> Result<Option<String>, String> {
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    return Ok(Some(text));
}

/// What:
/// `fn open_folder(directory: &Path) -> Result<Option<fs::ReadDir>, String>` opens one folder for its entry
/// list,
/// with `None` meaning the folder is no longer there.
/// Why:
/// One place says what a child folder that cannot be read does to the scan;
/// a folder that vanished after the listing is passed over,
/// while one that cannot be read for another reason keeps every named image and volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFolder(directory: string): Dir | undefined { try { return readdirSync(directory, { withFileTypes: true }); } catch (e) { if (e.code === 'ENOENT') return undefined; throw e; } }
/// ```
fn open_folder(directory: &Path) -> Result<Option<fs::ReadDir>, String> {
    let entries: fs::ReadDir = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", directory.display())),
    };
    return Ok(Some(entries));
}

/// What:
/// `pub fn collect_references(root: &Path, deadline: &Deadline) -> Result<Option<HashSet<String>>, String>`
/// reads the words of every source file under the root.
/// Why:
/// `Ok(None)` means the deadline passed before the whole checkout was read,
/// and `Err` means a part of the checkout could not be read;
/// in both cases nothing may be judged "not named".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectReferences(root: string, deadline: Deadline): Set<string> | undefined | Error
/// ```
pub fn collect_references(
    root: &Path,
    deadline: &Deadline,
) -> Result<Option<HashSet<String>>, String> {
    let mut words: HashSet<String> = HashSet::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        if deadline.passed() {
            return Ok(None);
        }
        // What: the root is opened directly; a child folder uses `open_folder` and may be gone.
        // Why: a vanished checkout must keep every named image and volume, not read as empty.
        let entries = if directory.as_path() == root {
            fs::read_dir(&directory)
                .map_err(|error| return format!("{}: {error}", directory.display()))?
        } else {
            let Some(found) = open_folder(&directory)? else {
                continue;
            };
            found
        };
        for found_entry in entries {
            let entry =
                found_entry.map_err(|error| return format!("{}: {error}", directory.display()))?;
            let path: PathBuf = entry.path();
            let kind = entry
                .file_type()
                .map_err(|error| return format!("{}: {error}", path.display()))?;
            if kind.is_dir() {
                let name: String = entry.file_name().to_string_lossy().to_string();
                if !SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                    stack.push(path);
                }
            } else if kind.is_file() && reads(&path) {
                let metadata = entry
                    .metadata()
                    .map_err(|error| return format!("{}: {error}", path.display()))?;
                if metadata.len() > LARGEST_FILE_BYTES {
                    continue;
                }
                let Some(text) = read_text_of_reference_file(&path)? else {
                    continue;
                };
                words_of(&text, &mut words);
            }
        }
    }
    return Ok(Some(words));
}

/// The tests of reading the words of a checkout's sources.
#[cfg(test)]
#[path = "container_references_tests.rs"]
mod container_references_tests;

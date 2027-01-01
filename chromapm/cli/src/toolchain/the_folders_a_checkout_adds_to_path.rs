//! What:
//! The one list of folders a checkout adds to `PATH`:
//! the file under the checkout,
//! the expansion of the plan's folder patterns into checkout-relative lines,
//! and the atomic write that leaves the file alone when its bytes did not change.
//! `reading_a_list_that_is_there` reads a list that came from somewhere else.
//! Why:
//! The shell hooks of another run read this file line by line without `jq`,
//! a regular expression or a program,
//! and they compare its bytes with the allowed copy this module's sibling keeps in the person's state folder.
//! A list must never hold a folder outside the checkout,
//! a line break or a colon,
//! so one module builds and checks every line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-folders-a-checkout-adds-to-path.ts
//! export const CHECKOUT_LIST_RELATIVE_PATH = '.chromapm/environment.list'
//! export function listFile(scope: Scope): string
//! export function foldersForPlan(scope: Scope, plan: Plan): string[]
//! export function writeListIfChanged(scope: Scope, folders: string[]): ListWrite
//! ```

/// Imports the file-system module the list is read and written through.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`,
/// the one failure type every toolchain command answers with.
use super::error::ToolchainError;
/// Imports `Plan` from `super::plan`,
/// whose `folders` patterns this module expands.
use super::plan::Plan;
/// Imports what this module uses from `super::scope`.
use super::scope::{
    Scope,
    ScopeKind,
};
/// Imports `write_atomically` from `super::util`,
/// the temporary-beside-and-rename write that publishes the list in one step.
use super::util::write_atomically;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// Reads a list that is there already and finds the checkout that holds it.
pub mod reading_a_list_that_is_there;
/// Imports the one rule for what may be a line of the list.
use self::reading_a_list_that_is_there::why_a_folder_cannot_be_listed;

/// What:
/// The folder under the checkout that holds the generated folder list.
/// Why:
/// The list is not a cache file,
/// so it sits under a name of the tool's own rather than `.cache`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT_LIST_DIRECTORY_NAME = '.chromapm'
/// ```
pub const CHECKOUT_LIST_DIRECTORY_NAME: &str = ".chromapm";

/// What:
/// The file name of the generated folder list under `CHECKOUT_LIST_DIRECTORY_NAME`.
/// Why:
/// The hooks and the README name one file,
/// so its spelling stands in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT_LIST_FILE_NAME = 'environment.list'
/// ```
pub const CHECKOUT_LIST_FILE_NAME: &str = "environment.list";

/// What:
/// The list file's path relative to the checkout,
/// the spelling the README and the shell hooks carry.
/// Why:
/// A second spelling in a document or a hook would point at a different file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT_LIST_RELATIVE_PATH = '.chromapm/environment.list'
/// ```
pub const CHECKOUT_LIST_RELATIVE_PATH: &str = ".chromapm/environment.list";

/// What:
/// The name of chromapm's own folder for a checkout's commands,
/// relative to the checkout.
/// Why:
/// The list carries this folder without the plan ever naming it,
/// and the same spelling is the exposure folder `bin --json` reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_COMMAND_FOLDER_RELATIVE = '.cache/chromapm-bin'
/// ```
pub const OWN_COMMAND_FOLDER_RELATIVE: &str = ".cache/chromapm-bin";

/// What:
/// What one write of the list did:
/// the file's path,
/// the exact bytes the list holds,
/// and whether the bytes were new.
/// Why:
/// `install` copies the list bytes to the checkout's allowed copy and reports whether it wrote the file or found it already equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListWrite = { file: string; bytes: Uint8Array; changed: boolean }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListWrite {
    /// The list file's path under the checkout.
    pub file: PathBuf,
    /// The exact bytes written to the list.
    pub bytes: Vec<u8>,
    /// Whether this call replaced the file's bytes.
    pub changed: bool,
}

/// What:
/// Answers the list file's path for a checkout scope.
/// Why:
/// Every reader and writer builds the path from the scope,
/// never from the process's working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listFile(scope: Scope): string {
///   return join(scope.root, CHECKOUT_LIST_DIRECTORY_NAME, CHECKOUT_LIST_FILE_NAME)
/// }
/// ```
pub fn list_file(scope: &Scope) -> PathBuf {
    return scope
        .root
        .join(CHECKOUT_LIST_DIRECTORY_NAME)
        .join(CHECKOUT_LIST_FILE_NAME);
}

/// What:
/// Checks one expanded folder string before it can become a line of the list.
/// Why:
/// A folder name on disk may hold a colon,
/// a line break or a segment that climbs out of the checkout,
/// and none of those may reach the file a shell reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseBadExpandedFolder(folder: string): void {
///   if (folder.includes(':') || folder.includes('\n') || folder.includes('\r')) throw new Error(...)
///   for (const segment of folder.split('/')) if (!segment || segment === '.' || segment === '..') throw new Error(...)
/// }
/// ```
fn check_expanded_folder(
    folder: &str,
    scope: &Scope,
) -> Result<(), ToolchainError> {
    if let Some(reason_text) = why_a_folder_cannot_be_listed(folder) {
        return Err(ToolchainError::failure(format!(
            "the folders list of {} cannot hold the folder {folder:?}, which {reason_text}",
            shown_in_a_sentence(&scope.root)
        )));
    }
    return Ok(());
}

/// What:
/// Expands one plan folder pattern into the existing folders it names,
/// relative to the checkout.
/// Why:
/// A whole segment `*` stands for the existing directories at that position,
/// sorted by name so the list is stable,
/// and every candidate is resolved through the file system to refuse one that points outside the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandFolderPattern(scope: Scope, rootCanonical: string, pattern: string): string[] {
///   let candidates = [{ absolute: scope.root, relative: [] as string[] }]
///   for (const segment of pattern.split('/')) { ... }
///   const answer: string[] = []
///   for (const candidate of candidates) {
///     if (!isDirectory(candidate.absolute)) continue
///     const canonical = realpathSync(candidate.absolute)
///     if (!canonical.startsWith(rootCanonical + '/')) throw new Error(...)
///     const relative = candidate.relative.join('/')
///     checkExpandedFolder(relative)
///     answer.push(relative)
///   }
///   return answer
/// }
/// ```
fn expand_folder_pattern(
    scope: &Scope,
    root_canonical: &Path,
    pattern: &str,
) -> Result<Vec<String>, ToolchainError> {
    // What: each candidate is one absolute path reached so far and the checkout-relative segments that spell it.
    // Why: the relative spelling is what goes into the list, and the absolute path is what the star lists and canonicalizes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type Candidate = { absolute: string; relative: string[] }
    // ```
    let mut candidates: Vec<(PathBuf, Vec<String>)> = vec![(scope.root.clone(), Vec::new())];
    for segment in pattern.split('/') {
        let mut next: Vec<(PathBuf, Vec<String>)> = Vec::new();
        if segment == "*" {
            for (absolute, relative) in candidates {
                let entries = match fs::read_dir(&absolute) {
                    Ok(entries) => entries,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(error) => {
                        return Err(ToolchainError::failure(format!(
                            "cannot list {} to expand {pattern:?}: {error}",
                            shown_in_a_sentence(&absolute)
                        )));
                    }
                };
                let mut names: Vec<String> = Vec::new();
                for entry_result in entries {
                    let entry = match entry_result {
                        Ok(entry) => entry,
                        Err(error) => {
                            return Err(ToolchainError::failure(format!(
                                "cannot read an entry of {} to expand {pattern:?}: {error}",
                                shown_in_a_sentence(&absolute)
                            )));
                        }
                    };
                    let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                        return Err(ToolchainError::failure(format!(
                            "a name under {} is not valid text, so {pattern:?} cannot be written in the folders list",
                            shown_in_a_sentence(&absolute)
                        )));
                    };
                    if !entry.path().is_dir() {
                        continue;
                    }
                    names.push(name);
                }
                names.sort();
                for name in names {
                    let mut child_relative: Vec<String> = relative.clone();
                    child_relative.push(name.clone());
                    next.push((absolute.join(name), child_relative));
                }
            }
        } else {
            for (absolute, relative) in candidates {
                let mut child_relative: Vec<String> = relative;
                child_relative.push(segment.to_string());
                next.push((absolute.join(segment), child_relative));
            }
        }
        candidates = next;
    }
    let mut folders: Vec<String> = Vec::new();
    for (absolute, relative) in candidates {
        let metadata = match fs::metadata(&absolute) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot read {} named by {pattern:?}: {error}",
                    shown_in_a_sentence(&absolute)
                )));
            }
        };
        if !metadata.is_dir() {
            continue;
        }
        let folder: String = relative.join("/");
        check_expanded_folder(&folder, scope)?;
        let canonical = match fs::canonicalize(&absolute) {
            Ok(canonical) => canonical,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot resolve {} named by {pattern:?}: {error}",
                    shown_in_a_sentence(&absolute)
                )));
            }
        };
        let inside: bool = canonical.starts_with(root_canonical);
        if !inside {
            return Err(ToolchainError::failure(format!(
                "the folder {folder:?} named by {pattern:?} resolves to {}, which is outside the checkout {}",
                shown_in_a_sentence(&canonical),
                shown_in_a_sentence(&scope.root)
            )));
        }
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    return Ok(folders);
}

/// What:
/// Builds the ordered list of checkout-relative folders for one plan:
/// chromapm's own command folder when the plan declares a tool,
/// then each plan pattern expanded in written order.
/// A plan that names chromapm's folder itself says where it stands.
/// Why:
/// The list puts the checkout's own installed commands first,
/// keeps the plan's order,
/// and holds no duplicate,
/// and a project with no tools may have only the plan's folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function foldersForPlan(scope: Scope, plan: Plan): string[] {
///   const folders: string[] = []
///   const placedByThePlan = plan.folders.includes(OWN_COMMAND_FOLDER_RELATIVE)
///   if (plan.tools.length > 0 && !placedByThePlan) folders.push(OWN_COMMAND_FOLDER_RELATIVE)
///   if (scope.kind !== 'repo') return folders
///   const rootCanonical = realpathSync(scope.root)
///   for (const pattern of plan.folders) for (const folder of expandFolderPattern(scope, rootCanonical, pattern)) if (!folders.includes(folder)) folders.push(folder)
///   return folders
/// }
/// ```
pub fn folders_for_plan(
    scope: &Scope,
    plan: &Plan,
) -> Result<Vec<String>, ToolchainError> {
    if scope.kind != ScopeKind::Repo {
        return Err(ToolchainError::failure(
            "a machine-global plan has no checkout, so it has no folder list to write",
        ));
    }
    let mut folders: Vec<String> = Vec::new();
    // What: whether the plan writes chromapm's own folder among its folders.
    // Why: a checkout with commands that must win over the locked programs,
    //  such as a guard in front of one of them,
    //  names the folder at the place where it belongs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const placedByThePlan = plan.folders.includes(OWN_COMMAND_FOLDER_RELATIVE)
    // ```
    let placed_by_the_plan: bool = plan
        .folders
        .iter()
        .any(|folder| return folder == OWN_COMMAND_FOLDER_RELATIVE);
    if !plan.tools.is_empty() && !placed_by_the_plan {
        folders.push(OWN_COMMAND_FOLDER_RELATIVE.to_string());
    }
    let root_canonical: PathBuf = match fs::canonicalize(&scope.root) {
        Ok(path) => path,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot resolve the checkout {}: {error}",
                shown_in_a_sentence(&scope.root)
            )));
        }
    };
    for pattern in &plan.folders {
        // What: chromapm's own folder is listed also while it is not there yet.
        // Why: the first install makes it,
        //  and a list without it would have to be allowed again after the second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pattern === OWN_COMMAND_FOLDER_RELATIVE) { if (!folders.includes(pattern)) folders.push(pattern); continue }
        // ```
        if pattern == OWN_COMMAND_FOLDER_RELATIVE {
            if !folders.contains(pattern) {
                folders.push(pattern.clone());
            }
            continue;
        }
        for folder in expand_folder_pattern(scope, &root_canonical, pattern)? {
            if !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }
    return Ok(folders);
}

/// What:
/// The exact text of a folder list:
/// one folder to a line,
/// each ending in a line break,
/// and no line at all for an empty list.
/// Why:
/// A shell can read the file line by line without a parser,
/// and the ending line break keeps the last folder on its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function renderFolderList(folders: string[]): string {
///   return folders.map((folder) => `${folder}\n`).join('')
/// }
/// ```
pub fn render_folder_list(folders: &[String]) -> String {
    let mut text: String = String::new();
    for folder in folders {
        text.push_str(folder);
        text.push('\n');
    }
    return text;
}

/// What:
/// Writes the list when its bytes differ from the file that is there,
/// and leaves the file alone when they are equal.
/// Why:
/// The rule says the list is written in one step and only when it changes,
/// so an unchanged install keeps the inode and the timestamp a shell or a watcher may be reading,
/// and a changed list appears whole through `write_atomically`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeListIfChanged(scope: Scope, folders: string[]): ListWrite {
///   const file = listFile(scope)
///   const text = renderFolderList(folders)
///   const bytes = Buffer.from(text)
///   try { if (readFileSync(file).equals(bytes)) return { file, bytes, changed: false } }
///   catch (error) { if (error.code !== 'ENOENT') throw error }
///   mkdirSync(dirname(file), { recursive: true })
///   writeAtomically(file, bytes)
///   return { file, bytes, changed: true }
/// }
/// ```
pub fn write_list_if_changed(
    scope: &Scope,
    folders: &[String],
) -> Result<ListWrite, ToolchainError> {
    let file: PathBuf = list_file(scope);
    let text: String = render_folder_list(folders);
    let bytes: &[u8] = text.as_bytes();
    match fs::read(&file) {
        Ok(existing) if existing.as_slice() == bytes => {
            return Ok(ListWrite {
                file,
                bytes: bytes.to_vec(),
                changed: false,
            });
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the folders list {}: {error}",
                shown_in_a_sentence(&file)
            )));
        }
    }
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot make the folder {} for the folders list: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    write_atomically(&file, bytes)?;
    return Ok(ListWrite {
        file,
        bytes: bytes.to_vec(),
        changed: true,
    });
}

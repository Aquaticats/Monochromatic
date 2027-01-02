//! What:
//!  The reading and publishing half of the functions index of main:
//!  which tracked paths count,
//!  the main commit and the changed records,
//!  the scanner pass over the blobs,
//!  and the one-rename publish.
//! Why:
//!  The update itself decides whether to build or bring forward,
//!  and this file holds the steps it calls so both stay within the package's line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const files = readFunctionsFiles(store, records);
//! ```

/// The closed failure causes that tell an oversized blob from a real read failure.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateFailure;
/// The candidate modes and the validated Git object name.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    ObjectId,
    parse_object_id,
};
/// One incoming candidate and its listing.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::one_candidate_version::Candidate;
/// The store that lists a commit's trees and reads many blobs through one Git process.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::owner_of_candidate_versions::CandidateStore;
/// The raw diff records and their parser.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::{
    CandidateChange,
    CandidateRecord,
    parse_raw_records,
};
/// One file of a commit's tree.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::TreeRecord;
/// The Git step runner the service's other Git children use.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// The line-ending trimmer for one line of Git's output.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::strip_git_line;
/// The two limits the commit check and this index share.
use crate::the_background_commit_helper::after_commit_work_of_the_service::what_counts_as_a_copied_function::{
    FEWEST_CODE_LINES,
    LEFT_OUT_FOLDER,
};
/// The test-only fault point reached before the index file is published.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach;
/// The scanner and index operations the copied-functions crate publishes.
use monochromatic_copied_functions::{
    Function,
    IndexedFile,
    Language,
    build_index,
    functions_in,
};
/// The private folder maker for the data folder under the common Git directory.
use monochromatic_waits_logs_and_checksums::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// The one-rename publisher that leaves the old index or the new one.
use monochromatic_waits_logs_and_checksums::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
/// The Git context,
/// request and output the real runner takes.
use monochromatic_waits_logs_and_checksums::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// Owned operating-system text for the `-C` option's value.
use std::ffi::OsString;
/// Borrowed and owned filesystem paths.
use std::path::Path;
/// The shared byte list the object reader hands back.
use std::rc::Rc;

/// What:
///  Whether one byte is the slash that separates path parts.
/// Why:
///  The path-part split takes one named predicate rather than a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlashByte = (byte) => byte === 0x2f;
/// ```
fn is_slash_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  Whether a path has a path part named `LEFT_OUT_FOLDER` and so lies under a `doc/` folder.
/// Why:
///  Measuring programs under any `doc/` folder are left out of the copy check,
///  both the repository's own `doc/` and a package's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesUnderLeftOutFolder = (path) => path.split('/').includes(LEFT_OUT_FOLDER.slice(0, -1));
/// ```
pub(super) fn lies_under_left_out_folder(path: &[u8]) -> bool {
    let folder: &str = LEFT_OUT_FOLDER.trim_end_matches('/');
    for part in path.split(is_slash_byte) {
        if part == folder.as_bytes() {
            return true;
        }
    }
    return false;
}

/// What:
///  The language of a tracked path this index holds,
///  or nothing for another file or one under a left-out `doc/` folder.
/// Why:
///  The commit check scans Rust and TypeScript files and no others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const languageOfIndexedPath = (path) => { if (liesUnderLeftOutFolder(path)) return undefined; if (path.endsWith('.rs')) return 'rust'; if (path.endsWith('.ts')) return 'typescript'; return undefined; };
/// ```
pub(super) fn language_of_indexed_path(path: &[u8]) -> Option<Language> {
    if lies_under_left_out_folder(path) {
        return None;
    }
    if path.ends_with(b".rs") {
        return Some(Language::Rust);
    }
    if path.ends_with(b".ts") {
        return Some(Language::TypeScript);
    }
    return None;
}

/// What:
///  Whether a mode names an ordinary file whose blob is source text;
///  a symbolic link or a submodule commit is not read.
/// Why:
///  A link's blob is its target text,
///  not source code,
///  and a submodule has no blob in this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOrdinaryFile = (mode) => mode === 'regular' || mode === 'executable';
/// ```
fn is_ordinary_file(mode: CandidateMode) -> bool {
    return matches!(mode, CandidateMode::Regular | CandidateMode::Executable);
}

/// What:
///  A copy of `context` whose Git children run in `repository`,
///  selected with `-C repository`.
/// Why:
///  The service's own context has no global prefix,
///  and the candidate store and object reader take only arguments before the subcommand,
///  so the repository is named there once for every Git process of the update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootedAt = (context, repository) => ({ ...context, globalPrefix: ['-C', repository] });
/// ```
pub(super) fn rooted_at(
    context: &GitContext,
    repository: &Path,
) -> GitContext {
    let mut rooted: GitContext = context.clone();
    rooted.global_prefix = vec![OsString::from("-C"), repository.as_os_str().to_os_string()];
    return rooted;
}

/// What:
///  The commit `refs/heads/main` names in this clone,
///  or nothing when that branch has no commit yet.
/// Why:
///  The index describes the commit `main` stands at,
///  and an unborn `main` has nothing to index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mainCommit = (context, repository) => { const out = git(context, repository, ['rev-parse', '--verify', '--quiet', 'refs/heads/main^{commit}']); return out.code === 0 ? parseObjectId(out.stdout.trim()) : undefined; };
/// ```
pub(super) fn main_commit(
    context: &GitContext,
    repository: &Path,
) -> Result<Option<ObjectId>, String> {
    let request: GitRequest = GitRequest::new(
        repository,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "refs/heads/main^{commit}",
        ],
    );
    let output: GitOutput = match run_git(context, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!("git rev-parse of main could not start: {error}"));
        }
    };
    if !output.succeeded() {
        return Ok(None);
    }
    let Some(commit) = parse_object_id(strip_git_line(output.stdout.as_slice())) else {
        return Err(String::from(
            "git rev-parse of main printed no complete object name",
        ));
    };
    return Ok(Some(commit));
}

/// What:
///  Whether Git has `commit` as a commit object.
/// Why:
///  An index whose commit Git no longer has cannot be brought forward over a diff,
///  so the update builds it anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commitIsKnown = (context, repository, commit) => git(context, repository, ['rev-parse', '--verify', '--quiet', `${commit}^{commit}`]).code === 0;
/// ```
pub(super) fn commit_is_known(
    context: &GitContext,
    repository: &Path,
    commit: &ObjectId,
) -> Result<bool, String> {
    let spec: String = format!("{}^{{commit}}", commit.as_str());
    let request: GitRequest = GitRequest::new(
        repository,
        &["rev-parse", "--verify", "--quiet", spec.as_str()],
    );
    let output: GitOutput = match run_git(context, &request) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "git rev-parse of the indexed commit could not start: {error}"
            ));
        }
    };
    if !output.succeeded() {
        return Ok(false);
    }
    return Ok(parse_object_id(strip_git_line(output.stdout.as_slice())).is_some());
}

/// What:
///  The changed paths between `old` and `new`,
///  with deletions and additions listed separately rather than as renames.
/// Why:
///  A renamed file is one deleted path and one added path,
///  so both the old path leaves the index and the new path enters it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changedRecords = (store, old, new) => parseRawRecords(store.runListing('diff-tree', ['diff-tree', '-r', '--raw', '-z', '--no-renames', '--no-abbrev', old, new]));
/// ```
pub(super) fn changed_records(
    store: &mut CandidateStore,
    old: &ObjectId,
    new: &ObjectId,
) -> Result<Vec<CandidateRecord>, String> {
    let command: [OsString; 8] = [
        OsString::from("diff-tree"),
        OsString::from("-r"),
        OsString::from("--raw"),
        OsString::from("-z"),
        OsString::from("--no-renames"),
        OsString::from("--no-abbrev"),
        OsString::from(old.as_str()),
        OsString::from(new.as_str()),
    ];
    let output: Vec<u8> = match store.run_listing("diff-tree", command.as_slice()) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!("git diff-tree failed: {error}"));
        }
    };
    return match parse_raw_records(output.as_slice()) {
        Ok(records) => Ok(records),
        Err(error) => Err(format!(
            "git diff-tree printed an unreadable listing: {error}"
        )),
    };
}

/// What:
///  Scans the files of `records` into index inputs,
///  reading each blob once through one object reader,
///  and skips any blob larger than the program's content ceiling.
/// Why:
///  One pass turns changed or whole-tree paths into the crate's `IndexedFile` records,
///  while a file larger than the ceiling this program reads anywhere else leaves no places behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readFunctions = (store, records) => { const version = store.derivedVersion(readable); store.readAhead(version.candidates); return version.candidates.map(candidate => { try { const bytes = store.bytes(candidate); return { path: candidate.path, functions: functionsIn(bytes, language, FEWEST_CODE_LINES) }; } catch (tooLarge) { return { path: candidate.path, functions: [] }; } }); };
/// ```
pub(super) fn read_functions_files(
    store: &mut CandidateStore,
    records: Vec<CandidateRecord>,
) -> Result<(Vec<IndexedFile>, usize, u64), String> {
    let mut readable: Vec<CandidateRecord> = Vec::new();
    let mut files: Vec<IndexedFile> = Vec::new();
    for record in records {
        if language_of_indexed_path(record.path.as_slice()).is_none() {
            continue;
        }
        if record.change == CandidateChange::Deleted {
            continue;
        }
        if is_ordinary_file(record.mode) && record.object.is_some() {
            readable.push(record);
            continue;
        }
        files.push(IndexedFile {
            path: record.path,
            functions: Vec::new(),
        });
    }
    let version = store.derived_version(readable);
    let borrowed: Vec<&Candidate> = version.candidates().iter().collect();
    store.read_ahead(borrowed.as_slice());
    let mut files_read: usize = 0;
    let mut source_bytes_read: u64 = 0;
    for candidate in version.candidates() {
        let Some(language) = language_of_indexed_path(candidate.path.as_slice()) else {
            continue;
        };
        let bytes: Rc<[u8]> = match store.bytes(candidate) {
            Ok(bytes) => {
                files_read += 1;
                source_bytes_read = source_bytes_read.saturating_add(bytes.len() as u64);
                bytes
            }
            Err(error) if error.failure == CandidateFailure::ObjectTooLarge => {
                files.push(IndexedFile {
                    path: candidate.path.clone(),
                    functions: Vec::new(),
                });
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "a source blob of {} could not be read: {}",
                    String::from_utf8_lossy(candidate.path.as_slice()).trim(),
                    error.message
                ));
            }
        };
        let functions: Vec<Function> = functions_in(bytes.as_ref(), language, FEWEST_CODE_LINES);
        files.push(IndexedFile {
            path: candidate.path.clone(),
            functions,
        });
    }
    return Ok((files, files_read, source_bytes_read));
}

/// What:
///  Builds the index bytes from the whole tree of `main`.
/// Why:
///  A missing,
///  damaged or unreadable index,
///  or one naming a commit Git does not know,
///  is replaced by a complete index of every source file of `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildFresh = (store, commit) => { const tree = store.commitTreeRecords(commit); const records = tree.filter(isSource).map(addedRecord); const [files, read, bytes] = readFunctions(store, records); return [buildIndex(files, commit), files.length, read, bytes]; };
/// ```
pub(super) fn build_fresh(
    store: &mut CandidateStore,
    commit: &ObjectId,
) -> Result<(Vec<u8>, usize, usize, u64), String> {
    let tree: Vec<TreeRecord> = match store.commit_tree_records(commit) {
        Ok(tree) => tree,
        Err(error) => {
            return Err(format!("git ls-tree of main failed: {}", error.message));
        }
    };
    let mut records: Vec<CandidateRecord> = Vec::new();
    for record in tree {
        if language_of_indexed_path(record.path.as_slice()).is_none()
            || !is_ordinary_file(record.mode)
        {
            continue;
        }
        records.push(CandidateRecord {
            path: record.path,
            mode: record.mode,
            change: CandidateChange::Added,
            object: Some(record.object),
        });
    }
    let (files, files_read, source_bytes_read) = read_functions_files(store, records)?;
    let count: usize = files.len();
    let bytes: Vec<u8> = build_index(files.as_slice(), commit.as_str().as_bytes());
    return Ok((bytes, count, files_read, source_bytes_read));
}

/// What:
///  Writes the index bytes at `path`,
///  creating its folder and naming a fault point before the atomic write.
/// Why:
///  A kill at the fault point leaves the old index or none and never half a new one,
///  because the bytes are staged beside the name and published by one rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishIndex = (path, bytes) => { mkdirPrivate(dirname(path), { recursive: true }); reach('functions-index-built'); replacePrivateFile(path, bytes); };
/// ```
pub(super) fn publish_index_file(
    path: &Path,
    bytes: &[u8],
) -> Result<(), String> {
    if let Some(directory) = path.parent()
        && let Err(error) = create_private_directory_all(directory)
    {
        return Err(format!(
            "the functions index folder {} could not be made ({error})",
            directory.display()
        ));
    }
    // A control arms the fault variable to kill the service here, before the old index is replaced.
    reach("functions-index-built");
    return match replace_private_file(path, bytes) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the functions index {} could not be written ({error})",
            path.display()
        )),
    };
}

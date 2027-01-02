//! What:
//!  The note lines a commit earns for bringing functions whose bodies stand word for word elsewhere:
//!  which files count,
//!  which functions are new against their parent version,
//!  the two optional index files,
//!  and verifying each hit in the committer's own tree.
//! Why:
//!  The decision says the note never stops a commit,
//!  names at most ten copies with a count of the rest,
//!  and costs a one-file commit no extra Git process when the changed bytes are already known.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notes = copiedFunctionNotes(content, lifecycle, facts, root, changedPaths, mainIndex, worktreeIndex);
//! ```

/// What:
///  The changed files of one commit,
///  the index reader,
///  and the committer's tree.
/// Why:
///  This file joins the input filter,
///  the index query and the verification of each hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copiedFunctionIndexPaths, copiesInIndex } from './index.ts';
/// import { copySentence, languageOfPath, verifiedFunctionAt } from './verification.ts';
/// ```
use super::copied_function_index_file::copies_in_index;
/// What:
///  The verification of one indexed place in the committer's tree and the sentence wording.
/// Why:
///  Both the tree check and the wording stay in one file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copySentence, languageOfPath, verifiedFunctionAt } from './copied_function_verification.ts';
/// ```
use super::copied_function_verification::{
    copy_sentence,
    language_of_path,
    verified_function_at,
};
/// What:
///  The candidate state,
///  its lifecycle request and the facts provider.
/// Why:
///  The changed files' commit bytes and parent objects come from the already prepared candidates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentState, LifecycleContent } from './content.ts';
/// import type { RepositoryFacts } from './facts.ts';
/// ```
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    LifecycleContent,
};
/// What:
///  The change kind that says whether a file has a parent version to subtract.
/// Why:
///  An added path has no parent functions,
///  while a modified one does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateChange } from './candidate.ts';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_diff_records::CandidateChange;
/// What:
///  The scanner's records and the index builders.
/// Why:
///  The commit's new functions become the incoming index files,
///  and the crate's `find_copies` compares them with each other too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildIndex, functionsIn, openIndex, type FunctionCopy, type IndexedFile, type Function as FunctionRecord } from 'monochromatic-copied-functions';
/// ```
use monochromatic_copied_functions::{
    Function,
    FunctionCopy,
    IndexedFile,
    build_index,
    functions_in,
    open_index,
};
/// What:
///  The service log's warning writer.
/// Why:
///  An unreadable index writes why it was skipped to the log while naming no copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './service-log.ts';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// What:
///  Ordered maps and sets.
///  `BTreeMap` and `BTreeSet` keep keys sorted (their sibling `HashMap` and `HashSet` are unordered).
/// Why:
///  Deduping copies and sorting the note lines gives the same answer in every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap, BTreeSet } from './sorted-collections.ts';
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
    HashSet,
};
/// What:
///  The shared immutable byte list and the filesystem path types.
/// Why:
///  Candidate bytes are shared with the verification step without copying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rc } from './shared-handle.ts';
/// import { Path, PathBuf } from './path.ts';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The shared handle to one heap value,
///  counted so it lives while any holder remains.
/// Why:
///  The changed file's bytes are used by the scan and later by the hit check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Every object reference in TS already behaves like this.
/// ```
use std::rc::Rc;

/// What:
///  The warning event code the commit note reports under.
/// Why:
///  A reader of the JSONL events can tell this warning from another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COPIED_FUNCTION_WARNING_CODE = 'commit/copied-functions';
/// ```
pub(crate) const COPIED_FUNCTION_WARNING_CODE: &str = "commit/copied-functions";

/// What:
///  The fewest code lines a function needs to count,
///  as the decision sets it.
/// Why:
///  Short helpers are not the copies the note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEWEST_CODE_LINES = 5;
/// ```
const FEWEST_CODE_LINES: usize = 5;

/// What:
///  The most copy sentences one commit prints before counting the rest.
/// Why:
///  The decision limits the note to ten lines then one line with the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AT_MOST_COPY_LINES = 10;
/// ```
const AT_MOST_COPY_LINES: usize = 10;

/// What:
///  The two index paths the note reads:
///  the shared index of `main` under the common Git directory,
///  and the worktree's short list under its own Git directory.
/// Why:
///  The caller hands these two paths to the check,
///  and the service half later replaces this one place with the paths it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiedFunctionIndexPaths = (commonDir: Path, gitDir: Path): [PathBuf, PathBuf] => [join(commonDir, 'monochromatic-copied-functions/main.index'), join(gitDir, 'monochromatic-copied-functions/worktree.index')];
/// ```
pub(crate) fn copied_function_index_paths(
    common_dir: &Path,
    git_dir: &Path,
) -> (PathBuf, PathBuf) {
    let main_folder: PathBuf = common_dir.join("monochromatic-copied-functions");
    let worktree_folder: PathBuf = git_dir.join("monochromatic-copied-functions");
    return (
        main_folder.join("main.index"),
        worktree_folder.join("worktree.index"),
    );
}

/// What:
///  Whether a path lies below a folder named `doc` in any of its directory segments.
///  `&[u8]` borrows the raw Git path bytes.
/// Why:
///  Measuring programs under `doc/` are copied on purpose and the decision leaves them out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const belowDoc = (path: Uint8Array) => path.toString().split('/').slice(0, -1).includes('doc');
/// ```
fn below_doc(path: &[u8]) -> bool {
    let mut segment_start: usize = 0;
    for (position, byte) in path.iter().enumerate() {
        if *byte != b'/' {
            continue;
        }
        if &path[segment_start..position] == b"doc" {
            return true;
        }
        segment_start = position + 1;
    }
    return false;
}

/// What:
///  One copy pair:
///  the incoming function's path,
///  line and checksum,
///  and one other place's path,
///  line and checksum.
/// Why:
///  The set dedups a pair reported by both index files or by one index and the batch comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyPair = { incomingPath: Uint8Array; incomingLine: number; incomingChecksum: bigint; otherPath: Uint8Array; otherLine: number; otherChecksum: bigint };
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct CopyPair {
    /// The incoming file's path bytes.
    incoming_path: Vec<u8>,
    /// The incoming function's first line.
    incoming_line: usize,
    /// The incoming function's body checksum.
    incoming_checksum: u64,
    /// The other place's path bytes.
    other_path: Vec<u8>,
    /// The other place's indexed first line.
    other_line: usize,
    /// The other place's body checksum.
    other_checksum: u64,
}

/// What:
///  Adds every copy of one index query into the pair set and the incoming-name table.
/// Why:
///  Both index files and the empty batch comparison feed the same deduplicated answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectCopies(copies: FunctionCopy[], pairs: Set<CopyPair>, names: Map<string, string>): void
/// ```
fn collect_copies(
    copies: Vec<FunctionCopy>,
    pairs: &mut BTreeSet<CopyPair>,
    names: &mut BTreeMap<(Vec<u8>, usize, u64), String>,
) {
    for copy in copies {
        let key = (
            copy.path.clone(),
            copy.function.first_line,
            copy.function.body_checksum,
        );
        names.entry(key).or_insert(copy.function.name.clone());
        for place in copy.other_places {
            pairs.insert(CopyPair {
                incoming_path: copy.path.clone(),
                incoming_line: copy.function.first_line,
                incoming_checksum: copy.function.body_checksum,
                other_path: place.path,
                other_line: place.first_line,
                other_checksum: place.body_checksum,
            });
        }
    }
}

/// What:
///  The note lines one commit earns,
///  in a stable order.
///  `Vec<String>` is the owned list of lines a caller turns into warning events.
/// Why:
///  The check never stops a commit:
///  an unreadable index or a failed candidate preparation is written to the log and answers no line,
///  and a hit is named only after its place is verified in the committer's own tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copiedFunctionNotes(content, lifecycle, facts, root, changedPaths, mainIndex, worktreeIndex): string[]
/// ```
pub(crate) fn copied_function_notes<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
    root: &Path,
    changed_paths: &[Vec<u8>],
    main_index: &Path,
    worktree_index: &Path,
) -> Vec<String> {
    let version = match content.version(lifecycle, facts) {
        Ok(Some(found)) => found,
        Ok(None) => return Vec::new(),
        Err(_outcome) => {
            warn(
                "copied functions: the changed files' contents could not be prepared; no copies are named",
            );
            return Vec::new();
        }
    };
    let changed_set: BTreeSet<Vec<u8>> = changed_paths.iter().cloned().collect();
    let mut incoming_files: Vec<IndexedFile> = Vec::new();
    let mut new_bytes: BTreeMap<Vec<u8>, Rc<[u8]>> = BTreeMap::new();
    for candidate in version.candidates() {
        if candidate.change == CandidateChange::Deleted
            || below_doc(candidate.path.as_slice())
            || language_of_path(candidate.path.as_slice()).is_none()
        {
            continue;
        }
        let language = match language_of_path(candidate.path.as_slice()) {
            Some(found) => found,
            None => continue,
        };
        let bytes = match content.bytes(candidate) {
            Ok(read) => read,
            Err(_outcome) => continue,
        };
        new_bytes.insert(candidate.path.clone(), Rc::clone(&bytes));
        let mut old_bytes: Option<Rc<[u8]>> = None;
        if candidate.change == CandidateChange::Modified
            && let Some((store, _corrected)) = content.store_with_corrections()
            && let Some(object) = store.previous_object(candidate.path.as_slice()).cloned()
        {
            old_bytes = store.object_bytes(&object).ok();
        }
        let mut parent_checksums: HashSet<u64> = HashSet::new();
        if let Some(old) = old_bytes {
            for function in functions_in(old.as_ref(), language, FEWEST_CODE_LINES) {
                parent_checksums.insert(function.body_checksum);
            }
        }
        let mut functions: Vec<Function> = Vec::new();
        for function in functions_in(bytes.as_ref(), language, FEWEST_CODE_LINES) {
            if parent_checksums.contains(&function.body_checksum) {
                continue;
            }
            functions.push(function);
        }
        if functions.is_empty() {
            continue;
        }
        incoming_files.push(IndexedFile {
            path: candidate.path.clone(),
            functions,
        });
    }
    if incoming_files.is_empty() {
        return Vec::new();
    }
    let mut pairs: BTreeSet<CopyPair> = BTreeSet::new();
    let mut names: BTreeMap<(Vec<u8>, usize, u64), String> = BTreeMap::new();
    let mut any_index_read: bool = false;
    for path in [main_index, worktree_index] {
        match copies_in_index(path, incoming_files.as_slice()) {
            Ok(None) => {}
            Ok(Some(copies)) => {
                any_index_read = true;
                collect_copies(copies, &mut pairs, &mut names);
            }
            Err(reason) => {
                warn(
                    format!(
                        "could not read the copied-functions index {}: {reason}; nothing is named from it",
                        path.display()
                    )
                    .as_str(),
                );
            }
        }
    }
    if !any_index_read {
        let empty_bytes: Vec<u8> = build_index(&[], b"");
        if let Ok(mut empty_index) = open_index(empty_bytes.as_slice())
            && let Ok(copies) = empty_index.find_copies(incoming_files.as_slice())
        {
            collect_copies(copies, &mut pairs, &mut names);
        }
    }
    let mut sentences: Vec<String> = Vec::new();
    for pair in pairs {
        let Some((other_name, other_line)) = verified_function_at(
            pair.other_path.as_slice(),
            pair.other_checksum,
            root,
            &new_bytes,
            &changed_set,
        ) else {
            continue;
        };
        let incoming_name: String = match names.get(&(
            pair.incoming_path.clone(),
            pair.incoming_line,
            pair.incoming_checksum,
        )) {
            Some(found) => found.clone(),
            None => String::from("a function"),
        };
        sentences.push(copy_sentence(
            pair.incoming_path.as_slice(),
            incoming_name.as_str(),
            pair.incoming_line,
            pair.other_path.as_slice(),
            other_name.as_str(),
            other_line,
        ));
    }
    if sentences.len() > AT_MOST_COPY_LINES {
        let more: usize = sentences.len() - AT_MOST_COPY_LINES;
        sentences.truncate(AT_MOST_COPY_LINES);
        sentences.push(format!("{more} more copied functions are in this commit."));
    }
    return sentences;
}

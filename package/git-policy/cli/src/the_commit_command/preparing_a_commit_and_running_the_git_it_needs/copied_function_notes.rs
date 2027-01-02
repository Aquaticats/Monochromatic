//! What:
//!  The note lines a commit earns for bringing functions whose bodies stand word for word elsewhere:
//!  which files count,
//!  which functions are new against their parent version,
//!  the repository's one functions index,
//!  and verifying each hit in the committer's own tree.
//! Why:
//!  The decision says the note never stops a commit,
//!  names at most ten copies with a count of the rest,
//!  and costs a one-file commit no extra Git process when the changed bytes are already known.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notes = copiedFunctionNotes(content, lifecycle, facts, root, changedPaths, mainIndex);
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
/// import { copiesInIndex } from './index.ts';
/// import { copySentence, languageOfPath, verifiedFunctionAt } from './verification.ts';
/// ```
use super::copied_function_index_file::copies_in_index;
/// What:
///  The verification of one indexed place in the committer's tree,
///  the shared five-line floor,
///  and the sentence wording.
/// Why:
///  The tree check,
///  the floor and the wording stay in one file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FEWEST_CODE_LINES, copySentence, languageOfPath, verifiedFunctionAt } from './copied_function_verification.ts';
/// ```
use super::copied_function_verification::{
    FEWEST_CODE_LINES,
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
///  The settled pass's events with the fix summary its corrections earned.
/// Why:
///  The commit note joins those events beside the word-merge event and the policy warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { eventsWithChangedSummary } from './commit_conclusion.ts';
/// ```
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_conclusion::events_with_changed_summary;
/// What:
///  The one warning event kind a policy warning is written as.
/// Why:
///  The copied-function note adds one warning event per message beside the pass's own events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PolicyEvent } from './policy_event.ts';
/// ```
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
/// What:
///  The conclusion a commit command makes,
///  which says when it is a merge.
/// Why:
///  A merge commit names no copied function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Conclusion } from './transaction_journal.ts';
/// ```
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::Conclusion;
/// What:
///  The preparation the event join reads the conclusion,
///  worktree and common directory from.
/// Why:
///  One record carries those facts rather than passing three more paths to the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Preparation } from './service_prepare_what_it_reads.ts';
/// ```
use super::service_prepare_what_it_reads::Preparation;
/// What:
///  The shipped checks with their private-index facts.
/// Why:
///  The helper reads the prepared candidates and their bytes through the checks' own content state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ShippedChecks } from './shipped_checks.ts';
/// ```
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
/// What:
///  The facts that point candidate reads at the commit's private index.
/// Why:
///  The preparation's checks hold this provider and the helper lends it to the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PrivateIndexFacts } from './commit_facts.ts';
/// ```
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_facts::PrivateIndexFacts;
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
///  The one function both the commit service and this preparation ask for the functions index path.
/// Why:
///  Both the service that writes the index and this path that reads it name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionsIndexPath } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::functions_index_path;
/// What:
///  Ordered maps and sets.
///  `BTreeMap` and `BTreeSet` keep keys sorted (their sibling `HashMap` and `HashSet` are unordered).
/// Why:
///  Deduping copies and sorting the note lines gives the same answer in every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap, BTreeSet, HashSet } from './sorted-collections.ts';
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
    HashSet,
};
/// What:
///  The borrowed filesystem path type.
/// Why:
///  The repository root is borrowed from the invocation's capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;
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
///  The set dedups a pair reported by the index and by the batch comparison.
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
///  Adds every copy of one query into the pair set.
/// Why:
///  The index and the empty-batch comparison feed the same deduplicated answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectCopies(copies: FunctionCopy[], pairs: Set<CopyPair>): void
/// ```
fn collect_copies(
    copies: Vec<FunctionCopy>,
    pairs: &mut BTreeSet<CopyPair>,
) {
    for copy in copies {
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
/// function copiedFunctionNotes(content, lifecycle, facts, root, changedPaths, mainIndex): string[]
/// ```
pub(crate) fn copied_function_notes<F: RepositoryFacts>(
    content: &mut ContentState,
    lifecycle: &LifecycleContent,
    facts: &mut F,
    root: &Path,
    changed_paths: &[Vec<u8>],
    main_index: &Path,
) -> Vec<String> {
    // What: `match` picks the prepared candidate version, or leaves the commit without a note.
    // Why:  A failure to prepare candidates is logged and never stops the commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let version; try { version = content.version(lifecycle, facts); } catch { warn(...); return []; }
    // ```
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
    let mut names: BTreeMap<(Vec<u8>, usize, u64), String> = BTreeMap::new();
    for candidate in version.candidates() {
        if candidate.change == CandidateChange::Deleted || below_doc(candidate.path.as_slice()) {
            continue;
        }
        // What: `let Some(..) = .. else { .. }` picks the language from the path, or skips another file type.
        // Why:  Only `.rs` and `.ts` files outside `doc/` are scanned, as the service's index holds them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const language = languageOfPath(candidate.path); if (!language) continue;
        // ```
        let Some(language) = language_of_path(candidate.path.as_slice()) else {
            continue;
        };
        // What: `match` reads the candidate's commit bytes, or skips one they cannot be read from.
        // Why:  A candidate whose bytes cannot be read has no functions the note can name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let bytes; try { bytes = content.bytes(candidate); } catch { continue; }
        // ```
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
        // What: `let mut parent_checksums` is the set of body checksums the parent version already held.
        // Why:  A function whose body already stood in the same file is not a function the commit brings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parentChecksums = new Set<bigint>();
        // ```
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
            names.insert(
                (
                    candidate.path.clone(),
                    function.first_line,
                    function.body_checksum,
                ),
                function.name.clone(),
            );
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
    let mut any_index_read: bool = false;
    // What: `match` reads the one repository index, or logs the reason it was skipped.
    // Why:  A missing index is ordinary and quiet, while a damaged one is named in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const answer = copiesInIndex(mainIndex, incomingFiles); if (answer.kind === 'copies') { anyIndexRead = true; collectCopies(answer.copies, pairs); } } catch (reason) { warn(...); }
    // ```
    match copies_in_index(main_index, incoming_files.as_slice()) {
        Ok(None) => {}
        Ok(Some(copies)) => {
            any_index_read = true;
            collect_copies(copies, &mut pairs);
        }
        Err(reason) => {
            warn(
                format!(
                    "could not read the copied-functions index {}: {reason}; nothing is named from it",
                    main_index.display()
                )
                .as_str(),
            );
        }
    }
    if !any_index_read {
        let empty_bytes: Vec<u8> = build_index(&[], b"");
        if let Ok(mut empty_index) = open_index(empty_bytes.as_slice())
            && let Ok(copies) = empty_index.find_copies(incoming_files.as_slice())
        {
            collect_copies(copies, &mut pairs);
        }
    }
    let mut sentences: Vec<String> = Vec::new();
    for pair in pairs {
        if below_doc(pair.other_path.as_slice()) {
            continue;
        }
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

/// What:
///  A commit's events from its settled pass,
///  with the copied-function warnings
///  and the word-merge event the preparation already made.
/// Why:
///  The preparation keeps this join in one file
///  so its own file stays within the repository's line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitEventsWithCopiedFunctions(setup, private, changedPaths, passEvents, passes, eventPaths, wordMergeEvents): PolicyEvent[]
/// ```
pub(crate) fn commit_events_with_copied_functions<'a, F: RepositoryFacts>(
    setup: &Preparation,
    private: &mut ShippedChecks<PrivateIndexFacts<&'a mut F>>,
    candidate_paths: &[Vec<u8>],
    pass_events: Vec<PolicyEvent>,
    changed_passes: u64,
    changed_paths: &[Vec<u8>],
    word_merge_events: Option<PolicyEvent>,
) -> Vec<PolicyEvent> {
    // What: `mut events` is the settled pass's events with its fix summary, which later events extend.
    // Why:  The commit's warning notes and the word-merge event join the same ordered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const events = eventsWithChangedSummary(passEvents, changedPasses, changedPaths);
    // ```
    let mut events: Vec<PolicyEvent> =
        events_with_changed_summary(pass_events, changed_passes, changed_paths);
    // What: `if setup...conclusion != Conclusion::Merge` adds a copy note only to a commit that is not a merge.
    // Why:  A merge brings functions from a side branch rather than new code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (setup.conclusion !== 'merge') { for (const message of copiedFunctionNotes(...)) events.push({ type: 'warning', code: COPIED_FUNCTION_WARNING_CODE, message }); }
    // ```
    if setup.capture.layout.conclusion != Conclusion::Merge {
        let sentences: Vec<String> = copied_function_notes(
            &mut private.content,
            &private.candidates,
            &mut private.facts,
            setup.capture.layout.repository_root.as_path(),
            candidate_paths,
            functions_index_path(setup.capture.layout.common_dir.as_path()).as_path(),
        );
        for message in sentences {
            events.push(PolicyEvent::Warning {
                code: COPIED_FUNCTION_WARNING_CODE,
                message,
            });
        }
    }
    events.extend(word_merge_events);
    return events;
}

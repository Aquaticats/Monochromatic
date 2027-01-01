//! What:
//!     Finding which program file or folder one typed word means:
//!     a line number,
//!     a path,
//!     a file name,
//!     or a product name.
//! Why:
//!     The person types one word after allow or block,
//!     and this crate decides which exact file or folder is meant from lists the caller passes in,
//!     without reading files,
//!     clocks or Windows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function resolveWord(input: LookupInput, word: string): ResolvedWord
//! ```

/// What:
///     `crate::update_following` decides whether a program rule follows a moved version
///     and orders version paths by their version folders.
/// Why:
///     Lookup merges sources that are versions of one signed program through these same update rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareVersionPaths, followsUpdate } from './update_following.ts';
/// ```
use crate::update_following::{
    compare_version_paths,
    follows_update,
};
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The resolver matches a typed or found path against source paths and existing paths,
///     so `C:\Apps\Ace.exe` and `c:\apps\ace.exe` must name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::windows_programs` knows the two programs that are parts of Windows:
///     `is_shared_service_host` tells `svchost.exe`,
///     and `is_windows_itself` tells `System`.
/// Why:
///     Both need words of their own in the questions,
///     and one place decides what counts as one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isSharedServiceHost, isWindowsItself } from './windows_programs.ts';
/// ```
use crate::windows_programs::{
    is_shared_service_host,
    is_windows_itself,
};
/// What:
///     `crate::word_lookup_text` recognizes paths and numbers and compares names.
/// Why:
///     This file calls those spelling checks before and during matching a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { candidateContainsWord, candidateMatchesName, findExistingPath, hasExeExtension, isAllAsciiDigits, looksLikeWindowsPath, stripMatchingQuotes } from './word_lookup_text.ts';
/// ```
use crate::word_lookup_text::{
    candidate_contains_word,
    candidate_matches_name,
    find_existing_path,
    has_exe_extension,
    is_all_ascii_digits,
    looks_like_windows_path,
    strip_matching_quotes,
};
/// What:
///     `crate::word_lookup_types::Candidate` is the private candidate row used during lookup,
///     and `windows_itself_running` is the one for the core of Windows.
/// Why:
///     The resolver functions build,
///     merge and order candidates through this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Candidate, windowsItselfRunning } from './word_lookup_types.ts';
/// ```
use crate::word_lookup_types::{
    Candidate,
    windows_itself_running,
};
/// What:
///     The public lookup input and result types re-exported here from `word_lookup_types`.
/// Why:
///     Callers import every lookup name from this one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ExistingKind, ExistingPath, LookupInput, ProgramFile, ProgramMatch, ProgramSource, RefusedProgram, ResolvedWord } from './word_lookup_types.ts';
/// ```
pub use crate::word_lookup_types::{
    ExistingKind,
    ExistingPath,
    LookupInput,
    ProgramFile,
    ProgramMatch,
    ProgramSource,
    RefusedProgram,
    ResolvedWord,
};

/// What:
///     `resolve_word` turns one typed word into the file or folder it means,
///     using only the passed-in sources.
/// Why:
///     A number picks the line last shown,
///     a path means exactly that path,
///     and a name matches files and product names without guessing between several.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveWord(input: LookupInput, word: string): ResolvedWord
/// ```
pub fn resolve_word(
    input: &LookupInput,
    word: &str,
) -> ResolvedWord {
    // `.trim()` borrows the word without leading or trailing whitespace;
    // `&str` is enough because the word is only read.
    let trimmed: &str = word.trim();
    // `strip_matching_quotes` returns a borrowed slice, so `.trim()` is needed again.
    let unquoted: &str = strip_matching_quotes(trimmed);
    let cleaned: &str = unquoted.trim();
    if cleaned.is_empty() {
        return ResolvedWord::EmptyWord;
    }
    if is_all_ascii_digits(cleaned) {
        return resolve_number(input, cleaned);
    }
    if looks_like_windows_path(cleaned) {
        return resolve_path(input, cleaned);
    }
    return resolve_name(input, cleaned);
}

/// What:
///     `resolve_number` picks one entry of the last shown list by its one-based line number.
/// Why:
///     The number means the line the person last saw,
///     even if the refusal list has changed since.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveNumber(input: LookupInput, digits: string): ResolvedWord
/// ```
fn resolve_number(
    input: &LookupInput,
    digits: &str,
) -> ResolvedWord {
    // `.as_slice()` lends the owned list as the borrowed slice `&[RefusedProgram]`.
    let list: &[RefusedProgram] = input.last_shown.as_slice();
    // A number too large for this machine is not a line of the list either.
    let line_number: usize = match digits.parse::<usize>() {
        Ok(parsed) => parsed,
        Err(_) => {
            return ResolvedWord::NumberNotInList {
                list_length: list.len(),
            };
        }
    };
    if line_number == 0 || line_number > list.len() {
        return ResolvedWord::NumberNotInList {
            list_length: list.len(),
        };
    }
    // Lines count from one, while the list indexes from zero.
    let chosen: &RefusedProgram = &list[line_number - 1];
    let candidate: Candidate = candidate_from_refused(chosen);
    return ResolvedWord::Program {
        program: into_program_match(candidate),
    };
}

/// What:
///     `resolve_path` answers for a typed Windows path from the paths the caller checked.
/// Why:
///     A path means exactly that file or folder,
///     and a missing path,
///     a folder,
///     or a file that is not a program each get their own result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvePath(input: LookupInput, text: string): ResolvedWord
/// ```
fn resolve_path(
    input: &LookupInput,
    text: &str,
) -> ResolvedWord {
    let typed_path: WindowsPath = WindowsPath::new(text);
    let existing: Option<&ExistingPath> = find_existing_path(&input.existing_paths, &typed_path);
    // `let ... else` runs the else block and returns when the option is empty;
    // `None` is the absent variant of `Option`.
    let Some(found) = existing else {
        return ResolvedWord::MissingPath {
            path: typed_path,
        };
    };
    match found.kind {
        ExistingKind::Folder => {
            return ResolvedWord::Folder {
                path: found.path.clone(),
            };
        }
        ExistingKind::File => {}
    }
    if !has_exe_extension(&found.path) {
        return ResolvedWord::NotProgram {
            path: found.path.clone(),
        };
    }
    return ResolvedWord::Program {
        program: match_for_existing_file(input, found),
    };
}

/// What:
///     `resolve_name` matches a typed name against file names and product names.
/// Why:
///     One match is the answer,
///     several become a choice,
///     and a name with no match offers only names that contain the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveName(input: LookupInput, name: string): ResolvedWord
/// ```
fn resolve_name(
    input: &LookupInput,
    name: &str,
) -> ResolvedWord {
    let candidates: Vec<Candidate> = collect_name_candidates(input);
    // `.to_lowercase()` allocates the lowercase word for case-insensitive matching.
    let lowered_word: String = name.to_lowercase();
    // What: `Vec::new()` starts an empty owned list of `ProgramMatch`.
    // Why: Exact matches and suggestions are gathered before the result is chosen.
    let mut exact: Vec<ProgramMatch> = Vec::new();
    for candidate in &candidates {
        if candidate_matches_name(candidate, &lowered_word) {
            exact.push(into_program_match(candidate.clone()));
        }
    }
    if exact.len() == 1 {
        // `remove(0)` takes the one owned match out of the list.
        let only: ProgramMatch = exact.remove(0);
        return ResolvedWord::Program {
            program: only,
        };
    }
    if exact.len() > 1 {
        return ResolvedWord::Choices {
            choices: exact,
        };
    }
    // The core of Windows runs all the time,
    // so it is found before anything of it was stopped, too.
    if is_windows_itself(&WindowsPath::new(name)) {
        return ResolvedWord::Program {
            program: into_program_match(windows_itself_running()),
        };
    }
    let mut suggestions: Vec<ProgramMatch> = Vec::new();
    for candidate in &candidates {
        if candidate_contains_word(candidate, &lowered_word) {
            suggestions.push(into_program_match(candidate.clone()));
        }
    }
    if suggestions.is_empty() {
        return ResolvedWord::NoMatch;
    }
    return ResolvedWord::Suggestions {
        suggestions,
    };
}

/// What:
///     `collect_candidates` turns every source list into deduplicated candidates in best-first order.
/// Why:
///     The same file in several sources is one match that keeps the best source,
///     and a stable order lets the screens list choices consistently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectCandidates(input: LookupInput): Candidate[]
/// ```
fn collect_candidates(input: &LookupInput) -> Vec<Candidate> {
    // An owned list starts empty; `Vec::new()` is its constructor.
    let mut candidates: Vec<Candidate> = Vec::new();
    for refused in &input.refused {
        let candidate: Candidate = candidate_from_refused(refused);
        insert_candidate(&mut candidates, candidate);
    }
    add_program_files(&mut candidates, &input.running, ProgramSource::Running);
    add_program_files(&mut candidates, &input.app_paths, ProgramSource::AppPath);
    add_program_files(&mut candidates, &input.start_menu, ProgramSource::StartMenu);
    // `sort()` orders by the derived and manual `Ord` implementations.
    candidates.sort();
    return candidates;
}

/// What:
///     `collect_name_candidates` deduplicates source entries and then merges versions
///     of one signed program into one candidate.
/// Why:
///     Typing one program name must offer one match covering every version of the same company,
///     while unsigned copies and different companies stay separate choices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectNameCandidates(input: LookupInput): Candidate[]
/// ```
fn collect_name_candidates(input: &LookupInput) -> Vec<Candidate> {
    let candidates: Vec<Candidate> = collect_candidates(input);
    // `Vec::new()` starts the list of version groups empty.
    let mut groups: Vec<Vec<Candidate>> = Vec::new();
    for candidate in candidates {
        let mut group_index: Option<usize> = None;
        // `.iter()` lends each group and `.enumerate()` adds its list position.
        for (index, group) in groups.iter().enumerate() {
            // The first member stands for the group because following versions are one family.
            let representative: &Candidate = &group[0];
            if follows_one_another(representative, &candidate) {
                // `Some(index)` wraps the group position to append this candidate to.
                group_index = Some(index);
                break;
            }
        }
        // `let ... else` starts a new group when no existing group follows this candidate.
        let Some(index) = group_index else {
            groups.push(vec![candidate]);
            continue;
        };
        groups[index].push(candidate);
    }
    let mut merged: Vec<Candidate> = Vec::new();
    for group in groups {
        merged.push(merge_candidate_group(group));
    }
    // The merged groups still order best first for choices and suggestions.
    merged.sort();
    return merged;
}

/// What:
///     `follows_one_another` says whether two candidates are versions of one signed program.
/// Why:
///     Only the same valid signer company and version-folder differences make one family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function followsOneAnother(first: Candidate, second: Candidate): boolean
/// ```
fn follows_one_another(
    first: &Candidate,
    second: &Candidate,
) -> bool {
    // `.as_deref()` lends each owned signer as `Option<&str>` for follows_update.
    let first_signer: Option<&str> = first.signer.as_deref();
    let second_signer: Option<&str> = second.signer.as_deref();
    // `&first.path` borrows both paths; the `Option<&str>` signers are `Copy` values.
    return follows_update(&first.path, first_signer, &second.path, second_signer);
}

/// What:
///     `merge_candidate_group` turns one group of following versions into one candidate:
///     the best source by the existing order,
///     refusals added up,
///     and the newest version's path.
/// Why:
///     One answer then covers every version,
///     and updating across version folders keeps the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeCandidateGroup(group: Candidate[]): Candidate
/// ```
fn merge_candidate_group(group: Vec<Candidate>) -> Candidate {
    // The group arrives in best-first order, so its first member keeps the best source.
    let best: &Candidate = &group[0];
    let mut total_refusals: u32 = 0;
    let mut product_name: Option<String> = None;
    // `.clone()` makes full owned copies of the path and optional signer so the merged entry owns them.
    let mut newest_path: WindowsPath = best.path.clone();
    let mut newest_signer: Option<String> = best.signer.clone();
    for candidate in &group {
        total_refusals = total_refusals.saturating_add(candidate.refused_count);
        if product_name.is_none() && candidate.product_name.is_some() {
            product_name = candidate.product_name.clone();
        }
        // Compare version folders as numbers and take the newer path when one exists.
        let order: std::cmp::Ordering = compare_version_paths(&candidate.path, &newest_path);
        if order == std::cmp::Ordering::Greater {
            newest_path = candidate.path.clone();
            newest_signer = candidate.signer.clone();
        }
    }
    return Candidate {
        path: newest_path,
        product_name,
        signer: newest_signer,
        source: best.source,
        refused_count: total_refusals,
    };
}

/// What:
///     `candidate_from_refused` builds one candidate from a refused program.
/// Why:
///     Refused rows,
///     the last shown list and number answers all need the same conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateFromRefused(entry: RefusedProgram): Candidate
/// ```
fn candidate_from_refused(entry: &RefusedProgram) -> Candidate {
    return Candidate {
        path: entry.path.clone(),
        product_name: entry.product_name.clone(),
        signer: entry.signer.clone(),
        source: ProgramSource::Refused,
        refused_count: entry.refused_count,
    };
}

/// What:
///     `add_program_files` inserts every entry of one non-refused source list as a candidate.
/// Why:
///     Running programs,
///     App Paths and Start menu shortcuts carry no refusal count of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addProgramFiles(candidates: Candidate[], entries: ProgramFile[], source: ProgramSource): void
/// ```
fn add_program_files(
    candidates: &mut Vec<Candidate>,
    entries: &[ProgramFile],
    source: ProgramSource,
) {
    for entry in entries {
        let candidate: Candidate = Candidate {
            path: entry.path.clone(),
            product_name: entry.product_name.clone(),
            signer: entry.signer.clone(),
            source,
            refused_count: 0,
        };
        insert_candidate(candidates, candidate);
    }
}

/// What:
///     `insert_candidate` adds one candidate,
///     merging it into an existing candidate for the same file.
/// Why:
///     The same file from several sources is one match that keeps the best source,
///     fills a missing product name,
///     and adds up refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertCandidate(candidates: Candidate[], candidate: Candidate): void
/// ```
fn insert_candidate(
    candidates: &mut Vec<Candidate>,
    candidate: Candidate,
) {
    let mut found_index: Option<usize> = None;
    // `.iter()` lends each stored candidate and `.enumerate()` adds its list position.
    for (index, existing) in candidates.iter().enumerate() {
        if existing.path == candidate.path {
            // `Some(index)` wraps the list position of the matching file.
            found_index = Some(index);
            break;
        }
    }
    // `let Some(index)` unwraps the found position or runs the else branch when absent.
    // What: `let Some(index) = found_index else { ... }` binds the found index or runs the else block;
    //       `&mut candidates[index]` borrows that entry mutably so its fields can change in place.
    // Why: Inserting a candidate either updates the matching entry or appends a new one.
    let Some(index) = found_index else {
        candidates.push(candidate);
        return;
    };
    let existing: &mut Candidate = &mut candidates[index];
    // `.saturating_add` adds the two refusal counts without overflowing.
    existing.refused_count = existing
        .refused_count
        .saturating_add(candidate.refused_count);
    if existing.product_name.is_none() && candidate.product_name.is_some() {
        existing.product_name = candidate.product_name;
    }
    if existing.signer.is_none() && candidate.signer.is_some() {
        existing.signer = candidate.signer;
    }
}

/// What:
///     `into_program_match` finishes one candidate for a result by adding the shared-host flag.
/// Why:
///     Every source match and every answer needs the same derived flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function intoProgramMatch(candidate: Candidate): ProgramMatch
/// ```
fn into_program_match(candidate: Candidate) -> ProgramMatch {
    return ProgramMatch {
        // Read before `path` moves out of the candidate in the next line.
        runs_many_services: is_shared_service_host(&candidate.path),
        path: candidate.path,
        product_name: candidate.product_name,
        signer: candidate.signer,
        source: candidate.source,
        refused_count: candidate.refused_count,
    };
}

/// What:
///     `match_for_existing_file` builds the answer for a typed program file path,
///     using a source entry for the same path when one exists.
/// Why:
///     A typed path means exactly that file,
///     while product name and refusal count may still be known from the sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchForExistingFile(input: LookupInput, found: ExistingPath): ProgramMatch
/// ```
fn match_for_existing_file(
    input: &LookupInput,
    found: &ExistingPath,
) -> ProgramMatch {
    let candidates: Vec<Candidate> = collect_candidates(input);
    for candidate in &candidates {
        if candidate.path == found.path {
            let mut program: ProgramMatch = into_program_match(candidate.clone());
            if program.signer.is_none() {
                program.signer = found.signer.clone();
            }
            return program;
        }
    }
    return ProgramMatch {
        path: found.path.clone(),
        product_name: None,
        signer: found.signer.clone(),
        source: ProgramSource::GivenPath,
        refused_count: 0,
        runs_many_services: is_shared_service_host(&found.path),
    };
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "word_lookup_tests.rs"]
mod tests;

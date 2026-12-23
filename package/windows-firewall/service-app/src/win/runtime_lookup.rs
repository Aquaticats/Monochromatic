//! What:
//!     Collecting the Windows sources for turning one typed word into programs,
//!     and reading signatures only for the matches that answer the word.
//! Why:
//!     The lookup decision stays in the rule core,
//!     while this file supplies refused,
//!     running,
//!     App Paths,
//!     Start menu and checked paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function buildLookupInput(core: ServiceCore, word: string): LookupInput
//! export function enrichResolvedWord(core: ServiceCore, resolved: ResolvedWord): ResolvedWord
//! ```

/// What:
///     `std::path::Path` borrows a filesystem path for metadata and product name reads.
/// Why:
///     The Windows access readers take ordinary path values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `wfwc_rule_core::{ ExistingKind, ExistingPath, LookupInput, ProgramFile, ProgramMatch, RefusedProgram, ResolvedWord, WindowsPath }`
///     are the lookup input and result records.
/// Why:
///     The runtime fills these from Windows and returns the resolver's own result unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    ExistingKind,
    ExistingPath,
    LookupInput,
    ProgramFile,
    ProgramMatch,
    RefusedProgram,
    ResolvedWord,
    WindowsPath,
};
/// What:
///     `wfwc_windows_access::{ app_path_programs, product_name, running_programs, start_menu_programs }`
///     list installed and running programs and read product names.
/// Why:
///     The service supplies every lookup source the design names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    app_path_programs,
    product_name,
    running_programs,
    start_menu_programs,
};

/// What:
///     `crate::core::ServiceCore` holds the stopped list,
///     present files and signature cache.
/// Why:
///     Refused rows and signer lookups read from the same service state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::win::runtime_files::signer_with_cache` reads a signature only when its cached stamp changed.
/// Why:
///     A resolved program's signer is read through the same cache as every other file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signerWithCache } from './runtime_files';
/// ```
use crate::win::runtime_files::signer_with_cache;

/// What:
///     `product_name_for` reads one file's product name and treats failure as no name.
/// Why:
///     A missing resource in one program must not stop the whole word lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function productNameFor(path: string): string | null { try { return productName(path); } catch { return null; } }
/// ```
fn product_name_for(path: &str) -> Option<String> {
    // What: `is_windows_itself(&WindowsPath::new(path))` checks the one classifier for `System`.
    // Why: Windows itself has no file whose product name Windows could read.
    if wfwc_rule_core::is_windows_itself(&WindowsPath::new(path)) {
        return None;
    }
    return product_name(Path::new(path)).ok().flatten();
}

/// What:
///     `program_files_from_paths` turns a list of program paths into lookup rows with product names.
/// Why:
///     Running programs,
///     App Paths and Start menu sources all have the same row shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFilesFromPaths(paths: string[]): ProgramFile[]
/// ```
fn program_files_from_paths(paths: Vec<String>) -> Vec<ProgramFile> {
    let mut files: Vec<ProgramFile> = Vec::new();
    for text in paths {
        // `disk_case_path` spells the source path as Windows writes it on disk.
        let disk_text: String = wfwc_windows_access::disk_case_path(text.as_str());
        let product: Option<String> = product_name_for(&disk_text);
        files.push(ProgramFile {
            path: WindowsPath::new(&disk_text),
            product_name: product,
            signer: None,
        });
    }
    return files;
}

/// What:
///     `looks_like_typed_path` says whether typed text could be a full filesystem path.
/// Why:
///     Only a path-like word is checked for existence on the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeTypedPath(word: string): boolean { return word.includes("\\") || word.includes("/") || word.includes(":"); }
/// ```
fn looks_like_typed_path(word: &str) -> bool {
    return word.contains('\\') || word.contains('/') || word.contains(':');
}

/// What:
///     `existing_paths_for_word` checks one typed path and reads its signer when it is a program file.
/// Why:
///     A typed existing file or folder needs its real kind and signer for the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function existingPathsForWord(core: ServiceCore, word: string): ExistingPath[]
/// ```
fn existing_paths_for_word(
    core: &mut ServiceCore,
    word: &str,
) -> Vec<ExistingPath> {
    let trimmed: &str = word.trim().trim_matches('"');
    if !looks_like_typed_path(trimmed) {
        return Vec::new();
    }
    let metadata: std::fs::Metadata = match std::fs::metadata(trimmed) {
        Ok(metadata) => metadata,
        Err(_) => return Vec::new(),
    };
    // `disk_case_path` spells the typed existing path as Windows writes it on disk.
    let disk_text: String = wfwc_windows_access::disk_case_path(trimmed);
    let path: WindowsPath = WindowsPath::new(disk_text.as_str());
    if metadata.is_dir() {
        return vec![ExistingPath {
            path,
            kind: ExistingKind::Folder,
            signer: None,
        }];
    }
    let mut signer: Option<String> = None;
    if disk_text.to_lowercase().ends_with(".exe") {
        signer = signer_with_cache(core, &path).ok().and_then(|signature| {
            return signature
                .company()
                .map(|company| return company.to_string());
        });
    }
    return vec![ExistingPath {
        path,
        kind: ExistingKind::File,
        signer,
    }];
}

/// What:
///     `build_lookup_input` collects every Windows lookup source for one typed word.
/// Why:
///     The rule core resolves the word from these sources without any Windows call inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildLookupInput(core: ServiceCore, word: string): LookupInput
/// ```
pub fn build_lookup_input(
    core: &mut ServiceCore,
    word: &str,
) -> LookupInput {
    let mut refused: Vec<RefusedProgram> = Vec::new();
    for entry in &core.data.stopped.entries {
        // `disk_case_path` shows an old stopped path with the letter case stored on disk.
        let disk_text: String = wfwc_windows_access::disk_case_path(entry.program.as_str());
        let path: WindowsPath = WindowsPath::new(disk_text.as_str());
        let product: Option<String> = product_name_for(disk_text.as_str());
        let signer: Option<String> = core.signer_for_present(&path);
        refused.push(RefusedProgram {
            path,
            product_name: product,
            signer,
            refused_count: entry.refused_count,
        });
    }
    let running: Vec<ProgramFile> =
        program_files_from_paths(running_programs().unwrap_or_default());
    let app_paths: Vec<ProgramFile> =
        program_files_from_paths(app_path_programs().unwrap_or_default());
    let start_menu: Vec<ProgramFile> =
        program_files_from_paths(start_menu_programs().unwrap_or_default());
    let existing_paths: Vec<ExistingPath> = existing_paths_for_word(core, word);
    return LookupInput {
        refused,
        running,
        app_paths,
        start_menu,
        last_shown: Vec::new(),
        existing_paths,
    };
}

/// What:
///     `enrich_program_match` fills a matched program's signer from its file when it had none.
/// Why:
///     A signer decides whether an update follows or an answer covers the file,
///     and only matches of the typed word need that read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enrichProgramMatch(core: ServiceCore, program: ProgramMatch): ProgramMatch
/// ```
fn enrich_program_match(
    core: &mut ServiceCore,
    mut program: ProgramMatch,
) -> ProgramMatch {
    // What: `is_windows_itself(&program.path)` checks the one classifier for `System`.
    // Why: Windows itself has no file to stat or sign, so it keeps its empty signer.
    if wfwc_rule_core::is_windows_itself(&program.path) {
        return program;
    }
    if program.signer.is_none()
        && std::fs::metadata(program.path.as_str()).is_ok()
        && let Ok(signature) = signer_with_cache(core, &program.path)
    {
        program.signer = signature
            .company()
            .map(|company| return company.to_string());
    }
    return program;
}

/// What:
///     `enrich_resolved_word` reads signers for a single program or a choice list after resolution.
/// Why:
///     Signatures are read only where an answer could depend on them,
///     never for every source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enrichResolvedWord(core: ServiceCore, resolved: ResolvedWord): ResolvedWord
/// ```
pub fn enrich_resolved_word(
    core: &mut ServiceCore,
    resolved: ResolvedWord,
) -> ResolvedWord {
    return match resolved {
        ResolvedWord::Program {
            program,
        } => ResolvedWord::Program {
            program: enrich_program_match(core, program),
        },
        ResolvedWord::Choices {
            choices,
        } => {
            let mut enriched: Vec<ProgramMatch> = Vec::new();
            for choice in choices {
                enriched.push(enrich_program_match(core, choice));
            }
            ResolvedWord::Choices {
                choices: enriched,
            }
        }
        other => other,
    };
}

//! What:
//!  Which crates lifted libraries took and which manifest lines must go.
//! Why:
//!  A crate is taken when a library's file writes its path and no held
//!  program file writes it,
//!  and a lifted library's own line is kept only when a program file names its
//!  crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { tookCratesOf, linesToLose } from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';
//! ```

/// Import the shared manifest dependency entry record.
use crate::split_manifest_syntax::DependencyEntry;
/// Import the ordered map type matching TypeScript `Map`.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the crate path writers.
use crate::split_program_dependencies_crate_paths::{
    written_crate_path_of,
    written_crate_path_of_a_library,
    writes_crate_path,
};
/// Import the returned records and the library file record.
use crate::split_program_dependencies_types::{
    DependencyLineToLose,
    LibraryFile,
    ProgramFile,
};

/// What:
///  Which lifted libraries write each crate's path,
///  by the crate name.
/// Why:
///  A crate no program file writes that a lifted library's file writes is one
///  the library took,
///  and the reason names every library that writes it.
///  A lifted library's own crate is read from the program's files instead,
///  so the map omits every library crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tookCratesOf({ lines, libraries, libraryCrates }): ReadonlyMap<string, readonly string[]> {
///   const took = new Map();
///   for (const one of lines) {
///     if (libraryCrates.has(one.crate)) continue;
///     const path = writtenCratePathOf({ crate: one.crate });
///     for (const file of libraries) {
///       if (!writesCratePath({ code: file.code, path })) continue;
///       const by = took.get(one.crate) ?? [];
///       if (!by.includes(file.library)) by.push(file.library);
///       took.set(one.crate, by);
///     }
///   }
///   return took;
/// }
/// ```
pub fn took_crates_of(
    lines: &[DependencyEntry],
    libraries: &[LibraryFile],
    library_crates: &OrderedStringMap<String>,
) -> OrderedStringMap<Vec<String>> {
    // The libraries that write each crate path so far.
    let mut took: OrderedStringMap<Vec<String>> = OrderedStringMap::new();
    for one in lines {
        if library_crates.contains_key(one.crate_name.as_str()) {
            continue;
        }
        // The crate path this line's crate is written by.
        let path: String = written_crate_path_of(one.crate_name.as_str());
        for file in libraries {
            if !writes_crate_path(file.code.as_str(), path.as_str()) {
                continue;
            }
            // The libraries that took this crate so far.
            let mut by: Vec<String> = match took.get(one.crate_name.as_str()) {
                Some(found) => found.clone(),
                None => Vec::new(),
            };
            if !by.contains(&file.library) {
                by.push(file.library.clone());
            }
            took.insert(one.crate_name.clone(), by);
        }
    }
    return took;
}

/// What:
///  The manifest's dependency lines that must go.
/// Why:
///  A lifted library's line goes when no file of the program names its crate,
///  and a crate a lifted library took goes when no file the program crate
///  still holds writes its path.
///  The lines keep the manifest's written order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesToLose({ lines, program, held, libraryCrates, took }): readonly DependencyLineToLose[] {
///   const toLose = [];
///   for (const one of lines) {
///     const namedLibrary = libraryCrates.get(one.crate);
///     if (namedLibrary !== undefined) {
///       const path = writtenCratePathOfALibrary({ library: namedLibrary });
///       if (program.some((file) => writesCratePath({ code: file.code, path }))) continue;
///       toLose.push({ crate: one.crate, line: one.line, namedLibrary, tookBy: took.get(one.crate) ?? [] });
///       continue;
///     }
///     const by = took.get(one.crate) ?? [];
///     if (by.length === 0) continue;
///     const path = writtenCratePathOf({ crate: one.crate });
///     if (held.some((code) => writesCratePath({ code, path }))) continue;
///     toLose.push({ crate: one.crate, line: one.line, tookBy: by });
///   }
///   return toLose;
/// }
/// ```
pub fn lines_to_lose(
    lines: &[DependencyEntry],
    program: &[ProgramFile],
    held: &[String],
    library_crates: &OrderedStringMap<String>,
    took: &OrderedStringMap<Vec<String>>,
) -> Vec<DependencyLineToLose> {
    // The lines that must go so far,
    // in the manifest's order.
    let mut to_lose: Vec<DependencyLineToLose> = Vec::new();
    for one in lines {
        // The library whose own crate this line names,
        // and nothing when it names a crate of another kind.
        let named_library: Option<&String> =
            library_crates.get(one.crate_name.as_str());
        if let Some(library) = named_library {
            // The crate path a program file writes to name this library.
            let path: String = written_crate_path_of_a_library(library.as_str());
            if program
                .iter()
                .any(|file| return writes_crate_path(file.code.as_str(), path.as_str()))
            {
                continue;
            }
            let took_by: Vec<String> = match took.get(one.crate_name.as_str()) {
                Some(found) => found.clone(),
                None => Vec::new(),
            };
            to_lose.push(DependencyLineToLose {
                crate_name: one.crate_name.clone(),
                line: one.line.clone(),
                named_library: Some(library.clone()),
                took_by,
            });
            continue;
        }
        // The lifted libraries whose files write this crate's path.
        let by: Vec<String> = match took.get(one.crate_name.as_str()) {
            Some(found) => found.clone(),
            None => Vec::new(),
        };
        if by.is_empty() {
            continue;
        }
        // The crate path this line's crate is written by.
        let path: String = written_crate_path_of(one.crate_name.as_str());
        if held
            .iter()
            .any(|code| return writes_crate_path(code.as_str(), path.as_str()))
        {
            continue;
        }
        to_lose.push(DependencyLineToLose {
            crate_name: one.crate_name.clone(),
            line: one.line.clone(),
            named_library: None,
            took_by: by,
        });
    }
    return to_lose;
}

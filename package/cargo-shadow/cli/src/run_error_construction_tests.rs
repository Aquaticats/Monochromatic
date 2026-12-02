//! The guard that every variant of `crate::bounded_run::RunError` is constructed by the crate's own shipped code.
//!
//! An error variant is a message about a state,
//! and a variant nothing constructs is a message about a state the code never reaches:
//! `RunError::TheDeadlineWasRefused` carried the words "none of the command ran in it",
//! and nothing in `src/` or `tests/` made one (L-3 of the second-pass read of `0.1.5-alpha.30`),
//! because the source answers a refused scope deadline by running the command in a weaker containment
//! (`src/bounded_run_fallback.rs`)
//! rather than by failing the call.
//! So the variant and its message were removed.
//! This guard is what says a later change does not put such a variant back:
//! it reads the enum's own definition out of the crate's source,
//! and it fails on every variant whose name is written nowhere else in `src/`.
//! The `impl Display` arm is in the definition's own file and does not count,
//! because a message is not a constructor.

/// What:
/// `source_tree_files` is the crate's one walk of its own sources:
/// every regular file below a folder,
/// named relative to it,
/// sorted,
/// and never reached through a link.
/// Why:
/// A guard that listed the files itself would stop reading a folder a later split adds.
use crate::test_scratch::source_tree_files::source_tree_files;
/// What:
/// `fs` is the file system's own functions.
/// Why:
/// Each source is read to find the lines that construct a variant of the run's error.
use std::fs;
/// What:
/// `PathBuf` is an owned file-system path.
/// Its sibling `Path` is the borrowed form a walk of a folder takes.
/// Why:
/// The walk answers owned paths, and each is joined onto the crate's folder.
use std::path::PathBuf;

/// What:
/// `DEFINITION_FILE` is the file that declares the run's error,
/// as a path relative to the crate's folder.
/// Why:
/// The enum's definition is read there,
/// and that file's own mentions of a variant are the message and the declaration rather than a constructor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFINITION_FILE = 'src/bounded_run/bound_and_error.rs'
/// ```
const DEFINITION_FILE: &str = "src/bounded_run/bound_and_error.rs";

/// What:
/// `DEFINITION_START` is the first words of the line that opens the enum's body.
/// Why:
/// The guard finds the variants by walking the lines between this one and the closing brace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFINITION_START = 'pub enum RunError'
/// ```
const DEFINITION_START: &str = "pub enum RunError";

/// What:
/// `SOURCE_FOLDER` names the folder the crate's shipped code lives in,
/// as a path relative to the crate's folder.
/// Why:
/// A constructor is shipped code;
/// a test that made a variant would not be a place the run reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FOLDER = 'src'
/// ```
const SOURCE_FOLDER: &str = "src";

/// What:
/// `fn crate_folder() -> PathBuf` answers the folder of the crate this test binary was built from.
/// Why:
/// Cargo compiles this file with `CARGO_MANIFEST_DIR` set to that folder,
/// so the walk starts where the source is whatever directory the tests run from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateFolder = (): string => process.env.CARGO_MANIFEST_DIR!
/// ```
fn crate_folder() -> PathBuf {
    // What: `env!(...)` reads one environment variable while the program is compiled and pastes its value in as a string
    // literal, which `PathBuf::from` owns.
    // Why: the crate's folder is known when it is built, and every path below is joined onto it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env.CARGO_MANIFEST_DIR
    // ```
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// What:
/// `fn the_variants_of_the_run_error() -> Vec<String>` is the name of every variant the enum declares,
/// in the order the file declares them.
/// Why:
/// The guard asks about each variant by name,
/// so the names have to come from the definition and not from a second list a change would leave behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theVariantsOfTheRunError = (): string[] => { const lines = readFileSync(join(crateFolder(), DEFINITION_FILE), 'utf8').split('\n'); const names: string[] = []; let inside = false; for (const line of lines) { if (line.startsWith(DEFINITION_START)) { inside = true; continue } if (!inside) continue; if (line.startsWith('}')) break; const body = line.startsWith('    ') ? line.slice(4) : ''; const name = body.match(/^[A-Za-z0-9]*/)?.[0] ?? ''; if (name.length > 0) names.push(name) } return names }
/// ```
fn the_variants_of_the_run_error() -> Vec<String> {
    // What: `source` is the definition file's whole text.
    // Why: the enum's body is read out of it line by line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = readFileSync(join(crateFolder(), DEFINITION_FILE), 'utf8')
    // ```
    let source: String = fs::read_to_string(crate_folder().join(DEFINITION_FILE))
        .expect("the file that declares the run's error");
    // What: `names` is one entry per variant declaration found.
    // Why: the guard visits each of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = []
    // ```
    let mut names: Vec<String> = Vec::new();
    // What: `inside` says whether the walk is between the enum's opening line and its closing brace.
    // Why: the file holds other declarations, and only the enum's own body names variants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inside = false
    // ```
    let mut inside: bool = false;
    for line in source.lines() {
        if line.starts_with(DEFINITION_START) {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with('}') {
            break;
        }
        // What: `body` is the line with the four spaces a variant's declaration is indented by,
        // and nothing at all for a line indented deeper or not at all.
        // Why: a variant's declaration is one level in, and a field of a variant or a doc comment above one is deeper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = line.startsWith('    ') ? line.slice(4) : ''
        // ```
        let body: &str = line.strip_prefix("    ").unwrap_or("");
        // What: `name` is the leading run of letters and digits of that line, which is the variant's name, or a field
        // type's first word on a deeper line.
        // Why: a variant's declaration opens with its own name, and a deeper line opens with a space, which no name
        // begins with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = body.match(/^[A-Za-z0-9]*/)?.[0] ?? ''
        // ```
        let name: String = body
            .chars()
            .take_while(|character| {
                return character.is_ascii_alphanumeric();
            })
            .collect();
        if name.is_empty() {
            continue;
        }
        names.push(name);
    }
    return names;
}

/// What:
/// `fn places_that_construct(variant: &str) -> Vec<String>` is one sentence per line of the crate's shipped code,
/// outside the definition's own file,
/// that writes `RunError::<variant>`.
/// Why:
/// A variant nothing constructs is a message about a state the code cannot reach,
/// and the finding has to say where the constructor would go if there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placesThatConstruct = (variant: string): string[] => { const written = `RunError::${variant}`; const findings: string[] = []; const root = crateFolder(); const directory = join(root, SOURCE_FOLDER); for (const relative of sourceTreeFiles(directory)) { const name = `${SOURCE_FOLDER}/${relative}`; if (name === DEFINITION_FILE) continue; const lines = readFileSync(join(directory, relative), 'utf8').split('\n'); for (const [index, line] of lines.entries()) { if (new RegExp(`${written}\\b`).test(line)) findings.push(`${name}:${index + 1}`) } } return findings }
/// ```
fn places_that_construct(variant: &str) -> Vec<String> {
    // What: `written` is the path a constructor of this variant spells: the type's name, `::`, and the variant's own name.
    // Why: the search is for that spelling and not for the variant's name alone, which a field or a doc comment could hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = `RunError::${variant}`
    // ```
    let written: String = format!("RunError::{variant}");
    // What: `found` is one place per line that spells it.
    // Why: one is enough, and the guard reports none as the finding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = []
    // ```
    let mut found: Vec<String> = Vec::new();
    // What: `directory` is the folder the crate's shipped code lives in.
    // Why: the walk takes a folder, and each file is named relative to this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(crateFolder(), SOURCE_FOLDER)
    // ```
    let directory: PathBuf = crate_folder().join(SOURCE_FOLDER);
    // What: `source_tree_files(&directory)` answers every regular file below that folder, sorted and never through a link.
    // Why: the walk reads a folder rather than a list, so a file a later split adds is judged without this guard changing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = sourceTreeFiles(directory)
    // ```
    let files: Vec<PathBuf> =
        source_tree_files(&directory).expect("read the crate's source folder");
    for relative in files {
        // What: `name` is the file as the crate's docs name it: the folder and then its name under it.
        // Why: the definition's own file is skipped by that name, and a finding names the same shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = `${SOURCE_FOLDER}/${relative}`
        // ```
        let name: String = format!("{SOURCE_FOLDER}/{}", relative.display());
        if name == DEFINITION_FILE {
            continue;
        }
        // What: `text` is the file's whole text.
        // Why: a constructor may stand on any of its lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(join(directory, relative), 'utf8')
        // ```
        let text: String = fs::read_to_string(directory.join(&relative)).expect("read a source");
        // What: `lines` is the file's lines, each paired with its index counted from zero.
        // Why: a finding names a line counted from one, and the index is what the loop has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [index, line] of text.split('\n').entries())
        // ```
        for (index, line) in text.lines().enumerate() {
            // What: `trimmed` is the line with no leading or trailing space.
            // Why: the spelled path is looked for without regard to indentation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trimmed = line.trim()
            // ```
            let trimmed: &str = line.trim();
            // What: a line that opens with `//` is a comment, which mentions a variant without ever making one.
            // Why: only a line the compiler reads as code can construct a variant, so a comment that named one would
            // otherwise be the false answer this guard must not give.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (trimmed.startsWith('//')) continue
            // ```
            if trimmed.starts_with("//") {
                continue;
            }
            if !trimmed.contains(&written) {
                continue;
            }
            found.push(format!("{name}:{}", index + 1));
        }
    }
    return found;
}

/// Every variant of the run's error is constructed by the crate's own shipped code.
/// A variant that nothing constructs is a message about a state the code never reaches:
/// the words are read by a person as a thing the tool can tell them,
/// and no run can print them.
/// `RunError::TheDeadlineWasRefused` was such a variant,
/// and this guard was red on the tree that carried it.
#[test]
fn every_variant_of_the_runs_error_is_constructed_by_the_crates_own_code() {
    // What: `variants` is the enum's own list of variant names, read out of its definition.
    // Why: a variant added later is judged without this control changing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const variants = theVariantsOfTheRunError()
    // ```
    let variants: Vec<String> = the_variants_of_the_run_error();
    assert!(
        variants.len() > 1,
        "the enum's definition was not read: the guard found {variants:?}, and a guard that reads no variant proves nothing"
    );
    // What: `unconstructed` is one sentence per variant that no shipped line makes.
    // Why: the assertion names every such variant at once, so one run mends them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unconstructed: string[] = []
    // ```
    let mut unconstructed: Vec<String> = Vec::new();
    for variant in &variants {
        if places_that_construct(variant).is_empty() {
            unconstructed.push(variant.clone());
        }
    }
    assert!(
        unconstructed.is_empty(),
        "these variants of RunError are written in no shipped line of the crate, so their messages describe a state no run reaches: {unconstructed:?} (the definition is {DEFINITION_FILE}, and every other file below {SOURCE_FOLDER}/ was read)"
    );
}

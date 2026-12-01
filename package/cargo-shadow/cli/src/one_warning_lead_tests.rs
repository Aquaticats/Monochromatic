//! The one lead every warning of this crate begins with:
//! `crate::constants::WARNING_LEAD` is the only place the words are typed,
//! and every warning writes that constant in front of its own sentence.
//!
//! A warning is picked out of a run's standard error by its lead,
//! and the controls that read one build the line they look for from the same constant.
//! A place that typed the words again would print the same line while leaving the constant behind,
//! so a change to the constant would move some warnings and not others,
//! and nothing would say so.
//! This guard is that saying:
//! it reads the crate's own sources through the crate's one source walk
//! (`src/test_scratch/source_tree_files.rs`,
//! which never enters a link),
//! and it fails on every line that spells the lead outside the constant's own definition.
//! It never spells the lead whole itself:
//! `LEAD_WORDS` holds it in three pieces,
//! because a guard that held the whole text would be the second copy it exists to find.

/// What:
/// `source_tree_files` is the crate's one walk of its own sources:
/// every regular file below a folder,
/// named relative to it,
/// sorted,
/// and never reached through a link.
/// Why:
/// A guard that listed the files itself would stop reading a folder a later split adds,
/// which is how the lean guard went blind to 18 files on 2026-11-27.
use crate::test_scratch::source_tree_files::source_tree_files;
/// What:
/// `fs` is the file system's own functions.
/// Why:
/// Each source that holds the words is read to find the line that holds them.
use std::fs;
/// What:
/// `Path` is a borrowed file-system path.
/// Its sibling `PathBuf` is the owned form,
/// which the walk answers with.
/// Why:
/// The one file the lead may be spelled in is compared as a path,
/// and the walk builds one for each source it finds.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `LEAD_WORDS` is the warning lead in three pieces:
/// the program's name,
/// the word that marks the line as a warning,
/// and the space between that word and the sentence.
/// The pieces cut through the words and not between them,
/// so no piece is a lead a person could paste elsewhere,
/// and no line of this file holds the lead whole.
/// `[&str; 3]` is a fixed-size array of borrowed string slices,
/// whose siblings are `Vec<&str>`,
/// which can grow,
/// and `&[&str]`,
/// a borrowed view of either;
/// the list is the same on every run,
/// so its length is part of its type.
/// Why:
/// The lead is what this guard forbids every other line of the crate to spell,
/// so it is assembled from pieces here rather than written whole:
/// a guard that held the whole text would be the second copy it exists to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAD_WORDS = ['cargo-shado', 'w: warnin', 'g: ']
/// ```
const LEAD_WORDS: [&str; 3] = ["cargo-shado", "w: warnin", "g: "];

/// What:
/// `DEFINITION_FILE` is the one file allowed to spell the lead,
/// as a path relative to the crate's folder.
/// Why:
/// The constant is defined there,
/// so its declaration and the documentation above it must be able to spell the text;
/// every other file takes the words from the constant instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFINITION_FILE = 'src/constants.rs'
/// ```
const DEFINITION_FILE: &str = "src/constants.rs";

/// What:
/// `DEFINITION_START` is the beginning of the declaration line in `DEFINITION_FILE` that defines the lead.
/// Why:
/// The guard has to find the definition to tell its own lines from a second copy in the same file,
/// and this is the one place the declaration's first words are stated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFINITION_START = 'pub(crate) const WARNING_LEAD'
/// ```
const DEFINITION_START: &str = "pub(crate) const WARNING_LEAD";

/// What:
/// `SOURCE_FOLDERS` names the two folders the crate's source lives in,
/// as paths relative to the crate's folder.
/// Why:
/// A warning is printed from `src/` and looked for from `tests/`,
/// so both are read for a line that typed the words again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FOLDERS = ['src', 'tests']
/// ```
const SOURCE_FOLDERS: [&str; 2] = ["src", "tests"];

/// What:
/// `fn crate_folder()` answers the folder of the crate this test binary was built from.
/// Why:
/// Cargo compiles this file with `CARGO_MANIFEST_DIR` set to that folder,
/// so the walk starts where the source is whatever directory the tests run from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateFolder(): string { return process.env.CARGO_MANIFEST_DIR! }
/// ```
fn crate_folder() -> PathBuf {
    // What: `env!(...)` reads one environment variable while the program is compiled and pastes its value in as a string
    // literal.
    // Why: the crate's folder is known when it is built, and every path below is joined onto it.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// What:
/// `fn lines_the_definition_owns(lines)` answers the line numbers of the constant's own definition,
/// counted from one:
/// the declaration line and the documentation lines directly above it.
/// Why:
/// The declaration and its documentation must spell the text they define,
/// and every other line of that file is judged like every line of every other file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesTheDefinitionOwns(lines: string[]): number[] {
///   const at = lines.findIndex((line) => line.trimStart().startsWith(DEFINITION_START))
///   if (at === -1) return []
///   const owned = [at + 1]
///   for (let index = at - 1; index >= 0 && lines[index].trimStart().startsWith('///'); index--) owned.push(index + 1)
///   return owned
/// }
/// ```
fn lines_the_definition_owns(lines: &[&str]) -> Vec<usize> {
    // What: `position(...)` answers the index of the first line a predicate accepts,
    // or `None` when it accepts none.
    // Why: the documentation block is found by walking back from the declaration,
    // so the declaration's index is where the walk starts.
    let declaration: Option<usize> = lines.iter().position(|line| {
        return line.trim_start().starts_with(DEFINITION_START);
    });
    // What: `let Some(at) = ... else { ... }` continues only when the declaration was found,
    // binding its index,
    // and runs the block after `else` when it was not.
    // Why: a file with no declaration owns no line,
    // and the positive control reports a missing declaration as its own finding.
    let Some(at) = declaration else {
        return Vec::new();
    };
    // What: `vec![at + 1]` is a one-element list holding the declaration's line number.
    // Why: the declaration itself spells the text it defines.
    let mut owned: Vec<usize> = vec![at + 1];
    // What: `(0..at).rev()` counts the line indices before the declaration backwards,
    // starting with the one nearest it.
    // Why: documentation lines are contiguous directly above the declaration,
    // so the walk stops at the first line that is not one.
    for index in (0..at).rev() {
        // What: the three slashes Rust uses for a documentation line,
        // tested at the start of the line without its indentation.
        // Why: the block ends at the first line above the declaration that is not one,
        // and everything above that belongs to something else.
        if !lines[index].trim_start().starts_with("///") {
            break;
        }
        owned.push(index + 1);
    }
    return owned;
}

/// What:
/// `fn places_that_spell_the_lead()` answers one sentence per line of the crate's source that spells the warning lead,
/// outside the constant's own definition,
/// naming the file,
/// the line number and the line itself.
/// Why:
/// The finding has to say where to go,
/// and a count alone would leave a reader searching every file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesThatSpellTheLead(): string[] {
///   const lead = LEAD_WORDS.join('')
///   const root = crateFolder()
///   const findings: string[] = []
///   for (const folder of SOURCE_FOLDERS) {
///     for (const relative of rustFilesUnder(join(root, folder))) {
///       const name = `${folder}/${relative}`
///       const lines = readFileSync(join(root, folder, relative), 'utf8').split('\n')
///       const owned = name === DEFINITION_FILE ? linesTheDefinitionOwns(lines) : []
///       for (const [index, line] of lines.entries()) {
///         if (!line.includes(lead)) continue
///         if (owned.includes(index + 1)) continue
///         findings.push(`${name}:${index + 1}: ${line.trim()}`)
///       }
///     }
///   }
///   return findings
/// }
/// ```
fn places_that_spell_the_lead() -> Vec<String> {
    // What: `LEAD_WORDS.concat()` joins the three pieces into the one text every warning begins with.
    // Why: the pieces are each not the lead on their own,
    // so this file spells it only once it is assembled.
    let lead: String = LEAD_WORDS.concat();
    // What: the crate's own folder,
    // which each source folder is joined onto.
    // Why: the walk reads a full path,
    // and a finding names the file relative to this folder.
    let root: PathBuf = crate_folder();
    // What: the sentences this guard answers,
    // empty when every place takes its lead from the constant.
    // Why: a red run must name every place at once,
    // so one run mends them all.
    let mut findings: Vec<String> = Vec::new();
    // What: `for folder in SOURCE_FOLDERS` visits the two folders the crate's source lives in.
    // Why: a warning is printed from `src/` and looked for from `tests/`,
    // so both are read.
    for folder in SOURCE_FOLDERS {
        let directory: PathBuf = root.join(folder);
        // What: `source_tree_files(&directory)` answers every regular file below that folder,
        // named relative to it, sorted, and never through a link.
        // Why: reading the folder itself means a file a later round adds is judged without this guard changing.
        let files: Vec<PathBuf> = source_tree_files(&directory).expect("read a source folder");
        // What: `for relative in &files` visits each source,
        // borrowed so the list stays whole for the length of the loop.
        // Why: each file is read and judged on its own.
        for relative in &files {
            // What: the file's path as the crate's docs name it:
            // its folder and then its name under it.
            // Why: a finding names `src/constants.rs`,
            // not the absolute path of this machine's checkout.
            let name: String = format!("{}/{}", folder, relative.to_string_lossy());
            let text: String = fs::read_to_string(directory.join(relative)).expect("read a source");
            let lines: Vec<&str> = text.lines().collect();
            // What: the lines the definition owns,
            // empty for every file but the constant's own.
            // Why: every line of every other file is judged,
            // and a file that defines nothing owns no exception.
            let mut owned: Vec<usize> = Vec::new();
            if name == DEFINITION_FILE {
                owned = lines_the_definition_owns(&lines);
            }
            // What: `lines.iter().enumerate()` pairs each line with its index,
            // counting from zero.
            // Why: a finding names a line number counted from one,
            // and the index is what the loop has.
            for (index, line) in lines.iter().enumerate() {
                if !line.contains(&lead) {
                    continue;
                }
                if owned.contains(&(index + 1)) {
                    continue;
                }
                findings.push(format!("{}:{}: {}", name, index + 1, line.trim()));
            }
        }
    }
    return findings;
}

/// What:
/// `fn read_definition()` answers the text of `DEFINITION_FILE`,
/// the file the constant is defined in.
/// Why:
/// The positive control has to show that the scan can see the text where it is allowed,
/// or a scan that found nothing anywhere would pass the check below without judging anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDefinition(): string { return readFileSync(join(crateFolder(), DEFINITION_FILE), 'utf8') }
/// ```
fn read_definition() -> String {
    // What: the declaration's file,
    // joined onto the crate's own folder.
    // Why: the read below needs a path to open.
    let path: PathBuf = crate_folder().join(Path::new(DEFINITION_FILE));
    return fs::read_to_string(&path).expect("read the file the constant is defined in");
}

/// `#[test]` makes `the_scan_sees_the_lead_where_the_definition_puts_it` a check of this crate:
/// the positive control of the scan below,
/// which fails unless the file the constant is defined in holds both the assembled lead and the declaration line.
/// Why:
/// A scan whose search text was mistyped,
/// or whose walk read no file,
/// would report no finding and look like a pass.
#[test]
fn the_scan_sees_the_lead_where_the_definition_puts_it() {
    let lead: String = LEAD_WORDS.concat();
    let definition: String = read_definition();
    assert!(
        definition.contains(&lead),
        "the file that defines the warning lead does not hold the words this guard assembles ({lead:?}), so the guard would pass without judging anything"
    );
    assert!(
        definition.contains(DEFINITION_START),
        "the file that defines the warning lead does not hold its declaration ({DEFINITION_START:?}), so no line could be told apart from a second copy"
    );
}

/// `#[test]` makes `every_warning_takes_its_lead_from_the_one_constant` a check of this crate:
/// it fails when any line of the crate's source spells the warning lead outside the constant's own definition.
/// Why:
/// One constant is what makes every warning's first words change together,
/// and a place that typed them again would print the same line while being moved by nothing.
#[test]
fn every_warning_takes_its_lead_from_the_one_constant() {
    let findings: Vec<String> = places_that_spell_the_lead();
    assert!(
        findings.is_empty(),
        "{} line(s) spell the warning lead outside the constant's own definition in {DEFINITION_FILE}, so take the words from `crate::constants::WARNING_LEAD` instead:\n{}",
        findings.len(),
        findings.join("\n")
    );
}

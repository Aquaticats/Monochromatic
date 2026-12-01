//! What:
//! The check that every warning this crate prints takes its lead from one constant,
//! `crate::constants::WARNING_LEAD`.
//! It reads the crate's own source,
//! finds every line that spells the warning lead whole,
//! and fails when a line does so outside the constant's own definition.
//! Why:
//! A warning is picked out of a run's standard error by its lead,
//! and a control elsewhere in the crate builds the line it looks for from that constant.
//! A new warning that typed the words again would print the same line while leaving that constant behind,
//! so a change to the constant would move some warnings and not others,
//! and nothing would say so.
//! This file is that saying:
//! it is the one place that judges every emitter at once,
//! so a round that adds a warning cannot forget the rule.
//! The words are never typed here,
//! not even as the text this check searches for:
//! `LEAD_WORDS` holds them in three pieces,
//! because a check that typed them whole would be the second copy it exists to find.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const LEAD_WORDS = ['cargo-shadow:', ' warning:', ' ']
//! const DEFINITION_FILE = 'src/constants.rs'
//! const files: string[] = rustFilesUnder('src').concat(rustFilesUnder('tests'))
//! const findings: string[] = []
//! for (const file of files) {
//!   for (const [index, line] of linesOf(file).entries()) {
//!     if (!line.includes(LEAD_WORDS.join(''))) continue
//!     if (file === DEFINITION_FILE && isTheConstantsOwnLine(index)) continue
//!     findings.push(`${file}:${index + 1}: ${line.trim()}`)
//!   }
//! }
//! expect(findings).toEqual([])
//! ```

/// Imports the operating-system string type,
/// which compares a file's extension without assuming the name is UTF-8.
use std::ffi::OsStr;
/// Imports the file-system module,
/// which reads a folder's entries and a file's bytes.
use std::fs;
/// Imports the borrowed, unsized path type.
/// Its owning sibling is `PathBuf`,
/// which the walk below builds for each file it finds.
use std::path::Path;
/// Imports the owning path type.
/// The sibling `&Path` is a borrowed view that cannot outlive the walk's stack frame,
/// and the collected list outlives it.
use std::path::PathBuf;

/// What:
/// `const LEAD_WORDS: [&str; 3] = ["cargo-shadow:", " warning:", " "];` is the warning lead in three pieces:
/// the program's name,
/// the word that marks the line as a warning,
/// and the space between that word and the sentence.
/// `[&str; 3]` is a fixed-size array of borrowed string slices (siblings: `Vec<&str>`, which can grow, and `&[&str]`, a
/// borrowed view of either);
/// the list is the same on every run,
/// so its length is part of its type.
/// Why:
/// The lead is what this check forbids every other line of the crate to spell,
/// so it is assembled from pieces here rather than written whole:
/// a check that held the whole text would be the second copy it exists to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEAD_WORDS = ['cargo-shadow:', ' warning:', ' ']
/// ```
const LEAD_WORDS: [&str; 3] = ["cargo-shadow:", " warning:", " "];

/// What:
/// `const DEFINITION_FILE: &str = "src/constants.rs";` is the one file allowed to spell the lead,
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
/// `const DEFINITION_START: &str = "pub(crate) const WARNING_LEAD";` is the beginning of the declaration line in
/// `DEFINITION_FILE` that defines the lead.
/// Why:
/// The check has to find the definition to tell its own lines from a second copy in the same file,
/// and this is the one place the declaration's first words are stated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFINITION_START = 'pub(crate) const WARNING_LEAD'
/// ```
const DEFINITION_START: &str = "pub(crate) const WARNING_LEAD";

/// What:
/// `const SOURCE_FOLDERS: [&str; 2] = ["src", "tests"];` names the two folders the crate's source lives in,
/// as paths relative to the crate's folder.
/// `[&str; 2]` is a fixed-size array of borrowed string slices (siblings: `Vec<&str>` and `&[&str]`, as above).
/// Why:
/// A warning is printed from `src/` and looked for from `tests/`,
/// so both have to be read for a line that typed the words again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FOLDERS: readonly string[] = ['src', 'tests']
/// ```
const SOURCE_FOLDERS: [&str; 2] = ["src", "tests"];

/// What:
/// `fn crate_folder() -> PathBuf` answers the folder of the crate these tests belong to.
/// Why:
/// Cargo compiles this file with `CARGO_MANIFEST_DIR` set to the crate's own folder,
/// so the walk starts where the source is whatever directory the tests are started from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateFolder(): string { return process.env.CARGO_MANIFEST_DIR! }
/// ```
fn crate_folder() -> PathBuf {
    // What:     `env!("CARGO_MANIFEST_DIR")` reads one environment variable while the program is compiled and pastes its value
    //           in as a string literal, so nothing is read from the environment at run time.
    // Why:      The crate's folder is known when it is built, and every path below is joined onto it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifestDirectory: string = process.env.CARGO_MANIFEST_DIR ?? ''
    // ```
    let folder: &str = env!("CARGO_MANIFEST_DIR");

    // What:     `PathBuf::from(folder)` builds an owned path from that text; no file is touched.
    // Why:      The walk joins names onto it, which a string does not offer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pathFrom(folder)
    // ```
    return PathBuf::from(folder);
}

/// What:
/// `fn rust_files_under(directory, found)` adds every `.rs` file below `directory` to the list `found`.
/// `&Path` lends the folder for the length of the walk,
/// and `&mut Vec<PathBuf>` lends the list so this function can append to it.
/// Why:
/// The crate's source is spread over several files and folders,
/// so a list of file names here would miss the file a later round adds;
/// reading the folders means a new file is judged without this check being changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustFilesUnder(directory: string, found: string[]): void {
///   for (const entry of readdirSync(directory, { withFileTypes: true })) {
///     const full = join(directory, entry.name)
///     if (entry.isDirectory()) rustFilesUnder(full, found)
///     else if (entry.name.endsWith('.rs')) found.push(full)
///   }
/// }
/// ```
fn rust_files_under(
    directory: &Path,
    found: &mut Vec<PathBuf>,
) {
    // What:     `fs::read_dir(directory)` lists the folder's entries and hands back an iterator of them.
    // Why:      The folder is read rather than assumed, so a file added later is judged too.
    // Gotcha:   A folder that cannot be listed ends the walk with the message below rather than skipping it,
    //           because a file left out of the walk is a line no finding can name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(directory, { withFileTypes: true })
    // ```
    let entries: fs::ReadDir = fs::read_dir(directory).expect("a source folder is readable");

    // What:     `for entry in entries` visits each entry of that listing, in the order the file system gives them.
    // Why:      Each entry is either a file to judge or a folder to enter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for entry in entries {
        // What:     `entry.expect(...)` takes one listed entry out of the iterator's result, ending the walk with the message
        //           when the listing failed partway.
        // Why:      A listing that fails partway is a read this check cannot vouch for, so it must not look like a pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dirent = entry
        // ```
        let listed: fs::DirEntry = entry.expect("a folder entry is readable");

        // What:     `listed.path()` builds this entry's full path, joining the folder with its name.
        // Why:      The file test and the read below both need a full path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const full = dirent.path()
        // ```
        let full: PathBuf = listed.path();

        // What:     `full.is_dir()` asks the file system whether this path names a folder.
        // Why:      A subfolder is entered, and a file is judged by its extension.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(full).isDirectory()) { ... }
        // ```
        if full.is_dir() {
            // Borrow `&full` and `&mut found`: the walk only reads the folder and only appends to the list.
            rust_files_under(&full, found);
            continue;
        }

        // What:     `full.extension()` answers the part of the name after its last dot, when it has one.
        // Why:      Only Rust files hold code that prints;
        //           a data file beside them is not judged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const extension = full.split('.').pop()
        // ```
        let extension: Option<&OsStr> = full.extension();

        // What:     `extension == Some(OsStr::new("rs"))` asks whether that extension is the Rust source one, spelled as an
        //           operating-system string so the comparison works for a name that is not UTF-8.
        // Why:      Only `.rs` files carry this crate's code.
        // Gotcha:   `None` compares unequal here, so a path with no extension is left out without a separate test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (extension === 'rs') found.push(full)
        // ```
        if extension == Some(OsStr::new("rs")) {
            // What:     `found.push(full)` moves this file's path to the end of the collected list.
            // Why:      The caller reads every collected file once the walk is done.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push(full)
            // ```
            found.push(full);
        }
    }
}

/// What:
/// `fn lines_the_definition_owns(lines) -> Vec<usize>` answers the line numbers, counted from one, that the constant's own
/// definition holds in `DEFINITION_FILE`:
/// the declaration line and the documentation lines directly above it.
/// The parameter borrows the file's lines, so this function reads them and copies none of their text.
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
    // What:     `lines.iter().position(predicate)` answers the index of the first line the predicate accepts, or `None` when
    //           no line is accepted.
    // Why:      The documentation block is found by walking back from the declaration, so the declaration's index is where the
    //           walk starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = lines.findIndex((line) => line.trimStart().startsWith(DEFINITION_START))
    // ```
    let declaration: Option<usize> = lines.iter().position(|line| {
        // What:     `line.trim_start()` answers the line without the spaces in front of it, and `.starts_with(...)` asks
        //           whether what is left begins with the declaration's first words.
        // Why:      The declaration is not indented today, and a check that matched the indentation exactly would stop finding
        //           it after a reformat of the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return line.trimStart().startsWith(DEFINITION_START)
        // ```
        return line.trim_start().starts_with(DEFINITION_START);
    });

    // What:     `let Some(at) = declaration else { ... }` continues only when the declaration was found, binding its index,
    //           and runs the block after `else` when it was not.
    // Why:      A file with no declaration owns no line, and the positive control reports a missing declaration as its own
    //           finding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (declaration === undefined) return []
    // ```
    let Some(at) = declaration else {
        // What:     `Vec::new()` builds an empty owned list (siblings: `vec![]`, its macro, and `[]`, an empty array).
        // Why:      Nothing in this file belongs to a definition that is not there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return []
        // ```
        return Vec::new();
    };

    // What:     `vec![at + 1]` builds a one-element list holding the declaration's line number, counted from one.
    // Why:      The declaration itself spells the text it defines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = [at + 1]
    // ```
    let mut owned: Vec<usize> = vec![at + 1];

    // What:     `(0..at).rev()` counts the line indices before the declaration backwards, starting with the one nearest it.
    // Why:      Documentation lines are contiguous directly above the declaration, so the walk stops at the first line that is
    //           not one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = at - 1; index >= 0; index--) { ... }
    // ```
    for index in (0..at).rev() {
        // What:     `lines[index]` reads the line at that index, borrowed from the caller's slice, and the test asks one
        //           question of it: is it not a documentation line.
        // Why:      The documentation block ends at the first line above the declaration that is not one, and every line above
        //           that belongs to something else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = lines[index]
        // ```
        let line: &str = lines[index];

        // What:     `!line.trim_start().starts_with("///")` is true when the line, without the spaces in front of it, does not
        //           begin with the three slashes Rust uses for documentation.
        // Why:      That first non-documentation line is where the walk stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.trimStart().startsWith('///')) break
        // ```
        if !line.trim_start().starts_with("///") {
            break;
        }

        // What:     `owned.push(index + 1)` adds this documentation line's number to the owned list.
        // Why:      A documentation line may spell the text it documents, as this constant's does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // owned.push(index + 1)
        // ```
        owned.push(index + 1);
    }

    // What:     `return owned;` hands the whole list back to the caller and ends this function here.
    // Why:      The caller asks each candidate line whether its number is in this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owned
    // ```
    return owned;
}

/// What:
/// `fn places_that_spell_the_lead() -> Vec<String>` answers one sentence per line of the crate's source that spells the
/// warning lead, outside the constant's own definition,
/// naming the file, the line number and the line itself.
/// Why:
/// The finding has to say where to go,
/// and a count alone would leave a reader searching every file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesThatSpellTheLead(): string[] {
///   const lead = LEAD_WORDS.join('')
///   const root = crateFolder()
///   const files: string[] = []
///   for (const folder of SOURCE_FOLDERS) rustFilesUnder(join(root, folder), files)
///   files.sort()
///   const findings: string[] = []
///   for (const file of files) {
///     const relative = relative(root, file)
///     const lines = readFileSync(file, 'utf8').split('\n')
///     const owned = relative === DEFINITION_FILE ? linesTheDefinitionOwns(lines) : []
///     for (const [index, line] of lines.entries()) {
///       if (!line.includes(lead)) continue
///       if (owned.includes(index + 1)) continue
///       findings.push(`${relative}:${index + 1}: ${line.trim()}`)
///     }
///   }
///   return findings
/// }
/// ```
fn places_that_spell_the_lead() -> Vec<String> {
    // What:     `LEAD_WORDS.concat()` joins the three pieces into the one text every warning begins with.
    // Why:      The pieces are each not the lead on their own, so this file spells it only once it is assembled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lead = LEAD_WORDS.join('')
    // ```
    let lead: String = LEAD_WORDS.concat();

    // What:     `crate_folder()` answers the crate's own folder, which every path below is built from.
    // Why:      The walk and the relative path in a finding both start there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = crateFolder()
    // ```
    let root: PathBuf = crate_folder();

    // What:     `Vec::new()` builds an empty owned list of file paths.
    // Why:      The walk fills it with every Rust file of the two source folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = []
    // ```
    let mut files: Vec<PathBuf> = Vec::new();

    // What:     `for folder in SOURCE_FOLDERS` visits the two folder names the crate's source lives in.
    // Why:      A warning is printed from `src/` and looked for from `tests/`, so both are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const folder of SOURCE_FOLDERS) { ... }
    // ```
    for folder in SOURCE_FOLDERS {
        // What:     `root.join(folder)` builds the path of that folder inside the crate.
        // Why:      The walk needs a full path to list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = join(root, folder)
        // ```
        let directory: PathBuf = root.join(folder);

        // Borrow `&directory` and `&mut files`: the walk only reads the folder and only appends to the list.
        rust_files_under(&directory, &mut files);
    }

    // What:     `files.sort()` orders the collected paths.
    // Why:      A folder's listing order is the file system's, and a finding list that reordered between runs would make two
    //           red runs hard to compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // files.sort()
    // ```
    files.sort();

    // What:     `Vec::new()` builds the empty list of findings this function answers.
    // Why:      Every file below adds its own findings to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings: string[] = []
    // ```
    let mut findings: Vec<String> = Vec::new();

    // What:     `for file in &files` visits each collected path, borrowed so the list stays whole for the length of the loop.
    // Why:      Each file is read and judged on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of files) { ... }
    // ```
    for file in &files {
        // What:     `file.strip_prefix(&root)` answers the path without the crate folder in front of it, ending with a
        //           message when the folder is not in front of it at all.
        // Why:      A finding names the file the way the crate's own docs do (`src/constants.rs`), and that form is this
        //           relative path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = relativeTo(root, file)
        // ```
        let relative: &Path = file
            .strip_prefix(&root)
            .expect("every collected file was found under the crate folder");

        // What:     `fs::read_to_string(file)` reads the whole file as UTF-8 text.
        // Why:      The check looks for one text on every line, and a line-oriented read needs the whole file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(file, 'utf8')
        // ```
        let text: String = fs::read_to_string(file).expect("a source file is readable");

        // What:     `text.lines()` splits the text into lines and `.collect()` gathers them into a list, each line borrowed
        //           from `text`.
        // Why:      The finding names a line number, which only a line-oriented read can give.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = text.split('\n')
        // ```
        let lines: Vec<&str> = text.lines().collect();

        // What:     `Vec::new()` builds the list of lines the definition owns, empty for every file but the definition's own.
        // Why:      Every line of every other file is judged, and a file that defines nothing owns no exception.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let owned: number[] = []
        // ```
        let mut owned: Vec<usize> = Vec::new();

        // What:     `relative == Path::new(DEFINITION_FILE)` asks whether this is the one file the constant is defined in.
        // Why:      Only that file owns lines that may spell the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (relative === DEFINITION_FILE) { ... }
        // ```
        if relative == Path::new(DEFINITION_FILE) {
            // Borrow `&lines`: lends the file's lines to the helper without giving them away.
            owned = lines_the_definition_owns(&lines);
        }

        // What:     `lines.iter().enumerate()` pairs each line with its index, counting from zero.
        // Why:      A finding names a line number, counted from one, and the index is what the loop has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [index, line] of lines.entries()) { ... }
        // ```
        for (index, line) in lines.iter().enumerate() {
            // What:     `line.contains(&lead)` asks whether this line holds the assembled lead anywhere in it.
            // Why:      A warning may begin the line or follow an indentation, and both are the same finding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!line.includes(lead)) continue
            // ```
            if !line.contains(&lead) {
                continue;
            }

            // What:     `owned.contains(&(index + 1))` asks whether this line is one the constant's own definition owns.
            // Why:      The declaration and its documentation must be able to spell the text they define.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (owned.includes(index + 1)) continue
            // ```
            if owned.contains(&(index + 1)) {
                continue;
            }

            // What:     `format!(...)` builds the finding's sentence, naming the file, its line number and the line itself.
            // Why:      A reader of a red run has to reach the line without searching the crate for the words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // findings.push(`${relative}:${index + 1}: ${line.trim()}`)
            // ```
            findings.push(format!(
                "{}:{}: {}",
                relative.display(),
                index + 1,
                line.trim()
            ));
        }
    }

    // What:     `return findings;` hands the whole list back to the caller and ends this function here.
    // Why:      The test answers with the places to mend, and an empty list is a pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return findings
    // ```
    return findings;
}

/// What:
/// `fn read_definition() -> String` answers the text of `DEFINITION_FILE`,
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
    // What:     `crate_folder().join(DEFINITION_FILE)` builds the full path of the file the constant is defined in.
    // Why:      The read below needs a path, and the crate's own folder is where the file is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(crateFolder(), DEFINITION_FILE)
    // ```
    let path: PathBuf = crate_folder().join(DEFINITION_FILE);

    // What:     `fs::read_to_string(&path)` reads that file as UTF-8 text.
    // Why:      The control looks for the assembled lead in it, and for the declaration line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readFileSync(path, 'utf8')
    // ```
    return fs::read_to_string(&path).expect("the file the constant is defined in is readable");
}

/// What:
/// `#[test] fn the_scan_sees_the_lead_where_the_definition_puts_it()` is the positive control of the check below:
/// it fails unless the file the constant is defined in holds both the assembled lead and the declaration line.
/// Why:
/// A scan whose search text was mistyped,
/// or whose walk read no file,
/// would report no finding and look like a pass;
/// this control makes such a scan red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the scan sees the lead where the definition puts it', () => {
///   const lead = LEAD_WORDS.join('')
///   const definition = readDefinition()
///   expect(definition).toContain(lead)
///   expect(definition).toContain(DEFINITION_START)
/// })
/// ```
#[test]
fn the_scan_sees_the_lead_where_the_definition_puts_it() {
    // What:     `LEAD_WORDS.concat()` joins the three pieces into the text the scan searches for.
    // Why:      The control has to look for exactly what the scan looks for, and both assemble it the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lead = LEAD_WORDS.join('')
    // ```
    let lead: String = LEAD_WORDS.concat();

    // What:     `read_definition()` answers the text of the file the constant is defined in.
    // Why:      Both assertions below read that one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const definition = readDefinition()
    // ```
    let definition: String = read_definition();

    // What:     `definition.contains(&lead)` asks whether that text holds the words this check searches for.
    // Why:      If it does not, the assembled search text and the constant have drifted apart, and every empty finding below
    //           would be meaningless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(definition).toContain(lead)
    // ```
    assert!(
        definition.contains(&lead),
        "the file that defines the warning lead does not hold the words this check assembles ({lead:?}); the check would pass without judging anything"
    );

    // What:     `definition.contains(DEFINITION_START)` asks whether that text holds the declaration line's beginning.
    // Why:      The check skips exactly the lines the declaration owns, and a file without the declaration would own none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(definition).toContain(DEFINITION_START)
    // ```
    assert!(
        definition.contains(DEFINITION_START),
        "the file that defines the warning lead does not hold its declaration ({DEFINITION_START:?}), so no line could be told apart from a second copy"
    );
}

/// What:
/// `#[test] fn every_warning_takes_its_lead_from_the_one_constant()` fails when any line of the crate's source spells the
/// warning lead outside the constant's own definition.
/// Why:
/// One constant is what makes every warning's first words change together,
/// and a place that typed them again would print the same line while being moved by nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every warning takes its lead from the one constant', () => {
///   expect(placesThatSpellTheLead()).toEqual([])
/// })
/// ```
#[test]
fn every_warning_takes_its_lead_from_the_one_constant() {
    // What:     `places_that_spell_the_lead()` answers one sentence per line that spells the lead outside the definition.
    // Why:      An empty list is a pass, and every entry is a place to mend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings = placesThatSpellTheLead()
    // ```
    let findings: Vec<String> = places_that_spell_the_lead();

    // What:     `assert!(findings.is_empty(), message)` fails with the message when the list holds anything.
    // Why:      The message names every place at once, so one red run mends them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(findings).toEqual([])
    // ```
    assert!(
        findings.is_empty(),
        "{} line(s) spell the warning lead outside the constant's own definition in {DEFINITION_FILE}; take the words from `crate::constants::WARNING_LEAD` instead:\n{}",
        findings.len(),
        findings.join("\n")
    );
}

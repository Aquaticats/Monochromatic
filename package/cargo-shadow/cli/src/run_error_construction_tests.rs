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
//! Neither does a mention that stands where a pattern stands,
//! because matching a variant is not reaching the state it describes,
//! and neither does a construction written in a file of controls,
//! which no run reaches (L-4 of the second-pass read of `0.1.5-alpha.31`).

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
/// `fn lines_that_construct(text: &str, written: &str) -> Vec<usize>` is the number of every line of a source that writes
/// `written` in code,
/// counting from one.
/// Why:
/// A comment and a string literal can spell a constructor without making one,
/// and a guard that counted either would certify a variant nothing ever builds.
/// The walk keeps three states:
/// whether it is inside a block comment (Rust's block comments nest, so they are counted),
/// whether it is inside a string literal or a character literal,
/// and whether the rest of the line after a `//` is prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesThatConstruct = (text: string, written: string): number[] => { const found: number[] = []; let depth = 0; let quote: string | undefined; let line = 1; let standing = ''; for (let i = 0; i < text.length; i += 1) { const c = text[i]; const next = text[i + 1]; if (c === '\n') { if (standing.includes(written)) found.push(line); standing = ''; line += 1; continue } if (depth > 0) { if (c === '/' && next === '*') { depth += 1; i += 1 } else if (c === '*' && next === '/') { depth -= 1; i += 1 } continue } if (quote !== undefined) { if (c === '\\') { i += 1; continue } if (c === quote) { quote = undefined } continue } if (c === '/' && next === '/') { break } if (c === '/' && next === '*') { depth = 1; i += 1; continue } if (c === '"' || c === "'") { quote = c; continue } standing += c } if (standing.includes(written)) found.push(line); return found }
/// ```
fn lines_that_construct(
    text: &str,
    written: &str,
) -> Vec<usize> {
    // What: `found` is the line numbers this walk collects, counted from one.
    // Why: a place is named by its line, and the walk visits the text once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: number[] = []
    // ```
    let mut found: Vec<usize> = Vec::new();
    // What: `depth` is how many block comments the walk is inside, since Rust's block comments nest.
    // Why: a spelling inside one is prose, and a spelling between two of them is code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let depth = 0
    // ```
    let mut depth: usize = 0;
    // What: `quote` is the character of the string or character literal the walk is inside, and nothing outside one.
    // Why: `"RunError::Io"` is a text and not a constructor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let quote: string | undefined
    // ```
    let mut quote: Option<char> = None;
    // What: `standing` is the part of the current line the compiler reads as code.
    // Why: the spelling is looked for there and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let standing = ''
    // ```
    let mut standing: String = String::new();
    // What: `number` is the number of the line the walk is on, counted from one.
    // Why: a finding names a line, and the walk has its bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let number = 1
    // ```
    let mut number: usize = 1;
    // What: `characters` is the text as characters with their positions, so the walk can look one ahead.
    // Why: two of the states are entered by a pair of characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...text]
    // ```
    let characters: Vec<(usize, char)> = text.char_indices().collect();
    // What: `at` is the position of the walk in that list.
    // Why: a pair of characters moves it twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0
    // ```
    let mut at: usize = 0;
    while at < characters.len() {
        // What: `next` is the character after this one, or nothing at the end of the text.
        // Why: the pair `/*` and the pair `//` and an escape are read from two characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = characters[at + 1]?.[1]
        // ```
        let next: Option<char> = characters.get(at + 1).map(|pair| {
            return pair.1;
        });
        // What: `character` is the character under the walk.
        // Why: every state is entered and left by one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = characters[at][1]
        // ```
        let character: char = characters[at].1;
        if character == '\n' {
            if a_constructor_stands_in(&standing, written) {
                found.push(number);
            }
            standing.clear();
            number += 1;
            at += 1;
            continue;
        }
        if depth > 0 {
            if character == '/' && next == Some('*') {
                depth += 1;
                at += 2;
                continue;
            }
            if character == '*' && next == Some('/') {
                depth -= 1;
                at += 2;
                continue;
            }
            at += 1;
            continue;
        }
        if let Some(open) = quote {
            if character == '\\' {
                at += 2;
                continue;
            }
            if character == open {
                quote = None;
            }
            at += 1;
            continue;
        }
        if character == '/' && next == Some('/') {
            // What: `while` moves the walk to the end of this line, which is where the comment it opened ends.
            // Why: everything after `//` is prose, and the line's answer is decided at its line feed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (at < characters.length && characters[at][1] !== '\n') at += 1
            // ```
            while at < characters.len() && characters[at].1 != '\n' {
                at += 1;
            }
            continue;
        }
        if character == '/' && next == Some('*') {
            depth = 1;
            at += 2;
            continue;
        }
        if character == '"' || character == '\'' {
            quote = Some(character);
            at += 1;
            continue;
        }
        standing.push(character);
        at += 1;
    }
    if a_constructor_stands_in(&standing, written) {
        found.push(number);
    }
    return found;
}

/// What:
/// `fn a_pattern_stands_before(line: &str, at: usize) -> bool` says whether the mention that starts at that byte of a line's
/// code stands where a pattern stands rather than where a value does.
/// Why:
/// A pattern spells a variant exactly as a constructor does, so a guard that counted the spelling would certify a variant no
/// run reaches (L-4 of the second-pass read of `0.1.5-alpha.31`).
/// Five shapes are read here:
/// a mention before the line's first `=>` is the arm's pattern;
/// a mention after an `@` binds the whole error with a pattern;
/// a mention after `if let` or `while let` is that binding's pattern;
/// a mention that the line binds with a `let` and an `=` after it is the same;
/// and a mention inside a `matches!` whose parenthesis is still open is one of the patterns it compares with.
/// What it does not read:
/// an arm whose pattern opens a `{` on a line of its own and binds nothing with `@`,
/// which no line of this crate's source has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPatternStandsBefore = (line: string, at: number): boolean => { const arrow = line.indexOf('=>'); if (arrow !== -1 && at < arrow) return true; const before = line.slice(0, at).trimEnd(); if (before.endsWith('@')) return true; if (before.endsWith('let')) return true; if (before.includes('let ') && line.slice(at).includes('=')) return true; const opened = line.slice(0, at).lastIndexOf('matches!('); if (opened !== -1) { const inside = line.slice(opened, at); if (inside.split('(').length > inside.split(')').length) return true } return false }
/// ```
fn a_pattern_stands_before(
    line: &str,
    at: usize,
) -> bool {
    // What: `arrow` is where the line's first `=>` stands, and that arm's pattern ends there.
    // Why: everything before it on that line is matched against, and everything after it is computed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrow = line.indexOf('=>')
    // ```
    if let Some(arrow) = line.find("=>")
        && at < arrow
    {
        return true;
    }
    // What: `before` is this line's code up to the mention, without the spaces before it.
    // Why: the two shapes below stand immediately before the variant's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = line.slice(0, at).trimEnd()
    // ```
    let before: &str = line[..at].trim_end();
    if before.ends_with('@') || before.ends_with("let") {
        return true;
    }
    // What: `bound` is where the nearest `let` before the mention stands, and nothing when the line binds nothing.
    // Why: a mention between a `let` and the `=` that follows it is the pattern the binding matches with, and one after
    // that `=` is the value it takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = before.lastIndexOf('let ')
    // ```
    if let Some(bound) = before.rfind("let ") {
        // What: `after_the_let` is the line from the end of that `let` to the mention.
        // Why: an `=` among those characters puts the mention after the binding's own separator, where a value stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const afterTheLet = before.slice(bound + 'let '.length); if (!afterTheLet.includes('=')) return true
        // ```
        let after_the_let: &str = &before[bound + "let ".len()..];
        if !after_the_let.contains('=') {
            return true;
        }
    }
    // What: `opened` is where the nearest `matches!(` before the mention stands, and nothing when there is none.
    // Why: the second argument of `matches!` is a pattern, and its first is an expression that may hold a constructor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = line.slice(0, at).lastIndexOf('matches!(')
    // ```
    if let Some(opened) = line[..at].rfind("matches!(") {
        // What: `inside` is that call from its opening to the mention, and it is still open when it holds more `(` than `)`
        // after the call's own parenthesis.
        // Why: a closed call's argument is behind the mention, so the mention is a sibling of it and not inside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inside = line.slice(opened, at); if (inside.split('(').length > inside.split(')').length) return true
        // ```
        let inside: &str = &line[opened..at];
        if inside.matches('(').count() > inside.matches(')').count() {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn a_constructor_stands_in(line: &str, written: &str) -> bool` says whether this line's code writes `written` where a value
/// stands.
/// Why:
/// A line can hold two mentions of one variant, a pattern and a value,
/// so each is judged on its own and one value on the line is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aConstructorStandsIn = (line: string, written: string): boolean => { let from = 0; while (true) { const found = line.indexOf(written, from); if (found === -1) return false; if (!aPatternStandsBefore(line, found)) return true; from = found + written.length } }
/// ```
fn a_constructor_stands_in(
    line: &str,
    written: &str,
) -> bool {
    // What: `from` is the byte of this line the search continues at.
    // Why: a second mention of the same variant is judged on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let from = 0
    // ```
    let mut from: usize = 0;
    while let Some(found) = line[from..].find(written) {
        // What: `at` is where this mention starts in the line, which is what the pattern test needs.
        // Why: `find` on a slice counts from that slice's start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = from + found
        // ```
        let at: usize = from + found;
        if !a_pattern_stands_before(line, at) {
            return true;
        }
        from = at + written.len();
    }
    return false;
}

/// What:
/// `fn places_that_construct(variant: &str) -> Vec<String>` is one sentence per line of the crate's shipped code,
/// outside the definition's own file,
/// that writes `RunError::<variant>` in code.
/// Why:
/// A variant nothing constructs is a message about a state the code cannot reach,
/// and the finding has to say where the constructor would go if there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placesThatConstruct = (variant: string): string[] => { const root = crateFolder(); const directory = join(root, SOURCE_FOLDER); const sources = sourceTreeFiles(directory).map((relative) => [`${SOURCE_FOLDER}/${relative}`, readFileSync(join(directory, relative), 'utf8')]); return placesThatConstructIn(variant, sources) }
/// ```
fn places_that_construct(variant: &str) -> Vec<String> {
    return places_that_construct_in(variant, &the_crates_sources());
}

/// What:
/// `fn is_a_test_file(name: &str) -> bool` says whether this source is a control's rather than shipped code.
/// Why:
/// A construction written in a control is a construction no run reaches,
/// and this crate names every file of controls `*_tests.rs` and keeps them beside the file they control
/// (L-4 of the second-pass read of `0.1.5-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isATestFile = (name: string): boolean => name.endsWith('_tests.rs') || name.startsWith('src/test_scratch/')
/// ```
fn is_a_test_file(name: &str) -> bool {
    return name.ends_with("_tests.rs") || name.starts_with("src/test_scratch/");
}

/// What:
/// `fn places_that_construct_in(variant: &str, sources: &[(String, String)]) -> Vec<String>` is one sentence per line of
/// these sources,
/// outside the definition's own file and outside the files of controls,
/// that writes `RunError::<variant>` where a value stands.
/// Why:
/// The crate's own text and a planted one are read by the same walk,
/// so a control can show what the walk refuses without a file on the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placesThatConstructIn = (variant: string, sources: [string, string][]): string[] => { const written = `RunError::${variant}`; const found: string[] = []; for (const [name, text] of sources) { if (name === DEFINITION_FILE) continue; for (const line of linesThatConstruct(text, written)) found.push(`${name}:${line}`) } return found }
/// ```
fn places_that_construct_in(
    variant: &str,
    sources: &[(String, String)],
) -> Vec<String> {
    // What: `written` is the path a constructor of this variant spells: the type's name, `::`, and the variant's own name.
    // Why: the search is for that spelling and not for the variant's name alone, which a field could hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = `RunError::${variant}`
    // ```
    let written: String = format!("RunError::{variant}");
    // What: `found` is one place per line that writes it in code.
    // Why: one is enough, and the guard reports none as the finding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = []
    // ```
    let mut found: Vec<String> = Vec::new();
    for (name, text) in sources {
        if name == DEFINITION_FILE || is_a_test_file(name) {
            continue;
        }
        for line in lines_that_construct(text, &written) {
            found.push(format!("{name}:{line}"));
        }
    }
    return found;
}

/// A variant that is only matched, and one that is only built in a test file, are both refused:
/// the guard counts a construction in shipped code and nothing else.
///
/// The two states are planted here rather than made in the crate's own source,
/// because a variant removed from the tree to be measured would fail the build the guard runs in.
/// The positive control beside them is one real construction,
/// which the walk has to find at the line it stands on,
/// so an empty answer means "no constructor" and not "the walk read nothing".
#[test]
fn a_variant_that_is_only_matched_or_only_built_in_a_test_is_not_constructed() {
    // What: `only_matched` is a shipped file whose one mention of the variant is a match arm's pattern, and a test file
    // beside it that builds the variant.
    // Why: both are the states the finding names, and no line of either is a construction in shipped code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const onlyMatched: [string, string][] = [['src/a_shipped_file.rs', '...match error { error @ RunError::Io { .. } => 1 ...'], ['src/a_shipped_file_tests.rs', '...RunError::Io(...)']]
    // ```
    let only_matched: [(String, String); 2] = [
        (
            String::from("src/a_shipped_file.rs"),
            String::from(
                "fn answered(error: RunError) -> u8 {\n    return match error {\n        error @ RunError::Io { .. } => 1,\n        _ => 0,\n    };\n}\n",
            ),
        ),
        (
            String::from("src/a_shipped_file_tests.rs"),
            String::from(
                "fn built() -> RunError {\n    return RunError::Io(std::io::Error::other(\"a control\"));\n}\n",
            ),
        ),
    ];
    assert_eq!(
        places_that_construct_in("Io", &only_matched),
        Vec::<String>::new(),
        "a mention in a match arm's pattern and a construction in a test file are no shipped construction"
    );
    // What: `constructed` is a shipped file that builds the variant on its second line, and the test file beside it again.
    // Why: the positive control shows the walk finds a real construction at its line, so the empty answer above is a
    // judgement and not a walk that read nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const constructed: [string, string][] = [['src/a_shipped_file.rs', 'fn built() -> RunError {\n    RunError::Io(...)\n}'], ['src/a_shipped_file_tests.rs', '...']]
    // ```
    let constructed: [(String, String); 2] = [
        (
            String::from("src/a_shipped_file.rs"),
            String::from(
                "fn built() -> RunError {\n    return RunError::Io(std::io::Error::other(\"a control\"));\n}\n",
            ),
        ),
        (
            String::from("src/a_shipped_file_tests.rs"),
            String::from(
                "fn also_built() -> RunError {\n    return RunError::Io(std::io::Error::other(\"a control\"));\n}\n",
            ),
        ),
    ];
    assert_eq!(
        places_that_construct_in("Io", &constructed),
        vec![String::from("src/a_shipped_file.rs:2")],
        "the construction in the shipped file is the one place, and the test file's own is not"
    );
    // What: `bound_in_a_condition` is a shipped file whose one mention of the variant is inside an `if let` pattern, and
    // `bound_to_a_name` one whose mention is the value a `let` takes.
    // Why: the two stand either side of the `=` a binding carries, so the guard's rule about a `let` is shown in both
    // directions, and a rule that read the whole line as a pattern would fail the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundInACondition: [string, string][] = [['src/a_shipped_file.rs', 'if let Err(RunError::Io(..)) = result {'], ['src/another_shipped_file.rs', 'let kept = RunError::Io(...)']]
    // ```
    let bound_in_a_condition: [(String, String); 2] = [
        (
            String::from("src/a_shipped_file.rs"),
            String::from(
                "fn answered(result: Result<(), RunError>) -> bool {\n    return matches!(result, Err(RunError::Io(..)));\n}\n",
            ),
        ),
        (
            String::from("src/another_shipped_file.rs"),
            String::from(
                "fn kept(error: std::io::Error) -> RunError {\n    let kept: RunError = RunError::Io(error);\n    return kept;\n}\n",
            ),
        ),
    ];
    assert_eq!(
        places_that_construct_in("Io", &bound_in_a_condition),
        vec![String::from("src/another_shipped_file.rs:2")],
        "a mention inside a `matches!` pattern is no construction, and the value a `let` takes is one"
    );
    // What: `verdict` is what the guard would report for a variant built by nothing in `only_matched`.
    // Why: the guard fails on a name in that answer, so this is the guard's failure itself and not a second
    // reading of its condition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = variantsWithNoConstructor(['Io'], onlyMatched)
    // ```
    let verdict: Vec<String> =
        variants_with_no_constructor(&[String::from("Io")], &only_matched);
    assert_eq!(
        verdict,
        vec![String::from("Io")],
        "the guard fails for a variant that is only matched and only built in a test file, and names it"
    );
    // What: `built` is what the guard would report for the same variant where a shipped line builds it.
    // Why: it is the positive control: the same judgement answers nothing, so the answer above is a judgement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const built = variantsWithNoConstructor(['Io'], constructed)
    // ```
    let built: Vec<String> = variants_with_no_constructor(&[String::from("Io")], &constructed);
    assert_eq!(
        built,
        Vec::<String>::new(),
        "the guard reports nothing for a variant a shipped line builds"
    );
}

/// What:
/// `fn the_crates_sources() -> Vec<(String, String)>` is every regular file below the crate's `src/`, sorted, never through
/// a link,
/// named the way the crate's docs name it and read whole.
/// Why:
/// The walk reads a folder rather than a list, so a file a later split adds is judged without the guard changing,
/// and a control plants its own list here instead of a file on the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCratesSources = (): [string, string][] => sourceTreeFiles(join(crateFolder(), SOURCE_FOLDER)).map((relative) => [`${SOURCE_FOLDER}/${relative}`, readFileSync(join(crateFolder(), SOURCE_FOLDER, relative), 'utf8')])
/// ```
fn the_crates_sources() -> Vec<(String, String)> {
    // What: `directory` is the folder the crate's shipped code lives in.
    // Why: the walk takes a folder, and each file is named relative to this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(crateFolder(), SOURCE_FOLDER)
    // ```
    let directory: PathBuf = crate_folder().join(SOURCE_FOLDER);
    // What: `files` is every regular file below that folder, sorted and never through a link.
    // Why: the walk is the crate's one, so a guard that listed files itself cannot stop reading a folder a split adds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = sourceTreeFiles(directory)
    // ```
    let files: Vec<PathBuf> =
        source_tree_files(&directory).expect("read the crate's source folder");
    // What: `sources` is one entry per file: the name the crate's docs give it and its whole text.
    // Why: the walk above reaches the disk and the judgement below is the same for a planted list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources: [string, string][] = files.map((relative) => [`${SOURCE_FOLDER}/${relative}`, readFileSync(join(directory, relative), 'utf8')])
    // ```
    let mut sources: Vec<(String, String)> = Vec::new();
    for relative in files {
        // What: `name` is the file as the crate's docs name it: the folder and then its name under it.
        // Why: the definition's own file is skipped by that name, and a finding names the same shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = `${SOURCE_FOLDER}/${relative}`
        // ```
        let name: String = format!("{SOURCE_FOLDER}/{}", relative.display());
        // What: `text` is the file's whole text.
        // Why: the walk of comments and literals reads a file at once, because a block comment may span lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(join(directory, relative), 'utf8')
        // ```
        let text: String = fs::read_to_string(directory.join(&relative)).expect("read a source");
        sources.push((name, text));
    }
    return sources;
}

/// What:
/// `fn variants_with_no_constructor(variants: &[String], sources: &[(String, String)]) -> Vec<String>` is the guard's own
/// judgement: the name of every variant of these that no shipped line of these sources builds.
/// Why:
/// The guard fails on a name in this answer, and a control asserts this answer for a planted variant, so the failure the
/// guard would report is the thing under test rather than a second copy of its condition
/// (L-4 of the second-pass read of `0.1.5-alpha.31`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variantsWithNoConstructor = (variants: string[], sources: [string, string][]): string[] => variants.filter((variant) => placesThatConstructIn(variant, sources).length === 0)
/// ```
fn variants_with_no_constructor(
    variants: &[String],
    sources: &[(String, String)],
) -> Vec<String> {
    // What: `unconstructed` collects the names nothing builds.
    // Why: the guard's answer is a list, so one run names every variant that needs a constructor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unconstructed: string[] = []
    // ```
    let mut unconstructed: Vec<String> = Vec::new();
    for variant in variants {
        if places_that_construct_in(variant, sources).is_empty() {
            unconstructed.push(variant.clone());
        }
    }
    return unconstructed;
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
    // What: `sources` is every file of the crate's shipped code, named and read once for all the variants.
    // Why: the judgement below is the one a control makes over planted sources, so both read the same list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = theCratesSources()
    // ```
    let sources: Vec<(String, String)> = the_crates_sources();
    // What: `unconstructed` is one name per variant that no shipped line builds.
    // Why: the assertion names every such variant at once, so one run mends them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unconstructed: string[] = variantsWithNoConstructor(variants, sources)
    // ```
    let unconstructed: Vec<String> = variants_with_no_constructor(&variants, &sources);
    assert!(
        unconstructed.is_empty(),
        "these variants of RunError are written in no shipped line of the crate, so their messages describe a state no run reaches: {unconstructed:?} (the definition is {DEFINITION_FILE}, and every other file below {SOURCE_FOLDER}/ was read)"
    );
}

/// A comment and a string literal can spell a constructor without making one,
/// and a guard that counted either would certify a variant no run can build.
/// The walk keeps the three states that tell them apart:
/// a block comment, which nests,
/// a string or character literal,
/// and the prose after a `//`.
#[test]
fn a_spelling_inside_a_comment_or_a_literal_is_no_constructor() {
    // What: `written` is the spelling this control looks for in every fixture below.
    // Why: it is the shape a real constructor has, so the fixture's other lines differ from it in one way each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = 'RunError::Io'
    // ```
    let written: &str = "RunError::Io";
    // What: `answers` is one fixture text and the line numbers a real constructor stands on in it.
    // Why: each state of the walk has a fixture, and the line numbers say the walk found exactly the code's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers: [string, number[]][] = [...]
    // ```
    let answers: [(&str, Vec<usize>); 4] = [
        (
            "let error: RunError = RunError::Io(io::Error::other(\"x\"));\n",
            vec![1],
        ),
        (
            "// RunError::Io is built by the caller\nlet other: u8 = 1;\n",
            Vec::new(),
        ),
        (
            "/* RunError::Io\n   is built by the caller */\nlet other: u8 = 1;\n",
            Vec::new(),
        ),
        (
            "let text: &str = \"RunError::Io\";\nlet other: u8 = 1;\n",
            Vec::new(),
        ),
    ];
    for (text, wanted) in answers {
        let found: Vec<usize> = lines_that_construct(text, written);
        assert_eq!(
            found, wanted,
            "the walk names the code's line and no line of a comment or a literal: {text:?}"
        );
    }
}

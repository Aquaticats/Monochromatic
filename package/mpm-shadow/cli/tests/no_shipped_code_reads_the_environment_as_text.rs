//! What:
//! The check that no shipped source file of this crate reads the environment as text.
//! Why:
//! `PATH` is operating-system text,
//! and one entry whose bytes are not valid UTF-8 used to make the whole value read as the empty text,
//! so the shadow said no real `mpm` was in any directory and ended 127 while the tool was there
//! (issue 6803).
//! The readers that take the bytes are `std::env::var_os`, `std::env::vars_os` and
//! `EnvMap::path_variable`;
//! the three that refuse or panic on such a value are `env::var("PATH")`, `env::vars()` and
//! `EnvMap::get("PATH")`,
//! and a later round that writes one of them would undo the mend without any test noticing.
//! This file is that noticing.
//! It reads the folder rather than a list of file names,
//! so a part added to a subfolder is scanned instead of skipped,
//! and a walk that reached no file fails instead of passing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings: string[] = []
//! for (const file of everyShippedSource()) {
//!   for (const line of readFileSync(file).split('\n')) for (const pattern of FORBIDDEN) if (line.includes(pattern)) findings.push(...)
//! }
//! expect(findings).toEqual([])
//! ```

/// Imports the file-system module that reads a folder's entries and a file's text.
use std::fs;
/// Imports the borrowed and owned path types;
/// `Path` is the borrowed view and `PathBuf` the owned one.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const SHIPPED_FOLDER: &str = "src";` is the folder whose files are compiled into the program.
/// Why:
/// The rule is about what a person's run does,
/// so it is about the shipped sources and not about the tests, which may read anything they like.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_FOLDER = 'src'
/// ```
const SHIPPED_FOLDER: &str = "src";

/// What:
/// `const FORBIDDEN: &[(&str, &str)]` pairs each text read of the environment with what it does wrong.
/// Why:
/// A finding has to say what to write instead,
/// and the three wrong shapes are three different mistakes:
/// `PATH` read as one text value,
/// an iteration that panics on a value that is not text,
/// and `PATH` read from the map that holds text alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORBIDDEN = [
///   ['var("PATH")', 'PATH read as text; use var_os'],
///   ['vars()', 'the whole environment read as text; use vars_os'],
///   ['get("PATH")', 'PATH read from the text map; use path_variable()'],
/// ]
/// ```
const FORBIDDEN: &[(&str, &str)] = &[
    (
        "var(\"PATH\")",
        "`PATH` read as text refuses a list whose bytes are not UTF-8; `std::env::var_os` takes the bytes",
    ),
    (
        "vars()",
        "the whole environment read as text panics on a value that is not UTF-8, and `PATH` is one of them; `std::env::vars_os` takes the bytes",
    ),
    (
        "get(\"PATH\")",
        "`PATH` read from the map holds text alone; `EnvMap::path_variable()` takes whatever bytes it carries",
    ),
];

/// What:
/// `const FILES_THE_RULE_NEEDS: &[&str]` names the shipped files a working walk must reach:
/// the one that reads `PATH` for the lookup,
/// and the one that reads the whole environment.
/// Why:
/// A walk that read no file,
/// or read the wrong folder,
/// would find nothing and pass;
/// naming the readers makes that failure a finding instead (issue 6803).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES_THE_RULE_NEEDS = ['src/shim.rs', 'src/toolchain/scope.rs']
/// ```
const FILES_THE_RULE_NEEDS: &[&str] = &["src/shim.rs", "src/toolchain/scope.rs"];

/// What:
/// `const THE_READER_THIS_RULE_WANTS: &str = "env::split_paths(";` is the standard library's reading of a path list,
/// which cuts operating-system text at the platform's own separator.
/// Why:
/// Finding it in the shipped code is what shows this guard reads that code at all:
/// a walk that reached no file would otherwise pass every check above without looking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_READER_THIS_RULE_WANTS = 'env::split_paths('
/// ```
const THE_READER_THIS_RULE_WANTS: &str = "env::split_paths(";

/// What:
/// `fn without_its_comment(line: &str) -> &str` answers one line with any comment removed.
/// Why:
/// A comment that tells a reader what the bad read looked like is not a bad read,
/// and this crate explains its own history in comments;
/// the removal keeps the guard from failing on the explanation of the defect it guards against.
/// Gotcha:
/// Only a whole-line comment and a comment that follows code after one space are removed,
/// which is how this crate writes them;
/// a comment written another way reads as code and turns the guard red,
/// and that is the safe direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutItsComment(line: string): string {
///   if (line.trimStart().startsWith('//')) return ''
///   const at = line.indexOf(' // ')
///   return at === -1 ? line : line.slice(0, at)
/// }
/// ```
fn without_its_comment(line: &str) -> &str {
    // What: `.trim_start()` answers the line without its leading spaces, as a borrowed view of the same text.
    // Why: This crate writes a whole-line comment starting with `//` after its indentation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trimStart()
    // ```
    let trimmed: &str = line.trim_start();
    if trimmed.starts_with("//") {
        return "";
    }
    // What: `.find(" // ")` answers the position of a comment that follows code, or `None` when there is none.
    // Why: The code before that position is what the rule reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = line.indexOf(' // ')
    // ```
    if let Some(at) = line.find(" // ") {
        return &line[..at];
    }
    return line;
}

/// What:
/// `fn this_crate() -> PathBuf` gives this crate's own folder,
/// which is the folder the test binary was built from.
/// Why:
/// Every path the check builds starts here,
/// and cargo writes that folder into the binary at build time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisCrate(): string { return process.env.CARGO_MANIFEST_DIR! }
/// ```
fn this_crate() -> PathBuf {
    // What: `env!("CARGO_MANIFEST_DIR")` is a macro that reads one environment variable while the program is compiled
    // and pastes its value in as a string literal, so nothing is read from the environment at run time.
    // Why: The crate's folder is known when it is built; asking at run time could get another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder: string = process.env.CARGO_MANIFEST_DIR ?? ''
    // ```
    let folder: &str = env!("CARGO_MANIFEST_DIR");
    return PathBuf::from(folder);
}

/// What:
/// `fn shipped_sources(folder: &Path, found: &mut Vec<PathBuf>)` collects every `.rs` file below `folder` whose
/// name does not end in `_tests`,
/// because a file of unit tests sits in `src` and is compiled into the test binary alone.
/// Why:
/// The walk sees a subfolder added later without a list that goes stale,
/// and the `_tests` rule is what keeps the crate's own unit tests,
/// which may read anything,
/// out of the finding list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shippedSources(folder: string, found: string[]): void {
///   for (const entry of readdirSync(folder, { withFileTypes: true })) {
///     const path = join(folder, entry.name)
///     if (entry.isDirectory()) shippedSources(path, found)
///     else if (entry.name.endsWith('.rs') && !entry.name.endsWith('_tests.rs')) found.push(path)
///   }
/// }
/// ```
fn shipped_sources(
    folder: &Path,
    found: &mut Vec<PathBuf>,
) {
    // What: `fs::read_dir(...)` answers a `Result`; `.expect(...)` takes the entries out and ends the test with the
    // folder's name when it cannot.
    // Why: A folder this check cannot read is a check that proves nothing, and it has to say which folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(folder, { withFileTypes: true })
    // ```
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("read the folder {}: {error}", folder.display()));
    for entry in entries {
        // What: `entry.expect(...)` takes the directory entry out of its `Result`, and `entry.path()` builds
        // the full path of one file or folder inside `folder`.
        // Why: The walk needs the child's own path to descend into a folder or to read a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = join(folder, entry.name)
        // ```
        let child = entry
            .expect("read a directory entry")
            .path();
        // What: `child.is_dir()` asks the file system whether this path is a folder, following links.
        // Why: A folder is walked and a file is read; the two cases are the whole of the walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(child).isDirectory()) { shippedSources(child, found); continue }
        // ```
        if child.is_dir() {
            shipped_sources(&child, found);
            continue;
        }
        // What: `child.file_name()` answers the file's own name as operating-system text, and
        // `.to_string_lossy()` writes it as text.
        // Why: This crate's files are named in text, so the name is compared as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = basename(child)
        // ```
        let name: String = child
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        // What: `name.ends_with(".rs")` and `!name.ends_with("_tests.rs")` are the two halves of the rule:
        // a Rust source that is not a file of unit tests.
        // Why: Only those files are shipped, and only they are subject to the rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name.endsWith('.rs') && !name.endsWith('_tests.rs')) found.push(child)
        // ```
        if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
            found.push(child);
        }
    }
}

/// What:
/// `fn findings() -> (Vec<String>, Vec<PathBuf>)` reads every shipped source and answers one line per text read of
/// the environment, together with the files it read.
/// Why:
/// The two answers let one test check the readings and another check that the walk reached the files the rule is
/// about, so a walk that found nothing cannot pass for a clean crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findings(): { findings: string[]; files: string[] } { ... }
/// ```
fn findings() -> (Vec<String>, Vec<PathBuf>) {
    let root: PathBuf = this_crate();
    let mut files: Vec<PathBuf> = Vec::new();
    shipped_sources(&root.join(SHIPPED_FOLDER), &mut files);
    let mut hits: Vec<String> = Vec::new();
    for file in &files {
        // What: `fs::read_to_string(...)` reads a file's bytes as text and answers a `Result`;
        // `.expect(...)` ends the test with the file's name when the file is not text or cannot be read.
        // Why: A shipped source file that cannot be read is a finding in itself, not a file to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(file, 'utf8')
        // ```
        let text: String = fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("read the source file {}: {error}", file.display()));
        // What: `.lines()` walks the file one line at a time, and `.enumerate()` pairs each line with its
        // zero-based number in that walk.
        // Why: A finding names the line a reader has to open, and the file alone would leave them to search it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text.split('\n').forEach((line, index) => { ... })
        // ```
        for (index, line) in text.lines().enumerate() {
            // What: `without_its_comment(line)` answers the line's code alone, so a comment that names a bad read is
            // not taken for one.
            // Why: This crate explains its own defects in comments, and the guard is about code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const code = withoutItsComment(line)
            // ```
            let code: &str = without_its_comment(line);
            // What: `.chars()` walks the code one character at a time, `.filter(...)` keeps only the ones that are not
            // whitespace (`.is_ascii_whitespace()` answers true for a space, a tab and a line end), and `.collect()`
            // joins them into one value.
            // Why: A call may be written with a space between its name and its parentheses, and a rule that matched
            // only one spelling would be a rule a later round escapes by pressing the space bar.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const squashed = [...code].filter((character) => !/\s/.test(character)).join('')
            // ```
            let squashed: String = code
                .chars()
                .filter(|character| return !character.is_ascii_whitespace())
                .collect();
            for (pattern, why) in FORBIDDEN {
                // What: `squashed.contains(pattern)` asks whether this line holds the forbidden shape at all, with
                // its whitespace removed.
                // Why: The shape is a call on one line, and its presence is what the rule forbids.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (squashed.includes(pattern)) hits.push(`${file}:${index + 1}: ${pattern}: ${why}`)
                // ```
                if squashed.contains(pattern) {
                    // What: the finding is the crate-relative path, the line number a person reads in an editor,
                    // the shape found, and what to write instead.
                    // Why: One line a reader can act on, in the order the files were read.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // hits.push(`${relative}:${index + 1}: ${pattern} -- ${why}`)
                    // ```
                    let relative: String = file
                        .strip_prefix(&root)
                        .unwrap_or(file.as_path())
                        .display()
                        .to_string();
                    hits.push(format!(
                        "{relative}:{}: `{pattern}` -- {why}",
                        index + 1
                    ));
                }
            }
        }
    }
    return (hits, files);
}

/// The walk reaches the files the rule is about,
/// so a clean finding list is a reading of the crate and not of nothing.
#[test]
fn the_walk_reaches_the_shipped_sources() {
    let (_, files) = findings();
    assert!(
        files.len() > 20,
        "the walk read {} shipped files, which is too few to be this crate: {files:?}",
        files.len()
    );
    let root: PathBuf = this_crate();
    for needed in FILES_THE_RULE_NEEDS {
        let path: PathBuf = root.join(needed);
        assert!(
            files.contains(&path),
            "the walk never read {needed}, so it cannot say anything about the file that reads `PATH`"
        );
    }
    // What: the reader this rule wants is the standard library's splitter of a path list, and one shipped file has to
    // hold it for the guard to be reading the code it guards.
    // Why:  a walk over an empty list, or over another folder, would otherwise be green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(files.some((file) => readFileSync(file, 'utf8').includes(THE_READER_THIS_RULE_WANTS))).toBe(true)
    // ```
    let reader_seen: bool = files.iter().any(|file| {
        let text: String = fs::read_to_string(file).expect("read a shipped source file");
        return text.contains(THE_READER_THIS_RULE_WANTS);
    });
    assert!(
        reader_seen,
        "no shipped file holds `{THE_READER_THIS_RULE_WANTS}`, so this guard cannot be reading the code it guards"
    );
}

/// No shipped file reads the environment as text.
#[test]
fn no_shipped_file_reads_the_environment_as_text() {
    let (hits, files) = findings();
    assert!(
        hits.is_empty(),
        "{} of {} shipped files read the environment as text, where the readers that take operating-system text are \
         `std::env::var_os`, `std::env::vars_os` and `EnvMap::path_variable`:\n{}",
        hits.len(),
        files.len(),
        hits.join("\n")
    );
}

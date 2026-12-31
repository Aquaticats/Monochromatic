//! What:
//! The guard on the shipped code:
//! `PATH` is read as operating-system text,
//! and no line of `src/` reads it as text.
//! Why:
//! Issue 6751:
//! `env::var("PATH")` answers an error for a value that is not valid UTF-8,
//! so one entry whose bytes are not text made the shadow answer that no real pnpm was on `PATH`.
//! A later line could put that read back,
//! and the tests that run the built binary only cover the shapes they name,
//! so this test reads the source itself and names the line that does it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('no shipped line reads PATH as text', () => { /* read src/**.rs and look for the text read */ });
//! ```

use monochromatic_empty_home as _;

/// What:
/// `use std::fs;` imports the file-system module,
/// which is how the guard reads the shipped source files.
/// Why:
/// The check is over the text of the files,
/// so the test reads them itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed path type (sibling:
/// `&str`,
/// text that cannot carry a path's bytes) and the owned one (sibling:
/// `String`).
/// Why:
/// The walk hands `Path` around and keeps the files it found as `PathBuf`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: Node uses strings for both.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const SOURCE_FOLDER: &str = "src";` is the folder of the shipped code,
/// named once.
/// Why:
/// The guard reads that folder and no other,
/// so the test folder it lives in is never scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_FOLDER = 'src';
/// ```
const SOURCE_FOLDER: &str = "src";

/// What:
/// `const PATH_AS_TEXT: &str = "\"PATH\"";` is the variable's name as Rust spells it in a string literal,
/// quotes included.
/// Why:
/// A read of the variable always spells that literal,
/// so one search finds every place the variable is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_AS_TEXT = '"PATH"';
/// ```
const PATH_AS_TEXT: &str = "\"PATH\"";

/// What:
/// `const TEXT_READER: &str = "var(";` is how a read that answers text starts,
/// leaving out the underscore form `var_os(` on purpose.
/// Why:
/// A line holding the variable's name and this text is a text read of `PATH`,
/// which is the shape issue 6751 came from;
/// `var_os(` does not hold `var(`,
/// so the operating-system read passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_READER = 'var(';
/// ```
const TEXT_READER: &str = "var(";

/// What:
/// `const TEXT_SPLIT: &str = "split(':')";` is how a list held as text is cut into entries.
/// Why:
/// The defect has two halves:
/// the value read as text,
/// and the list cut at the colon byte.
/// A text value is the only thing that split can be applied to,
/// so a line holding it is a text reading of a list of folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_SPLIT = "split(':')";
/// ```
const TEXT_SPLIT: &str = "split(':')";

/// What:
/// `const OPERATING_SYSTEM_SPLIT: &str = "env::split_paths(";` is the standard library's reading,
/// which takes operating-system text and cuts it at the platform's own separator into a list of folders.
/// Why:
/// Finding it is what shows the guard reads the shipped code at all:
/// a walk that found no file,
/// or a reader that saw no line,
/// would pass every check below without looking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPERATING_SYSTEM_SPLIT = 'env::split_paths(';
/// ```
const OPERATING_SYSTEM_SPLIT: &str = "env::split_paths(";

/// What:
/// `const WHICH_FILES: [&str; 2] = ...` names the two files this guard is about,
/// as fixed-size list (sibling:
/// `Vec<&str>`,
/// the growable list).
/// Why:
/// The read that decides which program runs is in these two,
/// and a walk that stopped seeing one of them would otherwise stay green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHICH_FILES = ['shim.rs', 'real_binary.rs'] as const;
/// ```
const WHICH_FILES: [&str; 2] = ["shim.rs", "real_binary.rs"];

/// What:
/// `fn source_files(folder: &Path, found: &mut Vec<PathBuf>)` adds every `.rs` file under `folder` to `found`,
/// looking inside its sub-folders.
/// `&mut Vec<PathBuf>` lends the list so the walk can add to it,
/// which a borrowed `&Vec` would not allow.
/// Why:
/// The crate keeps parts of its code in sub-folders
/// (`src/shadow_identity/`),
/// and a guard that read only the top folder would miss a read put there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceFiles(folder: string, found: string[]): void {
///   for (const entry of fs.readdirSync(folder, { withFileTypes: true })) {
///     if (entry.isDirectory()) sourceFiles(path.join(folder, entry.name), found);
///     else if (entry.name.endsWith('.rs')) found.push(path.join(folder, entry.name));
///   }
/// }
/// ```
fn source_files(
    folder: &Path,
    found: &mut Vec<PathBuf>,
) {
    let listing = fs::read_dir(folder).expect("read a folder of the shipped source");
    for entry in listing {
        // What:     `entry.expect(...)` unwraps the `Result` the listing answered for one entry, panicking with this
        // reason where the folder could not be read; its type is `std::fs::DirEntry`, one entry of a folder.
        // Why:      A folder that cannot be read is a broken fixture, and a test should say so rather than pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened: fs.Dirent = entry;
        // ```
        let opened: std::fs::DirEntry = entry.expect("read one entry of a source folder");
        // `opened.path()` answers the entry's whole path as an owned `PathBuf`.
        let entry_path: PathBuf = opened.path();
        if entry_path.is_dir() {
            source_files(&entry_path, found);
            continue;
        }
        // `extension()` answers `Some("rs")` for `shim.rs` and `None` for a name with no dot, and the `==` compares
        // that with the same text wrapped in `Some`.
        if entry_path.extension() == Some(std::ffi::OsStr::new("rs")) {
            found.push(entry_path);
        }
    }
}

/// What:
/// `fn without_its_comment(line: &str) -> &str` answers the code of one source line with any comment removed.
/// `&str` in and `&str` out means both are borrowed views of the caller's line,
/// so nothing is copied.
/// Why:
/// A comment that says what a bad read looked like is not a bad read,
/// and the guard is about code;
/// the removal keeps the guard from failing on the explanation of the defect it guards against.
/// Gotcha:
/// Only line comments are removed.
/// A block comment holding the text would read as code and turn the guard red,
/// which is the safe direction:
/// a person rewrites the comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutItsComment(line: string): string {
///   const trimmed = line.trimStart();
///   if (trimmed.startsWith('//')) return '';
///   const at = line.indexOf(' // ');
///   return at === -1 ? line : line.slice(0, at);
/// }
/// ```
fn without_its_comment(line: &str) -> &str {
    // `trim_start()` answers the line without its leading spaces, as a borrowed view of the same text.
    let trimmed: &str = line.trim_start();
    // `starts_with("//")` asks whether the comment starts the line, which is how this crate writes every comment.
    if trimmed.starts_with("//") {
        return "";
    }
    // `find(" // ")` answers the position of a comment that follows code, or `None` when there is none.
    if let Some(at) = line.find(" // ") {
        return &line[..at];
    }
    return line;
}

/// What:
/// `fn the_guard_reads_the_shipped_source()` checks that the walk and the reader see the files they are about.
/// Why:
/// A guard over an empty file list passes without looking,
/// and this test is what makes that failure visible instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the guard reads the shipped source', () => { /* files found, and the OS splitter seen */ });
/// ```
#[test]
fn the_guard_reads_the_shipped_source() {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<PathBuf> = Vec::new();
    source_files(&root.join(SOURCE_FOLDER), &mut files);

    assert!(!files.is_empty(), "the walk found no source file to read");
    for name in WHICH_FILES {
        // `iter()` lends each path in turn and `.any(...)` answers whether one of them has this file name.
        let seen: bool = files
            .iter()
            .any(|path| return path.file_name() == Some(std::ffi::OsStr::new(name)));
        assert!(seen, "the walk did not reach src/{name}");
    }

    let splitter_seen: bool = files.iter().any(|path| {
        let text: String = fs::read_to_string(path).expect("read a source file");
        return text.contains(OPERATING_SYSTEM_SPLIT);
    });
    assert!(
        splitter_seen,
        "no source file holds `{OPERATING_SYSTEM_SPLIT}`, so this guard cannot be reading the code it guards"
    );
}

/// What:
/// `fn no_shipped_line_reads_path_as_text()` fails on every line of the shipped code that reads `PATH` as text,
/// naming each file and line.
/// Why:
/// That read is issue 6751:
/// it answered an error for a value whose bytes are not valid UTF-8,
/// and the shadow then said no real pnpm was on `PATH`
/// although the real pnpm was.
/// The type of the value is now operating-system text,
/// and this test keeps a later edit from turning it back into text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no shipped line reads PATH as text', () => {
///   for (const file of sourceFiles) for (const [index, line] of lines) {
///     if (code.includes('"PATH"') && code.includes('var(')) findings.push(...);
///     if (code.includes("split(':')")) findings.push(...);
///   }
///   expect(findings).toEqual([]);
/// });
/// ```
#[test]
fn no_shipped_line_reads_path_as_text() {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<PathBuf> = Vec::new();
    source_files(&root.join(SOURCE_FOLDER), &mut files);

    let mut findings: Vec<String> = Vec::new();
    let mut lines_read: usize = 0;
    for file in &files {
        let text: String = fs::read_to_string(file).expect("read a source file");
        // `lines()` lends each line of the file in turn, and `enumerate()` pairs it with its count from zero.
        for (index, line) in text.lines().enumerate() {
            let code: &str = without_its_comment(line);
            lines_read += 1;
            if code.contains(PATH_AS_TEXT) && code.contains(TEXT_READER) {
                findings.push(format!(
                    "{}:{} reads the variable as text: {}",
                    file.display(),
                    index + 1,
                    code.trim()
                ));
            }
            if code.contains(TEXT_SPLIT) {
                findings.push(format!(
                    "{}:{} cuts a list of folders at the colon byte instead of reading it with `{OPERATING_SYSTEM_SPLIT}...)`: {}",
                    file.display(),
                    index + 1,
                    code.trim()
                ));
            }
        }
    }

    assert!(lines_read > 0, "the reader saw no line of the shipped code");
    assert!(
        findings.is_empty(),
        "the shipped code reads PATH as text in {} place(s):\n{}",
        findings.len(),
        findings.join("\n")
    );
}

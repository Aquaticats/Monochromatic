//! The guard that every read of `PATH` in this crate's shipped code takes operating-system text.
//!
//! `std::env::var` answers the same error for a value that is not valid UTF-8 as for an absent variable,
//! so a read through it cannot tell the two apart and reads a list holding one such entry as an empty list.
//! That was issue 6802:
//! one entry holding byte `0xFF` made the shadow answer that no real `cargo` was on `PATH`.
//! The crate reads the list in one place now (`src/real_binary.rs`,
//! `path_variable`),
//! and the other places take the list from there.
//!
//! A read that a later round adds as text would put the defect back and nothing would say so.
//! This guard is that saying:
//! it reads the crate's shipped sources through the crate's one source walk
//! (`src/test_scratch/source_tree_files.rs`,
//! which never enters a link),
//! and it fails on every line that reads an environment variable as text while naming `PATH`.
//! The test files,
//! the fixtures they share and the failpoints are not shipped code and are not read:
//! a control may build a `PATH` as text,
//! because it is not the program a person runs.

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
/// Each source is read to find the lines that read the variable as text.
use std::fs;
/// What:
/// `Path` is a borrowed file-system path.
/// Its sibling `PathBuf` is the owned form,
/// which the walk answers with.
/// Why:
/// The scan walks a folder and builds a path for each source it reads,
/// and the fixture's folder is lent to it.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `VARIABLE` is the whole name of the environment variable this guard is about,
/// as it is spelled in the environment and in a source line.
/// Why:
/// A line that reads a variable as text is only this guard's business when it names this one,
/// so the name it looks for is stated here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VARIABLE = 'PATH';
/// ```
const VARIABLE: &str = "PATH";

/// What:
/// `NAME_IN_CODE` is how a source line names `VARIABLE`:
/// the name in quotation marks,
/// which is what a literal read holds.
/// The constant `crate::constants::PATH_VARIABLE` holds the same name,
/// so a line that names the constant is looked for separately.
/// Why:
/// A scan that searched for the bare word would match every sentence of documentation,
/// and the finding has to point at code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameInCode = `"${VARIABLE}"`;
/// ```
fn name_in_code() -> String {
    return format!("\"{VARIABLE}\"");
}

/// What:
/// `CONSTANT_NAME` is the name of the crate's constant that holds `VARIABLE`,
/// which a reader takes the name from instead of spelling it.
/// Why:
/// A line that reads `std::env::var(PATH_VARIABLE)` reads the same variable as text,
/// and the guard must see it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONSTANT_NAME = 'PATH_VARIABLE';
/// ```
const CONSTANT_NAME: &str = "PATH_VARIABLE";

/// What:
/// `TEXT_READS` are the calls in this crate that answer an environment variable as text:
/// the standard library's one-variable read,
/// its whole-environment read,
/// and this crate's own `seen_variable`,
/// which reads one variable for a compiled Git.
/// `[&str; 3]` is a fixed-size array of borrowed string slices,
/// whose siblings are `Vec<&str>` (which can grow) and `&[&str]` (a borrowed view of either);
/// the list is the same on every run,
/// so its length is part of its type.
/// Why:
/// Each of them refuses a value that is not valid text,
/// so a line that uses one on this variable is the defect this guard exists to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEXT_READS = ['env::var(', 'env::vars(', 'seen_variable('];
/// ```
const TEXT_READS: [&str; 3] = ["env::var(", "env::vars(", "seen_variable("];

/// What:
/// `NOT_SHIPPED_SUFFIXES` are the endings of a file name that make a source a test or a fixture rather than shipped code:
/// `_tests.rs` is a control of a module beside it,
/// and `_support.rs` is the fixtures several controls share.
/// Why:
/// A control builds a `PATH` as text on purpose,
/// so reading it would fail this guard for work that is not the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_SHIPPED_SUFFIXES = ['_tests.rs', '_support.rs'];
/// ```
const NOT_SHIPPED_SUFFIXES: [&str; 2] = ["_tests.rs", "_support.rs"];

/// What:
/// `NOT_SHIPPED_NAMES` are the test-only sources that carry neither ending:
/// the scratch directories the controls share (`test_scratch.rs`),
/// the switches that make one step fail once (`failpoints*.rs`,
/// whose names are all matched by the prefix below).
/// Why:
/// These are compiled for a test build only,
/// so a `PATH` they read as text is no part of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_SHIPPED_NAMES = ['test_scratch.rs'];
/// ```
const NOT_SHIPPED_NAMES: [&str; 1] = ["test_scratch.rs"];

/// What:
/// `NOT_SHIPPED_PREFIXES` are the beginnings of a file name that make a source test-only:
/// `failpoints` holds the switches the controls arm.
/// Why:
/// Each of those files is compiled for a test build only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_SHIPPED_PREFIXES = ['failpoints'];
/// ```
const NOT_SHIPPED_PREFIXES: [&str; 1] = ["failpoints"];

/// What:
/// `NOT_SHIPPED_FOLDERS` are the folders below `src` whose every file is test support;
/// `test_scratch` holds the crate's one source walk and the fixture root's questions.
/// Why:
/// A folder is skipped as a whole so a file added inside it needs no entry here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_SHIPPED_FOLDERS = ['test_scratch'];
/// ```
const NOT_SHIPPED_FOLDERS: [&str; 1] = ["test_scratch"];

/// What:
/// `fn is_not_shipped(relative: &Path) -> bool` says whether a path the walk answered is test code:
/// its name carries a test ending,
/// is one of the test-only names,
/// starts with a test-only prefix,
/// or its first folder is a test-only folder.
/// Why:
/// Shipped code is what the guard must judge,
/// and this is the one rule that decides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNotShipped(relative: string): boolean { const name = basename(relative); return NOT_SHIPPED_SUFFIXES.some((s) => name.endsWith(s)) || NOT_SHIPPED_NAMES.includes(name) || NOT_SHIPPED_PREFIXES.some((p) => name.startsWith(p)) || (firstPart(relative) !== undefined && NOT_SHIPPED_FOLDERS.includes(firstPart(relative)!)); }
/// ```
fn is_not_shipped(relative: &Path) -> bool {
    // What: `file_name()` is the last part of the path as an `Option`, absent only for a path that ends in `..` or `/`.
    let Some(file_name) = relative.file_name() else {
        // What: `String::new()` is an empty text, which carries none of the endings or names above.
        // Why: A path with no name holds no source, so it is not shipped code the guard could read.
        return true;
    };
    // What: `to_string_lossy()` reads the bytes as text, replacing any that are not valid UTF-8.
    // Why: every source of this crate has a valid UTF-8 name, and a lossy read never fails here.
    let name: String = file_name.to_string_lossy().into_owned();
    // What: `NOT_SHIPPED_SUFFIXES.iter().any(|ending| ...)` answers `true` when the name ends with any of them.
    // Why: the two endings are what most test files carry.
    if NOT_SHIPPED_SUFFIXES
        .iter()
        .any(|ending| {
            return name.ends_with(ending);
        })
    {
        return true;
    }
    // What: `NOT_SHIPPED_NAMES.contains(&name.as_str())` asks whether the name is one of the listed files whole.
    if NOT_SHIPPED_NAMES.contains(&name.as_str()) {
        return true;
    }
    // What: the same `any` over the prefixes, with `starts_with`.
    if NOT_SHIPPED_PREFIXES.iter().any(|prefix| {
        return name.starts_with(prefix);
    }) {
        return true;
    }
    // What: `relative.components().next()` is the path's first part as an `Option`.
    let Some(first) = relative.components().next() else {
        return false;
    };
    // What: the same `contains` over the folders, comparing the first part's text.
    return NOT_SHIPPED_FOLDERS.contains(&first.as_os_str().to_string_lossy().as_ref());
}

/// What:
/// `fn places_that_read_the_list_as_text(folder: &Path) -> Vec<String>` answers one sentence per line of shipped code
/// below `folder` that reads an environment variable as text while naming `PATH`,
/// naming the file (relative to `folder`),
/// the line number and the line itself.
/// Why:
/// The finding has to say where to go,
/// and a count alone would leave a reader searching every file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesThatReadTheListAsText(folder: string): string[] {
///   const findings: string[] = [];
///   for (const relative of sourceTreeFiles(folder)) {
///     if (isNotShipped(relative)) continue;
///     const lines = readFileSync(join(folder, relative), 'utf8').split('\n');
///     for (const [index, line] of lines.entries()) {
///       const readsAsText = TEXT_READS.some((call) => line.includes(call));
///       const namesTheVariable = line.includes(nameInCode()) || line.includes(CONSTANT_NAME);
///       if (readsAsText && namesTheVariable) findings.push(`${relative}:${index + 1}: ${line.trim()}`);
///     }
///   }
///   return findings;
/// }
/// ```
fn places_that_read_the_list_as_text(folder: &Path) -> Vec<String> {
    // What: the sentences this guard answers, empty when every read of the list takes operating-system text.
    // Why: a red run must name every place at once, so one run mends them all.
    let mut findings: Vec<String> = Vec::new();
    // What: `source_tree_files(folder)` answers every regular file below it, named relative to it and sorted.
    // Why: reading the folder itself means a file a later round adds is judged without this guard changing.
    let files: Vec<PathBuf> = source_tree_files(folder).expect("read the crate's source folder");
    // What: `for relative in &files` visits each source, borrowed so the list stays whole for the loop.
    // Why: each file is read and judged on its own.
    for relative in &files {
        if is_not_shipped(relative) {
            continue;
        }
        // What: the file's path as a finding names it, relative to the folder the walk started at.
        let name: String = relative.to_string_lossy().into_owned();
        let text: String =
            fs::read_to_string(folder.join(relative)).expect("read a source of this crate");
        let lines: Vec<&str> = text.lines().collect();
        // What: `lines.iter().enumerate()` pairs each line with its index, counting from zero.
        // Why: a finding names a line number counted from one, and the index is what the loop has.
        for (index, line) in lines.iter().enumerate() {
            let reads_as_text: bool = TEXT_READS.iter().any(|call| {
                return line.contains(call);
            });
            if !reads_as_text {
                continue;
            }
            if !line.contains(&name_in_code()) && !line.contains(CONSTANT_NAME) {
                continue;
            }
            findings.push(format!("{}:{}: {}", name, index + 1, line.trim()));
        }
    }
    return findings;
}

/// What:
/// `fn source_folder()` answers the `src` folder of the crate this test binary was built from.
/// Why:
/// Cargo compiles this file with `CARGO_MANIFEST_DIR` set to the crate's folder,
/// so the scan starts where the source is whatever directory the tests run from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourceFolder = (): string => join(process.env.CARGO_MANIFEST_DIR!, 'src');
/// ```
fn source_folder() -> PathBuf {
    // What: `env!(...)` reads one environment variable while the program is compiled and pastes its value in as a string
    // literal.
    // Why: the crate's folder is known when it is built, and `src` is joined onto it.
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
}

/// `#[test]` makes `the_scan_sees_a_text_read_of_the_list_where_a_fixture_puts_it` the positive control of the scan below:
/// a fixture folder holding one line that reads `PATH` as text,
/// beside one that reads it as operating-system text and one test file that reads it as text.
/// Why:
/// A scan whose search text was mistyped,
/// or whose walk read no file,
/// would report no finding and look like a pass.
#[test]
fn the_scan_sees_a_text_read_of_the_list_where_a_fixture_puts_it() {
    let fixture = crate::test_scratch::scratch();
    let shipped: PathBuf = fixture.path().join("shipped.rs");
    let read_as_text: String = format!(
        "let list: String = std::env::var({}).unwrap_or_default();\n",
        name_in_code()
    );
    fs::write(
        &shipped,
        format!(
            "// a fixture, not a source of this crate\nlet list: std::ffi::OsString = std::env::var_os({}:&str).unwrap_or_default();\n{read_as_text}",
            name_in_code()
        ),
    )
    .expect("write the fixture's shipped source");
    let control: PathBuf = fixture.path().join("something_tests.rs");
    fs::write(&control, read_as_text).expect("write the fixture's test source");

    let findings: Vec<String> = places_that_read_the_list_as_text(fixture.path());

    assert_eq!(
        findings.len(),
        1,
        "the scan found {} line(s) in a fixture holding one text read of the list in a shipped source and one in a test source:\n{}",
        findings.len(),
        findings.join("\n")
    );
    assert!(
        findings[0].starts_with("shipped.rs:3:"),
        "the one finding does not name the shipped source's third line: {}",
        findings[0]
    );
}

/// `#[test]` makes `every_read_of_the_list_takes_operating_system_text` a check of this crate:
/// it fails when any line of the crate's shipped code reads an environment variable as text while naming `PATH`.
/// Why:
/// One read is what makes every place take the list in the same shape,
/// and a place that read it as text would answer that no real tool is on a list holding one entry that is not text.
#[test]
fn every_read_of_the_list_takes_operating_system_text() {
    let findings: Vec<String> = places_that_read_the_list_as_text(&source_folder());
    assert!(
        findings.is_empty(),
        "{} line(s) of this crate's shipped code read `{VARIABLE}` as text, so take the list from `crate::real_binary::path_variable` instead:\n{}",
        findings.len(),
        findings.join("\n")
    );
}

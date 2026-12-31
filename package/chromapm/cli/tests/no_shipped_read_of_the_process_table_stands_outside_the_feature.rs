//! What:
//! The check that no shipped source file of this crate names the variable a control hands a run its table by,
//! which is `CHROMAPM_TEST_PROCESS_TABLE`,
//! and none reads the environment for it,
//! outside an item carrying the crate's `test-seams` feature.
//! Why:
//! The seam merged at `7c71cbd5b0` lets a control of the built binary name the folder its run reads as this account's
//! process table.
//! The prune keeps every copy a process that hides what it runs may hold,
//! so a released binary that read that variable would delete a toolchain a running process uses.
//! The keep rule that states that loss is the one in `package/chromapm/cli/README.md`,
//! under the heading that a version a running process holds stays.
//! The read is compiled out of a build without the feature,
//! and no release route passes it,
//! so the property holds today because every occurrence of the variable stands behind a `cfg`.
//! Nothing would notice a later round that wrote a second read at the top of another module,
//! or that spelled the variable's name in the arm that ships without naming the feature.
//! This file is that noticing,
//! and it is the crate's third guard of its kind,
//! beside `tests/no_shipped_code_reads_the_environment_as_text.rs`,
//! and `tests/no_shipped_line_spells_a_path_without_the_rule.rs`.
//! It reads the folder rather than a list of file names,
//! so a part added to a subfolder is scanned instead of skipped,
//! and a walk that reached no file fails instead of passing.
//!
//! The rule is the whole of this check's subject:
//! a line's code,
//! with its comment removed,
//! either holds the variable's name,
//! or reads the environment through the crate's own name for it,
//! which is `std::env::var_os(A_TABLE_A_CONTROL_NAMES)`,
//! and that line stands inside an item whose own attribute block holds the line `#[cfg(feature = "test-seams")]`.
//! An item is a declaration and the body under it:
//! the walk takes the next line after the attribute block as the declaration,
//! and it takes the first later line that starts with `}` at the declaration's own indentation as the item's end.
//! So a read in a guarded function's body is hidden,
//! a read in the arm written for a build without the feature is a finding,
//! and a read whose item carries no such attribute is a finding.
//! A test's own table is outside `src` and stays,
//! such as the copy of the name at `tests/toolchain.rs:62`:
//! this check reads only the shipped sources.
//!
//! What this check cannot see,
//! and why:
//! a read reached through another function,
//! such as a helper that calls `std::env::var_os` on a name it was handed,
//! is not a line this walk reads;
//! a read whose argument is a name this file does not know,
//! such as another constant that holds the same text,
//! is not a name this walk looks for;
//! and a text carried through a variable,
//! such as a name built by joining two pieces,
//! holds neither the name nor the read on the line where it is used.
//! A line whose attribute is written another way reads as unguarded and turns this guard red,
//! whether it is spaced differently or written as `#[cfg(all(feature = "test-seams", …))]`,
//! and that is the safe direction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings: string[] = []
//! for (const file of everyShippedSource()) {
//!   const codes = readFileSync(file, 'utf8').split('\n').map(withoutItsComment)
//!   const guardedItems = theItemsBehindTheFeature(codes)
//!   codes.forEach((code, line) => {
//!     if (!namesTheVariable(code) && !readsTheVariable(code)) return
//!     if (isInsideAnItem(guardedItems, line)) return
//!     findings.push(`${file}:${line + 1}: the read is not behind the feature`)
//!   })
//! }
//! expect(findings).toEqual([])
//! ```

use monochromatic_empty_home as _;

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
/// so it is about the shipped sources and not about the tests,
/// which may name any table they like.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_FOLDER = 'src'
/// ```
const SHIPPED_FOLDER: &str = "src";

/// What:
/// `const THE_VARIABLES_NAME: &str = "CHROMAPM_TEST_PROCESS_TABLE";` is the name a control's run reads its process
/// table from.
/// Why:
/// A line of code that holds this text names the channel a release must not read,
/// and the guard fails on such a line unless that line stands in a guarded item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_VARIABLES_NAME = 'CHROMAPM_TEST_PROCESS_TABLE'
/// ```
const THE_VARIABLES_NAME: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// What:
/// `const THE_CONSTANT_THIS_CRATE_READS: &str = "A_TABLE_A_CONTROL_NAMES";` is the crate's own name for that variable.
/// Why:
/// The guarded read hands this constant to `std::env::var_os` and never spells the variable's text again,
/// so a rule that looked only for the text would miss a read written that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CONSTANT_THIS_CRATE_READS = 'A_TABLE_A_CONTROL_NAMES'
/// ```
const THE_CONSTANT_THIS_CRATE_READS: &str = "A_TABLE_A_CONTROL_NAMES";

/// What:
/// `const THE_ATTRIBUTE_THAT_HIDES_IT: &str` is the attribute line a build without the feature leaves the item out
/// for.
/// Why:
/// The manifest decides that the release holds no read,
/// so that one line is what the walk looks for above an item's declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ATTRIBUTE_THAT_HIDES_IT = '#[cfg(feature = "test-seams")]'
/// ```
const THE_ATTRIBUTE_THAT_HIDES_IT: &str = "#[cfg(feature = \"test-seams\")]";

/// What:
/// `const FILES_THE_RULE_NEEDS: &[&str]` names the shipped file a working walk must reach:
/// the one that declares the variable's name,
/// reads it,
/// and answers both arms of the seam.
/// Why:
/// A walk that read no file,
/// or read the wrong folder,
/// would find nothing and pass;
/// naming this file makes that failure a finding instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES_THE_RULE_NEEDS = ['src/toolchain/the_process_table_this_run_reads.rs']
/// ```
const FILES_THE_RULE_NEEDS: &[&str] = &["src/toolchain/the_process_table_this_run_reads.rs"];

/// What:
/// `const THE_READER_THIS_RULE_WANTS: &str = "A_TABLE_A_CONTROL_NAMES";` is the crate's own name for the variable,
/// which the guarded declaration and the guarded read both hold.
/// Why:
/// Finding it in the shipped code is what shows this guard reads that code at all:
/// a walk that reached no file would otherwise pass every check above without looking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_READER_THIS_RULE_WANTS = 'A_TABLE_A_CONTROL_NAMES'
/// ```
const THE_READER_THIS_RULE_WANTS: &str = "A_TABLE_A_CONTROL_NAMES";

/// What:
/// `struct AnItem` is one shipped item whose own attribute block carries the feature:
/// the zero-based line its declaration starts on,
/// and the zero-based line its body ends on.
/// Why:
/// A finding is excused when it stands between those two lines,
/// and those two numbers are all the walk needs to decide that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnItem = { firstLine: number; lastLine: number }
/// ```
struct AnItem {
    /// What:
    /// `first_line: usize` is the zero-based line the item's declaration starts on,
    /// which is the line after its attribute block.
    /// Why:
    /// A hit on the declaration itself is inside the item,
    /// such as the constant that holds the name,
    /// so the span has to start there and not on the attribute.
    first_line: usize,
    /// What:
    /// `last_line: usize` is the zero-based line the item's body closes on,
    /// or the declaration's own line when the item has no body.
    /// Why:
    /// A hit after that line stands in another item,
    /// which may carry no attribute at all.
    last_line: usize,
}

/// What:
/// `fn without_its_comment(line: &str) -> &str` answers one line with any comment removed.
/// Why:
/// A comment that tells a reader what the guarded read looks like is not a read,
/// and this crate explains its own history in comments;
/// the removal keeps the guard from failing on the explanation of the seam it guards.
/// Gotcha:
/// It removes a whole-line comment and a comment that follows code after one space,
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
    // Why: this crate writes a whole-line comment starting with `//` after its indentation.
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
    // Why: the code before that position is what the rule reads.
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
    // What: `env!("CARGO_MANIFEST_DIR")` pastes the crate's folder in as a string literal at build time.
    // Why: the folder is known when the crate is built, and asking at run time could get another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder: string = process.env.CARGO_MANIFEST_DIR ?? ''
    // ```
    let folder: &str = env!("CARGO_MANIFEST_DIR");
    return PathBuf::from(folder);
}

/// What:
/// `fn shipped_sources(folder: &Path, found: &mut Vec<PathBuf>)` collects every `.rs` file below `folder` whose name
/// does not end in `_tests`,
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
    // What: `fs::read_dir(...)` answers a `Result`.
    // Why: a folder this check cannot read is a check that proves nothing, and it has to say which folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(folder, { withFileTypes: true })
    // ```
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("read the folder {}: {error}", folder.display()));
    for entry in entries {
        // What: `entry.expect(...)` takes one directory entry out of its `Result`.
        // Why: the walk needs the child's own path to descend into a folder or to read a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = join(folder, entry.name)
        // ```
        let child = entry.expect("read a directory entry").path();
        // What: `child.is_dir()` asks the file system whether this path is a folder, following links.
        // Why: a folder is walked and a file is read, and the two cases are the whole of the walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(child).isDirectory()) { shippedSources(child, found); continue }
        // ```
        if child.is_dir() {
            shipped_sources(&child, found);
            continue;
        }
        // What: `.file_name()` answers the file's own name as operating-system text.
        // Why: this crate's files are named in text, so the name is compared as text.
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
        // What: `.ends_with(".rs")` and `!.ends_with("_tests.rs")` are the two halves of the rule.
        // Why: only those files are shipped, and only they are subject to the rule.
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
/// `fn spaces_before(code: &str) -> usize` counts the spaces that indent one line of code.
/// Why:
/// An item's closing brace is the first line that starts with `}` at the same indentation as its declaration,
/// and this count is how the walk tells that brace from one inside the body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spacesBefore(code: string): number { return code.length - code.trimStart().length }
/// ```
fn spaces_before(code: &str) -> usize {
    // What: `.chars()` walks the code one character at a time.
    // Why: only the indentation matters, and rustfmt writes it as spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indent = [...code].findIndex((character) => character !== ' ')
    // return indent === -1 ? code.length : indent
    // ```
    let indent: usize = code
        .chars()
        .take_while(|character| return *character == ' ')
        .count();
    return indent;
}

/// What:
/// `fn opens_a_body(code: &str) -> bool` answers whether a declaration's own line opens a body with `{`.
/// Why:
/// A constant's declaration holds no body and ends on its own line,
/// while a function's body runs to a closing brace,
/// and the walk has to tell those two items apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensABody(code: string): boolean { return code.includes('{') }
/// ```
fn opens_a_body(code: &str) -> bool {
    return code.contains('{');
}

/// What:
/// `fn the_line_that_closes_it(codes: &[&str], first_line: usize) -> usize` answers the zero-based line an item
/// ends on:
/// its declaration's own line when the item has no body,
/// and otherwise the first later line that starts with `}` at the declaration's own indentation.
/// Why:
/// The span is what tells a read inside the guarded item from a read in whatever stands below it,
/// and a file whose item never closes makes the span run to the file's last line,
/// which turns a hit below it red rather than green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineThatClosesIt(codes: string[], firstLine: number): number {
///   if (!opensABody(codes[firstLine])) return firstLine
///   const indent = spacesBefore(codes[firstLine])
///   for (let line = firstLine + 1; line < codes.length; line += 1) {
///     if (codes[line].trim().startsWith('}') && spacesBefore(codes[line]) === indent) return line
///   }
///   return codes.length - 1
/// }
/// ```
fn the_line_that_closes_it(
    codes: &[&str],
    first_line: usize,
) -> usize {
    if !opens_a_body(codes[first_line]) {
        return first_line;
    }
    // What: the indentation of the item's own declaration, as a number of leading spaces.
    // Why: the closing brace the walk wants is the one written at exactly that column.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indent = spacesBefore(codes[firstLine])
    // ```
    let indent: usize = spaces_before(codes[first_line]);
    for (line, code) in codes.iter().enumerate().skip(first_line + 1) {
        // What: whether this line is a closing brace written at the declaration's own indentation.
        // Why: a deeper brace closes a block inside the body, and the item goes on past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (code.trim().startsWith('}') && spacesBefore(code) === indent) return line
        // ```
        if code.trim().starts_with('}') && spaces_before(code) == indent {
            return line;
        }
    }
    return codes.len() - 1;
}

/// What:
/// `fn the_guarded_items(codes: &[&str]) -> Vec<AnItem>` answers one span for every item whose own attribute block
/// holds the feature's `cfg` line.
/// Why:
/// One walk over the attribute lines finds every guarded item of a file,
/// and then a hit asks the list whether its line is inside one of them,
/// which is the whole decision this guard makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGuardedItems(codes: string[]): AnItem[] {
///   const items: AnItem[] = []
///   codes.forEach((code, index) => {
///     if (code.trim() !== THE_ATTRIBUTE_THAT_HIDES_IT) return
///     let declaration = index + 1
///     while (declaration < codes.length && (codes[declaration].trim() === '' || codes[declaration].trim().startsWith('#['))) declaration += 1
///     if (declaration >= codes.length) return
///     items.push({ firstLine: declaration, lastLine: theLineThatClosesIt(codes, declaration) })
///   })
///   return items
/// }
/// ```
fn the_guarded_items(codes: &[&str]) -> Vec<AnItem> {
    // What: the spans this walk has found so far, one per guarded item.
    // Why: the findings ask this list about every line of the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: AnItem[] = []
    // ```
    let mut items: Vec<AnItem> = Vec::new();
    for (index, code) in codes.iter().enumerate() {
        // What: whether this line is exactly the feature's `cfg` attribute, after its indentation.
        // Why: another attribute guards nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (code.trim() !== THE_ATTRIBUTE_THAT_HIDES_IT) continue
        // ```
        if code.trim() != THE_ATTRIBUTE_THAT_HIDES_IT {
            continue;
        }
        // What: the line the declaration starts on.
        // Why: an item may carry more than one attribute, and the span starts at the declaration itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let declaration = index + 1
        // ```
        let mut declaration: usize = index + 1;
        while declaration < codes.len() {
            // What: this next line's code without its indentation.
            // Why: both questions below are about the line itself and not its column.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = codes[declaration].trim()
            // ```
            let next: &str = codes[declaration].trim();
            if !next.is_empty() && !next.starts_with("#[") {
                break;
            }
            declaration += 1;
        }
        if declaration >= codes.len() {
            continue;
        }
        // What: the span of the item this attribute block belongs to.
        // Why: one entry per guarded item is what the findings ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // items.push({ firstLine: declaration, lastLine: theLineThatClosesIt(codes, declaration) })
        // ```
        let span: AnItem = AnItem {
            first_line: declaration,
            last_line: the_line_that_closes_it(codes, declaration),
        };
        items.push(span);
    }
    return items;
}

/// What:
/// `fn stands_in_a_guarded_item(items: &[AnItem], line: usize) -> bool` answers whether a zero-based line stands
/// inside one of the spans.
/// Why:
/// A read inside the guarded item is compiled out of the build that ships,
/// and the same read in any other place is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standsInAGuardedItem(items: AnItem[], line: number): boolean {
///   return items.some((item) => line >= item.firstLine && line <= item.lastLine)
/// }
/// ```
fn stands_in_a_guarded_item(
    items: &[AnItem],
    line: usize,
) -> bool {
    for item in items {
        if line >= item.first_line && line <= item.last_line {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn findings() -> (Vec<String>, Vec<PathBuf>)` reads every shipped source.
/// It answers one line per occurrence of the variable's name,
/// or of a read of the environment through the crate's constant for it,
/// that stands outside a guarded item.
/// It answers the files it read as well.
/// Why:
/// The two answers let one test check the readings.
/// Another test checks that the walk reached the file the rule is about,
/// so a walk that found nothing cannot pass for a clean crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findings(): { findings: string[]; files: string[] } { ... }
/// ```
fn findings() -> (Vec<String>, Vec<PathBuf>) {
    let root: PathBuf = this_crate();
    // What: the files the walk read, collected by `shipped_sources`.
    // Why: the test that the walk reached the crate's sources asks this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = []
    // ```
    let mut files: Vec<PathBuf> = Vec::new();
    shipped_sources(&root.join(SHIPPED_FOLDER), &mut files);
    // What: the read the walk looks for, as a squashed line holds it.
    // Why: the guarded read names no text of its own, so the text alone would not find it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readOfIt = `var_os(${THE_CONSTANT_THIS_CRATE_READS})`
    // ```
    let read_of_it: String = format!("var_os({THE_CONSTANT_THIS_CRATE_READS})");
    // What: the findings, one line per hit outside a guarded item.
    // Why: the finding test asserts this list is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hits: string[] = []
    // ```
    let mut hits: Vec<String> = Vec::new();
    for file in &files {
        // What: the file's bytes read as text.
        // Why: a shipped source file that cannot be read is a finding in itself, not a file to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(file, 'utf8')
        // ```
        let text: String = fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("read the source file {}: {error}", file.display()));
        // What: every line of the file with its comment removed, in the file's own order.
        // Why: the walk decides on code alone, and the item spans are lines of this list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const codes = text.split('\n').map(withoutItsComment)
        // ```
        let codes: Vec<&str> = text.lines().map(without_its_comment).collect();
        // What: the spans of this file's items that carry the feature.
        // Why: a hit inside one of them is compiled out of the release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const items = theGuardedItems(codes)
        // ```
        let items: Vec<AnItem> = the_guarded_items(&codes);
        for (index, code) in codes.iter().enumerate() {
            // What: whether this line's code holds the variable's name.
            // Why: a line that names the channel is a line the release must not hold.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const namesIt = code.includes(THE_VARIABLES_NAME)
            // ```
            let names_it: bool = code.contains(THE_VARIABLES_NAME);
            // What: the same line with every space, tab and line end removed.
            // Why: a call may be written with a space between its name and its parentheses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const squashed = [...code].filter((character) => !/\s/.test(character)).join('')
            // ```
            let squashed: String = code
                .chars()
                .filter(|character| return !character.is_ascii_whitespace())
                .collect();
            // What: whether this line reads the environment through the crate's own name for the variable.
            // Why: that read is the seam itself, and it is what a release must not hold.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const readsIt = squashed.includes(readOfIt)
            // ```
            let reads_it: bool = squashed.contains(&read_of_it);
            if !names_it && !reads_it {
                continue;
            }
            if stands_in_a_guarded_item(&items, index) {
                continue;
            }
            // What: the crate-relative path of the file the hit stands in.
            // Why: a finding names the file a reader has to open.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relative = file.slice(root.length)
            // ```
            let relative: String = file
                .strip_prefix(&root)
                .unwrap_or(file.as_path())
                .display()
                .to_string();
            // What: the shape the line holds, named in the finding.
            // Why: a reader has to know whether the line names the variable or reads it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const shape = namesIt ? THE_VARIABLES_NAME : `var_os(${THE_CONSTANT_THIS_CRATE_READS})`
            // ```
            let shape: &str = if names_it {
                THE_VARIABLES_NAME
            } else {
                &read_of_it
            };
            hits.push(format!(
                "{relative}:{}: `{shape}` -- a release build reads no such variable: an occurrence belongs in \
                 `src/toolchain/the_process_table_this_run_reads.rs` behind `{THE_ATTRIBUTE_THAT_HIDES_IT}`, and the \
                 arm without the feature answers `None` without reading anything",
                index + 1
            ));
        }
    }
    return (hits, files);
}

/// The walk reaches the shipped sources,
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
            "the walk never read {needed}, so it cannot say anything about the file that reads the process table"
        );
    }
    // What: the crate's own name for the variable is what the guarded declaration and the guarded read hold.
    // Why: a walk over an empty list, or over another folder, would otherwise be green.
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

/// No shipped read of the process table stands outside the feature.
#[test]
fn no_shipped_read_of_the_process_table_stands_outside_the_feature() {
    let (hits, files) = findings();
    assert!(
        hits.is_empty(),
        "{} of {} shipped files name the process table's variable or read it outside an item behind `{}`:\n{}",
        hits.len(),
        files.len(),
        THE_ATTRIBUTE_THAT_HIDES_IT,
        hits.join("\n")
    );
}

//! What:
//! The check that no shipped line of this crate spells a path's text without the rule
//! that decides how a path is shown in a line this tool prints.
//! Why:
//! Every path here comes from the account,
//! and a folder's name may hold a line break or a terminal escape.
//! `src/a_path_in_a_printed_line.rs` states the two spellings that keep such a character out of printed lines:
//! and `shell_quote_on_one_line` from the shared package for a path inside a command a person pastes,
//! and `shown_in_a_sentence` for one inside a sentence,
//! and two hundred and twenty-eight places of `src` call the second of them,
//! while nothing failed when a new line interpolated a path with neither (issue 6871).
//! A later round that writes `format!("… {}", path.display())` would print a folder's own line ends with no test
//! noticing;
//! this file is that noticing,
//! and it is the sibling of `tests/no_shipped_code_reads_the_environment_as_text.rs`,
//! which holds the crate's other text-boundary rule the same way.
//! It reads the folder rather than a list of file names,
//! so a part added to a subfolder is scanned instead of skipped,
//! and a walk that reached no file fails instead of passing.
//!
//! What counts as a path interpolation,
//! which is the whole of this check's subject:
//! a place where the shipped source turns a path into a line's text by one of three spellings,
//! `.display()`,
//! `.to_string_lossy()`,
//! and a `{:?}` placement whose own name says the value is a path,
//! and where that text does not pass through `shown_in_a_sentence` or the shared one-line quoting function.
//! The two routes out of a finding are these:
//! the site shows the path with one of the two functions where the path stands,
//! or the site names itself in the table beside this file with the reason the text it makes cannot add a line.
//! A route the table records is of two kinds,
//! and the table says which on every row:
//! a line the tool prints,
//! whose writer applies `shown_in_a_sentence` to the whole line where it becomes bytes
//! (`notices::say_on` and `notices::report_line_on`),
//! and a text that is no printed line at all,
//! such as a comment,
//! a label handed to a parser,
//! a program's own command or argument,
//! an environment value,
//! a document's string,
//! or a name compared against another.
//! What this check cannot see,
//! and why,
//! is stated in the report beside it:
//! a path turned into text by another call,
//! such as `Path::to_str` or a `{:?}` placement whose name is not a path's,
//! is not one of the three spellings,
//! and a text carried to a writer through a variable that four functions away holds a path
//! is not an interpolation this check can read;
//! both were searched with `grep` for the round's own audit,
//! and neither is what the walk decides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listed: ListedSite[] = parseTable(THE_AUDIT_TABLE)
//! const flagged: FlaggedLine[] = everyShippedSource().flatMap((file) => shapesIn(shippedCode(file)))
//! expect(unaccounted(flagged, listed)).toEqual([])
//! expect(miscounted(flagged, listed)).toEqual([])
//! ```

use monochromatic_empty_home as _;

/// Imports the file-system module that reads a folder's entries and a file's text.
use std::fs;
/// Imports the borrowed and owned path types.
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
/// which may print anything they like.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_FOLDER = 'src'
/// ```
const SHIPPED_FOLDER: &str = "src";

/// What:
/// `const THE_AUDIT_TABLE: &str = include_str!("…")` is the table beside this file,
/// one row per line of `src` that spells a path's text,
/// with the reason that spelling cannot add a line to what the tool prints.
/// Why:
/// The round that added the check had to decide every one of those lines once,
/// and a table keeps that decision readable without growing this file past the linter's code-line limit;
/// a row is read at compile time,
/// so a table that went missing stops the build instead of the run.
/// The columns are the file,
/// the number of its flagged lines,
/// the piece of text those lines hold,
/// the kind of route,
/// and the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_AUDIT_TABLE: string = readFileSync(new URL('./every-path-this-crate-spells-without-the-rule.txt', import.meta.url), 'utf8')
/// ```
const THE_AUDIT_TABLE: &str = include_str!("every_path_this_crate_spells_without_the_rule.txt");

/// What:
/// `const SHAPES: &[(&str, &str)]` pairs each spelling that turns a path into text with what makes it that.
/// Why:
/// A finding has to say what the line does,
/// and the three are three different calls:
/// a path shown lossily,
/// operating-system text read as text,
/// and a `Debug` placement whose own name says the value is a path.
/// Gotcha:
/// `.to_string_lossy()` is also a call on text that is no path,
/// such as the value of an environment variable,
/// so the walk reports every line that holds the call,
/// and the table is where each one is judged;
/// this is why the reason is a column and not a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHAPES = [
///   ['.display()', 'a path spelled as text, and lossily'],
///   ['.to_string_lossy()', 'operating-system text spelled as text'],
///   ['path:?}', 'a Debug placement whose name says the value is a path'],
/// ]
/// ```
const SHAPES: &[(&str, &str)] = &[
    (
        ".display()",
        "`Path::display` turns a path into text, and a byte that is no text becomes the replacement character",
    ),
    (
        ".to_string_lossy()",
        "operating-system text, which is a path's own bytes or one of its components, turned into text",
    ),
    (
        "path:?}",
        "a `Debug` placement whose own name says the value is a path, which is how `path_text` spells one",
    ),
];

/// What:
/// `const SHOWN_AT_THE_LINE: &str = "shown-at-the-line";` is the row kind of a text that stands in a line the tool
/// prints and is shown there.
/// Why:
/// The sentence rule is applied where a line becomes bytes
/// (`notices::say_on` and `notices::report_line_on` pass the whole line through `shown_in_a_sentence`),
/// so a path interpolated anywhere in that line cannot add a line to it,
/// and a row has to be able to say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_AT_THE_LINE = 'shown-at-the-line'
/// ```
const SHOWN_AT_THE_LINE: &str = "shown-at-the-line";

/// What:
/// `const NOT_PRINTED: &str = "not-printed";` is the row kind of a text that is no line the tool prints.
/// Why:
/// A comment,
/// a label handed to a parser,
/// a program's own command or argument,
/// an environment value,
/// a document's string and a name compared against another
/// are turned into text for something other than a printed line,
/// and a row has to be able to say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_PRINTED = 'not-printed'
/// ```
const NOT_PRINTED: &str = "not-printed";

/// What:
/// `const NOT_A_PATH: &str = "not-a-path";` is the row kind of an account's own name that is no path.
/// Why:
/// A file's name or a toolchain's directory name is not a path,
/// so the crate's rule for showing a path does not cover it,
/// and a row has to be able to say that rather than claim a safety the source does not hold,
/// which is what the round's report records as the check's one known gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_A_PATH = 'not-a-path'
/// ```
const NOT_A_PATH: &str = "not-a-path";

/// What:
/// `const FILES_THE_RULE_NEEDS: &[&str]` names the shipped files a working walk must reach:
/// the two that state and apply the rule,
/// and one that shows a path in several sentences.
/// Why:
/// A walk that read no file,
/// or read the wrong folder,
/// would find nothing and pass;
/// naming these makes that failure a finding instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES_THE_RULE_NEEDS = ['src/a_path_in_a_printed_line.rs', 'src/notices.rs', 'src/toolchain/worktrees.rs']
/// ```
const FILES_THE_RULE_NEEDS: &[&str] = &[
    "src/a_path_in_a_printed_line.rs",
    "src/notices.rs",
    "src/toolchain/worktrees.rs",
];

/// What:
/// `const THE_RULE_IT_WANTS: &str = "shown_in_a_sentence(";` is the call this rule is about.
/// Why:
/// Finding it in the shipped code is what shows this guard reads that code at all:
/// a walk that reached no file would otherwise pass every check without looking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_RULE_IT_WANTS = 'shown_in_a_sentence('
/// ```
const THE_RULE_IT_WANTS: &str = "shown_in_a_sentence(";

/// What:
/// `struct AFlaggedLine` is one line of the shipped source that spells a path's text,
/// held with the file it stands in,
/// the line number a reader opens,
/// and the line's own code with any comment removed.
/// Why:
/// The three answers are what a finding names and what a table row is matched against,
/// and a line number alone would stop matching as soon as a file above it grew.
struct AFlaggedLine {
    /// The file's path relative to the crate's folder.
    file: String,
    /// The line number a person reads in an editor.
    number: usize,
    /// The line's code with any comment removed,
    /// which is what a table row's text is found in.
    code: String,
}

/// What:
/// `struct AListedSite` is one row of the table:
/// a file and a piece of text that stands in the lines of it the walk flags,
/// how many such lines there are,
/// the kind of route,
/// and the reason.
/// Why:
/// Naming the text rather than the line number is what keeps a row true when the file above it changes,
/// and the count is what catches a second copy of the same spelling added beside the first.
struct AListedSite {
    /// The file's path relative to the crate's folder.
    file: String,
    /// How many of that file's flagged lines hold `text`.
    lines: usize,
    /// A piece of the flagged line itself.
    text: String,
    /// `SHOWN_AT_THE_LINE` or `NOT_PRINTED`.
    kind: String,
    /// Why this spelling cannot add a line to what the tool prints.
    why: String,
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
    // What: `env!("CARGO_MANIFEST_DIR")` is a macro that reads one environment variable while the program is
    // compiled and pastes its value in as a string literal, so nothing is read from the environment at run time.
    // Why: The crate's folder is known when it is built; asking at run time could get another folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder: string = process.env.CARGO_MANIFEST_DIR ?? ''
    // ```
    let folder: &str = env!("CARGO_MANIFEST_DIR");
    // What: `PathBuf::from(...)` builds the owning path type out of the text; its borrowed sibling is `Path`.
    // Why: The walk joins names onto this folder, which is what the owning form offers.
    return PathBuf::from(folder);
}

/// What:
/// `fn shipped_sources(folder: &Path, found: &mut Vec<PathBuf>)` collects every `.rs` file below `folder` whose
/// name does not end in `_tests`,
/// because a file of unit tests sits in `src` and is compiled into the test binary alone.
/// Why:
/// The walk sees a subfolder added later without a list that goes stale,
/// and the `_tests` rule keeps the crate's own unit tests,
/// which may print anything,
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
    // What: `fs::read_dir(...)` answers a `Result`; `.unwrap_or_else(...)` takes the entries out and ends the test
    // with the folder's name when it cannot.
    // Why: A folder this check cannot read is a check that proves nothing, and it has to say which folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(folder, { withFileTypes: true })
    // ```
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("read the folder {}: {error}", folder.display()));
    for entry in entries {
        // What: `entry.expect(...)` takes one directory entry out of its `Result`, and `.path()` builds the full
        // path of that file or folder inside `folder`.
        // Why: The walk needs the child's own path to descend into a folder or to read a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = join(folder, entry.name)
        // ```
        let child = entry.expect("read a directory entry").path();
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
        // `.to_string_lossy()` writes it as text;
        // `.unwrap_or_default()` gives the empty text when the path names no file at all.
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
/// `fn without_its_comment(line: &str) -> &str` answers one line with any comment removed.
/// Why:
/// A comment that shows what the bad spelling looked like is not a bad spelling,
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
/// `fn listed_sites() -> Vec<AListedSite>` reads the table beside this file into one value per row.
/// Why:
/// The table is the round's own audit,
/// so a row that cannot be read has to stop the run with the row's number rather than be skipped;
/// a skipped row would leave a line of the source unaccounted and pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedSites(): ListedSite[] { return THE_AUDIT_TABLE.split('\n').filter((row) => row.trim() !== '' && !row.startsWith('#')).map(parseRow) }
/// ```
fn listed_sites() -> Vec<AListedSite> {
    // What: `Vec::new()` makes an empty growable list; its siblings are the fixed-size array and a borrowed slice.
    // Why: The rows are read at run time, so the list grows as they are found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sites: ListedSite[] = []
    // ```
    let mut sites: Vec<AListedSite> = Vec::new();
    // What: `.lines().enumerate()` walks the table one line at a time, pairing each with its number from one.
    // Why: A row that cannot be read is named by the number a person reads in an editor.
    for (index, row) in THE_AUDIT_TABLE.lines().enumerate() {
        // What: `.trim_start()` and `.starts_with('#')` skip the table's own heading lines, and `.is_empty()`
        // skips a blank line; both continue to the next row.
        // Why: The heading says what the columns are, and it is not a row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = row.trimStart()
        // if (trimmed === '' || trimmed.startsWith('#')) continue
        // ```
        let trimmed: &str = row.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // What: `.split('\t')` cuts the row at each tab into its five columns.
        // Why: A tab is the one byte no path, no line of Rust and no sentence of this table holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const columns = row.split('\t')
        // ```
        let columns: Vec<&str> = row.split('\t').collect();
        if columns.len() != 5 {
            panic!(
                "row {} of the audit table holds {} columns where every row holds 5: file, lines, text, kind, why",
                index + 1,
                columns.len()
            );
        }
        // What: `columns[1].parse::<usize>()` reads the count as a number; `.unwrap_or_else(...)` ends the run with
        // the row's number when the column is not one.
        // Why: A count that is not a number cannot be compared with the walk's answer, and skipping it would hide
        // the lines it stands for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = Number.parseInt(columns[1], 10)
        // if (Number.isNaN(lines)) throw new Error(`row ${index + 1} has no number in its second column`)
        // ```
        let lines: usize = columns[1].parse::<usize>().unwrap_or_else(|_| {
            panic!(
                "row {} holds no number in its second column: {}",
                index + 1,
                columns[1]
            )
        });
        if lines == 0 {
            panic!(
                "row {} stands for no line of the source, which accounts for nothing",
                index + 1
            );
        }
        // What: `columns[3]` is the kind of route, and it has to be one of the three this check knows.
        // Why: A mistyped kind would otherwise be a row the check reads and never asks about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (![SHOWN_AT_THE_LINE, NOT_PRINTED, NOT_A_PATH].includes(columns[3])) throw new Error(`row ${index + 1} names no kind of route`)
        // ```
        if columns[3] != SHOWN_AT_THE_LINE && columns[3] != NOT_PRINTED && columns[3] != NOT_A_PATH
        {
            panic!(
                "row {} names the route `{}`, and a row names `{SHOWN_AT_THE_LINE}`, `{NOT_PRINTED}` or \
                 `{NOT_A_PATH}`",
                index + 1,
                columns[3]
            );
        }
        // What: `sites.push(AListedSite { ... })` appends one row, copying each column into the owning text type.
        // Why: The walk below asks every row of the file it was given, so each row has to be held whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sites.push({ file: columns[0], lines, text: columns[2], kind: columns[3], why: columns[4] })
        // ```
        sites.push(AListedSite {
            file: String::from(columns[0]),
            lines,
            text: String::from(columns[2]),
            kind: String::from(columns[3]),
            why: String::from(columns[4]),
        });
    }
    return sites;
}

/// What:
/// `fn flagged_lines() -> (Vec<AFlaggedLine>, Vec<PathBuf>)` reads every shipped source and answers one value per
/// line that spells a path's text,
/// together with the files it read.
/// Why:
/// The two answers let one test check the spellings and another check that the walk reached the files the rule is
/// about,
/// so a walk that found nothing cannot pass for a clean crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flaggedLines(): { flagged: FlaggedLine[]; files: string[] } { ... }
/// ```
fn flagged_lines() -> (Vec<AFlaggedLine>, Vec<PathBuf>) {
    let root: PathBuf = this_crate();
    let mut files: Vec<PathBuf> = Vec::new();
    shipped_sources(&root.join(SHIPPED_FOLDER), &mut files);
    // What: `Vec::new()` starts the list of flagged lines; `&mut` below lends it to the loop.
    // Why: One run reports every spelling at once instead of stopping at the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flagged: FlaggedLine[] = []
    // ```
    let mut flagged: Vec<AFlaggedLine> = Vec::new();
    for file in &files {
        // What: `fs::read_to_string(...)` reads a file's bytes as text and answers a `Result`;
        // `.unwrap_or_else(...)` ends the test with the file's name when the file is not text or cannot be read.
        // Why: A shipped source file that cannot be read is a finding in itself, not a file to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(file, 'utf8')
        // ```
        let text: String = fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("read the source file {}: {error}", file.display()));
        // What: `.lines().enumerate()` walks the file one line at a time, pairing each line with its number.
        // Why: A finding names the line a reader has to open, and the file alone would leave them to search it.
        for (index, line) in text.lines().enumerate() {
            // What: `without_its_comment(line)` answers the line's code alone, so a comment that shows a spelling is
            // not taken for one.
            // Why: This crate explains its own defects in comments, and the rule is about code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const code = withoutItsComment(line)
            // ```
            let code: &str = without_its_comment(line);
            // What: `.chars().filter(...).collect()` joins the code's characters with every whitespace removed.
            // Why: A call may be written with a space before its parentheses, and a rule that matched only one
            // spelling would be a rule a later round escapes by pressing the space bar.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const squashed = [...code].filter((character) => !/\s/.test(character)).join('')
            // ```
            let squashed: String = code
                .chars()
                .filter(|character| return !character.is_ascii_whitespace())
                .collect();
            // What: `SHAPES.iter().any(...)` answers whether one of the three spellings stands on this line.
            // Why: A line is read once and reported once, however many of the spellings it holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const holdsAShape = SHAPES.some(([shape]) => squashed.includes(shape))
            // ```
            let holds_a_shape: bool = SHAPES.iter().any(|shape| return squashed.contains(shape.0));
            if !holds_a_shape {
                continue;
            }
            // What: `file.strip_prefix(&root)` answers the file's name relative to the crate's folder, and
            // `.display().to_string()` writes that path as text.
            // Why: A table row names `src/…`, which is the path a reader opens from the crate's folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relative = relativeTo(root, file)
            // ```
            let relative: String = file
                .strip_prefix(&root)
                .unwrap_or(file.as_path())
                .display()
                .to_string();
            // What: `flagged.push(AFlaggedLine { ... })` appends the file, the line's number and its code.
            // Why: Every check below reads these three answers and nothing else.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // flagged.push({ file: relative, number: index + 1, code: code.toString() })
            // ```
            flagged.push(AFlaggedLine {
                file: relative,
                number: index + 1,
                code: String::from(code),
            });
        }
    }
    return (flagged, files);
}

/// What:
/// `fn unaccounted(flagged: &[AFlaggedLine], listed: &[AListedSite]) -> Vec<String>` answers one line per flagged
/// line that no row of the table accounts for.
/// Why:
/// This is the finding the rule exists for:
/// a line that spells a path's text and shows it with neither function,
/// and a table that has not decided what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unaccounted(flagged: FlaggedLine[], listed: ListedSite[]): string[] {
///   return flagged.filter((line) => !listed.some((site) => site.file === line.file && line.code.includes(site.text))).map(describe)
/// }
/// ```
fn unaccounted(
    flagged: &[AFlaggedLine],
    listed: &[AListedSite],
) -> Vec<String> {
    // What: `Vec::new()` starts the list of findings this function answers.
    // Why: The test prints every one of them in one run, so a round sees its whole work at once.
    let mut findings: Vec<String> = Vec::new();
    for line in flagged {
        // What: `.any(...)` answers whether one row names this line's file and holds a piece of this line's code.
        // Why: A row is matched by what the line says, not by where it stands, so a row stays true when the file
        // above it grows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const accounted = listed.some((site) => site.file === line.file && line.code.includes(site.text))
        // ```
        let accounted: bool = listed
            .iter()
            .any(|site| return site.file == line.file && line.code.contains(&site.text));
        if accounted {
            continue;
        }
        // What: `.chars().filter(...).collect()` joins the line's characters with every whitespace removed, which
        // is how `flagged_lines` decided the line holds a spelling.
        // Why: The finding has to name the call the line makes, and the call may be written with a space in it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const squashed = [...line.code].filter((character) => !/\s/.test(character)).join('')
        // ```
        let squashed: String = line
            .code
            .chars()
            .filter(|character| return !character.is_ascii_whitespace())
            .collect();
        // What: `.map(|shape| ...)` names the spellings the line holds, and `.collect::<Vec<String>>().join(", ")`
        // puts them in one list.
        // Why: A reader has to know which of the three calls the line makes before deciding how to route it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shapes = SHAPES.filter(([shape]) => squashed.includes(shape)).map(([shape]) => `\`${shape}\``).join(', ')
        // ```
        let shapes: String = SHAPES
            .iter()
            .filter(|shape| return squashed.contains(shape.0))
            .map(|shape| return format!("`{}`", shape.0))
            .collect::<Vec<String>>()
            .join(", ");
        findings.push(format!(
            "{}:{}: spells a path with {shapes} and shows it with neither `shown_in_a_sentence` nor \
             the shared one-line quoting function, and no row of the audit table accounts for it:\n    {}",
            line.file, line.number, line.code
        ));
    }
    return findings;
}

/// What:
/// `fn miscounted(flagged: &[AFlaggedLine], listed: &[AListedSite]) -> Vec<String>` answers one line per row of the
/// table whose count is not how many flagged lines of that file hold its text.
/// Why:
/// A row keeps the audit honest in both directions:
/// a row whose lines were routed or removed is stale,
/// and a second copy of the same spelling beside the first adds a line the row never judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function miscounted(flagged: FlaggedLine[], listed: ListedSite[]): string[] {
///   return listed.filter((site) => flagged.filter((line) => line.file === site.file && line.code.includes(site.text)).length !== site.lines).map(describe)
/// }
/// ```
fn miscounted(
    flagged: &[AFlaggedLine],
    listed: &[AListedSite],
) -> Vec<String> {
    // What: `Vec::new()` starts the list of findings this function answers.
    // Why: The test prints every stale or miscounted row of the table in one run.
    let mut findings: Vec<String> = Vec::new();
    for site in listed {
        // What: `.filter(...).count()` answers how many flagged lines of the row's file hold the row's text.
        // Why: That number is what the row claims, so the two are compared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = flagged.filter((line) => line.file === site.file && line.code.includes(site.text)).length
        // ```
        let found: usize = flagged
            .iter()
            .filter(|line| return line.file == site.file && line.code.contains(&site.text))
            .count();
        if found == site.lines {
            continue;
        }
        findings.push(format!(
            "the audit table's row for `{}` in {} stands for {} line(s) of kind `{}`, and {found} flagged line(s) of \
             that file hold it: route the line through the rule and delete the row, or judge it and mend the count; the \
             row says: {}",
            site.text, site.file, site.lines, site.kind, site.why
        ));
    }
    return findings;
}

/// The walk reaches the files the rule is about,
/// so a clean finding list is a reading of the crate and not of nothing.
#[test]
fn the_walk_reaches_the_shipped_sources() {
    let (_, files) = flagged_lines();
    assert!(
        files.len() > 200,
        "the walk read {} shipped files, which is too few to be this crate: {files:?}",
        files.len()
    );
    let root: PathBuf = this_crate();
    for needed in FILES_THE_RULE_NEEDS {
        let path: PathBuf = root.join(needed);
        assert!(
            files.contains(&path),
            "the walk never read {needed}, so it cannot say anything about the rule this check is about"
        );
    }
    // What: the rule this check wants is the crate's showing of a path in a sentence, and one shipped file has to
    // hold a call of it for the guard to be reading the code it guards.
    // Why: a walk over an empty list, or over another folder, would otherwise be green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(files.some((file) => readFileSync(file, 'utf8').includes(THE_RULE_IT_WANTS))).toBe(true)
    // ```
    let rule_seen: bool = files.iter().any(|file| {
        let text: String = fs::read_to_string(file).expect("read a shipped source file");
        return text.contains(THE_RULE_IT_WANTS);
    });
    assert!(
        rule_seen,
        "no shipped file holds `{THE_RULE_IT_WANTS}`, so this guard cannot be reading the code it guards"
    );
}

/// No shipped line spells a path's text without the rule,
/// or without a row of the table saying why that spelling cannot add a line.
#[test]
fn no_shipped_line_spells_a_path_without_the_rule() {
    let (flagged, files) = flagged_lines();
    let listed: Vec<AListedSite> = listed_sites();
    let findings: Vec<String> = unaccounted(&flagged, &listed);
    assert!(
        findings.is_empty(),
        "{} of the {} flagged lines of {} shipped files spell a path's text with neither \
         `shown_in_a_sentence` nor the shared one-line quoting function:\n{}",
        findings.len(),
        flagged.len(),
        files.len(),
        findings.join("\n")
    );
}

/// Every row of the table still stands for the lines it was written for.
#[test]
fn every_row_of_the_table_stands_for_its_lines() {
    let (flagged, files) = flagged_lines();
    let listed: Vec<AListedSite> = listed_sites();
    let findings: Vec<String> = miscounted(&flagged, &listed);
    assert!(
        findings.is_empty(),
        "{} of the {} rows of the audit table stand for a number of lines that the {} shipped files do not hold:\n{}",
        findings.len(),
        listed.len(),
        files.len(),
        findings.join("\n")
    );
}

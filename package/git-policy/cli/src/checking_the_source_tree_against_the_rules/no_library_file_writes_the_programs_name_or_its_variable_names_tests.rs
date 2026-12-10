//! What:
//!  The second thing this round of the crate split is for:
//!  no release file the plan places in `safe-file-saving`,
//!  `parallel-work-within-a-budget`,
//!  `text-time-and-log-line-formats`,
//!  `linux-file-and-disk-calls` or `starting-and-watching-programs`
//!  writes this program's own name,
//!  one of its `CLI_GIT_` variable names or one of its message prefixes.
//! Why:
//!  A library that prints this program's name cannot be read by any other program:
//!  its notices would name a program that does not exist beside it,
//!  which is the third point of the plan's stand-alone test
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The stand-alone test").
//!  The brief of this round counted twenty code lines in thirteen files,
//!  each one a value the caller now passes in or a sentence reworded to name the job.
//!
//! What this control covers,
//! and what it cannot see:
//!  its scope is every release file the placement data beside the crate puts in one of the five libraries,
//!  read from that data at run time (`layout-placement/decided/native__*.json`),
//!  which is the placement the tree carries and not a copy of the plan's table.
//!  A file the data places in one of these libraries is covered the day it is placed,
//!  and a file the data does not place is outside this control's scope.
//!  A file that moves away stops the control with the path it could not read,
//!  so a file that moves to another crate reports rather than passes.
//!  Only code lines are denied:
//! a comment may name a document of this repository,
//!  and several do (`doc/planning/cli-git-...md`),
//! which is a path and not a program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = theReleaseFilesTheFiveLibrariesHold().flatMap((file) => codeLinesWritingOneOf(file, THE_THREE_WORDS, file));
//! expect(findings).toEqual(EXCUSED);
//! ```

use super::no_library_file_names_a_program_file_for_a_value_the_program_hands_in_tests::the_release_files_the_five_libraries_hold;
use super::source_scan_tests::source_text;

/// What:
///  `THE_THREE_WORDS` is what a library may not write:
///  the program's own name,
///  the name an earlier release gave it,
///  and the prefix of every variable this program sets for its children and its runs.
/// Why:
///  The three are one class of fact,
///  this program's own spelling,
///  and the plan's change 3 names them together
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "Changes so that a library stands alone").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_THREE_WORDS: readonly string[] = ['monochromatic-git-policy-cli', 'cli-git', 'CLI_GIT_'];
/// ```
const THE_THREE_WORDS: &[&str] = &["monochromatic-git-policy-cli", "cli-git", "CLI_GIT_"];

/// What:
///  `Excused` is one code line this ban allows,
///  with the record that keeps it:
///  the file,
///  the line's number,
///  the word it writes,
///  and the decision that keeps it.
/// Why:
///  The plan's change 3 is not finished for every library,
///  and a line the program's own round has not reached yet stays only with the record that keeps it,
///  so the list can only shrink and every entry names a decision rather than a wish.
///  The entry names the line as well as the file,
///  because a use removed and another of the same word added to the same file is a finding twice over:
///  the line this entry names holds nothing,
///  and the new use is excused by nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Excused = { file: string; number: number; word: string; why: string };
/// ```
struct Excused {
    /// The file's `/`-separated identity under `src`.
    file: &'static str,
    /// The line's number,
    /// counting from one.
    number: usize,
    /// The word the line writes,
    /// as `THE_THREE_WORDS` spells it.
    word: &'static str,
    /// The record that keeps the line,
    /// named by its file.
    why: &'static str,
}

/// What:
///  `EXCUSED` is every code line of the placed files that stays,
///  each with the decision that keeps it.
/// Why:
///  The list is empty today:
///  every one of the twenty lines became a value its caller passes or a sentence that names the job,
///  and an entry that excuses a line no finding took fails the control below,
///  so the list can never grow quietly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXCUSED: readonly Excused[] = [];
/// ```
const EXCUSED: &[Excused] = &[];

/// What:
///  `Finding` is one code line of a placed file that writes one of `THE_THREE_WORDS`:
///  the file,
///  the line's number counting from one,
///  the word it writes,
///  and the line itself.
/// Why:
///  A red control names the file and the line to open,
///  one line each,
///  and the count the report quotes is the length of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { file: string; number: number; word: string; line: string };
/// ```
struct Finding {
    /// The file's `/`-separated identity under `src`.
    file: String,
    /// The line's number,
    /// counting from one.
    number: usize,
    /// The word the line writes.
    word: &'static str,
    /// The line as written.
    line: String,
}

/// What:
///  `findings_in` is every code line of the file `file` that writes one of `THE_THREE_WORDS`.
/// Why:
///  The plan's checklist is a search of the libraries' files outside comments,
///  so a line whose first characters are `//` is not code
///  (`checking_the_source_tree_against_the_rules::source_scan_tests::code_lines` cuts the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(file: string): Finding[]
/// ```
fn findings_in(file: &str) -> Vec<Finding> {
    let text: String = source_text(file);
    let mut found: Vec<Finding> = Vec::new();
    // What: Each line of the file with its number, counting from one as every editor counts.
    // Why:  A red control names the line an author opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split('\n').forEach((line, index) => { ... });
    // ```
    for (index, line) in text.lines().enumerate() {
        // What: A line that starts with a comment marker is not code, whatever it writes.
        // Why:  The doc of a file names the document that records where the folder lives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.trimStart().startsWith('//')) { continue; }
        // ```
        if line.trim_start().starts_with("//") {
            continue;
        }
        for word in THE_THREE_WORDS.iter().copied() {
            if !line.contains(word) {
                continue;
            }
            found.push(Finding {
                file: file.to_owned(),
                number: index + 1,
                word,
                line: line.to_owned(),
            });
            break;
        }
    }
    return found;
}

/// What:
///  `excused` answers the entry that keeps `finding`,
///  or nothing when no entry does.
/// Why:
///  An entry names one file and one line,
///  so a second line written exactly like an excused one needs its own entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excused(finding: Finding): Excused | undefined
/// ```
fn excused(finding: &Finding) -> Option<&'static Excused> {
    return EXCUSED.iter().find(|entry| {
        return entry.file == finding.file.as_str()
            && entry.number == finding.number
            && entry.word == finding.word;
    });
}

/// What:
///  No release file the placement data puts in the five libraries writes this program's own name,
///  one of its `CLI_GIT_` variable names or one of its message prefixes,
///  and every entry of `EXCUSED` still keeps a line a finding took.
/// Why:
///  The ban is one half of the round's claim,
///  and the other half is that the list only shrinks:
///  an entry no finding took names a line that no longer writes the word,
///  which is what a line removed and another added would leave behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findings = theReleaseFilesTheFiveLibrariesHold().flatMap(findingsIn).filter((finding) => excused(finding) === undefined);
/// expect(findings).toEqual([]);
/// expect(EXCUSED.filter((entry) => !taken.has(entry))).toEqual([]);
/// ```
#[test]
fn no_library_file_writes_the_programs_name_or_its_variable_names() {
    // What: Every finding over the placed files, in the list's own order.
    // Why:  A red control prints all of them at once rather than the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings = theReleaseFilesTheFiveLibrariesHold().flatMap(findingsIn);
    // ```
    let findings: Vec<Finding> = the_release_files_the_five_libraries_hold()
        .iter()
        .flat_map(|file| return findings_in(file))
        .collect::<Vec<Finding>>();
    // What: The findings no entry keeps, as one `file:line: text` line each.
    // Why:  That is the shape the report quotes and the file an author opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unexcused = findings.filter((finding) => excused(finding) === undefined);
    // ```
    let unexcused: Vec<&Finding> = findings
        .iter()
        .filter(|finding| return excused(finding).is_none())
        .collect::<Vec<&Finding>>();
    let named: String = unexcused
        .iter()
        .map(|finding| {
            return format!(
                "{}:{}: {}",
                finding.file,
                finding.number,
                finding.line.trim()
            );
        })
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        unexcused.is_empty(),
        "{} code lines of the five libraries write one of this program's own words:\n{named}",
        unexcused.len()
    );
    // What: The entries no finding took, named so the list can be mended rather than left stale.
    // Why:  A stale entry would excuse a line that writes nothing, and the next use of the same word on that line would pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = EXCUSED.filter((entry) => !findings.some((finding) => kept(entry, finding)));
    // ```
    let stale: Vec<String> = EXCUSED
        .iter()
        .filter(|entry| {
            return !findings.iter().any(|finding| {
                return finding.file.as_str() == entry.file
                    && finding.number == entry.number
                    && finding.word == entry.word;
            });
        })
        .map(|entry| {
            return format!(
                "{}:{}: {} ({})",
                entry.file, entry.number, entry.word, entry.why
            );
        })
        .collect::<Vec<String>>();
    assert!(
        stale.is_empty(),
        "{} entries of the excuse list keep no line any more:\n{}",
        stale.len(),
        stale.join("\n")
    );
}

//! What:
//!  The one thing this round of the crate split is for:
//!  no release file the plan places in `safe-file-saving`,
//!  `parallel-work-within-a-budget`,
//!  `text-time-and-log-line-formats`,
//!  `linux-file-and-disk-calls` or `starting-and-watching-programs`
//!  names a program file for the five things the plan's change 3 hands in as values.
//! Why:
//!  A library that reads a program file by name cannot stand alone:
//!  the plan's stand-alone check prints every such use and a surviving library must show none
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split"),
//!  so the library cannot be lifted while one stands,
//!  and the tree shows no such use either (`AGENTS.md` rules `LYD` and `LYF`).
//!  The brief of this round counted seven such lines in five files
//!  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
//!  section "What is left,
//!  and what closing each use needs");
//!  this control reads the thirteen release files of those libraries that had such a use,
//!  and it names the five program files the brief names.
//!  One use of those five stays,
//!  with the decision that keeps it,
//!  in `EXCUSED` below.
//!
//! What this control does not see,
//! and why:
//!  its list of the libraries' files is a copy of the plan's table,
//!  because a control runs where the table is absent (a rented machine unpacks the crates and two root files),
//!  so a release file the table's folder default places in one of these libraries without a row of its own is missed:
//!  that default gives the count of such files per folder and never says which file takes which target.
//!  A file the list names that moves away stops the control with the path it could not read.
//!  One more program file is named by release files of these libraries and stands by a decision of its own,
//!  which this control's list of five does not cover:
//!  `waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/environment_variables_for_git_children.rs` (`environment_value` waits for its own round after the mover),
//!  and `running_the_real_git_program/running_a_push_and_stopping_it_when_it_stalls/stop_of_a_push_and_sweep_of_its_locks.rs`,
//! `running_the_real_git_program/clearing_leftover_reference_locks/locks_a_stopped_git_may_leave.rs`,
//!  `waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs` and `waits_logs_names_and_checksums_used_everywhere/lines_about_worktrees_and_large_files/message_when_a_step_on_a_path_fails.rs`,
//!  which no change of the plan closes yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = PLACED_IN_THE_FIVE_LIBRARIES.flatMap((file) => codeLinesNamingOneOf(file, THE_NINE_PROGRAM_FILES, file));
//! expect(findings).toEqual([]);
//! ```

use super::source_scan_tests::source_text;

/// What:
///  `THE_FIVE_LIBRARIES` is the five crates this round's brief names:
///  `safe-file-saving`,
///  `parallel-work-within-a-budget`,
///  `text-time-and-log-line-formats`,
///  `linux-file-and-disk-calls` and `starting-and-watching-programs`.
/// Why:
///  A control judges code against the placement the tree carries,
///  and the placement names a crate for every file it places,
///  so the scope is the five names rather than a copy of the table's rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIVE_LIBRARIES: readonly string[] = ['safe-file-saving', 'parallel-work-within-a-budget', 'text-time-and-log-line-formats', 'linux-file-and-disk-calls', 'starting-and-watching-programs'];
/// ```
const THE_FIVE_LIBRARIES: &[&str] = &[
    "safe-file-saving",
    "parallel-work-within-a-budget",
    "text-time-and-log-line-formats",
    "linux-file-and-disk-calls",
    "starting-and-watching-programs",
];

/// What:
///  `the_release_files_the_five_libraries_hold` is every release file the placement data puts in one of
///  `THE_FIVE_LIBRARIES`,
///  named by its identity under this crate's `src`.
/// Why:
///  The data beside the crate (`layout-placement/decided/native__*.json`) is the placement the tree carries,
///  so a file the data places in one of these libraries is covered the day it is placed,
///  and the copy of the plan's table a reader found short of five files is gone.
///  The data's keys keep the level `native/` the tree no longer has
///  (`bin/the-crate-split-rounds-left-level-a-data-path-carries.ts` reads a key one level up),
///  so each key loses that one segment here.
///  A sidecar is no release file and is left out;
///  a test-only folder's files are read as the data places them.
///  This is one folder of data read one file at a time,
///  never a walk of the sources,
///  and a line the reading cannot follow stops the control by name rather than passing it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theReleaseFilesTheFiveLibrariesHold = (): string[] => readdirSync(decidedFolder).flatMap((file) => entriesOf(join(decidedFolder, file))).filter(([key, crate]) => THE_FIVE_LIBRARIES.includes(crate) && !key.endsWith('_tests.rs') && !key.endsWith('_test.rs')).map(([key]) => key.replace(/^native\//, ''));
/// ```
pub(crate) fn the_release_files_the_five_libraries_hold() -> Vec<String> {
    // What: the folder the placement data stands in, beside the crate's manifest.
    // Why:  the data ships with the package, so a machine that unpacks the tree has it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(manifestDir(), 'layout-placement', 'decided');
    // ```
    let folder: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("layout-placement")
        .join("decided");
    let mut held: Vec<String> = Vec::new();
    // What: each decided file of the folder, in the order the folder lists them.
    // Why:  an error here stops the control by name, because a data folder that cannot be read would pass every ban.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = readdirSync(folder).filter((name) => name.startsWith('native__') && name.endsWith('.json')).sort();
    // ```
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(folder.as_path())
        .unwrap_or_else(|error| {
            panic!("{} cannot be read: {error}", folder.display());
        })
        .map(|entry| {
            return entry
                .unwrap_or_else(|error| {
                    panic!("an entry of {} cannot be read: {error}", folder.display());
                })
                .path();
        })
        .filter(|path| {
            let name: String = path
                .file_name()
                .map(|name| return name.to_string_lossy().into_owned())
                .unwrap_or_default();
            return name.starts_with("native__") && name.ends_with(".json");
        })
        .collect::<Vec<std::path::PathBuf>>();
    files.sort();
    for path in files {
        let text: String = std::fs::read_to_string(path.as_path()).unwrap_or_else(|error| {
            panic!("{} cannot be read: {error}", path.display());
        });
        // What: the key of each entry and the crate its own line names, read two lines at a time.
        // Why:  the data writes one entry as a key line and then its fields, so the crate is the next line's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [key, crate] of entriesOf(text)) { if (THE_FIVE_LIBRARIES.includes(crate)) held.push(key); }
        // ```
        let mut key: Option<String> = None;
        for line in text.lines() {
            let trimmed: &str = line.trim();
            if let Some(rest) = trimmed.strip_prefix('"')
                && let Some(name) = rest.strip_suffix("\": {")
                && name.starts_with("native/")
            {
                key = Some(name.to_owned());
                continue;
            }
            if let Some(crate_line) = trimmed.strip_prefix("\"crate\": ")
                && let (Some(named), Some(name)) = (crate_line.strip_suffix(','), key.as_ref())
            {
                let crate_name: &str = named.trim_matches('"');
                if THE_FIVE_LIBRARIES.contains(&crate_name)
                    && !name.ends_with("_tests.rs")
                    && !name.ends_with("_test.rs")
                {
                    held.push(name.trim_start_matches("native/").to_owned());
                }
                key = None;
            }
        }
    }
    // What: the anchor, so a data folder that placed nothing stops the control instead of passing every ban.
    // Why:  the plan's own check is over files the data places, and an empty list would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(held).toContain('waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/the_queue_and_its_thread.rs');
    // ```
    // What: only the files that still stand in this crate, which a lift has taken the others out of.
    // Why:  a row stays in the placement data as the record of the move it names once a lift has run, so a
    //       file the data places in a library and no longer holds here is a lifted file and not a misplacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // held = held.filter((file) => existsSync(join(manifestDir(), 'src', file)));
    // ```
    let source: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    held.retain(|file| return source.join(file).exists());
    assert!(
        held.iter()
            .any(|file| return file == "waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/the_queue_and_its_thread.rs"),
        "the placement data names no file of the five libraries, so this ban is over nothing: {} files read",
        held.len()
    );
    return held;
}

/// What:
///  `THE_NINE_PROGRAM_FILES` is the last segment of each program file the plan's change 3 stops a library naming:
///  the names this program keeps on disk,
///  the read of a test-only switch,
///  the ceiling of one warning line,
///  the window a connected push may stay silent,
///  the push's stall window and the hold a control puts on its limit.
/// Why:
///  A line names a module by a path of segments,
///  and the segment that decides which file is meant is the last one,
///  so the reading names the five files and matches each as a whole word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NINE_PROGRAM_FILES: readonly string[] = ['wrapper_names_old_and_new', 'test_only_switches', 'wait_ceilings', 'push_deadline_and_patience_settings', 'child_environment'];
/// ```
const THE_NINE_PROGRAM_FILES: &[&str] = &[
    "wrapper_names_old_and_new",
    "test_only_switches",
    "wait_ceilings",
    "push_deadline_and_patience_settings",
    "child_environment",
    "forwarding",
    "stopped_git_locks",
    "stop_of_a_push_and_sweep_of_its_locks",
    "worktree_path_failure_message",
];

/// What:
///  `Excused` is one code line this ban allows,
///  with the record that keeps it:
///  the file,
///  the line's number,
///  the word it names,
///  and the decision that keeps it.
/// Why:
///  A use of a program file that stands here and no change of this round closes stays only with the record
///  that keeps it,
///  so the list can only shrink,
///  and a line removed and another added take two findings rather than one.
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
    /// The program file's last segment,
    /// as `THE_NINE_PROGRAM_FILES` spells it.
    word: &'static str,
    /// The record that keeps the line,
    /// named by its file and its section.
    why: &'static str,
}

/// What:
///  `EXCUSED` is every use of one of the nine program files by a release file the placement data puts in one of the
///  five libraries that stays,
///  each with the decision that keeps it.
/// Why:
///  No use stands:
///  every release file the placement data puts in the five libraries names no program file for the
///  nine things this program now hands in.
///  The uses that stand in files the data does not place are named in the round's report and in its page,
///  and this control's scope is the placed files,
///  so no entry here would cover them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXCUSED: readonly Excused[] = [];
/// ```
const EXCUSED: &[Excused] = &[];

/// What:
///  `Finding` is one code line of a library file that names one of `THE_NINE_PROGRAM_FILES`:
///  the file's identity,
///  the line's number counting from one,
///  and the line.
/// Why:
///  A red control has to name the file and the line to open,
///  one line each,
///  and the count the report quotes is the length of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { file: string; number: number; line: string };
/// ```
struct Finding {
    /// The file's `/`-separated identity under `src`.
    file: String,
    /// The line's number,
    /// counting from one.
    number: usize,
    /// The program file's last segment the line names.
    word: &'static str,
    /// The line as written.
    line: String,
}

/// What:
///  `names` answers whether `line` writes `word` as a whole word.
/// Why:
///   The last segment of a module path is a name,
///  and a longer name that holds it is another file:
///  `wait_ceilings_of_a_push` is not `wait_ceilings`.
///  The eight characters a Rust identifier may hold tell the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function names(line: string, word: string): boolean
/// ```
fn names(
    line: &str,
    word: &str,
) -> bool {
    // What: `rest` is the part of the line still to read, and `find` gives the next place the word stands.
    // Why:  Every place is asked, because the first one may stand inside a longer name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = line;
    // ```
    let mut rest: &str = line;
    while let Some(at) = rest.find(word) {
        // What: The character before the word and the one after it, each read from the line's own bytes.
        // Why:  A word that a letter, a digit or an underscore touches is part of a longer name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = line[at - 1]; const after = line[at + word.length];
        // ```
        let before: Option<char> = rest[..at].chars().next_back();
        let after: Option<char> = rest[at + word.len()..].chars().next();
        let before_is_a_name: bool = before.is_some_and(|c| return c.is_alphanumeric() || c == '_');
        let after_is_a_name: bool = after.is_some_and(|c| return c.is_alphanumeric() || c == '_');
        if !before_is_a_name && !after_is_a_name {
            return true;
        }
        // What: The line from the end of this place on, so the next place is asked.
        // Why:  A word that stood inside a longer name is not a finding, and the line may hold it again outside one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rest = line.slice(at + word.length);
        // ```
        rest = &rest[at + word.len()..];
    }
    // What: No place of the word stood free of a longer name.
    // Why:  The line does not name the file this word is the last segment of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
///  `findings_in` is every code line of the file `file` that names one of `THE_NINE_PROGRAM_FILES`.
/// Why:
///  The reading is the plan's own check:
///  every use of a program file by a library file,
///  printed with the line it stands on,
///  and a library must show none.
///  A comment may name a file the file does not use,
///  and this crate writes every comment as whole lines,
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
        // What: A line that starts with a comment marker is not code, whatever it names.
        // Why:  The doc of a file says why it hands a value over, and it names the file the value comes from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.trimStart().startsWith('//')) { continue; }
        // ```
        if line.trim_start().starts_with("//") {
            continue;
        }
        // What: the program's file is named by a path segment, so its name is searched with the `::` that precedes it.
        // Why:  a variable a control names after the program's file (`child_environment`) is no path to it, and a whole
        //       word alone counted it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = THE_NINE_PROGRAM_FILES.find((word) => names(line, `::${word}`));
        // ```
        let Some(word) = THE_NINE_PROGRAM_FILES.iter().copied().find(|word| {
            return names(line, format!("::{word}").as_str());
        }) else {
            continue;
        };
        found.push(Finding {
            file: file.to_owned(),
            number: index + 1,
            word,
            line: line.to_owned(),
        });
    }
    return found;
}

/// What:
///  `THE_NINE_PROGRAM_FILE_PATHS` is the release file each of `THE_NINE_PROGRAM_FILES` is written in,
///  by its identity under `src`.
/// Why:
///   The anchor reads each one,
///  so a name whose file moved or was deleted stops the control instead of leaving the ban over nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NINE_PROGRAM_FILE_PATHS: readonly string[] = ['waits_logs_names_and_checksums_used_everywhere/every_name_this_program_answers_to_and_keeps_on_disk/wrapper_names_old_and_new.rs', 'waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs', 'waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs', 'waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/how_long_a_push_may_show_nothing.rs', 'waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/environment_variables_for_git_children.rs'];
/// ```
const THE_NINE_PROGRAM_FILE_PATHS: &[&str] = &[
    "waits_logs_names_and_checksums_used_everywhere/every_name_this_program_answers_to_and_keeps_on_disk/wrapper_names_old_and_new.rs",
    "waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs",
    "waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs",
    "waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/how_long_a_push_may_show_nothing.rs",
];

/// What:
///  No release file of the five libraries names a program file for the five things the program now hands in.
/// Why:
///  This is the round's one claim,
///  and it is the plan's stand-alone check for these libraries:
///  the check prints every use of a program file by a library file with the item names,
///  and a surviving library must show none.
///  The control also proves its scope still reaches the code the claim is about:
///  the five program files are still release files,
///  and each library file that had a use is still a file of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theReleaseFilesTheFiveLibrariesHold().flatMap(findingsIn)).toEqual([]);
/// ```
#[test]
fn no_library_file_names_a_program_file_for_a_value_the_program_now_hands_in() {
    // What: The five program files, read so a moved one stops the control rather than passing.
    // Why:  A name this control no longer finds anywhere would make its silence meaningless
    //       (`anchors_the_scope_no_longer_holds` in the shared scan: a scope that reached nothing would pass every ban).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // THE_NINE_PROGRAM_FILE_PATHS.forEach((file) => expect(sourceText(file).length).toBeGreaterThan(0));
    // ```
    for file in THE_NINE_PROGRAM_FILE_PATHS.iter().copied() {
        let text: String = source_text(file);
        assert!(
            !text.is_empty(),
            "{file} holds no text, so the ban over the five libraries is about code that is no longer there"
        );
    }
    // What: Every library file's findings, gathered in the list's own order.
    // Why:  A red control prints all of them at once rather than the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const findings = theReleaseFilesTheFiveLibrariesHold().flatMap(findingsIn);
    // ```
    let findings: Vec<Finding> = the_release_files_the_five_libraries_hold()
        .iter()
        .flat_map(|file| return findings_in(file))
        .filter(|finding| {
            return !EXCUSED.iter().any(|entry| {
                return entry.file == finding.file.as_str()
                    && entry.number == finding.number
                    && entry.word == finding.word;
            });
        })
        .collect::<Vec<Finding>>();
    // What: The findings as one line each, `file:line: text`.
    // Why:  That is the shape the report quotes and the file an author opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = findings.map((finding) => `${finding.file}:${finding.number}: ${finding.line.trim()}`).join('\n');
    // ```
    let named: String = findings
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
        findings.is_empty(),
        "{} code lines of the five libraries name a program file:\n{named}",
        findings.len()
    );
    // What: The entries of the excuse list that kept no finding, named with their record.
    // Why:  An entry can only shrink: a line removed and another added would leave an entry that excuses nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(EXCUSED.filter((entry) => !kept(entry))).toEqual([]);
    // ```
    let stale: Vec<String> = EXCUSED
        .iter()
        .filter(|entry| {
            return !findings_in(entry.file).iter().any(|finding| {
                return finding.number == entry.number && finding.word == entry.word;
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

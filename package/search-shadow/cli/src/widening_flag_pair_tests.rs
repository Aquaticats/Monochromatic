//! What:
//! The test that holds the ripgrep walk reader (`walk_reader.rs`) against what the real tool walked,
//! for every flag of ripgrep's own help that turns an ignore source or hidden files on or off,
//! for each such flag alone and for every ordered pair of two of them,
//! with and without the rule file of the `--ignore-file` source and with a ripgrep configuration file.
//! Why:
//! The reader keeps one switch per part of the walk and lets the last flag for a part decide.
//! That reading is a claim about another program,
//! so it is measured against the real tool and kept:
//! `tests/widening_flag_pairs/table.json` holds one row per combination,
//! and `tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts` measures those rows again.
//! The reader's own cases cannot show this:
//! a case written from the same understanding as the code agrees with the code,
//! not with ripgrep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // widening-flag-pair.test.ts
//! import table from '../tests/widening_flag_pairs/table.json' with { type: 'json' };
//! describe('the walk reader', () => { it('agrees with the real tool on every measured row', () => { ... }); });
//! ```

/// What:
/// `use serde_json::Value;` imports the loosely typed JSON value this test reads the table into
/// (its sibling `serde_json::Map<String, Value>` is the object case on its own).
/// Why:
/// The table is data measured by another program,
/// and reading it as a `Value` keeps this test from needing a type of its own for a shape it never writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsonValue } from './json.ts';
/// ```
use serde_json::Value;

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
/// Why:
/// The configuration file's path is made once and lent to every row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses plain strings for paths, so there is no owned/borrowed choice.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use std::process::{Command, Output};` imports the type that starts another program and the record of what it
/// printed (`Output`).
/// Why:
/// The table is only true for the ripgrep it was measured on,
/// so the first thing this test does is ask the installed one its version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Imports the reader under test and the two types its answer is read through.
use crate::policy::{
    WalkDescription,
    describe_walk,
    words_ripgrep_reads,
};

/// Imports the reader of ripgrep's configuration file,
/// so the rows of the third arm are decided by the same code a search uses and not by a second copy of the rule.
use crate::rg_config;
use crate::rg_config::RipgrepConfig;

/// Imports the six ignore sources,
/// which `WalkPart` wraps one by one.
use crate::rg_flags::IgnoreSource;

/// Imports the parts of the walk the reader answers with.
use crate::walk_part::WalkPart;

/// Imports the scratch directory beside the build output,
/// where the configuration file of the third arm is written.
use crate::test_scratch;

/// What:
/// `const TABLE_TEXT: &str = include_str!("../tests/widening_flag_pairs/table.json")` reads the measured table
/// into the test binary at compile time
/// (`&str` is the borrowed view of text;
/// `String` is the owned sibling,
/// and `&'static str` says the text lives
/// as long as the program).
/// Why:
/// The test then needs no working directory and no file at run time,
/// and a table that cannot be read is a build error rather than a skipped test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import tableText from '../tests/widening_flag_pairs/table.json' with { type: 'text' };
/// ```
const TABLE_TEXT: &str = include_str!("../tests/widening_flag_pairs/table.json");

/// What:
/// `const MEASURE_COMMAND: &str` is the command that measures the table again,
/// printed by every failure a version mismatch causes.
/// Why:
/// A person whose ripgrep moved needs the one command that settles the question,
/// not the table's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURE_COMMAND = 'node package/search-shadow/cli/tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts <path to the real ripgrep>';
/// ```
const MEASURE_COMMAND: &str = "node package/search-shadow/cli/tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts <path to the real ripgrep>";

/// What:
/// `const FILES_PART: &str = "files"` is the name the table and this test use for the part of the walk that the
/// `--ignore-file` flags govern.
/// Why:
/// That part is the one part a row can be unable to observe,
/// so its name is written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES_PART = 'files';
/// ```
const FILES_PART: &str = "files";

/// What:
/// `fn the_table() -> Value` parses the measured table.
/// Why:
/// Every case below reads the same document,
/// and a broken table must stop the test with one clear sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTable(): unknown { return JSON.parse(tableText); }
/// ```
fn the_table() -> Value {
    // `serde_json::from_str(text)` parses JSON text and answers a `Result`; the answer is matched by hand below.
    let parsed: Result<Value, serde_json::Error> = serde_json::from_str(TABLE_TEXT);
    // `match` splits the two cases of `Result`; `Ok(found)` takes the parsed value, `Err(error)` the failure.
    return match parsed {
        Ok(found) => found,
        Err(error) => panic!("the measured table is not valid JSON: {}", error),
    };
}

/// What:
/// `fn fixture_of(table: &Value) -> &Value` answers the table's record of the fixture its runs used.
/// Why:
/// Three cases read the fixture's own fields,
/// and a missing record must name itself once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureOf(table: unknown): unknown { return table.fixture ?? (() => { throw new Error('no fixture'); })(); }
/// ```
fn fixture_of(table: &Value) -> &Value {
    // `.get("fixture")` answers the field as a borrowed value or nothing.
    let found: Option<&Value> = table.get("fixture");
    // `match` splits "the record is there" from "it is not"; `Some(record)` borrows it.
    return match found {
        Some(record) => record,
        None => panic!("the measured table holds no fixture record"),
    };
}

/// What:
/// `fn text_of(document: &Value, key: &str) -> String` reads one JSON string out of an object as owned text.
/// Why:
/// The version,
/// the generator's path and the mark names are strings,
/// and a missing one must name itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(document: unknown, key: string): string {
///   const found = document?.[key];
///   if (typeof found !== 'string') throw new Error(`the table has no text ${key}`);
///   return found;
/// }
/// ```
fn text_of(
    document: &Value,
    key: &str,
) -> String {
    // `.get(key)` answers the field as a borrowed value or nothing.
    let found: Option<&Value> = document.get(key);
    // `match` splits "the field is there" from "it is not".
    let field: &Value = match found {
        Some(value) => value,
        None => panic!("the measured table has no text named `{}`", key),
    };
    // `.as_str()` keeps the value only when it is a string; `.to_string()` copies it into an owned `String`.
    let text: Option<&str> = field.as_str();
    return match text {
        Some(inside) => inside.to_string(),
        None => panic!("the table's `{}` is not text", key),
    };
}

/// What:
/// `fn text_items(document: &Value, key: &str) -> Vec<String>` reads one JSON array of strings into an owned list of
/// owned texts.
/// Why:
/// Six of the table's fields are lists of words,
/// marks or flags,
/// and one helper keeps the same sentence for a missing
/// or mistyped one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textItems(document: unknown, key: string): string[] { ... }
/// ```
fn text_items(
    document: &Value,
    key: &str,
) -> Vec<String> {
    // `Vec::new()` makes an empty growable list to fill.
    let mut items: Vec<String> = Vec::new();
    // `.get(key)` answers the field; `.and_then(...)` would need a closure, so the two steps are matched by hand.
    let field: Option<&Value> = document.get(key);
    // `match` splits "the field is there" from "it is not".
    let list: &Vec<Value> = match field {
        Some(value) => match value.as_array() {
            Some(found) => found,
            None => panic!("the table's `{}` is not a list", key),
        },
        None => panic!("the measured table has no list named `{}`", key),
    };
    for item in list {
        // The same two steps for each item: it is there, and it is text.
        let text: Option<&str> = item.as_str();
        match text {
            Some(found) => items.push(found.to_string()),
            None => panic!("an item of the table's `{}` is not text: {}", key, item),
        }
    }
    return items;
}

/// What:
/// `fn number_of(document: &Value, key: &str) -> u64` reads one JSON number out of an object.
/// `u64` is the unsigned 64-bit integer (its siblings are `u32`,
/// `usize` and `i64`).
/// Why:
/// Two counts of rows are numbers,
/// and `u64` covers any count of rows a table can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberOf(document: unknown, key: string): number { ... }
/// ```
fn number_of(
    document: &Value,
    key: &str,
) -> u64 {
    // `.get(key)` answers the field as a borrowed value or nothing.
    let found: Option<&Value> = document.get(key);
    // `match` splits "the field is there" from "it is not".
    let field: &Value = match found {
        Some(value) => value,
        None => panic!("the measured table has no number named `{}`", key),
    };
    // `.as_u64()` keeps the value only when it is a non-negative integer that fits `u64`.
    let number: Option<u64> = field.as_u64();
    return match number {
        Some(inside) => inside,
        None => panic!("the table's `{}` is not a whole number", key),
    };
}

/// What:
/// `fn part_label(part: WalkPart) -> &'static str` names one part of the walk with the word the table uses for it,
/// which is also the word the fixture's mark for that part is filed under.
/// Why:
/// The table was written by another program,
/// so this test needs a name for each part that a JSON file can hold,
/// and one function keeps the two vocabularies from drifting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partLabel(part: WalkPart): string {
///   if (part.kind === 'hidden-files') return 'hidden';
///   return part.source; // 'dot' | 'exclude' | 'files' | 'global' | 'parent' | 'vcs'
/// }
/// ```
fn part_label(part: WalkPart) -> &'static str {
    // `match` names every case of the enum, which is exhaustive: the compiler rejects a missing one.
    return match part {
        WalkPart::HiddenFiles => "hidden",
        WalkPart::IgnoreSource(IgnoreSource::Dot) => "dot",
        WalkPart::IgnoreSource(IgnoreSource::Exclude) => "exclude",
        WalkPart::IgnoreSource(IgnoreSource::Files) => FILES_PART,
        WalkPart::IgnoreSource(IgnoreSource::Global) => "global",
        WalkPart::IgnoreSource(IgnoreSource::Parent) => "parent",
        WalkPart::IgnoreSource(IgnoreSource::Vcs) => "vcs",
    }
}

/// What:
/// `fn sorted(mut items: Vec<String>) -> Vec<String>` orders a list of names so two lists with the same items are
/// equal.
/// Why:
/// The order the reader happens to write its parts in,
/// and the order a run happens to print its files in,
/// are not facts about ripgrep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sorted = (items: string[]): string[] => [...items].sort();
/// ```
fn sorted(mut items: Vec<String>) -> Vec<String> {
    // `.sort()` orders the list in place, comparing the texts.
    items.sort();
    return items;
}

/// What:
/// `fn without_the_files_part(items: Vec<String>) -> Vec<String>` copies a list of part names without the `files`
/// part.
/// Why:
/// A row that names no `--ignore-file` cannot observe that part,
/// so both sides of the comparison drop it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutTheFilesPart = (items: string[]): string[] => items.filter((item) => item !== FILES_PART);
/// ```
fn without_the_files_part(items: Vec<String>) -> Vec<String> {
    // `Vec::new()` makes an empty growable list to fill with the items that are not the `files` part.
    let mut kept: Vec<String> = Vec::new();
    // `files_part` is the name to leave out, as owned text so it can be compared with an owned item.
    let files_part: String = FILES_PART.to_string();
    for item in items {
        if item == files_part {
            continue;
        }
        kept.push(item);
    }
    return kept;
}

/// What:
/// `fn labels_of(description: &WalkDescription) -> Vec<String>` turns the reader's answer into the sorted list of
/// part names a row of the table can be compared with.
/// Why:
/// One place names the reader's parts,
/// so every comparison speaks the table's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const labelsOf = (description: WalkDescription): string[] => description.widenedParts.map(partLabel).sort();
/// ```
fn labels_of(description: &WalkDescription) -> Vec<String> {
    // `Vec::new()` makes an empty growable list to fill with one name per wide part.
    let mut labels: Vec<String> = Vec::new();
    for part in &description.widened_parts {
        // `*part` reads the borrowed part, because the loop lends each element; `.to_string()` owns its name.
        labels.push(part_label(*part).to_string());
    }
    return sorted(labels);
}

/// What:
/// `fn version_parts(version: &str) -> Vec<u64>` splits a three-part version text into its numbers.
/// Why:
/// `16.0.0` and `9.0.0` must be compared as numbers,
/// not as text,
/// where `9` sorts after `16`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionParts = (version: string): number[] => version.split('.').map(Number);
/// ```
fn version_parts(version: &str) -> Vec<u64> {
    // `Vec::new()` makes an empty list to fill with one number per dot-separated piece.
    let mut numbers: Vec<u64> = Vec::new();
    for piece in version.split('.') {
        // `.parse()` turns text into a number and answers a `Result`.
        let parsed: Result<u64, _> = piece.parse();
        // `match` splits the parse's two cases; `Ok(number)` is its success case.
        match parsed {
            Ok(number) => numbers.push(number),
            Err(_) => panic!("`{}` is not a version of the shape 16.0.0", version),
        }
    }
    return numbers;
}

/// What:
/// `fn the_installed_ripgrep_version() -> String` asks the ripgrep on `PATH` its version.
/// Why:
/// The table holds what one version of ripgrep does,
/// so the test must know which version it is holding it against.
/// A `search-shadow` link is fine here:
/// the shadow runs the real tool and prints its own line after the real one,
/// so the version line is the real tool's either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installedRipgrepVersion(): string {
///   const printed = spawnSync('rg', ['--version'], { encoding: 'utf8' });
///   const line = printed.stdout.split('\n').find((line) => line.startsWith('ripgrep '));
///   if (line === undefined) throw new Error('...');
///   return line.split(' ')[1];
/// }
/// ```
fn the_installed_ripgrep_version() -> String {
    // `.arg("--version")` gives the program its one argument; `.output()` runs it and collects both streams.
    let output: Result<Output, std::io::Error> = Command::new("rg").arg("--version").output();
    // `match` splits "the program ran" from "it could not be started".
    let finished: Output = match output {
        Ok(found) => found,
        Err(error) => panic!(
            "no ripgrep could be started to compare the measured table with ({}). Install ripgrep 16.0.0, or measure the table again with: {}",
            error,
            MEASURE_COMMAND,
        ),
    };
    // `String::from_utf8_lossy(&finished.stdout)` reads the program's standard output as text, replacing bytes that
    // are not UTF-8; `&finished.stdout` lends the bytes.
    let printed: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&finished.stdout);
    for line in printed.lines() {
        // `.strip_prefix("ripgrep ")` answers the rest of the line after that word, or nothing.
        let rest: Option<&str> = line.strip_prefix("ripgrep ");
        // `match` splits "this line is the version line" from "it is another line".
        match rest {
            Some(found) => {
                // `.split(' ').next()` takes the word before any `(rev ...)`.
                let version: Option<&str> = found.split(' ').next();
                // `match` splits "there is a word" from "there is none".
                match version {
                    Some(word) => return word.to_string(),
                    None => panic!("the ripgrep version line holds no version: {}", line),
                }
            }
            None => continue,
        }
    }
    panic!(
        "`rg --version` printed no line beginning with `ripgrep `. Measure the table again with: {}",
        MEASURE_COMMAND,
    );
}

/// What:
/// `fn check_the_installed_version(table: &Value)` fails unless the installed ripgrep is the version the table was
/// measured on.
/// Why:
/// A reading held against the wrong tool is worse than no reading,
/// so a newer or older ripgrep must stop the test and say how to measure again,
/// rather than let every row fail for a reason nobody can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTheInstalledVersion(table: unknown): void {
///   const expected = table.measuredVersion;
///   const installed = installedRipgrepVersion();
///   if (installed === expected) return;
///   throw new Error(`the measured table holds ripgrep ${expected} ... measure again with ${MEASURE_COMMAND}`);
/// }
/// ```
fn check_the_installed_version(table: &Value) {
    // The version the table was measured on, and the one installed here.
    let measured: String = text_of(table, "measuredVersion");
    let installed: String = the_installed_ripgrep_version();
    if installed == measured {
        return;
    }
    // `version_parts` gives both as lists of numbers, which `.cmp` compares item by item.
    let difference: std::cmp::Ordering = version_parts(&installed).cmp(&version_parts(&measured));
    // What:     `let message: String = match difference { ... }` builds the sentence this failure prints, with one
    // arm per direction.
    // Why:      Every arm ends the test, so the sentence is built first and printed once below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message = difference === 'equal' ? `...` : difference === 'greater' ? `...` : `...`;
    // ```
    let message: String = match difference {
        std::cmp::Ordering::Equal => format!(
            "`rg --version` says `{}` and the table was measured on `{}`, which the numbers read as equal. Measure again with: {}",
            installed, measured, MEASURE_COMMAND,
        ),
        std::cmp::Ordering::Greater => format!(
            "the installed ripgrep is newer than the table: the table holds what ripgrep {} walked and this machine has {}. Measure it again with: {}",
            measured, installed, MEASURE_COMMAND,
        ),
        std::cmp::Ordering::Less => format!(
            "the installed ripgrep is older than the table: the table holds what ripgrep {} walked and this machine has {}. Install ripgrep {}, or measure the table again with: {}",
            measured,
            installed,
            measured,
            MEASURE_COMMAND,
        ),
    };
    panic!("{}", message);
}

/// What:
/// `fn words_of_a_row(table: &Value, row: &Value) -> Vec<String>` rebuilds the exact word list the real tool was given
/// for one row,
/// with the fixture's folder replaced by a stand-in path.
/// Why:
/// The reader must read the same words the measurement did,
/// or the comparison is about two different commands;
/// and the stand-in keeps an absolute path of the machine that measured the table out of the table itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsOfARow(table: unknown, row: unknown): string[] {
///   return row.arguments.map((word) => word.replace('<fixture>', '/fixture'));
/// }
/// ```
fn words_of_a_row(
    _table: &Value,
    row: &Value,
) -> Vec<String> {
    // What:     `Vec::new()` makes the empty list the row's words are copied into.
    // Why:      The reader takes a list of its own; the table's values stay where they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: string[] = [];
    // ```
    let mut words: Vec<String> = Vec::new();
    for own in text_items(row, "arguments") {
        // `.replace(from, to)` answers a new text with every `from` swapped; here the fixture's path for the stand-in.
        words.push(own.replace("<fixture>", "/fixture"));
    }
    return words;
}

/// What:
/// `fn arm_and_subject_of(row: &Value, table: &Value) -> (String, Vec<String>)` reads one row's arm and the words that
/// widen the walk,
/// leaving out the words that say which arm the row belongs to:
/// `--files`,
/// and the rule file named by `--ignore-file`.
/// Why:
/// The arms differ only in those words,
/// so the subject is what the coverage check compares,
/// and an arm is what says whether the `files` source could be governed at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armAndSubjectOf(row: unknown, table: unknown): [string, string[]] {
///   if (Array.isArray(row.configurationWords)) return ['file', subjectOf(row.arguments)];
///   return [row.arguments.includes('--ignore-file') ? 'rule-file' : 'plain', subjectOf(row.arguments)];
/// }
/// ```
fn arm_and_subject_of(
    row: &Value,
    table: &Value,
) -> (String, Vec<String>) {
    // The fixture record names the words an arm's rows start with.
    let fixture: &Value = fixture_of(table);
    let lists_files: String = text_of(fixture, "listsFiles");
    // The `--ignore-file` flag and its value, as two words.
    let mut names_a_rule_file: Vec<String> = Vec::new();
    for word in text_items(fixture, "namesARuleFile") {
        names_a_rule_file.push(word.replace("<fixture>", "/fixture"));
    }
    // What:     `Vec::new()` starts the subject's word list, which is the row's words without the arm's own.
    // Why:      Two rows of the same subject in two arms compare equal here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subject: string[] = [];
    // ```
    let mut subject: Vec<String> = Vec::new();
    let words: Vec<String> = words_of_a_row(table, row);
    let mut index: usize = 0;
    while index < words.len() {
        if words[index] == lists_files {
            index += 1;
            continue;
        }
        if names_a_rule_file.len() == 2 && words[index] == names_a_rule_file[0] {
            index += 2;
            continue;
        }
        subject.push(words[index].clone());
        index += 1;
    }
    // The arm: a row with a configuration file is that arm's; otherwise the presence of the rule file decides.
    let configured: bool = configured_row(row);
    // `rule_file_named` turns true on the word `--ignore-file`, wherever it stands in the row's words.
    let mut rule_file_named: bool = false;
    let rule_file_flag: String = names_a_rule_file[0].clone();
    for word in &words {
        if *word == rule_file_flag {
            rule_file_named = true;
        }
    }
    let arm: &str = if configured {
        "file"
    } else if rule_file_named {
        "rule-file"
    } else {
        "plain"
    };
    return (arm.to_string(), subject);
}

/// What:
/// `fn joined(arm: &str, subject: &[String]) -> String` builds the one text a row is filed under:
/// its arm and then its widening words,
/// joined with a byte no argument can hold.
/// Why:
/// Two lists of keys compare as lists of text,
/// so a missing,
/// extra or duplicated row is one differing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const joined = (arm: string, subject: string[]): string => [arm, ...subject].join('\u0000');
/// ```
fn joined(
    arm: &str,
    subject: &[String],
) -> String {
    // `Vec::new()` starts the pieces; the arm is the first of them.
    let mut pieces: Vec<String> = Vec::new();
    pieces.push(arm.to_string());
    for word in subject {
        pieces.push(word.clone());
    }
    return pieces.join("\u{0}");
}

/// What:
/// `fn configuration_file_of(table: &Value, folder: &Path) -> PathBuf` writes the table's configuration words into a
/// real file and answers its path.
/// Why:
/// The rows of the third arm were measured with a file holding exactly those words,
/// so the test hands `rg_config::read` a file holding them too,
/// and the arm's `--no-config` rows are then decided by the reader a search uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationFileOf(table: unknown, folder: string): string {
///   const path = join(folder, 'ripgrep-configuration.txt');
///   writeFileSync(path, table.fixture.configurationWords.join('\n') + '\n');
///   return path;
/// }
/// ```
fn configuration_file_of(
    table: &Value,
    folder: &Path,
) -> PathBuf {
    // `.join(...)` builds the file's path under the scratch folder.
    let path: PathBuf = folder.join("ripgrep-configuration.txt");
    // `String::new()` starts the file's text; one word takes one line, as ripgrep reads such a file.
    let mut text: String = String::new();
    for word in text_items(fixture_of(table), "configurationWords") {
        text.push_str(&word);
        text.push('\n');
    }
    // `fs::write` creates the file and writes the whole text; `&path` lends the path.
    std::fs::write(&path, text).expect("write the fixture's ripgrep configuration file");
    return path;
}

/// What:
/// `fn configuration_of_a_row(words: &[String], row: &Value, configuration_file: &Path) -> RipgrepConfig` answers which
/// words ripgrep read from a configuration file for one row,
/// by asking the reader a search uses.
/// Why:
/// `--no-config` on the command line stops that read,
/// and that rule is ripgrep's own:
/// a test that decided it here would be a second copy of it,
/// agreeing with the reader's copy whatever the real tool does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationOfARow(words: string[], row: unknown, configurationFile: string): RipgrepConfig {
///   const configured = row.configurationWords === null ? undefined : configurationFile;
///   return readRipgrepConfig(configured, words);
/// }
/// ```
fn configuration_of_a_row(
    words: &[String],
    row: &Value,
    configuration_file: &Path,
) -> RipgrepConfig {
    // A row measured with no configuration file at all is the one whose field is JSON's null.
    let no_file: bool = !configured_row(row);
    // What:     `None` here is the absent case of `Option`; `Some(OsString::from(path))` wraps the path when a file
    // was read.
    // Why:      It is the same pair of answers the shim gives, so the test walks the production path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configured: OsString | undefined = noFile ? undefined : path;
    // ```
    let mut configured: Option<std::ffi::OsString> = None;
    if !no_file {
        configured = Some(std::ffi::OsString::from(configuration_file));
    }
    return rg_config::read(configured, words);
}

/// What:
/// `fn describe_a_row(table: &Value, row: &Value, configuration_file: &Path) -> WalkDescription` asks the walk reader
/// about one measured row,
/// through the same composition of configuration words and command line the refusal uses.
/// Why:
/// Calling `describe_walk` directly would test a different path through the code than the one a search takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeARow(table: unknown, row: unknown, configurationFile: string): WalkDescription {
///   const words = wordsOfARow(table, row);
///   const configuration = wordsRipgrepReads(words, ...);
///   return describeWalk(wordsRipgrepReadsOrThrow(words, configuration));
/// }
/// ```
fn describe_a_row(
    table: &Value,
    row: &Value,
    configuration_file: &Path,
) -> WalkDescription {
    // The words ripgrep was given, without any configuration file's words in front of them.
    let words: Vec<String> = words_of_a_row(table, row);
    let configuration: RipgrepConfig = configuration_of_a_row(&words, row, configuration_file);
    // `match` splits the record's three cases: no file, the words the reader read, or a file it could not read.
    match &configuration {
        RipgrepConfig::Unknown { path } => panic!(
            "the reader could not read the configuration file it was handed ({:?}), so this row tests nothing",
            path,
        ),
        RipgrepConfig::Words { words: read_words, .. } => {
            // What:     `Vec::new()` starts the list of the file's words as the table remembers them.
            // Why:      The reader must have read the words of the measured file, not another file's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expected: string[] = [];
            // ```
            let mut expected: Vec<String> = Vec::new();
            for word in text_items(row, "configurationWords") {
                expected.push(word);
            }
            assert_eq!(
                read_words, &expected,
                "the file the reader read is not the file this row was measured with",
            );
        }
        RipgrepConfig::NotRead => {}
    }
    // The word list ripgrep parsed for this row, which is the file's words in front of the command line's.
    let decision_words: Option<Vec<String>> = words_ripgrep_reads(&words, &configuration);
    // `match` splits "the words are known" from "the file was not read"; every measured row held known words.
    return match decision_words {
        Some(known) => describe_walk(&known),
        None => panic!("a measured row names a configuration file the reader could not read: {}", row),
    };
}

/// What:
/// `fn printed_marks_of(table: &Value, row: &Value) -> Vec<String>` reads the marks a row's run printed,
/// as a sorted list of part names.
/// Why:
/// A mark's name is also the name of the part it stands for,
/// so the run's printed files and the reader's parts compare directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printedMarksOf = (row: unknown): string[] => [...row.printedMarks].sort();
/// ```
fn printed_marks_of(
    _table: &Value,
    row: &Value,
) -> Vec<String> {
    return sorted(text_items(row, "printedMarks"));
}

/// What:
/// `fn words_text(words: &[String]) -> String` renders a word list for a failure report.
/// Why:
/// The report must show the command a differing row stood for,
/// as one readable line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsText = (words: string[]): string => words.join(' ');
/// ```
fn words_text(words: &[String]) -> String {
    return words.join(" ");
}

/// What:
/// `fn rows_of(table: &Value) -> &Vec<Value>` answers the table's measured rows as a borrowed list
/// (`Vec<Value>` owns the list;
/// `&Vec<Value>` lends it,
/// and `&Value` lends one row).
/// Why:
/// Rows are JSON objects,
/// not texts,
/// so `text_items` cannot read them,
/// and two cases need the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowsOf(table: unknown): unknown[] { return table.rows; }
/// ```
fn rows_of(table: &Value) -> &Vec<Value> {
    // `.get("rows")` answers the field as a borrowed value or nothing.
    let found: Option<&Value> = table.get("rows");
    // `match` splits "the field is there" from "it is not".
    let field: &Value = match found {
        Some(value) => value,
        None => panic!("the measured table has no rows"),
    };
    // `.as_array()` keeps the value only when it is a list; `Some(list)` borrows the list itself.
    return match field.as_array() {
        Some(list) => list,
        None => panic!("the table's `rows` is not a list"),
    };
}

/// What:
/// `fn configured_row(row: &Value) -> bool` answers whether this row was measured with a ripgrep configuration file.
/// Why:
/// Three cases ask the question,
/// and the second arm's `--no-config` rows make it the only reliable mark of the arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const configuredRow = (row: unknown): boolean => Array.isArray(row.configurationWords);
/// ```
fn configured_row(row: &Value) -> bool {
    // `.get(...)` answers the field; `is_array()` asks whether it is a list of words rather than JSON's null.
    let field: Option<&Value> = row.get("configurationWords");
    return match field {
        Some(value) => value.is_array(),
        None => false,
    };
}

/// What:
/// `#[test] fn the_table_was_measured_on_the_installed_ripgrep()` is the case that asks only the version question.
/// Why:
/// A person whose ripgrep moved reads this one name in the test output,
/// beside the sentence naming the command that settles it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('was measured on the installed ripgrep', () => { checkTheInstalledVersion(theTable()); });
/// ```
#[test]
fn the_table_was_measured_on_the_installed_ripgrep() {
    check_the_installed_version(&the_table());
}

/// What:
/// `#[test] fn the_table_holds_every_flag_alone_and_every_ordered_pair()` holds the coverage claim:
/// each flag alone in both the arm that names a rule file of the `files` source and the arm that does not,
/// every ordered pair of two different flags with the rule file named,
/// every ordered pair that mentions one of the two `files` flags without it,
/// the configuration file's own words,
/// and `--no-config` beside every other flag in both orders.
/// Why:
/// A row quietly dropped from the table would leave the pair it stands for unmeasured,
/// and the table's own row count cannot show that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('holds every flag alone and every ordered pair', () => { expect(measuredKeys).toEqual(expectedKeys); });
/// ```
#[test]
fn the_table_holds_every_flag_alone_and_every_ordered_pair() {
    let table: Value = the_table();
    // `text_items` gives the flags and the two `files` flags as owned words.
    let flags: Vec<String> = text_items(&table, "wideningFlags");
    let files_flags: Vec<String> = text_items(fixture_of(&table), "filesSourceFlags");
    // What:     `Vec::new()` starts the list of row keys the flags call for.
    // Why:      The same key for the same combination, built from the header and from the rows, is what is compared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected: string[] = [];
    // ```
    let mut expected: Vec<String> = Vec::new();
    for flag in &flags {
        expected.push(joined("rule-file", std::slice::from_ref(flag)));
        expected.push(joined("plain", std::slice::from_ref(flag)));
        for other in &flags {
            if other == flag {
                continue;
            }
            // What:     `[flag.clone(), other.clone()]` builds the pair's subject as owned text.
            // Why:      The two orders of a pair are two rows, and each is expected here once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pair = [flag, other];
            // ```
            let pair: Vec<String> = vec![flag.clone(), other.clone()];
            expected.push(joined("rule-file", &pair));
            // Only a pair that mentions one of the two `files` flags can change with the rule file, so only those
            // pairs are measured in the arm that names none.
            if files_flags.contains(flag) || files_flags.contains(other) {
                expected.push(joined("plain", &pair));
            }
        }
    }
    // The configuration arm: the file's words alone, and `--no-config` beside every other flag in both orders.
    expected.push(joined("file", &[]));
    for flag in &flags {
        if flag == "--no-config" {
            continue;
        }
        expected.push(joined("file", &["--no-config".to_string(), flag.clone()]));
        expected.push(joined("file", &[flag.clone(), "--no-config".to_string()]));
    }
    // The same keys, read from the table's rows.
    let mut measured: Vec<String> = Vec::new();
    for row in rows_of(&table) {
        let (arm, subject) = arm_and_subject_of(row, &table);
        measured.push(joined(&arm, &subject));
    }
    // `.sort()` orders both lists so their item order is not part of the comparison.
    let expected_sorted: Vec<String> = sorted(expected);
    let measured_sorted: Vec<String> = sorted(measured);
    assert_eq!(
        measured_sorted,
        expected_sorted,
        "the measured table holds {} rows and the {} widening flags of its header call for {} rows",
        measured_sorted.len(),
        flags.len(),
        expected_sorted.len(),
    );
}

/// What:
/// `#[test] fn every_measured_row_agrees_with_the_walk_reader()` is the case this file exists for:
/// for each row,
/// the parts of the walk the reader names are exactly the parts the real tool did not respect,
/// which its run showed by listing that part's marked file.
/// Why:
/// A wrong reading is a guard bypass in one direction and a refused search in the other,
/// and only the real tool's own runs can say which one it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('agrees on every measured row', () => {
///   for (const row of table.rows) expect(labelsOf(describeARow(table, row))).toEqual(row.printedMarks.sort());
/// });
/// ```
#[test]
fn every_measured_row_agrees_with_the_walk_reader() {
    let table: Value = the_table();
    check_the_installed_version(&table);
    // One scratch folder beside the build output, dropped when this test ends.
    let scratch = test_scratch::scratch();
    let configuration_file: PathBuf = configuration_file_of(&table, scratch.path());
    // `String::new()` starts the report a failing run prints, one line per row that differs.
    let mut differences: String = String::new();
    let mut compared: usize = 0;
    let mut refused: usize = 0;
    // The rows are JSON objects, so they are read as borrowed values rather than through `text_items`.
    let rows: &Vec<Value> = rows_of(&table);
    for row in rows {
        // The parts the real tool did not respect, as the marks its run printed.
        let printed: Vec<String> = printed_marks_of(&table, row);
        // A row ripgrep refused before walking has no marks to compare: it printed no file at all.
        if number_of(row, "exitCode") != 0 {
            if !printed.is_empty() {
                differences.push_str(&format!(
                    "\n  a refused row printed marks {}: {}\n",
                    words_text(&printed),
                    row,
                ));
            }
            refused += 1;
            continue;
        }
        let description: WalkDescription = describe_a_row(&table, row, &configuration_file);
        // The reader's two answers must agree with each other before either is compared with the real tool.
        let consistent: bool = description.widened == !description.widened_parts.is_empty();
        if !consistent {
            differences.push_str(&format!(
                "\n  `widened` is {} while `widened_parts` holds {} parts: {}\n",
                description.widened,
                description.widened_parts.len(),
                row,
            ));
        }
        compared += 1;
        // The reader's parts, named the way the table names them.
        let answered: Vec<String> = labels_of(&description);
        // What:     `arm_and_subject_of` says which arm this row belongs to.
        // Why:      The arm that names no rule file cannot observe the `files` source: its marked file is listed there
        //           whether or not a flag turns that source off, because no rule hides it. The rows of that arm are
        //           still measured, and they show how neither flag changes any other part of the walk.
        let (arm, _subject) = arm_and_subject_of(row, &table);
        let files_part: String = FILES_PART.to_string();
        if arm == "plain" {
            // The measured evidence for the arm's reading: with no rule file, that source's marked file is listed.
            if !printed.contains(&files_part) {
                differences.push_str(&format!(
                    "\n  a row that names no rule file did not print the files source's mark: {}\n",
                    row,
                ));
            }
            // And the reading this arm cannot show must not be invented from the switch alone.
            if answered.contains(&files_part) {
                differences.push_str(&format!(
                    "\n  the reader says the files source is wide although no --ignore-file names a rule for it: {}\n",
                    row,
                ));
            }
        }
        let mut observed_printed: Vec<String> = printed.clone();
        let mut observed_answered: Vec<String> = answered.clone();
        if arm == "plain" {
            observed_printed = without_the_files_part(observed_printed);
            observed_answered = without_the_files_part(observed_answered);
        }
        if observed_answered != observed_printed {
            // What:     `configured_row` says whether this row read a configuration file; the file's words are then
            // the fixture's own.
            // Why:      The report must name what the run was given, and a row without a file says `none`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const configurationText = configuredRow(row) ? fixtureConfigurationWords(table).join(' ') : 'none';
            // ```
            let configuration_text: String = if configured_row(row) {
                words_text(&fixture_configuration_words(&table))
            } else {
                "none".to_string()
            };
            differences.push_str(&format!(
                "\n  ripgrep left {} wide and the reader says {}\n    words: {}\n    configuration file: {}\n",
                if observed_printed.is_empty() { "nothing".to_string() } else { words_text(&observed_printed) },
                if observed_answered.is_empty() { "nothing".to_string() } else { words_text(&observed_answered) },
                words_text(&text_items(row, "arguments")),
                configuration_text,
            ));
        }
    }
    // The header's own counts hold the rows this run skipped, so a table that lost one is not passed quietly.
    assert_eq!(
        refused,
        number_of(&table, "refusedRowCount") as usize,
        "the table says {} rows were refused before any walk, and {} rows carry a status other than 0",
        number_of(&table, "refusedRowCount"),
        refused,
    );
    assert_eq!(
        compared + refused,
        number_of(&table, "rowCount") as usize,
        "the table's own row count",
    );
    assert_eq!(
        differences, "",
        "the walk reader disagrees with the real tool on the measured rows above. Every row is kept in package/search-shadow/cli/tests/widening_flag_pairs/table.json, and the tool that measured them is named there.",
    );
}

/// What:
/// `fn fixture_configuration_words(table: &Value) -> Vec<String>` answers the words the fixture's ripgrep
/// configuration file holds.
/// Why:
/// A failure report names what the third arm's file added,
/// without reading it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureConfigurationWords = (table: unknown): string[] => table.fixture.configurationWords;
/// ```
fn fixture_configuration_words(table: &Value) -> Vec<String> {
    return text_items(fixture_of(table), "configurationWords");
}

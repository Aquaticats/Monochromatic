//! What:
//! Finds the rule files and reads them into one list of strings and one of rules.
//! Why:
//! Files are read in the byte order of their names,
//! and a broken file is off while every other file still works.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadRules(directory: string): ParsedFiles;
//! ```

/// Import the environment variables.
/// What:
/// `env` is the part of the standard library that knows how this program was started:
/// its variables and its arguments.
/// A variable that is not set comes back as `None` instead of an empty text.
/// Why:
/// The folder is under `XDG_CONFIG_HOME` when that is set,
/// and under `HOME` when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const home: string | undefined = process.env.HOME;
/// ```
use std::env;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Lists the folder and reads the files in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the bytes of a file name.
/// What:
/// `OsStrExt` is a trait that shows a name from the operating system as the bytes it consists of.
/// It is under `os::unix` because file names are bytes only there;
/// on Windows they are 16-bit numbers.
/// Why:
/// Files apply in the order of their names,
/// and comparing bytes gives the same order everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// const names = readdirSync(directory, { encoding: 'buffer' });
/// ```
use std::os::unix::ffi::OsStrExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Reading a folder only looks at its path,
/// so it is enough to be lent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function loadDirectory(directory: string): ParsedFiles;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The path of the folder is put together here and given to the caller to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// Import the functions and errors that read JSONC into types.
/// `monochromatic-jsonc-edit` is the JSONC library of this repository.
/// `parse_jsonc_as` reads a whole text,
/// `jsonc_value_as` reads a part that was kept,
/// `JsoncValue` is such a part,
/// `JsoncPairs` is an object as a list of its keys and values,
/// and `JsoncReadError` says whether the text is no JSONC or only holds something unexpected.
/// Why:
/// This package says what a rule file holds and never takes one apart by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declare function parseJsoncAs<T>(source: string): T;
/// declare function jsoncValueAs<T>(value: JsoncValue): T;
/// ```
use monochromatic_jsonc_edit::{
    JsoncPairs,
    JsoncReadError,
    JsoncValue,
    jsonc_value_as,
    parse_jsonc_as,
};

/// What:
/// Import the promise of a type that it can be read.
/// `#[derive(Deserialize)]` above a type writes the reading code while the program is built.
/// Why:
/// The name of a wrong rule is read by a small type of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as v from 'valibot';
/// ```
use serde::Deserialize;

/// What:
/// A rule or string and the file it is in.
/// Why:
/// Every mistake says which of them it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Part } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Part;

/// What:
/// Something wrong in a rule file.
/// Why:
/// The mistakes of all files go into one list,
/// in the order of the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

/// What:
/// A function that makes a mistake out of a part and a text.
/// Why:
/// The messages of `serde` become mistakes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeIn } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::mistake_in;

/// What:
/// A rule file's path and a number made from its text.
/// Why:
/// A file that cannot be read still gets an entry,
/// so the file numbers in every `Part` stay right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SourceMeta } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::SourceMeta;

/// What:
/// A function that makes a number from a text.
/// Why:
/// An edit gives another number,
/// and then the mistakes of the file are told again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentHash } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::content_hash;

/// What:
/// What a rule file may hold,
/// and what is kept of it.
/// Why:
/// The texts of the files are read into these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Group, GroupKeys, GroupMember, RuleInFile, StringInFile, whatDoesNotGoTogether, WrittenRule } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::{
    Group,
    GroupKeys,
    GroupMember,
    RuleInFile,
    StringInFile,
    WrittenRule,
    what_does_not_go_together,
};

/// What:
/// Everything that was read from all rule files.
/// Why:
/// Names are looked up across all files later,
/// while the order of reading still decides which of two equal names counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedFiles = { metas: SourceMeta[]; mistakes: Mistake[]; strings: StringInFile[]; rules: RuleInFile[]; root: Group };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ParsedFiles {
    /// The files that were found,
    /// in the order their rules apply.
    pub metas: Vec<SourceMeta>,
    /// Everything wrong so far,
    /// file by file.
    pub mistakes: Vec<Mistake>,
    /// The named strings of all files.
    pub strings: Vec<StringInFile>,
    /// The rules of all files,
    /// also those inside groups.
    pub rules: Vec<RuleInFile>,
    /// One sequence that holds the rules and groups of all files.
    pub root: Group,
}

/// What:
/// The rule folder path for the current user.
/// Why:
/// Rules come only from the person's own config folder,
/// never from a project.
pub fn config_directory() -> Result<PathBuf, String> {
    // What:
    // `var_os` gives the value of a variable or `None`,
    // and `&&` adds a second condition to `if let`.
    // Why:
    // The standard for these folders says that an empty variable counts as not set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const xdg = process.env.XDG_CONFIG_HOME;
    // if (xdg !== undefined && xdg !== '') {
    // ```
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        // `join` adds one folder at a time and puts the slash in.
        return Ok(PathBuf::from(xdg)
            .join("monochromatic-dev")
            .join("before-enter"));
    }
    // What:
    // `ok_or_else` turns `None` into a failure with this message,
    // and the `?` ends the function with it.
    // Why:
    // With neither variable there is no folder to read,
    // and a guess could end up in the rules of someone else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = process.env.HOME;
    // if (home === undefined) throw new Error('...');
    // ```
    let home: std::ffi::OsString = env::var_os("HOME")
        .ok_or_else(|| return String::from("HOME is not set and XDG_CONFIG_HOME is not set"))?;
    return Ok(PathBuf::from(home)
        .join(".config")
        .join("monochromatic-dev")
        .join("before-enter"));
}

/// What:
/// Lists the `.jsonc` files directly in the rule folder,
/// in byte order of their names.
/// Why:
/// Dot names are passed over,
/// and only files directly in the folder are read.
pub fn list_rule_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    // A person who has no rules yet has no such folder,
    // and that is no mistake.
    let entries = match fs::read_dir(directory) {
        Ok(reader) => reader,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "cannot read rule folder {}: {error}",
                directory.display()
            ));
        }
    };
    // The name is kept beside the path,
    // because the order goes by it.
    let mut named_files: Vec<(Vec<u8>, PathBuf)> = Vec::new();
    for entry_result in entries {
        // What:
        // `map_err` replaces a failure and leaves a success alone,
        // and the `?` further down passes the failure on.
        // Why:
        // A folder can go away while it is being read,
        // and the message should say which one it was.
        let entry = entry_result.map_err(|error| {
            return format!("cannot list rule folder {}: {error}", directory.display());
        })?;
        let name_bytes: Vec<u8> = entry.file_name().as_bytes().to_vec();
        // Files that start with a dot are hidden,
        // and some editors keep such a copy while a file is open.
        if name_bytes.first() == Some(&b'.') || !name_bytes.ends_with(b".jsonc") {
            continue;
        }
        let path: PathBuf = entry.path();
        // What:
        // `file_type` says what the entry is,
        // from what listing the folder already told,
        // without asking the drive again where the file system says it in the listing.
        // It does not follow a link,
        // so a link is followed by `is_file`.
        // `match` picks the arm,
        // and `if kind.is_symlink()` narrows the first one.
        // Why:
        // A folder can be called `old.jsonc` too,
        // and the program starts at every Enter,
        // where one more look at each rule file is disk work for nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isRuleFile = entry.isSymbolicLink() ? statSync(path).isFile() : entry.isFile();
        // ```
        let is_rule_file: bool = match entry.file_type() {
            Ok(kind) if kind.is_symlink() => path.is_file(),
            Ok(kind) => kind.is_file(),
            // The entry went away after it was listed.
            Err(_) => false,
        };
        if !is_rule_file {
            continue;
        }
        named_files.push((name_bytes, path));
    }
    // What:
    // `cmp` says which of two names comes first,
    // byte by byte.
    // Why:
    // The order decides which rule acts first,
    // so it has to be the same on every computer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // namedFiles.sort((a, b) => Buffer.compare(a.name, b.name));
    // ```
    named_files.sort_by(|left, right| return left.0.cmp(&right.0));
    // What:
    // `into_iter` takes the list apart,
    // `map` keeps the second half of each pair,
    // and `collect` makes a list again.
    // Why:
    // The names have done their work once the order is settled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return namedFiles.map(([, path]) => path);
    // ```
    return Ok(named_files
        .into_iter()
        .map(|(_, path)| return path)
        .collect());
}

/// What:
/// Reads every rule file in the folder.
/// Why:
/// A file that cannot be used becomes a mistake,
/// and all other files still count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadDirectory(directory: string): ParsedFiles
/// ```
pub fn load_directory(directory: &Path) -> Result<ParsedFiles, String> {
    // What:
    // `default()` makes one in which every list is empty,
    // and `mut` says that it will change.
    // Why:
    // Every file adds to the same lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed: ParsedFiles = { metas: [], mistakes: [], strings: [], rules: [], root: { parallel: false, members: [] } };
    // ```
    let mut parsed: ParsedFiles = ParsedFiles::default();
    // What:
    // `into_iter` hands over each path instead of lending it,
    // and `enumerate` counts along.
    // Why:
    // This number is what every part of the file refers to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [file, path] of listRuleFiles(directory).entries()) {
    // ```
    for (file, path) in list_rule_files(directory)?.into_iter().enumerate() {
        let whole_file: Part = Part {
            file,
            label: String::new(),
        };
        match fs::read_to_string(&path) {
            Ok(source) => {
                parsed.metas.push(SourceMeta {
                    path,
                    hash: content_hash(source.as_bytes()),
                });
                read_file(&whole_file, &source, &mut parsed);
            }
            Err(error) => {
                parsed.metas.push(SourceMeta {
                    path,
                    hash: 0,
                });
                let message: String = format!("cannot read rule file: {error}");
                parsed.mistakes.push(mistake_in(&whole_file, message));
            }
        }
    }
    return Ok(parsed);
}

/// What:
/// Reads the text of one file and adds what is in it to the lists.
/// Why:
/// Each section,
/// each string and each rule is read by itself,
/// so a wrong one turns off nothing but itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFile(wholeFile: Part, source: string, parsed: ParsedFiles): void
/// ```
fn read_file(
    whole_file: &Part,
    source: &str,
    parsed: &mut ParsedFiles,
) {
    // What:
    // `match` takes the file out of a success and deals with each kind of failure.
    // Why:
    // Nothing in a file with broken syntax has a name yet,
    // so its line is the only way to find the mistake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { sections = parseJsoncAs<[string, unknown][]>(source); } catch (error) { parsed.mistakes.push(/* ... */); return; }
    // ```
    let sections: JsoncPairs<JsoncValue> = match parse_jsonc_as(source) {
        Ok(read) => read,
        Err(JsoncReadError::Syntax {
            position,
            message,
        }) => {
            let text: String = format!("not valid .jsonc on line {}: {message}", position.line);
            parsed.mistakes.push(mistake_in(whole_file, text));
            return;
        }
        Err(JsoncReadError::Shape {
            error,
        }) => {
            parsed
                .mistakes
                .push(mistake_in(whole_file, error.to_string()));
            return;
        }
    };
    for (key, value) in sections.pairs {
        // What:
        // `as_str` lends the text of the key,
        // and `match` compares it with each of these.
        // Why:
        // Every section is read by itself,
        // so a mistyped or wrong one leaves the other alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (key) { case 'strings': return readStrings(/* ... */); case 'rules': return readRules(/* ... */); default: /* ... */ }
        // ```
        let outcome: Result<(), String> = match key.as_str() {
            "strings" => read_strings(whole_file, &value, parsed),
            "rules" => read_rules(whole_file, &value, parsed),
            _ => Err(format!(
                "unknown key \"{key}\", expected \"strings\" or \"rules\""
            )),
        };
        if let Err(problem) = outcome {
            parsed.mistakes.push(mistake_in(whole_file, problem));
        }
    }
}

/// What:
/// Reads a `strings` section.
/// `Result<(), String>` is a success without a value or the reason why there is none.
/// Why:
/// A failure means that the section is no object;
/// a wrong string in it is a mistake of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStrings(wholeFile: Part, value: JsoncValue, parsed: ParsedFiles): void
/// ```
fn read_strings(
    whole_file: &Part,
    value: &JsoncValue,
    parsed: &mut ParsedFiles,
) -> Result<(), String> {
    let strings: JsoncPairs<JsoncValue> =
        jsonc_value_as(value).map_err(|error| return format!("strings: {error}"))?;
    for (name, written) in strings.pairs {
        let part: Part = Part {
            file: whole_file.file,
            label: format!("string \"{name}\""),
        };
        let text = match jsonc_value_as(&written) {
            Ok(read) => Some(read),
            Err(error) => {
                parsed.mistakes.push(mistake_in(&part, error.to_string()));
                None
            }
        };
        parsed.strings.push(StringInFile {
            part,
            name,
            text,
        });
    }
    return Ok(());
}

/// What:
/// Reads a `rules` section.
/// Why:
/// A failure means that the section is no list;
/// a wrong rule in it is a mistake of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRules(wholeFile: Part, value: JsoncValue, parsed: ParsedFiles): void
/// ```
fn read_rules(
    whole_file: &Part,
    value: &JsoncValue,
    parsed: &mut ParsedFiles,
) -> Result<(), String> {
    let entries: Vec<JsoncValue> =
        jsonc_value_as(value).map_err(|error| return format!("rules: {error}"))?;
    for entry in entries {
        // A group with a wrong key is left out,
        // and a rule never is,
        // because other rules can name it.
        if let Some(member) = read_member(whole_file, &entry, parsed) {
            parsed.root.members.push(member);
        }
    }
    return Ok(());
}

/// What:
/// The keys by which a group is told from a rule.
/// `#[derive(Deserialize)]` without further words ignores all other keys.
/// Why:
/// A mistyped key is then reported by the type that the rest of the object fits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeysThatTell = { name?: unknown; sequence?: unknown; parallel?: unknown };
/// ```
#[derive(Debug, Deserialize)]
struct KeysThatTell {
    /// The name of a rule.
    name: Option<JsoncValue>,
    /// What a group runs one after the other.
    sequence: Option<JsoncValue>,
    /// What a group runs from the same line.
    parallel: Option<JsoncValue>,
}

/// What:
/// Reads one entry of `rules` or of a group.
/// Why:
/// An object with `sequence` or `parallel` is a group,
/// and everything else is read as a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMember(wholeFile: Part, value: JsoncValue, parsed: ParsedFiles): GroupMember | undefined
/// ```
fn read_member(
    whole_file: &Part,
    value: &JsoncValue,
    parsed: &mut ParsedFiles,
) -> Option<GroupMember> {
    // What:
    // `ok()` turns a failure into `None`.
    // Why:
    // An entry that is no object has none of these keys,
    // and it is reported when it is read as a rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keys = safeParse(KeysThatTell, value);
    // ```
    let keys: Option<KeysThatTell> = jsonc_value_as(value).ok();
    if let Some(told) = &keys
        && (told.sequence.is_some() || told.parallel.is_some())
    {
        return read_group(whole_file, value, parsed).map(GroupMember::Group);
    }
    // What:
    // `and_then` goes on only when there is a value,
    // and the `ok()` in it drops a name that is no text.
    // Why:
    // The name is wanted even when something else in the rule is wrong,
    // so it is read before the rule is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = typeof keys?.name === 'string' ? keys.name : undefined;
    // ```
    let name: Option<String> = keys
        .and_then(|told| return told.name)
        .and_then(|written| return jsonc_value_as(&written).ok());
    let part: Part = Part {
        file: whole_file.file,
        label: match &name {
            Some(text) => format!("rule \"{text}\""),
            None => String::from("a rule without a name"),
        },
    };
    let problems: Vec<String>;
    let written: Option<WrittenRule>;
    match jsonc_value_as::<WrittenRule>(value) {
        Ok(rule) => {
            problems = what_does_not_go_together(&rule);
            // A rule that is only half right could do something nobody asked for.
            written = if problems.is_empty() {
                Some(rule)
            } else {
                None
            };
        }
        Err(error) => {
            problems = vec![error.to_string()];
            written = None;
        }
    }
    for problem in problems {
        parsed.mistakes.push(mistake_in(&part, problem));
    }
    // The next free position in the list of all rules.
    let position: usize = parsed.rules.len();
    parsed.rules.push(RuleInFile {
        part,
        name,
        written,
    });
    return Some(GroupMember::Rule(position));
}

/// What:
/// Reads a group with everything in it.
/// Why:
/// Groups can hold groups,
/// so this function and the one for an entry call each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGroup(wholeFile: Part, value: JsoncValue, parsed: ParsedFiles): Group | undefined
/// ```
fn read_group(
    whole_file: &Part,
    value: &JsoncValue,
    parsed: &mut ParsedFiles,
) -> Option<Group> {
    let part: Part = Part {
        file: whole_file.file,
        label: String::from("a group"),
    };
    let keys: GroupKeys = match jsonc_value_as(value) {
        Ok(read) => read,
        Err(error) => {
            parsed.mistakes.push(mistake_in(&part, error.to_string()));
            return None;
        }
    };
    let parallel: bool = keys.parallel.is_some();
    // What:
    // `match` on a pair looks at both at once,
    // and `_` stands for every case not named before.
    // Why:
    // The entries of a group run in one way or the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (keys.sequence && keys.parallel) { /* ... */ return undefined; }
    // const entries = keys.sequence ?? keys.parallel;
    // ```
    let entries: Vec<JsoncValue> = match (keys.sequence, keys.parallel) {
        (Some(list), None) | (None, Some(list)) => list,
        _ => {
            parsed.mistakes.push(mistake_in(
                &part,
                String::from("needs either \"sequence\" or \"parallel\""),
            ));
            return None;
        }
    };
    let mut members: Vec<GroupMember> = Vec::with_capacity(entries.len());
    for entry in entries {
        if let Some(member) = read_member(whole_file, &entry, parsed) {
            members.push(member);
        }
    }
    return Some(Group {
        parallel,
        members,
    });
}

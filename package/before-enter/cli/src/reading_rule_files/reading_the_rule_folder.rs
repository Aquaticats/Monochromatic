//! What:
//! Reads the rule folder and turns the files into the positioned rule syntax tree.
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
/// A file,
/// a line and a column.
/// Why:
/// A file that cannot be read has no line to point at,
/// so its mistake points at the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// The mistakes of all files go into one list,
/// in the order of the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// Sections and groups have keys of their own,
/// which can be mistyped like any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeAt } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::mistake_at;

/// What:
/// A rule file's path and a number made from its text.
/// Why:
/// A file that cannot be read still gets an entry,
/// so the file numbers in every `Place` stay right.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SourceMeta } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::SourceMeta;

/// What:
/// One JSON value and where it was written.
/// Why:
/// The sections `strings` and `rules` are passed on as JSON until their entries are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsonNode } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::JsonNode;

/// What:
/// What kind of JSON value something is,
/// with the value.
/// Why:
/// `strings` must be an object and `rules` an array,
/// and anything else is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NodeKind } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::NodeKind;

/// What:
/// One key of a JSON object,
/// its value,
/// and where the key was written.
/// Why:
/// The key of a group says whether its rules run in sequence or in parallel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EntryNode } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::EntryNode;

/// What:
/// One rule file after its JSON was read.
/// Why:
/// A file comes back as its outer object or as the reason there is none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoadedSource } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::LoadedSource;

/// What:
/// A function that reads the JSON of one rule file.
/// Why:
/// Reads the JSON,
/// so this file only has to know folders and sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadSource } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::load_source;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// A string that cannot be read is kept as empty text that is off,
/// so its name stays taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// A rule as it was written.
/// Why:
/// The rules of all files go into one list,
/// and groups refer to a rule by its position there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RuleAst;

/// What:
/// One named string as it was written.
/// Why:
/// Each key of `strings` becomes one of these,
/// in one list for all files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringDefAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::StringDefAst;

/// What:
/// One entry of a group as it was written:
/// a rule or another group.
/// Why:
/// Rules and groups stand in one list,
/// so they run in the order they were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GroupMemberAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::GroupMemberAst;

/// What:
/// A `sequence` or `parallel` as it was written.
/// Why:
/// All files together are one outer sequence,
/// and each written group is another one inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GroupAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::GroupAst;

/// What:
/// A function that reads a string in any of its forms.
/// Why:
/// The text of a named string may itself be joined from other strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseForm } from './reading_texts_rewrites_and_variables.ts';
/// ```
use crate::reading_rule_files::reading_texts_rewrites_and_variables::parse_form;

/// What:
/// A function that reads one rule.
/// Why:
/// An entry of `rules` that is not a group is a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseRule } from './reading_one_rule.ts';
/// ```
use crate::reading_rule_files::reading_one_rule::parse_rule;

/// What:
/// Everything the syntax parser read from all rule files.
/// Why:
/// Names are resolved across all files later,
/// while read order still decides duplicates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedFiles {
    /// The files that were found,
    /// in the order their rules apply.
    pub metas: Vec<SourceMeta>,
    /// Everything wrong so far,
    /// file by file.
    pub mistakes: Vec<Mistake>,
    /// The named strings of all files.
    pub strings: Vec<StringDefAst>,
    /// The rules of all files,
    /// also those inside groups.
    pub rules: Vec<RuleAst>,
    /// One sequence that holds the rules and groups of all files.
    pub root: GroupAst,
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
        // A folder can be called `old.jsonc` too.
        if !path.is_file() {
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
/// Reads and parses every rule file in the folder.
/// Why:
/// A file that cannot be read or is not valid `.jsonc` becomes a mistake and its rules are off as a whole.
pub fn load_directory(directory: &Path) -> Result<ParsedFiles, String> {
    let files: Vec<PathBuf> = list_rule_files(directory)?;
    let mut sources: Vec<LoadedSource> = Vec::with_capacity(files.len());
    // What:
    // `into_iter` hands over each path instead of lending it,
    // and `enumerate` counts along.
    // Why:
    // This number is what every place in the file refers to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [fileIndex, path] of files.entries()) {
    // ```
    for (file_index, path) in files.into_iter().enumerate() {
        match fs::read_to_string(&path) {
            Ok(source) => sources.push(load_source(file_index, path, source)),
            Err(error) => {
                // The file keeps its number and says why it is empty,
                // and the others are read as usual.
                sources.push(LoadedSource {
                    meta: SourceMeta {
                        path,
                        hash: 0,
                    },
                    root: None,
                    mistakes: vec![Mistake {
                        place: Place {
                            file: file_index,
                            line: 1,
                            column: 1,
                        },
                        message: format!("cannot read rule file: {error}"),
                    }],
                });
            }
        }
    }
    return Ok(parse_loaded(sources));
}

/// What:
/// Parses loaded source files into the AST,
/// collecting file-level mistakes.
/// Why:
/// The file index in every place matches the order of `metas`.
pub fn parse_loaded(sources: Vec<LoadedSource>) -> ParsedFiles {
    let mut metas: Vec<SourceMeta> = Vec::with_capacity(sources.len());
    let mut mistakes: Vec<Mistake> = Vec::new();
    let mut strings: Vec<StringDefAst> = Vec::new();
    let mut rules: Vec<RuleAst> = Vec::new();
    let mut root_members: Vec<GroupMemberAst> = Vec::new();
    // This stands in for the place of the outer sequence when there is no file at all.
    let mut root_place: Place = Place {
        file: 0,
        line: 1,
        column: 1,
    };
    for (file_index, source) in sources.into_iter().enumerate() {
        metas.push(source.meta);
        // `extend` adds all entries of one list to another.
        mistakes.extend(source.mistakes);
        // A file that cannot be used adds nothing but its mistake.
        let Some(root) = source.root else {
            continue;
        };
        root_place = Place {
            file: file_index,
            line: root.place.line,
            column: root.place.column,
        };
        let NodeKind::Record(entries) = &root.kind else {
            continue;
        };
        for entry in entries {
            // The sections can stand in any order,
            // because names are looked up only after all files are read.
            match entry.key.as_str() {
                "strings" => parse_strings(&entry.value, &mut strings, &mut mistakes),
                "rules" => parse_rules(&entry.value, &mut rules, &mut root_members, &mut mistakes),
                other => mistakes.push(mistake_at(
                    &entry.key_place,
                    format!("unknown key \"{other}\" in rule file"),
                )),
            }
        }
    }
    return ParsedFiles {
        metas,
        mistakes,
        strings,
        rules,
        root: GroupAst {
            // Files apply one after the other,
            // each to the line that the one before it left.
            parallel: false,
            members: root_members,
            place: root_place,
        },
    };
}

/// What:
/// Reads one `strings` section into global order.
/// Why:
/// A bad definition still reserves its name so a later definition cannot silently replace it.
fn parse_strings(
    node: &JsonNode,
    strings: &mut Vec<StringDefAst>,
    mistakes: &mut Vec<Mistake>,
) {
    let NodeKind::Record(entries) = &node.kind else {
        mistakes.push(mistake_at(
            &node.place,
            String::from("\"strings\" needs an object"),
        ));
        return;
    };
    for entry in entries {
        match parse_form(&entry.value) {
            // Strings of the same name all go into the list;
            // which of them keeps it is settled once all files are read.
            Ok(form) => strings.push(StringDefAst {
                name: entry.key.clone(),
                name_place: entry.key_place.clone(),
                form,
                place: entry.value.place.clone(),
                end: entry.value.end.clone(),
                disabled: false,
            }),
            Err(mistake) => {
                // The name stays known,
                // so a rule that uses it goes off without a second and misleading mistake about a missing name.
                mistakes.push(mistake.clone());
                strings.push(StringDefAst {
                    name: entry.key.clone(),
                    name_place: entry.key_place.clone(),
                    form: FormAst::Literal {
                        text: String::new(),
                        place: mistake.place.clone(),
                    },
                    place: entry.value.place.clone(),
                    end: entry.value.end.clone(),
                    disabled: true,
                });
            }
        }
    }
}

/// What:
/// Reads one `rules` section into the flat rule list and root group members.
/// Why:
/// The root sequence keeps top-level rules and groups in source order.
fn parse_rules(
    node: &JsonNode,
    rules: &mut Vec<RuleAst>,
    members: &mut Vec<GroupMemberAst>,
    mistakes: &mut Vec<Mistake>,
) {
    let NodeKind::Array(elements) = &node.kind else {
        mistakes.push(mistake_at(
            &node.place,
            String::from("\"rules\" needs an array"),
        ));
        return;
    };
    for element in elements {
        // A group with a wrong key is left out,
        // and a rule never is,
        // because other rules can name it.
        if let Some(member) = parse_member(element, rules, mistakes) {
            members.push(member);
        }
    }
}

/// What:
/// Parses one rule or group member.
/// Why:
/// An object with `sequence` or `parallel` is a group;
/// every other object is a rule.
fn parse_member(
    node: &JsonNode,
    rules: &mut Vec<RuleAst>,
    mistakes: &mut Vec<Mistake>,
) -> Option<GroupMemberAst> {
    if let NodeKind::Record(entries) = &node.kind {
        // Only these keys make an entry a group.
        // Everything else is read as a rule,
        // so a mistyped key is reported there.
        let has_group_key: bool = entries
            .iter()
            .any(|entry| return entry.key == "sequence" || entry.key == "parallel");
        if has_group_key {
            return parse_group(node, entries, rules, mistakes);
        }
    }
    // The next free position in the list of all rules.
    let index: usize = rules.len();
    let rule: RuleAst = parse_rule(node, index);
    mistakes.extend(rule.mistakes.clone());
    rules.push(rule);
    return Some(GroupMemberAst::Rule(index));
}

/// What:
/// Parses a `sequence` or `parallel` group.
/// Why:
/// Groups nest freely;
/// an unknown key or two group kinds makes the group unusable.
fn parse_group(
    node: &JsonNode,
    entries: &[EntryNode],
    rules: &mut Vec<RuleAst>,
    mistakes: &mut Vec<Mistake>,
) -> Option<GroupMemberAst> {
    let mut parallel: Option<bool> = None;
    let mut group_value: Option<&JsonNode> = None;
    for entry in entries {
        match entry.key.as_str() {
            "sequence" | "parallel" => {
                // The entries of a group run in one way or the other.
                if group_value.is_some() {
                    mistakes.push(mistake_at(
                        &entry.key_place,
                        // A group has no name,
                        // so its mistakes say the line.
                        format!(
                            "group on line {} holds both \"sequence\" and \"parallel\"",
                            node.place.line
                        ),
                    ));
                    return None;
                }
                parallel = Some(entry.key == "parallel");
                group_value = Some(&entry.value);
            }
            other => {
                mistakes.push(mistake_at(
                    &entry.key_place,
                    format!(
                        "unknown key \"{other}\" in group on line {}",
                        node.place.line
                    ),
                ));
                return None;
            }
        }
    }
    // The caller only comes here after seeing one of the keys,
    // so there is a value.
    let value_node = group_value?;
    let NodeKind::Array(elements) = &value_node.kind else {
        mistakes.push(mistake_at(
            &value_node.place,
            format!(
                "group on line {} needs an array of rules and groups",
                node.place.line
            ),
        ));
        return None;
    };
    let mut members: Vec<GroupMemberAst> = Vec::with_capacity(elements.len());
    for element in elements {
        // A group can hold further groups,
        // to any depth.
        if let Some(member) = parse_member(element, rules, mistakes) {
            members.push(member);
        }
    }
    return Some(GroupMemberAst::Group(GroupAst {
        parallel: parallel.unwrap_or(false),
        members,
        place: node.place.clone(),
    }));
}

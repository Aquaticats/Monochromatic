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

/// Imports a dependency this module uses.
use std::env;
/// Imports a dependency this module uses.
use std::fs;
/// Imports a dependency this module uses.
use std::path::Path;
/// Imports a dependency this module uses.
use std::path::PathBuf;

/// Imports a dependency this module uses.
use crate::rule_ast::FormAst;
/// Imports a dependency this module uses.
use crate::rule_ast::GroupAst;
/// Imports a dependency this module uses.
use crate::rule_ast::GroupMemberAst;
/// Imports a dependency this module uses.
use crate::rule_ast::RuleAst;
/// Imports a dependency this module uses.
use crate::rule_ast::StringDefAst;
/// Imports a dependency this module uses.
use crate::rule_ast_parse::parse_form;
/// Imports a dependency this module uses.
use crate::rule_ast_rule::parse_rule;
/// Imports a dependency this module uses.
use crate::rule_source::JsonNode;
/// Imports a dependency this module uses.
use crate::rule_source::LoadedSource;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::NodeKind;
/// Imports a dependency this module uses.
use crate::rule_source::Place;
/// Imports a dependency this module uses.
use crate::rule_source::SourceMeta;
/// Imports a dependency this module uses.
use crate::rule_source::load_source;

/// What:
/// Everything the syntax parser read from all rule files.
/// Why:
/// Names are resolved across all files later,
/// while read order still decides duplicates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedFiles {
    /// What the `metas` field holds.
    pub metas: Vec<SourceMeta>,
    /// What the `mistakes` field holds.
    pub mistakes: Vec<Mistake>,
    /// What the `strings` field holds.
    pub strings: Vec<StringDefAst>,
    /// What the `rules` field holds.
    pub rules: Vec<RuleAst>,
    /// What the `root` field holds.
    pub root: GroupAst,
}

/// What:
/// The rule folder path for the current user.
/// Why:
/// Rules come only from the person's own config folder,
/// never from a project.
pub fn config_directory() -> Result<PathBuf, String> {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Ok(PathBuf::from(xdg)
            .join("monochromatic-dev")
            .join("before-enter"));
    }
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
    /// Imports a dependency this module uses.
    use std::os::unix::ffi::OsStrExt;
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
    let mut named_files: Vec<(Vec<u8>, PathBuf)> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.map_err(|error| {
            return format!("cannot list rule folder {}: {error}", directory.display());
        })?;
        let name_bytes: Vec<u8> = entry.file_name().as_bytes().to_vec();
        if name_bytes.first() == Some(&b'.') || !name_bytes.ends_with(b".jsonc") {
            continue;
        }
        let path: PathBuf = entry.path();
        if !path.is_file() {
            continue;
        }
        named_files.push((name_bytes, path));
    }
    named_files.sort_by(|left, right| return left.0.cmp(&right.0));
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
    for (file_index, path) in files.into_iter().enumerate() {
        match fs::read_to_string(&path) {
            Ok(source) => sources.push(load_source(file_index, path, source)),
            Err(error) => {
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
    let mut root_place: Place = Place {
        file: 0,
        line: 1,
        column: 1,
    };
    for (file_index, source) in sources.into_iter().enumerate() {
        metas.push(source.meta);
        mistakes.extend(source.mistakes);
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
            match entry.key.as_str() {
                "strings" => parse_strings(&entry.value, &mut strings, &mut mistakes),
                "rules" => parse_rules(&entry.value, &mut rules, &mut root_members, &mut mistakes),
                other => mistakes.push(Mistake {
                    place: entry.key_place.clone(),
                    message: format!("unknown key \"{other}\" in rule file"),
                }),
            }
        }
    }
    return ParsedFiles {
        metas,
        mistakes,
        strings,
        rules,
        root: GroupAst {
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
        mistakes.push(Mistake {
            place: node.place.clone(),
            message: String::from("\"strings\" needs an object"),
        });
        return;
    };
    for entry in entries {
        match parse_form(&entry.value) {
            Ok(form) => strings.push(StringDefAst {
                name: entry.key.clone(),
                name_place: entry.key_place.clone(),
                form,
                place: entry.value.place.clone(),
                disabled: false,
            }),
            Err(mistake) => {
                mistakes.push(mistake.clone());
                strings.push(StringDefAst {
                    name: entry.key.clone(),
                    name_place: entry.key_place.clone(),
                    form: FormAst::Literal {
                        text: String::new(),
                        place: mistake.place.clone(),
                    },
                    place: entry.value.place.clone(),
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
        mistakes.push(Mistake {
            place: node.place.clone(),
            message: String::from("\"rules\" needs an array"),
        });
        return;
    };
    for element in elements {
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
        let has_group_key: bool = entries
            .iter()
            .any(|entry| return entry.key == "sequence" || entry.key == "parallel");
        if has_group_key {
            return parse_group(node, entries, rules, mistakes);
        }
    }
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
    entries: &[crate::rule_source::EntryNode],
    rules: &mut Vec<RuleAst>,
    mistakes: &mut Vec<Mistake>,
) -> Option<GroupMemberAst> {
    let mut parallel: Option<bool> = None;
    let mut group_value: Option<&JsonNode> = None;
    for entry in entries {
        match entry.key.as_str() {
            "sequence" | "parallel" => {
                if group_value.is_some() {
                    mistakes.push(Mistake {
                        place: entry.key_place.clone(),
                        message: String::from("group holds both \"sequence\" and \"parallel\""),
                    });
                    return None;
                }
                parallel = Some(entry.key == "parallel");
                group_value = Some(&entry.value);
            }
            other => {
                mistakes.push(Mistake {
                    place: entry.key_place.clone(),
                    message: format!("unknown key \"{other}\" in group"),
                });
                return None;
            }
        }
    }
    let value_node = group_value?;
    let NodeKind::Array(elements) = &value_node.kind else {
        mistakes.push(Mistake {
            place: value_node.place.clone(),
            message: String::from("a group needs an array of rules and groups"),
        });
        return None;
    };
    let mut members: Vec<GroupMemberAst> = Vec::with_capacity(elements.len());
    for element in elements {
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

//! What:
//! Works out the finished text of named strings,
//! and of every string in a rule that uses them.
//! Why:
//! Strings can use each other across files,
//! and a rule can only be made ready from finished text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolveDef(index: number): string | undefined;
//! function resolveRuleForm(form: FormAst, tables: StringTables): string | undefined;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// Strings use each other by name,
/// and the list of them only knows positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// A name that is taken or that nothing has is reported where it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// Joining a string means walking through this and collecting the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// One named string as it was written.
/// Why:
/// The named strings of all files arrive as a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringDefAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::StringDefAst;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// Mistakes are only added through it,
/// so the list holds each of them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// The finished text of every named string,
/// found by name.
/// Why:
/// Rules only read these two tables,
/// so they are lent to each rule (which is what `'a` keeps track of) instead of copied.
pub(crate) struct StringTables<'a> {
    /// The position of each string,
    /// by its name.
    pub(crate) def_map: &'a HashMap<String, usize>,
    /// The finished text at each position;
    /// `None` when the string is off.
    pub(crate) results: &'a [Option<String>],
}

/// What:
/// Current state of resolving one named string.
/// Why:
/// A cycle is detected before resolution,
/// so an in-progress result returning absence is only a guard.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ResolveStatus {
    /// Nobody asked for it yet.
    Unknown,
    /// It is being joined right now,
    /// so meeting it again means its name leads back to itself.
    InProgress,
    /// It is finished,
    /// with a text or without one.
    Done,
}

/// What:
/// Keeps the first definition of each string name and reports later duplicates.
/// Why:
/// Names are unique across all files,
/// and the first one read keeps it.
pub(crate) fn register_strings(
    strings: Vec<StringDefAst>,
    mistakes: &mut Vec<Mistake>,
) -> (Vec<StringDefAst>, HashMap<String, usize>) {
    let mut defs: Vec<StringDefAst> = Vec::new();
    let mut def_map: HashMap<String, usize> = HashMap::new();
    for definition in strings {
        if def_map.contains_key(&definition.name) {
            push_unique(
                mistakes,
                Mistake {
                    place: definition.name_place.clone(),
                    message: format!("string name \"{}\" is already taken", definition.name),
                },
            );
            continue;
        }
        def_map.insert(definition.name.clone(), defs.len());
        defs.push(definition);
    }
    return (defs, def_map);
}

/// What:
/// Resolves one named string definition,
/// caching its result.
/// Why:
/// A string may be used many times;
/// a bad definition resolves once and turns its users off.
pub(crate) fn resolve_def(
    index: usize,
    defs: &[StringDefAst],
    def_map: &HashMap<String, usize>,
    results: &mut [Option<String>],
    status: &mut [ResolveStatus],
    mistakes: &mut Vec<Mistake>,
) -> Option<String> {
    if status[index] == ResolveStatus::Done {
        return results[index].clone();
    }
    if status[index] == ResolveStatus::InProgress || defs[index].disabled {
        status[index] = ResolveStatus::Done;
        results[index] = None;
        return None;
    }
    status[index] = ResolveStatus::InProgress;
    let resolved: Option<String> = match &defs[index].form {
        FormAst::Literal {
            text,
            ..
        } => Some(text.clone()),
        FormAst::Name {
            name,
            place,
        } => match def_map.get(name) {
            Some(&target) => resolve_def(target, defs, def_map, results, status, mistakes),
            None => {
                push_unique(
                    mistakes,
                    Mistake {
                        place: place.clone(),
                        message: format!("string \"{name}\" is not defined"),
                    },
                );
                None
            }
        },
        FormAst::Concat {
            pieces,
            ..
        } => {
            let mut out: String = String::new();
            let mut failed: bool = false;
            for piece in pieces {
                match resolve_def_form(piece, defs, def_map, results, status, mistakes) {
                    Some(text) => out.push_str(&text),
                    None => failed = true,
                }
            }
            if failed { None } else { Some(out) }
        }
    };
    status[index] = ResolveStatus::Done;
    results[index] = resolved.clone();
    return resolved;
}

/// What:
/// Resolves a form inside a string definition.
/// Why:
/// Each unknown name reports at the reference that names it.
fn resolve_def_form(
    form: &FormAst,
    defs: &[StringDefAst],
    def_map: &HashMap<String, usize>,
    results: &mut [Option<String>],
    status: &mut [ResolveStatus],
    mistakes: &mut Vec<Mistake>,
) -> Option<String> {
    return match form {
        FormAst::Literal {
            text,
            ..
        } => Some(text.clone()),
        FormAst::Name {
            name,
            place,
        } => {
            let Some(&target) = def_map.get(name) else {
                push_unique(
                    mistakes,
                    Mistake {
                        place: place.clone(),
                        message: format!("string \"{name}\" is not defined"),
                    },
                );
                return None;
            };
            resolve_def(target, defs, def_map, results, status, mistakes)
        }
        FormAst::Concat {
            pieces,
            ..
        } => {
            let mut out: String = String::new();
            for piece in pieces {
                let text: String =
                    resolve_def_form(piece, defs, def_map, results, status, mistakes)?;
                out.push_str(&text);
            }
            Some(out)
        }
    };
}

/// What:
/// Resolves a string form used by a rule.
/// Why:
/// Unknown names report at the rule's reference;
/// a disabled or unresolved named string silently turns the rule off.
pub(crate) fn resolve_rule_form(
    form: &FormAst,
    tables: &StringTables<'_>,
    mistakes: &mut Vec<Mistake>,
) -> Option<String> {
    match form {
        FormAst::Literal {
            text,
            ..
        } => return Some(text.clone()),
        FormAst::Name {
            name,
            place,
        } => {
            let Some(&target) = tables.def_map.get(name) else {
                push_unique(
                    mistakes,
                    Mistake {
                        place: place.clone(),
                        message: format!("string \"{name}\" is not defined"),
                    },
                );
                return None;
            };
            return tables.results.get(target).cloned().flatten();
        }
        FormAst::Concat {
            pieces,
            ..
        } => {
            let mut out: String = String::new();
            for piece in pieces {
                let resolved: String = resolve_rule_form(piece, tables, mistakes)?;
                out.push_str(&resolved);
            }
            return Some(out);
        }
    }
}

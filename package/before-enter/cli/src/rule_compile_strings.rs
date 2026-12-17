//! What:
//! Resolves named string definitions and finds circles among them.
//! Why:
//! Strings may be joined and reused across files,
//! so unknown names,
//! duplicates and circles turn rules off.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolveString(name: string): string | undefined;
//! ```

/// Imports a dependency this module uses.
use std::collections::HashMap;

/// Imports a dependency this module uses.
use crate::rule_ast::FormAst;
/// Imports a dependency this module uses.
use crate::rule_ast::StringDefAst;
/// Imports a dependency this module uses.
use crate::rule_compile::ResolveStatus;
/// Imports a dependency this module uses.
use crate::rule_compile_report::push_unique;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;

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

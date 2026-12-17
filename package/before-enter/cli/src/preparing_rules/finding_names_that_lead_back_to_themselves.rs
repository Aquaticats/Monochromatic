//! What:
//! Finds circles among named strings and named rules and turns off everything that depends on one.
//! Why:
//! A rule or string that names itself would evaluate forever or have no text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function markCycles(nodes: Node[]): void;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// Strings name each other,
/// and the walk goes from position to position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// Import the set.
/// What:
/// `HashSet` holds each value once and answers whether a value is in it.
/// Unlike a TS `Set` it forgets in which order things were added;
/// its sibling `BTreeSet` keeps them sorted.
/// Why:
/// Remembers which circles were found,
/// so the same one is not reported again from another of its names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// What:
/// A file,
/// a line and a column.
/// Why:
/// Every use of a name keeps where it was written,
/// and a circle is reported at the use that closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Each circle becomes one of these,
/// with its names spelled out in order.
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
/// Which strings a string uses is read from how it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// One named string as it was written.
/// Why:
/// A string in a circle has no text,
/// so it is turned off here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringDefAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::StringDefAst;

/// What:
/// One rule that is ready to run.
/// Why:
/// A rule in a circle can never be decided,
/// so it is turned off here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// Adds a circle to the mistakes of all files without listing it twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// Finds circles among named string definitions and turns every member off.
/// Why:
/// Names that form a circle are a mistake,
/// and the rule naming them follows them off.
pub(crate) fn mark_string_cycles(
    defs: &mut [StringDefAst],
    def_map: &HashMap<String, usize>,
    mistakes: &mut Vec<Mistake>,
) {
    let mut refs: Vec<Vec<(String, Place)>> = vec![Vec::new(); defs.len()];
    for (index, definition) in defs.iter().enumerate() {
        collect_form_names(&definition.form, &mut refs[index]);
    }
    let mut colors: Vec<u8> = vec![0; defs.len()];
    let mut stack: Vec<usize> = Vec::new();
    let mut seen_cycles: HashSet<Vec<usize>> = HashSet::new();
    let mut records: Vec<(Mistake, Vec<usize>)> = Vec::new();
    for index in 0..defs.len() {
        if colors[index] == 0 {
            visit_string_node(
                index,
                defs,
                def_map,
                &refs,
                &mut colors,
                &mut stack,
                &mut seen_cycles,
                &mut records,
            );
        }
    }
    for (mistake, nodes) in records {
        push_unique(mistakes, mistake);
        for node in nodes {
            defs[node].disabled = true;
        }
    }
}

/// What:
/// Collects every named string a form refers to,
/// with the reference place.
/// Why:
/// Cycle detection and unknown-name reporting need the references in source order.
fn collect_form_names(
    form: &FormAst,
    out: &mut Vec<(String, Place)>,
) {
    match form {
        FormAst::Literal {
            ..
        } => {}
        FormAst::Name {
            name,
            place,
        } => out.push((name.clone(), place.clone())),
        FormAst::Concat {
            pieces,
            ..
        } => {
            for piece in pieces {
                collect_form_names(piece, out);
            }
        }
    }
}

/// What:
/// Depth-first walk over string names looking for back edges.
/// Why:
/// A back edge names a circle,
/// which is reported once per circle with its joined text.
#[allow(clippy::too_many_arguments)]
fn visit_string_node(
    index: usize,
    defs: &[StringDefAst],
    def_map: &HashMap<String, usize>,
    refs: &[Vec<(String, Place)>],
    colors: &mut [u8],
    stack: &mut Vec<usize>,
    seen_cycles: &mut HashSet<Vec<usize>>,
    records: &mut Vec<(Mistake, Vec<usize>)>,
) {
    colors[index] = 1;
    stack.push(index);
    for (name, place) in &refs[index] {
        let Some(&target) = def_map.get(name) else {
            continue;
        };
        if colors[target] == 0 {
            visit_string_node(
                target,
                defs,
                def_map,
                refs,
                colors,
                stack,
                seen_cycles,
                records,
            );
        } else if colors[target] == 1 {
            let Some(start) = stack.iter().position(|node| return *node == target) else {
                continue;
            };
            let nodes: Vec<usize> = stack[start..].to_vec();
            let mut key_nodes: Vec<usize> = nodes.clone();
            key_nodes.sort_unstable();
            key_nodes.dedup();
            if seen_cycles.insert(key_nodes) {
                let mut names: Vec<String> = nodes
                    .iter()
                    .map(|node| return defs[*node].name.clone())
                    .collect();
                names.push(defs[target].name.clone());
                records.push((
                    Mistake {
                        place: place.clone(),
                        message: format!("string names form a circle: {}", names.join(" -> ")),
                    },
                    nodes,
                ));
            }
        }
    }
    stack.pop();
    colors[index] = 2;
}

/// What:
/// Finds circles among rule names and disables every rule in one.
/// Why:
/// A rule naming itself or a chain back to itself would otherwise evaluate forever.
pub(crate) fn mark_rule_cycles(
    rules: &mut [CompiledRule],
    refs: &[Vec<(usize, Place)>],
    mistakes: &mut Vec<Mistake>,
) {
    let mut colors: Vec<u8> = vec![0; rules.len()];
    let mut stack: Vec<usize> = Vec::new();
    let mut seen_cycles: HashSet<Vec<usize>> = HashSet::new();
    let mut records: Vec<(Mistake, Vec<usize>)> = Vec::new();
    for index in 0..rules.len() {
        if colors[index] == 0 {
            visit_rule_node(
                index,
                rules,
                refs,
                &mut colors,
                &mut stack,
                &mut seen_cycles,
                &mut records,
            );
        }
    }
    for (mistake, nodes) in records {
        push_unique(mistakes, mistake);
        for node in nodes {
            rules[node].enabled = false;
        }
    }
}

/// What:
/// Depth-first walk over rule references looking for back edges.
/// Why:
/// A circle is reported once with the rule names in order.
fn visit_rule_node(
    index: usize,
    rules: &[CompiledRule],
    refs: &[Vec<(usize, Place)>],
    colors: &mut [u8],
    stack: &mut Vec<usize>,
    seen_cycles: &mut HashSet<Vec<usize>>,
    records: &mut Vec<(Mistake, Vec<usize>)>,
) {
    colors[index] = 1;
    stack.push(index);
    for (target, place) in &refs[index] {
        if *target >= rules.len() {
            continue;
        }
        if colors[*target] == 0 {
            visit_rule_node(*target, rules, refs, colors, stack, seen_cycles, records);
        } else if colors[*target] == 1 {
            let Some(start) = stack.iter().position(|node| return *node == *target) else {
                continue;
            };
            let nodes: Vec<usize> = stack[start..].to_vec();
            let mut key_nodes: Vec<usize> = nodes.clone();
            key_nodes.sort_unstable();
            key_nodes.dedup();
            if seen_cycles.insert(key_nodes) {
                let mut names: Vec<String> = nodes
                    .iter()
                    .map(|node| return rules[*node].name.clone())
                    .collect();
                names.push(rules[*target].name.clone());
                records.push((
                    Mistake {
                        place: place.clone(),
                        message: format!("rule names form a circle: {}", names.join(" -> ")),
                    },
                    nodes,
                ));
            }
        }
    }
    stack.pop();
    colors[index] = 2;
}

/// What:
/// Turns off every rule that names a rule that is off,
/// until nothing changes.
/// Why:
/// A mistake in one rule turns off every rule that names it,
/// directly or through a chain.
pub(crate) fn disable_dependents(
    rules: &mut [CompiledRule],
    refs: &[Vec<(usize, Place)>],
) {
    loop {
        let mut changed: bool = false;
        for index in 0..rules.len() {
            if !rules[index].enabled {
                continue;
            }
            let depends_on_disabled: bool = refs[index]
                .iter()
                .any(|(target, _)| return *target >= rules.len() || !rules[*target].enabled);
            if depends_on_disabled {
                rules[index].enabled = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

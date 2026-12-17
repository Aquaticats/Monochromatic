//! What:
//! Turns the parsed rule files into compiled rules:
//! resolved strings,
//! regexes,
//! templates and groups.
//! Why:
//! A mistake in one rule turns that rule off and every rule that names it,
//! while everything else keeps working.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compile(parsed: ParsedFiles): CompiledProgram;
//! ```

use std::collections::HashMap;
use std::collections::HashSet;

use regex::Regex;

use crate::rule_ast::ConditionAst;
use crate::rule_ast::EnvOpAst;
use crate::rule_ast::FormAst;
use crate::rule_ast::GroupAst;
use crate::rule_ast::GroupMemberAst;
use crate::rule_ast::On;
use crate::rule_ast::RewriteAst;
use crate::rule_ast::RuleAst;
use crate::rule_ast::StringDefAst;
use crate::rule_parse::ParsedFiles;
use crate::rule_source::Mistake;
use crate::rule_source::Place;
use crate::rule_source::SourceMeta;
use crate::template::validate_template;

/// What:
/// The compiled rule program:
/// every rule,
/// the root group sequence,
/// and every mistake found.
/// Why:
/// Evaluation and explanation read this one structure without touching files again.
#[derive(Clone, Debug)]
pub struct CompiledProgram {
    pub metas: Vec<SourceMeta>,
    pub mistakes: Vec<Mistake>,
    pub rules: Vec<CompiledRule>,
    pub root: CompiledGroup,
}

/// What:
/// A compiled sequence or parallel group.
/// Why:
/// Groups nest freely and keep their order.
#[derive(Clone, Debug)]
pub struct CompiledGroup {
    pub parallel: bool,
    pub members: Vec<CompiledMember>,
}

/// What:
/// One compiled group member.
/// Why:
/// A disabled rule is left out of the runtime tree.
#[derive(Clone, Debug)]
pub enum CompiledMember {
    Rule(usize),
    Group(CompiledGroup),
}

/// What:
/// One compiled rule ready to evaluate.
/// Why:
/// Conditions hold compiled regexes;
/// rewrites hold their template and pattern;
/// env holds final values.
#[derive(Clone, Debug)]
pub struct CompiledRule {
    pub index: usize,
    pub name: String,
    pub when: Option<Condition>,
    pub on: On,
    pub warn: Option<String>,
    pub rewrite: Option<CompiledRewrite>,
    pub env: Vec<CompiledEnvOp>,
    pub hold: bool,
    pub notify: bool,
    pub enabled: bool,
    pub report_patterns: Vec<String>,
}

/// What:
/// A compiled condition tree.
/// Why:
/// Patterns are compiled once and rule references are indices into the rule list.
#[derive(Clone, Debug)]
pub enum Condition {
    Pattern {
        regex: Regex,
        text: String,
    },
    Rule {
        target: usize,
        place: Place,
    },
    Env {
        name: String,
        pattern: Option<Regex>,
        pattern_text: Option<String>,
    },
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
}

/// What:
/// A compiled rewrite:
/// the pattern,
/// its joined text,
/// and the validated template.
/// Why:
/// Every match of `replace` is substituted with `with` expanded from its captures.
#[derive(Clone, Debug)]
pub struct CompiledRewrite {
    pub replace: Regex,
    pub replace_text: String,
    pub with_template: String,
}

/// What:
/// One compiled environment operation.
/// Why:
/// Values are final strings by the time evaluation writes the line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompiledEnvOp {
    Set {
        name: String,
        value: String,
    },
    Remove {
        name: String,
    },
}

/// What:
/// A resolved string value from a form.
/// Why:
/// Unknown or invalid string names already recorded a mistake;
/// the caller only needs absence.
struct StringTables<'a> {
    def_map: &'a HashMap<String, usize>,
    results: &'a [Option<String>],
}

/// What:
/// Current state of resolving one named string.
/// Why:
/// A cycle is detected before resolution,
/// so an in-progress result returning absence is only a guard.
#[derive(Clone, Copy, Eq, PartialEq)]
enum ResolveStatus {
    Unknown,
    InProgress,
    Done,
}

/// What:
/// Compiles parsed files into the runtime program.
/// Why:
/// This is the one place where pattern errors,
/// duplicate names and circles are decided.
pub fn compile(parsed: ParsedFiles) -> CompiledProgram {
    let mut mistakes: Vec<Mistake> = parsed.mistakes.clone();
    let (mut defs, def_map): (Vec<StringDefAst>, HashMap<String, usize>) =
        register_strings(parsed.strings, &mut mistakes);
    mark_string_cycles(&mut defs, &def_map, &mut mistakes);
    let mut results: Vec<Option<String>> = vec![None; defs.len()];
    let mut status: Vec<ResolveStatus> = vec![ResolveStatus::Unknown; defs.len()];
    for index in 0..defs.len() {
        if !defs[index].disabled && status[index] == ResolveStatus::Unknown {
            let _ = resolve_def(index, &defs, &def_map, &mut results, &mut status, &mut mistakes);
        }
    }
    let tables: StringTables<'_> = StringTables {
        def_map: &def_map,
        results: &results,
    };
    let mut rule_map: HashMap<String, usize> = HashMap::new();
    let mut initially_disabled: Vec<bool> = vec![false; parsed.rules.len()];
    register_rules(&parsed.rules, &mut rule_map, &mut initially_disabled, &mut mistakes);
    let mut compiled_rules: Vec<CompiledRule> = Vec::with_capacity(parsed.rules.len());
    let mut rule_refs: Vec<Vec<(usize, Place)>> = vec![Vec::new(); parsed.rules.len()];
    for (position, ast) in parsed.rules.iter().enumerate() {
        let name: String = ast
            .name
            .as_ref()
            .map(|(text, _)| return text.clone())
            .unwrap_or_else(|| return String::from("<unnamed>"));
        if initially_disabled[position] {
            compiled_rules.push(disabled_rule(position, name));
            continue;
        }
        let compiled = compile_rule(position, ast, &tables, &rule_map, &mut mistakes, &mut rule_refs[position]);
        compiled_rules.push(compiled);
    }
    mark_rule_cycles(&mut compiled_rules, &rule_refs, &mut mistakes);
    disable_dependents(&mut compiled_rules, &rule_refs);
    let root: CompiledGroup = compile_group(&parsed.root, &compiled_rules);
    return CompiledProgram {
        metas: parsed.metas,
        mistakes: dedupe_mistakes(mistakes),
        rules: compiled_rules,
        root,
    };
}

/// What:
/// Keeps the first definition of each string name and reports later duplicates.
/// Why:
/// Names are unique across all files,
/// and the first one read keeps it.
fn register_strings(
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
/// Registers rule names across all files,
/// keeping the first definition of each name.
/// Why:
/// A duplicate rule is off,
/// and a rule without a name has already been reported by the parser.
fn register_rules(
    rules: &[RuleAst],
    rule_map: &mut HashMap<String, usize>,
    initially_disabled: &mut [bool],
    mistakes: &mut Vec<Mistake>,
) {
    for (position, rule) in rules.iter().enumerate() {
        let mut disabled: bool = rule.disabled;
        match &rule.name {
            Some((name, place)) => {
                if rule_map.contains_key(name) {
                    push_unique(
                        mistakes,
                        Mistake {
                            place: place.clone(),
                            message: format!("rule name \"{name}\" is already taken"),
                        },
                    );
                    disabled = true;
                } else {
                    rule_map.insert(name.clone(), position);
                }
            }
            None => disabled = true,
        }
        initially_disabled[position] = disabled;
    }
}

/// What:
/// Compiles one rule's conditions,
/// warning,
/// rewrite and environment operations.
/// Why:
/// Any mistake in any part turns the rule off while its error is still reported.
fn compile_rule(
    position: usize,
    ast: &RuleAst,
    tables: &StringTables<'_>,
    rule_map: &HashMap<String, usize>,
    mistakes: &mut Vec<Mistake>,
    refs: &mut Vec<(usize, Place)>,
) -> CompiledRule {
    let mut local_mistakes: Vec<Mistake> = Vec::new();
    let mut report_patterns: Vec<String> = Vec::new();
    let mut failed: bool = false;
    let when: Option<Condition> = match &ast.when {
        Some(condition_ast) => {
            let compiled: Option<Condition> = compile_condition(
                condition_ast,
                tables,
                rule_map,
                &mut local_mistakes,
                &mut report_patterns,
                refs,
            );
            if compiled.is_none() {
                failed = true;
            }
            compiled
        }
        None => None,
    };
    let warn: Option<String> = match &ast.warn {
        Some(form) => match resolve_rule_form(form, tables, &mut local_mistakes) {
            Some(text) => Some(text),
            None => {
                failed = true;
                None
            }
        },
        None => None,
    };
    let rewrite: Option<CompiledRewrite> = match &ast.rewrite {
        Some(rewrite_ast) => match compile_rewrite(
            rewrite_ast,
            tables,
            &mut local_mistakes,
            &mut report_patterns,
        ) {
            Some(compiled) => Some(compiled),
            None => {
                failed = true;
                None
            }
        },
        None => None,
    };
    let mut env: Vec<CompiledEnvOp> = Vec::new();
    for operation in &ast.env {
        if let Some(compiled) = compile_env_op(operation, tables, &mut local_mistakes) {
            env.push(compiled);
        } else {
            failed = true;
        }
    }
    for mistake in local_mistakes {
        push_unique(mistakes, mistake);
    }
    let enabled: bool = !failed && !ast.disabled;
    return CompiledRule {
        index: position,
        name: ast
            .name
            .as_ref()
            .map(|(text, _)| return text.clone())
            .unwrap_or_else(|| return String::from("<unnamed>")),
        when,
        on: ast.on,
        warn,
        rewrite,
        env,
        hold: ast.hold,
        notify: ast.notify,
        enabled,
        report_patterns,
    };
}

/// What:
/// A disabled rule placeholder that keeps the rule list indexed by source position.
/// Why:
/// Named references resolve by index even when the target was turned off.
fn disabled_rule(position: usize, name: String) -> CompiledRule {
    return CompiledRule {
        index: position,
        name,
        when: None,
        on: On::Command,
        warn: None,
        rewrite: None,
        env: Vec::new(),
        hold: false,
        notify: false,
        enabled: false,
        report_patterns: Vec::new(),
    };
}

/// What:
/// Compiles a condition tree,
/// recording pattern texts and named-rule references.
/// Why:
/// Unknown rules,
/// unknown strings and bad patterns are all mistakes in the rule being compiled.
fn compile_condition(
    ast: &ConditionAst,
    tables: &StringTables<'_>,
    rule_map: &HashMap<String, usize>,
    mistakes: &mut Vec<Mistake>,
    report_patterns: &mut Vec<String>,
    refs: &mut Vec<(usize, Place)>,
) -> Option<Condition> {
    match ast {
        ConditionAst::Pattern {
            form,
            ..
        } => {
            let text: String = resolve_rule_form(form, tables, mistakes)?;
            let regex: Regex = compile_pattern(&text, form.place(), mistakes)?;
            report_patterns.push(text.clone());
            return Some(Condition::Pattern {
                regex,
                text,
            });
        }
        ConditionAst::Rule {
            name,
            place,
        } => {
            let Some(&target) = rule_map.get(name) else {
                push_unique(
                    mistakes,
                    Mistake {
                        place: place.clone(),
                        message: format!("rule \"{name}\" is not defined"),
                    },
                );
                return None;
            };
            refs.push((target, place.clone()));
            return Some(Condition::Rule {
                target,
                place: place.clone(),
            });
        }
        ConditionAst::Env {
            name,
            matches,
            ..
        } => {
            let (pattern, pattern_text): (Option<Regex>, Option<String>) = match matches {
                Some(form) => {
                    let text: String = resolve_rule_form(form, tables, mistakes)?;
                    let regex: Regex = compile_pattern(&text, form.place(), mistakes)?;
                    report_patterns.push(text.clone());
                    (Some(regex), Some(text))
                }
                None => (None, None),
            };
            return Some(Condition::Env {
                name: name.clone(),
                pattern,
                pattern_text,
            });
        }
        ConditionAst::All {
            items,
            ..
        } => {
            let mut compiled: Vec<Condition> = Vec::with_capacity(items.len());
            let mut failed: bool = false;
            for item in items {
                match compile_condition(item, tables, rule_map, mistakes, report_patterns, refs) {
                    Some(condition) => compiled.push(condition),
                    None => failed = true,
                }
            }
            if failed {
                return None;
            }
            return Some(Condition::All(compiled));
        }
        ConditionAst::Any {
            items,
            ..
        } => {
            let mut compiled: Vec<Condition> = Vec::with_capacity(items.len());
            let mut failed: bool = false;
            for item in items {
                match compile_condition(item, tables, rule_map, mistakes, report_patterns, refs) {
                    Some(condition) => compiled.push(condition),
                    None => failed = true,
                }
            }
            if failed {
                return None;
            }
            return Some(Condition::Any(compiled));
        }
        ConditionAst::Not {
            inner,
            ..
        } => {
            let compiled: Condition =
                compile_condition(inner, tables, rule_map, mistakes, report_patterns, refs)?;
            return Some(Condition::Not(Box::new(compiled)));
        }
    }
}

/// What:
/// Compiles one regex pattern,
/// reporting the joined text when it does not compile.
/// Why:
/// The design says a joined pattern is reported with its joined text.
fn compile_pattern(text: &str, place: &Place, mistakes: &mut Vec<Mistake>) -> Option<Regex> {
    match Regex::new(text) {
        Ok(regex) => return Some(regex),
        Err(error) => {
            push_unique(
                mistakes,
                Mistake {
                    place: place.clone(),
                    message: format!("pattern \"{text}\" does not compile: {error}"),
                },
            );
            return None;
        }
    }
}

/// What:
/// Compiles a rewrite object after resolving its pattern and template.
/// Why:
/// A `with` naming a missing group is a mistake in the rule,
/// reported with the pattern text.
fn compile_rewrite(
    ast: &RewriteAst,
    tables: &StringTables<'_>,
    mistakes: &mut Vec<Mistake>,
    report_patterns: &mut Vec<String>,
) -> Option<CompiledRewrite> {
    let replace_text: String = resolve_rule_form(&ast.replace, tables, mistakes)?;
    let regex: Regex = compile_pattern(&replace_text, ast.replace.place(), mistakes)?;
    report_patterns.push(replace_text.clone());
    let with_template: String = resolve_rule_form(&ast.with, tables, mistakes)?;
    if let Err(message) = validate_template(&with_template, &regex) {
        push_unique(
            mistakes,
            Mistake {
                place: ast.with.place().clone(),
                message: format!("rewrite \"with\": {message}"),
            },
        );
        return None;
    }
    return Some(CompiledRewrite {
        replace: regex,
        replace_text,
        with_template,
    });
}

/// What:
/// Compiles one environment operation.
/// Why:
/// A set value is a string form resolved from the global string table.
fn compile_env_op(
    operation: &EnvOpAst,
    tables: &StringTables<'_>,
    mistakes: &mut Vec<Mistake>,
) -> Option<CompiledEnvOp> {
    return match operation {
        EnvOpAst::Set {
            name,
            value,
            ..
        } => Some(CompiledEnvOp::Set {
            name: name.clone(),
            value: resolve_rule_form(value, tables, mistakes)?,
        }),
        EnvOpAst::Remove {
            name,
            ..
        } => Some(CompiledEnvOp::Remove {
            name: name.clone(),
        }),
    };
}

/// What:
/// Resolves a string form used by a rule.
/// Why:
/// Unknown names report at the rule's reference;
/// a disabled or unresolved named string silently turns the rule off.
fn resolve_rule_form(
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

/// What:
/// Resolves one named string definition,
/// caching its result.
/// Why:
/// A string may be used many times;
/// a bad definition resolves once and turns its users off.
fn resolve_def(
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
            if failed {
                None
            } else {
                Some(out)
            }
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
                let text: String = resolve_def_form(piece, defs, def_map, results, status, mistakes)?;
                out.push_str(&text);
            }
            Some(out)
        }
    };
}

/// What:
/// Finds circles among named string definitions and turns every member off.
/// Why:
/// Names that form a circle are a mistake,
/// and the rule naming them follows them off.
fn mark_string_cycles(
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
fn collect_form_names(form: &FormAst, out: &mut Vec<(String, Place)>) {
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
            visit_string_node(target, defs, def_map, refs, colors, stack, seen_cycles, records);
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
fn mark_rule_cycles(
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
fn disable_dependents(rules: &mut [CompiledRule], refs: &[Vec<(usize, Place)>]) {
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

/// What:
/// Builds the runtime group tree,
/// leaving out disabled rules.
/// Why:
/// Evaluation walks only what can act,
/// while named rules remain available by index.
fn compile_group(group: &GroupAst, rules: &[CompiledRule]) -> CompiledGroup {
    let mut members: Vec<CompiledMember> = Vec::new();
    for member in &group.members {
        match member {
            GroupMemberAst::Rule(index) => {
                if *index < rules.len() && rules[*index].enabled {
                    members.push(CompiledMember::Rule(*index));
                }
            }
            GroupMemberAst::Group(nested) => {
                let compiled: CompiledGroup = compile_group(nested, rules);
                if !compiled.members.is_empty() {
                    members.push(CompiledMember::Group(compiled));
                }
            }
        }
    }
    return CompiledGroup {
        parallel: group.parallel,
        members,
    };
}

/// What:
/// Adds a mistake unless the exact same place and message already has one.
/// Why:
/// The same string or pattern can be reached through more than one resolution path.
pub fn push_unique(mistakes: &mut Vec<Mistake>, mistake: Mistake) {
    if !mistakes.contains(&mistake) {
        mistakes.push(mistake);
    }
}

/// What:
/// Removes duplicate mistakes while keeping first-seen order.
/// Why:
/// Parse and compile phases may both see the same mistake in a shared file.
fn dedupe_mistakes(mistakes: Vec<Mistake>) -> Vec<Mistake> {
    let mut unique: Vec<Mistake> = Vec::new();
    for mistake in mistakes {
        if !unique.contains(&mistake) {
            unique.push(mistake);
        }
    }
    return unique;
}

/// What:
/// Formats a mistake with its file path,
/// line and column.
/// Why:
/// The design requires every mistake reported with its file and line.
pub fn format_mistake(program: &CompiledProgram, mistake: &Mistake) -> String {
    let path: String = program
        .metas
        .get(mistake.place.file)
        .map(|meta| return meta.path.display().to_string())
        .unwrap_or_else(|| return String::from("<unknown file>"));
    return format!(
        "{path}:{}:{}: {}",
        mistake.place.line, mistake.place.column, mistake.message
    );
}

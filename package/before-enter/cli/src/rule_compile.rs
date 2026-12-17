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

use regex::Regex;

use crate::rule_ast::On;
use crate::rule_ast::StringDefAst;
use crate::rule_parse::ParsedFiles;
use crate::rule_source::Mistake;
use crate::rule_source::Place;
use crate::rule_source::SourceMeta;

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
pub(crate) struct StringTables<'a> {
    pub(crate) def_map: &'a HashMap<String, usize>,
    pub(crate) results: &'a [Option<String>],
}

/// What:
/// Current state of resolving one named string.
/// Why:
/// A cycle is detected before resolution,
/// so an in-progress result returning absence is only a guard.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ResolveStatus {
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
        crate::rule_compile_strings::register_strings(parsed.strings, &mut mistakes);
    crate::rule_compile_cycles::mark_string_cycles(&mut defs, &def_map, &mut mistakes);
    let mut results: Vec<Option<String>> = vec![None; defs.len()];
    let mut status: Vec<ResolveStatus> = vec![ResolveStatus::Unknown; defs.len()];
    for index in 0..defs.len() {
        if !defs[index].disabled && status[index] == ResolveStatus::Unknown {
            let _ = crate::rule_compile_strings::resolve_def(index, &defs, &def_map, &mut results, &mut status, &mut mistakes);
        }
    }
    let tables: StringTables<'_> = StringTables {
        def_map: &def_map,
        results: &results,
    };
    let mut rule_map: HashMap<String, usize> = HashMap::new();
    let mut initially_disabled: Vec<bool> = vec![false; parsed.rules.len()];
    crate::rule_compile_register::register_rules(&parsed.rules, &mut rule_map, &mut initially_disabled, &mut mistakes);
    let mut compiled_rules: Vec<CompiledRule> = Vec::with_capacity(parsed.rules.len());
    let mut rule_refs: Vec<Vec<(usize, Place)>> = vec![Vec::new(); parsed.rules.len()];
    for (position, ast) in parsed.rules.iter().enumerate() {
        let name: String = ast
            .name
            .as_ref()
            .map(|(text, _)| return text.clone())
            .unwrap_or_else(|| return String::from("<unnamed>"));
        if initially_disabled[position] {
            compiled_rules.push(crate::rule_compile_register::disabled_rule(position, name));
            continue;
        }
        let compiled = crate::rule_compile_rules::compile_rule(position, ast, &tables, &rule_map, &mut mistakes, &mut rule_refs[position]);
        compiled_rules.push(compiled);
    }
    crate::rule_compile_cycles::mark_rule_cycles(&mut compiled_rules, &rule_refs, &mut mistakes);
    crate::rule_compile_cycles::disable_dependents(&mut compiled_rules, &rule_refs);
    let root: CompiledGroup = crate::rule_compile_report::compile_group(&parsed.root, &compiled_rules);
    return CompiledProgram {
        metas: parsed.metas,
        mistakes: crate::rule_compile_report::dedupe_mistakes(mistakes),
        rules: compiled_rules,
        root,
    };
}

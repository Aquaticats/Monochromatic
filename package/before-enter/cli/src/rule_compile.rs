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

/// Imports a dependency this module uses.
use std::collections::HashMap;

/// Imports a dependency this module uses.
use regex::Regex;

/// Imports a dependency this module uses.
use crate::rule_ast::On;
/// Imports a dependency this module uses.
use crate::rule_ast::StringDefAst;
/// Imports a dependency this module uses.
use crate::rule_parse::ParsedFiles;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::Place;
/// Imports a dependency this module uses.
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
    /// What the `metas` field holds.
    pub metas: Vec<SourceMeta>,
    /// What the `mistakes` field holds.
    pub mistakes: Vec<Mistake>,
    /// What the `rules` field holds.
    pub rules: Vec<CompiledRule>,
    /// What the `root` field holds.
    pub root: CompiledGroup,
}

/// What:
/// A compiled sequence or parallel group.
/// Why:
/// Groups nest freely and keep their order.
#[derive(Clone, Debug)]
pub struct CompiledGroup {
    /// What the `parallel` field holds.
    pub parallel: bool,
    /// What the `members` field holds.
    pub members: Vec<CompiledMember>,
}

/// What:
/// One compiled group member.
/// Why:
/// A disabled rule is left out of the runtime tree.
#[derive(Clone, Debug)]
pub enum CompiledMember {
    /// The `Rule` variant.
    Rule(
        /// Index of the enabled rule.
        usize,
    ),
    /// The `Group` variant.
    Group(
        /// The nested compiled group.
        CompiledGroup,
    ),
}

/// What:
/// One compiled rule ready to evaluate.
/// Why:
/// Conditions hold compiled regexes;
/// rewrites hold their template and pattern;
/// env holds final values.
#[derive(Clone, Debug)]
pub struct CompiledRule {
    /// What the `index` field holds.
    pub index: usize,
    /// What the `name` field holds.
    pub name: String,
    /// What the `when` field holds.
    pub when: Option<Condition>,
    /// What the `on` field holds.
    pub on: On,
    /// What the `warn` field holds.
    pub warn: Option<String>,
    /// What the `rewrite` field holds.
    pub rewrite: Option<CompiledRewrite>,
    /// What the `env` field holds.
    pub env: Vec<CompiledEnvOp>,
    /// What the `hold` field holds.
    pub hold: bool,
    /// What the `notify` field holds.
    pub notify: bool,
    /// What the `enabled` field holds.
    pub enabled: bool,
    /// What the `report_patterns` field holds.
    pub report_patterns: Vec<String>,
}

/// What:
/// A compiled condition tree.
/// Why:
/// Patterns are compiled once and rule references are indices into the rule list.
#[derive(Clone, Debug)]
pub enum Condition {
    /// The `Pattern` variant.
    Pattern {
        /// What the `regex` field holds.
        regex: Regex,
        /// What the `text` field holds.
        text: String,
    },
    /// The `Rule` variant.
    Rule {
        /// What the `target` field holds.
        target: usize,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Env` variant.
    Env {
        /// What the `name` field holds.
        name: String,
        /// What the `pattern` field holds.
        pattern: Option<Regex>,
        /// What the `pattern_text` field holds.
        pattern_text: Option<String>,
    },
    /// The `All` variant.
    All(
        /// Conditions that must all hold.
        Vec<Condition>,
    ),
    /// The `Any` variant.
    Any(
        /// Conditions of which one must hold.
        Vec<Condition>,
    ),
    /// The `Not` variant.
    Not(
        /// The condition that must not hold.
        Box<Condition>,
    ),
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
    /// What the `replace` field holds.
    pub replace: Regex,
    /// What the `replace_text` field holds.
    pub replace_text: String,
    /// What the `with_template` field holds.
    pub with_template: String,
}

/// What:
/// One compiled environment operation.
/// Why:
/// Values are final strings by the time evaluation writes the line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompiledEnvOp {
    /// The `Set` variant.
    Set {
        /// What the `name` field holds.
        name: String,
        /// What the `value` field holds.
        value: String,
    },
    /// The `Remove` variant.
    Remove {
        /// What the `name` field holds.
        name: String,
    },
}

/// What:
/// A resolved string value from a form.
/// Why:
/// Unknown or invalid string names already recorded a mistake;
/// the caller only needs absence.
pub(crate) struct StringTables<'a> {
    /// What the `def_map` field holds.
    pub(crate) def_map: &'a HashMap<String, usize>,
    /// What the `results` field holds.
    pub(crate) results: &'a [Option<String>],
}

/// What:
/// Current state of resolving one named string.
/// Why:
/// A cycle is detected before resolution,
/// so an in-progress result returning absence is only a guard.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ResolveStatus {
    /// The `Unknown` variant.
    Unknown,
    /// The `InProgress` variant.
    InProgress,
    /// The `Done` variant.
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
            let _ = crate::rule_compile_strings::resolve_def(
                index,
                &defs,
                &def_map,
                &mut results,
                &mut status,
                &mut mistakes,
            );
        }
    }
    let tables: StringTables<'_> = StringTables {
        def_map: &def_map,
        results: &results,
    };
    let mut rule_map: HashMap<String, usize> = HashMap::new();
    let mut initially_disabled: Vec<bool> = vec![false; parsed.rules.len()];
    crate::rule_compile_register::register_rules(
        &parsed.rules,
        &mut rule_map,
        &mut initially_disabled,
        &mut mistakes,
    );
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
        let compiled = crate::rule_compile_rules::compile_rule(
            position,
            ast,
            &tables,
            &rule_map,
            &mut mistakes,
            &mut rule_refs[position],
        );
        compiled_rules.push(compiled);
    }
    crate::rule_compile_cycles::mark_rule_cycles(&mut compiled_rules, &rule_refs, &mut mistakes);
    crate::rule_compile_cycles::disable_dependents(&mut compiled_rules, &rule_refs);
    let root: CompiledGroup =
        crate::rule_compile_report::compile_group(&parsed.root, &compiled_rules);
    return CompiledProgram {
        metas: parsed.metas,
        mistakes: crate::rule_compile_report::dedupe_mistakes(mistakes),
        rules: compiled_rules,
        root,
    };
}

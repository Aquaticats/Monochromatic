//! What:
//! The shapes of rules that can be applied to a line.
//! Why:
//! Applying a rule must not fail halfway,
//! so everything that can be wrong in one is settled before it takes one of these shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CompiledProgram = { metas: SourceMeta[]; mistakes: Mistake[]; rules: CompiledRule[]; root: CompiledGroup };
//! ```

/// Import the pattern matching.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// It leaves out look-around and backreferences on purpose,
/// and in exchange no pattern can make it run away:
/// the time grows evenly with the length of the text.
/// `Regex` is one compiled pattern.
/// Why:
/// Every pattern runs while a person waits after Enter,
/// so none may ever take long,
/// and a wrong one is reported even when no typed line would reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const pattern = new RegExp('^npm', 'u');
/// ```
use regex::Regex;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// The finished rules bring along every mistake found on the way,
/// for the person to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A file,
/// a line and a column.
/// Why:
/// With the start and the end of a rule it is known which mistakes are in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// A rule file's path and a number made from its text.
/// Why:
/// A mistake holds only the number of its file,
/// and this list has the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SourceMeta } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::SourceMeta;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// What the rule looks at is taken over as it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// The compiled rule program:
/// every rule,
/// the root group sequence,
/// and every mistake found.
/// Why:
/// Evaluation and explanation read this one structure without touching files again.
#[derive(Clone, Debug)]
pub struct CompiledProgram {
    /// The files the rules came from,
    /// in the order they were read.
    pub metas: Vec<SourceMeta>,
    /// Everything wrong in those files,
    /// each mistake once.
    pub mistakes: Vec<Mistake>,
    /// The rules of all files;
    /// one that is off keeps its position.
    pub rules: Vec<CompiledRule>,
    /// What to run:
    /// one sequence over all files.
    pub root: CompiledGroup,
    /// Every rule and named string with the place it takes up,
    /// also those that are off.
    pub parts: Vec<NamedPart>,
}

/// What:
/// A rule or a named string,
/// with the words to call it by and where it starts and ends.
/// Why:
/// A person finds a mistake by the name of what it is in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NamedPart {
    /// What to call it,
    /// such as `rule "claude-yolo"`.
    pub label: String,
    /// Where it starts.
    pub start: Place,
    /// Where the first character behind it is.
    pub end: Place,
}

/// What:
/// A compiled sequence or parallel group.
/// Why:
/// Groups nest freely and keep their order.
#[derive(Clone, Debug)]
pub struct CompiledGroup {
    /// Whether all members start from the same line,
    /// or each from the line the one before it left.
    pub parallel: bool,
    /// What to run,
    /// without the rules that are off.
    pub members: Vec<CompiledMember>,
}

/// What:
/// One compiled group member.
/// Why:
/// A disabled rule is left out of the runtime tree.
#[derive(Clone, Debug)]
pub enum CompiledMember {
    /// A rule,
    /// by its position in `CompiledProgram::rules`.
    Rule(
        /// Index of the enabled rule.
        usize,
    ),
    /// A group inside this one.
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
    /// Its name,
    /// which every warning starts with.
    pub name: String,
    /// When it acts;
    /// `None` means wherever its rewrite matches.
    pub when: Option<Condition>,
    /// Whether it looks at each command or at the whole line.
    pub on: On,
    /// What to tell the person,
    /// as finished text.
    pub warn: Option<String>,
    /// What to change in the text.
    pub rewrite: Option<CompiledRewrite>,
    /// Variables to set or take away.
    pub env: Vec<CompiledEnvOp>,
    /// Whether to wait for a second Enter.
    pub hold: bool,
    /// Whether to show a desktop notification as well.
    pub notify: bool,
    /// Whether it may run;
    /// a mistake in it,
    /// or in a rule or string it names,
    /// turns it off.
    pub enabled: bool,
    /// Its patterns as text,
    /// for `explain`.
    pub report_patterns: Vec<String>,
}

/// What:
/// A compiled condition tree.
/// Why:
/// Patterns are compiled once and rule references are indices into the rule list.
#[derive(Clone, Debug)]
pub enum Condition {
    /// True when the text matches the pattern.
    Pattern(
        /// The compiled pattern.
        Regex,
    ),
    /// True when the condition of another rule is,
    /// which is given by its position in `CompiledProgram::rules`.
    Rule(
        /// Where that rule is in the list.
        usize,
    ),
    /// True when the command would see the variable.
    Env {
        /// The variable.
        name: String,
        /// What its value has to match;
        /// `None` accepts any value.
        pattern: Option<Regex>,
    },
    /// True when everything in the list is.
    All(
        /// What has to be true.
        Vec<Condition>,
    ),
    /// True when something in the list is.
    Any(
        /// What can make it true.
        Vec<Condition>,
    ),
    /// True when what it holds is not.
    Not(
        /// What has to be false.
        /// `Box` keeps it elsewhere in memory,
        /// because a type cannot contain itself directly.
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
    /// The pattern for the text to replace.
    pub replace: Regex,
    /// The same pattern as text,
    /// for `explain`.
    pub replace_text: String,
    /// The text to put there,
    /// with `$1` and `${name}` still to be filled in for each match.
    pub with_template: String,
}

/// What:
/// One compiled environment operation.
/// Why:
/// Values are final strings by the time evaluation writes the line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompiledEnvOp {
    /// Gives the command a variable.
    Set {
        /// The variable to set.
        name: String,
        /// Its exact value;
        /// quotes are added when it is written into the line.
        value: String,
    },
    /// Takes a variable away from the command.
    Remove {
        /// The variable to take away.
        name: String,
    },
}

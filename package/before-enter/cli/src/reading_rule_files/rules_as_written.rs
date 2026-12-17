//! What:
//! What a rule file may hold,
//! as types that are filled in from the file.
//! Why:
//! The types are the whole description of the format:
//! which keys there are,
//! which of them may be left out,
//! and what each of them takes.
//! `serde` does the reading and words what does not fit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RuleFile = { strings?: Record<string, WrittenText>; rules?: (WrittenRule | Group)[] };
//! ```

/// What:
/// Import the promise of a type that it can be read.
/// `serde` is by far the most used library for turning data into types in Rust.
/// Its aim is that a type describes itself once and every format can fill it in.
/// `#[derive(Deserialize)]` above a type writes the reading code while the program is built.
/// Why:
/// Nothing here walks through a file by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as v from 'valibot';
/// ```
use serde::Deserialize;

/// What:
/// Import three shapes that rule files use.
/// `monochromatic-jsonc-edit` is the JSONC library of this repository.
/// `JsoncPairs` is an object as a list of its entries,
/// `JsoncTextOr` is a text or an object,
/// and `JsoncValue` keeps a part as it was written.
/// Why:
/// Two strings of the same name must both be seen,
/// most texts are written without any object,
/// and each rule is read by itself,
/// so a wrong one leaves the others alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncPairs<T> = [string, T][];
/// type JsoncTextOr<T> = string | T;
/// ```
use monochromatic_jsonc_edit::{
    JsoncPairs,
    JsoncTextOr,
    JsoncValue,
};

/// What:
/// Whether a text can be the name of a variable.
/// Why:
/// A name that no shell accepts is a mistake in the rule and not in the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isVariableName } from '../reading_shell_text/variable_assignments.ts';
/// ```
use crate::reading_shell_text::variable_assignments::is_variable_name;

/// What:
/// The rule or string that something was written in.
/// Why:
/// It is kept beside everything that was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Part } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Part;

/// What:
/// A whole rule file.
/// `deny_unknown_fields` refuses any other key,
/// `default` lets a key be left out,
/// and `expecting` is what the person reads when the file holds something else.
/// Why:
/// The strings and rules stay as they were written here,
/// because each of them is read by itself afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleFile = { strings?: Record<string, unknown>; rules?: unknown[] };
/// ```
#[derive(Debug, Default, Deserialize)]
#[serde(
    deny_unknown_fields,
    default,
    expecting = "an object with \"strings\" and \"rules\""
)]
pub struct RuleFile {
    /// Texts by name.
    pub strings: JsoncPairs<JsoncValue>,
    /// Rules and groups,
    /// in the order they apply.
    pub rules: Vec<JsoncValue>,
}

/// What:
/// A text as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// Parts of a pattern can be named once and used in every file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenText = string | { string: string } | { concat: WrittenText[] };
/// ```
pub type WrittenText = JsoncTextOr<TextByParts>;

/// What:
/// A text that is made from others.
/// `rename` gives the key under which each kind is written.
/// Why:
/// An object with one of these keys stands where a plain text could.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TextByParts = { string: string } | { concat: WrittenText[] };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub enum TextByParts {
    /// The text of a named string.
    #[serde(rename = "string")]
    Name(
        /// The name.
        String,
    ),
    /// Several texts,
    /// one directly behind the other.
    #[serde(rename = "concat")]
    Pieces(
        /// What to join.
        Vec<WrittenText>,
    ),
}

/// What:
/// A condition as it was written.
/// `try_from` reads the keys first and then checks them with the function below.
/// Why:
/// A condition is a pattern or an object with one key that says its kind,
/// and only `env` allows a second one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenCondition = WrittenText | { rule: string } | { env: string; matches?: WrittenText }
///   | { all: WrittenCondition[] } | { any: WrittenCondition[] } | { not: WrittenCondition };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "JsoncTextOr<ConditionKeys>")]
pub enum WrittenCondition {
    /// True when the text matches.
    Pattern(
        /// The pattern.
        WrittenText,
    ),
    /// True when the condition of another rule is.
    Rule(
        /// The name of that rule.
        String,
    ),
    /// True when the command would see the variable.
    Env {
        /// The variable.
        name: String,
        /// What its value has to match.
        matches: Option<WrittenText>,
    },
    /// True when everything in the list is.
    All(
        /// What has to be true.
        Vec<WrittenCondition>,
    ),
    /// True when something in the list is.
    Any(
        /// What can make it true.
        Vec<WrittenCondition>,
    ),
    /// True when what it holds is not.
    Not(
        /// What has to be false.
        /// `Box` keeps it elsewhere in memory,
        /// because a type cannot contain itself directly.
        Box<WrittenCondition>,
    ),
}

/// What:
/// Every key that the object form of a condition may have.
/// Why:
/// Reading them all first gives an unknown key a message with its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConditionKeys = { string?: string; concat?: WrittenText[]; rule?: string; env?: string; matches?: WrittenText /* ... */ };
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConditionKeys {
    /// A pattern by name.
    string: Option<String>,
    /// A pattern joined from pieces.
    concat: Option<Vec<WrittenText>>,
    /// Another rule.
    rule: Option<String>,
    /// A variable.
    env: Option<String>,
    /// A pattern for its value.
    matches: Option<WrittenText>,
    /// Conditions that all have to be true.
    all: Option<Vec<WrittenCondition>>,
    /// Conditions of which one has to be true.
    any: Option<Vec<WrittenCondition>>,
    /// A condition that has to be false.
    not: Option<WrittenCondition>,
}

/// What:
/// Makes a condition out of its keys,
/// or says which keys do not go together.
/// `TryFrom` is the trait for a conversion that can fail.
/// Why:
/// Two kinds in one object could mean `all` or `any`,
/// and a guess would be wrong half of the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function conditionFrom(written: string | ConditionKeys): WrittenCondition
/// ```
impl TryFrom<JsoncTextOr<ConditionKeys>> for WrittenCondition {
    /// What is wrong,
    /// in words for the person who wrote the rule.
    type Error = String;

    /// Counts the kinds that were written and takes the only one.
    fn try_from(written: JsoncTextOr<ConditionKeys>) -> Result<WrittenCondition, String> {
        let keys: ConditionKeys = match written {
            JsoncTextOr::Text(pattern) => {
                return Ok(WrittenCondition::Pattern(JsoncTextOr::Text(pattern)));
            }
            JsoncTextOr::Object(object) => object,
        };
        if keys.matches.is_some() && keys.env.is_none() {
            return Err(String::from("\"matches\" needs \"env\" beside it"));
        }
        let mut kinds: Vec<WrittenCondition> = Vec::new();
        if let Some(name) = keys.string {
            let text: WrittenText = JsoncTextOr::Object(TextByParts::Name(name));
            kinds.push(WrittenCondition::Pattern(text));
        }
        if let Some(pieces) = keys.concat {
            let text: WrittenText = JsoncTextOr::Object(TextByParts::Pieces(pieces));
            kinds.push(WrittenCondition::Pattern(text));
        }
        if let Some(name) = keys.rule {
            kinds.push(WrittenCondition::Rule(name));
        }
        if let Some(name) = keys.env {
            if !is_variable_name(&name) {
                return Err(format!("\"{name}\" is not a variable name"));
            }
            kinds.push(WrittenCondition::Env {
                name,
                matches: keys.matches,
            });
        }
        if let Some(conditions) = keys.all {
            kinds.push(WrittenCondition::All(conditions));
        }
        if let Some(conditions) = keys.any {
            kinds.push(WrittenCondition::Any(conditions));
        }
        if let Some(condition) = keys.not {
            kinds.push(WrittenCondition::Not(Box::new(condition)));
        }
        // What:
        // `pop` takes the last entry out of the list or gives `None`.
        // Why:
        // With exactly one kind there is nothing left afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kinds.length === 1) return kinds[0];
        // ```
        let last: Option<WrittenCondition> = kinds.pop();
        if let Some(only) = last
            && kinds.is_empty()
        {
            return Ok(only);
        }
        return Err(String::from(
            "condition needs exactly one of \"string\", \"concat\", \"rule\", \"env\", \"all\", \"any\" or \"not\"",
        ));
    }
}

/// What:
/// Whether a rule looks at each command by itself or at the whole line.
/// `#[default]` marks the one that counts when nothing is written.
/// Why:
/// Most rules are about one command,
/// wherever it stands in the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type On = 'command' | 'line';
/// ```
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum On {
    /// Each command by itself.
    #[default]
    Command,
    /// The whole line.
    Line,
}

/// What:
/// A `rewrite` as it was written.
/// Why:
/// Both parts are needed:
/// replacing with nothing is written as an empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenRewrite = { replace: WrittenText; with: WrittenText };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(
    deny_unknown_fields,
    expecting = "an object with \"replace\" and \"with\""
)]
pub struct WrittenRewrite {
    /// The pattern for the text to replace.
    pub replace: WrittenText,
    /// The text to put there.
    pub with: WrittenText,
}

/// What:
/// A rule as it was written.
/// Why:
/// The names in it are looked up only after all files are read,
/// so a rule can use what a later file defines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenRule = { name: string; when?: WrittenCondition; on?: On; warn?: WrittenText; hold?: boolean /* ... */ };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, expecting = "a rule, which is an object")]
pub struct WrittenRule {
    /// Its name.
    pub name: String,
    /// When it acts.
    pub when: Option<WrittenCondition>,
    /// What it looks at.
    #[serde(default)]
    pub on: On,
    /// What to tell the person.
    pub warn: Option<WrittenText>,
    /// What to change in the text.
    pub rewrite: Option<WrittenRewrite>,
    /// Whether to ask before the line runs.
    #[serde(default)]
    pub hold: bool,
    /// Whether to show a desktop notification as well.
    #[serde(default)]
    pub notify: bool,
    /// Variables to set,
    /// or to take away where the value is `null`.
    #[serde(default)]
    pub env: JsoncPairs<Option<WrittenText>>,
}

/// What:
/// Says which keys of a rule do not go together.
/// Why:
/// Each key can be right by itself and the rule still make no sense.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatDoesNotGoTogether(rule: WrittenRule): string[]
/// ```
pub fn what_does_not_go_together(rule: &WrittenRule) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    // A rewrite says by its own pattern where it acts;
    // anything else would act on every command.
    if rule.when.is_none() && rule.rewrite.is_none() {
        problems.push(String::from("needs \"when\" unless it has a \"rewrite\""));
    }
    // A line can hold several commands,
    // and nobody says which of them the variable is for.
    if rule.on == On::Line && !rule.env.pairs.is_empty() {
        problems.push(String::from("\"env\" cannot be used with \"on\": \"line\""));
    }
    for (name, _) in &rule.env.pairs {
        if !is_variable_name(name) {
            problems.push(format!("env: \"{name}\" is not a variable name"));
        }
    }
    return problems;
}

/// What:
/// A rule and where it stands.
/// Why:
/// A wrong rule keeps its place in the list,
/// because groups refer to rules by position,
/// and its name,
/// because other rules may ask for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleInFile = { part: Part; name?: string; written?: WrittenRule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleInFile {
    /// What to call it and which file it is in.
    pub part: Part,
    /// Its name,
    /// also when something else in the rule is wrong.
    pub name: Option<String>,
    /// The rule,
    /// or `None` when something in it is wrong.
    pub written: Option<WrittenRule>,
}

/// What:
/// A named string and where it stands.
/// Why:
/// A wrong string keeps its name,
/// so a rule that uses it goes off without a second and misleading mistake about a missing name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StringInFile = { part: Part; name: string; text?: WrittenText };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StringInFile {
    /// What to call it and which file it is in.
    pub part: Part,
    /// The name by which rules and other strings use it.
    pub name: String,
    /// The text it stands for,
    /// or `None` when it has no usable one.
    pub text: Option<WrittenText>,
}

/// What:
/// One entry of a group:
/// a rule or another group.
/// Why:
/// Rules and groups stand in one list,
/// so they run in the order they were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GroupMember = { rule: number } | { group: Group };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GroupMember {
    /// A rule,
    /// by its position among the rules of all files.
    Rule(
        /// Where that rule is in the list.
        usize,
    ),
    /// A group inside this one.
    Group(
        /// The inner group.
        Group,
    ),
}

/// What:
/// A `sequence` or `parallel`.
/// Why:
/// A sequence lets each rule see what the one before it left;
/// the rules of a parallel group all start from the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Group = { parallel: boolean; members: GroupMember[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Group {
    /// True for `parallel` and false for `sequence`.
    pub parallel: bool,
    /// Its rules and groups,
    /// in the order they were written.
    pub members: Vec<GroupMember>,
}

/// What:
/// The keys of a group.
/// Why:
/// An object with one of them is a group,
/// and every other object is a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GroupKeys = { sequence?: unknown[]; parallel?: unknown[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupKeys {
    /// Rules that run one after the other.
    pub sequence: Option<Vec<JsoncValue>>,
    /// Rules that all start from the same line.
    pub parallel: Option<Vec<JsoncValue>>,
}

//! What:
//! The rule-file shapes before names are resolved:
//! string forms,
//! conditions,
//! rules and groups.
//! Why:
//! Parsing records every mistake with a file and line and keeps the valid parts usable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type StringForm = string | { string: string } | { concat: StringForm[] };
//! type Condition = StringForm | { rule: string } | { env: string; matches?: StringForm } | ...
//! ```

/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::Place;

/// What:
/// A string written literally,
/// named from `strings`,
/// or joined from pieces.
/// Why:
/// Patterns,
/// warnings,
/// replacement templates and environment values all share this one form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormAst {
    /// The `Literal` variant.
    Literal {
        /// What the `text` field holds.
        text: String,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Name` variant.
    Name {
        /// What the `name` field holds.
        name: String,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Concat` variant.
    Concat {
        /// What the `pieces` field holds.
        pieces: Vec<FormAst>,
        /// What the `place` field holds.
        place: Place,
    },
}

/// Methods for this type.
impl FormAst {
    /// What:
    /// The place this form starts,
    /// used for mistakes about its resolved text.
    /// Why:
    /// A joined pattern is reported where the form was written.
    pub fn place(&self) -> &Place {
        return match self {
            FormAst::Literal {
                place,
                ..
            }
            | FormAst::Name {
                place,
                ..
            }
            | FormAst::Concat {
                place,
                ..
            } => place,
        };
    }
}

/// What:
/// A condition as written:
/// a pattern,
/// a named rule,
/// an environment check or a combinator.
/// Why:
/// Conditions nest freely and are resolved against the global string and rule tables.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConditionAst {
    /// The `Pattern` variant.
    Pattern {
        /// What the `form` field holds.
        form: FormAst,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Rule` variant.
    Rule {
        /// What the `name` field holds.
        name: String,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Env` variant.
    Env {
        /// What the `name` field holds.
        name: String,
        /// What the `matches` field holds.
        matches: Option<FormAst>,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `All` variant.
    All {
        /// What the `items` field holds.
        items: Vec<ConditionAst>,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Any` variant.
    Any {
        /// What the `items` field holds.
        items: Vec<ConditionAst>,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Not` variant.
    Not {
        /// What the `inner` field holds.
        inner: Box<ConditionAst>,
        /// What the `place` field holds.
        place: Place,
    },
}

/// What:
/// A rewrite's two string forms.
/// Why:
/// `replace` is a pattern and `with` is a template with captures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewriteAst {
    /// What the `replace` field holds.
    pub replace: FormAst,
    /// What the `with` field holds.
    pub with: FormAst,
    /// What the `place` field holds.
    pub place: Place,
}

/// What:
/// One environment change from a rule's `env` object.
/// Why:
/// A string value sets a variable;
/// `null` removes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnvOpAst {
    /// The `Set` variant.
    Set {
        /// What the `name` field holds.
        name: String,
        /// What the `value` field holds.
        value: FormAst,
        /// What the `place` field holds.
        place: Place,
    },
    /// The `Remove` variant.
    Remove {
        /// What the `name` field holds.
        name: String,
        /// What the `place` field holds.
        place: Place,
    },
}

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// The default is one command at a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum On {
    /// The `Command` variant.
    Command,
    /// The `Line` variant.
    Line,
}

/// What:
/// One rule as read,
/// with its parse-time mistakes and disabled flag.
/// Why:
/// Every object entry becomes a rule index so groups can refer to disabled rules without breaking order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleAst {
    /// What the `index` field holds.
    pub index: usize,
    /// What the `place` field holds.
    pub place: Place,
    /// What the `name` field holds.
    pub name: Option<(String, Place)>,
    /// What the `when` field holds.
    pub when: Option<ConditionAst>,
    /// What the `on` field holds.
    pub on: On,
    /// What the `warn` field holds.
    pub warn: Option<FormAst>,
    /// What the `rewrite` field holds.
    pub rewrite: Option<RewriteAst>,
    /// What the `hold` field holds.
    pub hold: bool,
    /// What the `notify` field holds.
    pub notify: bool,
    /// What the `env` field holds.
    pub env: Vec<EnvOpAst>,
    /// What the `disabled` field holds.
    pub disabled: bool,
    /// What the `mistakes` field holds.
    pub mistakes: Vec<Mistake>,
}

/// What:
/// One string definition from a `strings` section.
/// Why:
/// Names are global across files,
/// and the first definition read keeps its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StringDefAst {
    /// What the `name` field holds.
    pub name: String,
    /// What the `name_place` field holds.
    pub name_place: Place,
    /// What the `form` field holds.
    pub form: FormAst,
    /// What the `place` field holds.
    pub place: Place,
    /// What the `disabled` field holds.
    pub disabled: bool,
}

/// What:
/// One member of a group:
/// a rule index or a nested group.
/// Why:
/// Groups nest freely and keep their source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GroupMemberAst {
    /// The `Rule` variant.
    Rule(
        /// Index of the rule in the rule list.
        usize,
    ),
    /// The `Group` variant.
    Group(
        /// The nested group.
        GroupAst,
    ),
}

/// What:
/// A sequence or parallel group.
/// Why:
/// A sequence lets each rule see the previous result;
/// a parallel group merges changes from one base line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupAst {
    /// What the `parallel` field holds.
    pub parallel: bool,
    /// What the `members` field holds.
    pub members: Vec<GroupMemberAst>,
    /// What the `place` field holds.
    pub place: Place,
}

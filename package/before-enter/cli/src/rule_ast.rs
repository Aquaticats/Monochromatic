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

use crate::rule_source::Mistake;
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
    Literal {
        text: String,
        place: Place,
    },
    Name {
        name: String,
        place: Place,
    },
    Concat {
        pieces: Vec<FormAst>,
        place: Place,
    },
}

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
    Pattern {
        form: FormAst,
        place: Place,
    },
    Rule {
        name: String,
        place: Place,
    },
    Env {
        name: String,
        matches: Option<FormAst>,
        place: Place,
    },
    All {
        items: Vec<ConditionAst>,
        place: Place,
    },
    Any {
        items: Vec<ConditionAst>,
        place: Place,
    },
    Not {
        inner: Box<ConditionAst>,
        place: Place,
    },
}

/// What:
/// A rewrite's two string forms.
/// Why:
/// `replace` is a pattern and `with` is a template with captures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewriteAst {
    pub replace: FormAst,
    pub with: FormAst,
    pub place: Place,
}

/// What:
/// One environment change from a rule's `env` object.
/// Why:
/// A string value sets a variable;
/// `null` removes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnvOpAst {
    Set {
        name: String,
        value: FormAst,
        place: Place,
    },
    Remove {
        name: String,
        place: Place,
    },
}

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// The default is one command at a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum On {
    Command,
    Line,
}

/// What:
/// One rule as read,
/// with its parse-time mistakes and disabled flag.
/// Why:
/// Every object entry becomes a rule index so groups can refer to disabled rules without breaking order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleAst {
    pub index: usize,
    pub place: Place,
    pub name: Option<(String, Place)>,
    pub when: Option<ConditionAst>,
    pub on: On,
    pub warn: Option<FormAst>,
    pub rewrite: Option<RewriteAst>,
    pub hold: bool,
    pub notify: bool,
    pub env: Vec<EnvOpAst>,
    pub disabled: bool,
    pub mistakes: Vec<Mistake>,
}

/// What:
/// One string definition from a `strings` section.
/// Why:
/// Names are global across files,
/// and the first definition read keeps its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StringDefAst {
    pub name: String,
    pub name_place: Place,
    pub form: FormAst,
    pub place: Place,
    pub disabled: bool,
}

/// What:
/// One member of a group:
/// a rule index or a nested group.
/// Why:
/// Groups nest freely and keep their source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GroupMemberAst {
    Rule(usize),
    Group(GroupAst),
}

/// What:
/// A sequence or parallel group.
/// Why:
/// A sequence lets each rule see the previous result;
/// a parallel group merges changes from one base line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupAst {
    pub parallel: bool,
    pub members: Vec<GroupMemberAst>,
    pub place: Place,
}

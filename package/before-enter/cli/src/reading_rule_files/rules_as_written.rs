//! What:
//! The shapes a rule file is made of:
//! strings,
//! conditions,
//! rewrites,
//! variables,
//! rules and groups.
//! Why:
//! A name may be used before the place that gives it,
//! even in another file,
//! so reading keeps names as names and leaves looking them up for later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FormAst = { text: string } | { string: string } | { concat: FormAst[] };
//! type RuleAst = { name?: string; when?: ConditionAst; warn?: FormAst; rewrite?: RewriteAst; hold: boolean };
//! ```

/// What:
/// A file,
/// a line and a column.
/// Why:
/// Names are looked up after everything is read,
/// so each piece has to remember where it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// A rule carries its own mistakes,
/// so a bad field turns off that rule and no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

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
    /// Plain text.
    Literal {
        /// The text itself.
        text: String,
        /// Where the text was written.
        place: Place,
    },
    /// `{ "string": name }`,
    /// which stands for the text of a named string.
    Name {
        /// The name to look up.
        name: String,
        /// Where the name was used,
        /// for when nothing has it.
        place: Place,
    },
    /// `{ "concat": [...] }`,
    /// which joins its pieces with nothing between them.
    Concat {
        /// The pieces,
        /// first to last.
        pieces: Vec<FormAst>,
        /// Where the list was written.
        place: Place,
    },
}

/// What can be asked of a string without knowing which way it was written.
impl FormAst {
    /// What:
    /// The place this form starts,
    /// used for mistakes about its resolved text.
    /// Why:
    /// A joined pattern is reported where the form was written.
    pub fn place(&self) -> &Place {
        // What:
        // `|` joins the forms into one case,
        // and `..` stands for the fields that are not needed.
        // Why:
        // Every form has a place,
        // but Rust wants to see that for each of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return form.place;
        // ```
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
    /// True when the text matches a pattern.
    Pattern {
        /// The pattern,
        /// which may use named strings.
        form: FormAst,
        /// Where the pattern was written.
        place: Place,
    },
    /// `{ "rule": name }`,
    /// true when the condition of that rule is.
    Rule {
        /// The rule to ask.
        name: String,
        /// Where the rule was named,
        /// for when there is none of that name.
        place: Place,
    },
    /// `{ "env": name }`,
    /// true when the command would see that variable.
    Env {
        /// The variable.
        name: String,
        /// A pattern for its value;
        /// `None` accepts any value.
        matches: Option<FormAst>,
        /// Where the condition was written.
        place: Place,
    },
    /// True when everything in the list is.
    All {
        /// What has to be true.
        items: Vec<ConditionAst>,
        /// Where the list was written.
        place: Place,
    },
    /// True when something in the list is.
    Any {
        /// What can make it true.
        items: Vec<ConditionAst>,
        /// Where the list was written.
        place: Place,
    },
    /// True when what it holds is not.
    Not {
        /// What has to be false.
        /// `Box` keeps it elsewhere in memory,
        /// because a type cannot contain itself directly.
        inner: Box<ConditionAst>,
        /// Where the condition was written.
        place: Place,
    },
}

/// What:
/// The pattern and the text of a rewrite.
/// Why:
/// `replace` is a pattern and `with` is a template with captures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewriteAst {
    /// The pattern for the text to replace.
    pub replace: FormAst,
    /// The text to put there,
    /// which may name groups of the pattern as `$1` or `${name}`.
    pub with: FormAst,
    /// Where the rewrite was written.
    pub place: Place,
}

/// What:
/// One environment change from a rule's `env` object.
/// Why:
/// A string value sets a variable;
/// `null` removes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnvOpAst {
    /// Gives the command a variable.
    Set {
        /// The variable to set.
        name: String,
        /// Its new value,
        /// which may use named strings.
        value: FormAst,
        /// Where the variable was written.
        place: Place,
    },
    /// Takes a variable away from the command,
    /// which is written as `null`.
    Remove {
        /// The variable to take away.
        name: String,
        /// Where the variable was written.
        place: Place,
    },
}

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// The default is one command at a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum On {
    /// The rule looks at each command by itself.
    Command,
    /// The rule looks at the whole line at once.
    Line,
}

/// What:
/// One rule as read,
/// with its parse-time mistakes and disabled flag.
/// Why:
/// Every object entry becomes a rule index so groups can refer to disabled rules without breaking order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleAst {
    /// Its position among the rules of all files,
    /// by which groups refer to it.
    pub index: usize,
    /// Where the rule starts.
    pub place: Place,
    /// Its name and where that was written;
    /// a rule without one is off.
    pub name: Option<(String, Place)>,
    /// When it acts;
    /// a rule with a rewrite may leave this out and act wherever its pattern matches.
    pub when: Option<ConditionAst>,
    /// Whether it looks at each command or at the whole line.
    pub on: On,
    /// What to tell the person.
    pub warn: Option<FormAst>,
    /// What to change in the text.
    pub rewrite: Option<RewriteAst>,
    /// Whether to wait for a second Enter.
    pub hold: bool,
    /// Whether to show a desktop notification as well.
    pub notify: bool,
    /// Variables to set or take away.
    pub env: Vec<EnvOpAst>,
    /// Whether something wrong in the rule turned it off.
    pub disabled: bool,
    /// Everything wrong in the rule.
    pub mistakes: Vec<Mistake>,
}

/// What:
/// One string definition from a `strings` section.
/// Why:
/// Names are global across files,
/// and the first definition read keeps its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StringDefAst {
    /// The name by which rules and other strings use it.
    pub name: String,
    /// Where the name was written,
    /// for when it is taken.
    pub name_place: Place,
    /// The text it stands for.
    pub form: FormAst,
    /// Where that text was written.
    pub place: Place,
    /// Whether it has no usable text,
    /// which turns off every rule that uses it.
    pub disabled: bool,
}

/// What:
/// One member of a group:
/// a rule index or a nested group.
/// Why:
/// Groups nest freely and keep their source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GroupMemberAst {
    /// A rule,
    /// by its position among the rules of all files.
    Rule(
        /// Index of the rule in the rule list.
        usize,
    ),
    /// A group inside this one.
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
    /// True for `parallel` and false for `sequence`.
    pub parallel: bool,
    /// Its rules and groups,
    /// in the order they were written.
    pub members: Vec<GroupMemberAst>,
    /// Where the group was written.
    pub place: Place,
}

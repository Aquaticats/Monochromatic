//! What:
//! The shapes that pass between a rule,
//! a group and whoever asked.
//! Why:
//! Rules and groups give back the same shape,
//! so a group can hold another group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Outcome = { line: string; hold: boolean; warnings: Warning[]; reports: RuleReport[]; changedBy: RuleBehindAChange[] };
//! type EvalResult = { line: string; hold: boolean; warnings: Warning[]; reports: RuleReport[] };
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// The grammar and the quoting both depend on it,
/// so it is kept for the whole check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Where one command stands in a line.
/// Why:
/// Variables are written in front of the command,
/// whose place is no longer in its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandOccurrence } from '../reading_shell_text/commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::CommandOccurrence;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// `explain` says whether a rule looked at commands or at the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// A change that writes variables keeps the list of them,
/// because two such changes can be made into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

/// What:
/// The variables one command would see.
/// Why:
/// Commands in one line can have different variables in front,
/// so each text keeps its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandEnvironment } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::CommandEnvironment;

/// What:
/// One message to print or send as a system notification.
/// Why:
/// A rule with `notify` asks for the same warning to appear even when a full-screen program hides the print.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Warning {
    /// The line to print,
    /// or `None` when the rule only wants a notification.
    pub text: Option<String>,
    /// The title and the text of the notification,
    /// when the rule wants one.
    pub notify: Option<(String, String)>,
}

/// What:
/// What one matched rule did,
/// for `explain`.
/// Why:
/// Explain prints which rules matched,
/// their joined patterns and each action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleReport {
    /// Which rule this is about,
    /// by the name in its file.
    pub name: String,
    /// Whether it looked at each command or at the whole line.
    pub on: On,
    /// Its patterns with all named strings joined in,
    /// so a wrong join can be seen.
    pub patterns: Vec<String>,
    /// What it did,
    /// in words,
    /// one entry for each action.
    pub actions: Vec<String>,
    /// The whole line after its turn.
    pub line_after: String,
    /// Whether it asked for a second Enter.
    pub held: bool,
}

/// What:
/// A rule that changed a line,
/// with what the person may have to be told about it.
/// Why:
/// Which line runs is known only after the person was asked,
/// so the rule's text for that moment travels with the change it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleBehindAChange = { name: string; hasWarning: boolean; afterwards?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleBehindAChange {
    /// Its name,
    /// by which a question or a clash tells it from others.
    pub name: String,
    /// Whether it has a `warn`,
    /// which names the rule already.
    pub has_warning: bool,
    /// The whole message for when the question is gone and the changed line runs,
    /// or `None` when the rule has none.
    pub afterwards: Option<String>,
}

/// What:
/// One line that a person can choose to run.
/// Why:
/// Rules that clash each lead to a line of their own,
/// and the person should see which rule stands behind which.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Offer {
    /// The whole line as the rules have made it.
    pub line: String,
    /// The rules that changed it,
    /// in the order they did.
    pub rules: Vec<RuleBehindAChange>,
}

/// What:
/// What all rules together make of a line.
/// Why:
/// The caller prints and asks;
/// this only says what there is to print and to ask about.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvalResult {
    /// Every line the rules lead to that is not the typed one,
    /// in the order they were found.
    /// There is more than one only when parallel rules clash.
    pub offers: Vec<Offer>,
    /// The line to run,
    /// with every change in it.
    pub line: String,
    /// Whether any rule asked for a second Enter.
    pub hold: bool,
    /// What to tell the person,
    /// in the order the rules ran.
    pub warnings: Vec<Warning>,
    /// One entry for each rule that matched,
    /// which only `explain` prints.
    pub reports: Vec<RuleReport>,
}

/// What:
/// The shell and editable range for one evaluation.
/// Why:
/// An unfinished bash or zsh line can only change its new line.
#[derive(Clone, Copy)]
pub(crate) struct EvalContext {
    /// The shell the line runs in.
    pub(crate) shell: Shell,
    /// Where the newest line of an unfinished command starts;
    /// the shell already took what comes before it,
    /// so only text from here on may change.
    /// `None` means all of it may.
    pub(crate) edit_floor: Option<usize>,
}

/// What:
/// One text range replacement.
/// Why:
/// Rewrites and environment prefixes are collected before the line is rebuilt once.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TextEdit {
    /// The first byte to replace,
    /// counted from the start of the whole line.
    pub(crate) start: usize,
    /// The byte after the last one to replace;
    /// the same as `start` when text is only put in.
    pub(crate) end: usize,
    /// The text that goes there.
    pub(crate) replacement: String,
    /// What made the change.
    pub(crate) origin: ChangeOrigin,
}

/// What:
/// What made a change.
/// Why:
/// Two changes at the same place can be a clash or fit together,
/// and the text alone does not show which.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ChangeOrigin {
    /// The pattern of one rule matched exactly the replaced text.
    Rewrite,
    /// These variables are written in front of a command.
    /// Two rules that write some in front of the same command get one text made from both lists.
    Variables(
        /// What is set and what is taken away,
        /// in the order it is written.
        Vec<CompiledEnvOp>,
    ),
    /// Several rules worked on the line one after another.
    /// The change reaches from the first difference to the last one,
    /// and which text between them they looked at is not known.
    SeveralRules,
}

/// What:
/// A line together with the texts in it that rules look at.
/// Why:
/// Taking a line apart costs more than most rules do,
/// so it is done once for all rules that see the same line.
#[derive(Clone)]
pub(crate) struct LineToCheck {
    /// The whole line.
    pub(crate) text: String,
    /// The commands a rule may look at.
    pub(crate) commands: Vec<Unit>,
    /// The line as the one text for rules about whole lines.
    /// The list is empty when a command in it has `BEFORE_ENTER=off` in front.
    pub(crate) whole: Vec<Unit>,
}

/// What:
/// One text unit a rule looks at:
/// a command or the whole line.
/// Why:
/// Every unit has its own text and environment view.
#[derive(Clone)]
pub(crate) struct Unit {
    /// Where this text starts in the whole line,
    /// so a match in it can be found there.
    pub(crate) start: usize,
    /// What the patterns of the rule are tested on.
    pub(crate) text: String,
    /// The variables the command would see,
    /// for conditions on `env`.
    pub(crate) env: CommandEnvironment,
    /// Where the command stands,
    /// for writing variables in front of it;
    /// `None` when the text is the whole line.
    pub(crate) occurrence: Option<CommandOccurrence>,
}

/// What:
/// The working result of a group or a rule.
/// Why:
/// Parallel merging uses the final line and the rules that changed text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Outcome {
    /// The line as it is after this rule or group.
    pub(crate) line: String,
    /// Whether something in here asked for a second Enter.
    pub(crate) hold: bool,
    /// What to tell the person,
    /// in the order it came up.
    pub(crate) warnings: Vec<Warning>,
    /// What each rule in here did,
    /// for `explain`.
    pub(crate) reports: Vec<RuleReport>,
    /// The rules that changed text,
    /// so a clash can name both sides.
    pub(crate) changed_by: Vec<RuleBehindAChange>,
    /// What was changed,
    /// counted in the line as it was before.
    pub(crate) edits: Vec<TextEdit>,
}

/// The one way to make an `Outcome`,
/// so no field is forgotten.
impl Outcome {
    /// What:
    /// The outcome of doing nothing:
    /// the line as it was,
    /// no hold,
    /// and nothing to tell.
    /// Why:
    /// Every rule and group starts from it and then adds what it did.
    pub(crate) fn empty(line: &str) -> Outcome {
        return Outcome {
            line: line.to_string(),
            hold: false,
            warnings: Vec::new(),
            reports: Vec::new(),
            changed_by: Vec::new(),
            edits: Vec::new(),
        };
    }
}

/// What:
/// What one member of a parallel group changed.
/// Why:
/// Two members that want the same text to be different things are the clash that holds the line.
#[derive(Clone, Debug)]
pub(crate) struct MemberChange {
    /// What the member changed in the line that all members started from.
    pub(crate) edits: Vec<TextEdit>,
    /// The rules behind the change,
    /// which a warning about a clash names.
    pub(crate) authors: Vec<RuleBehindAChange>,
    /// The place of the member in its group.
    /// A member that is a group itself can lead to several changes,
    /// and only one of them can be made at a time.
    pub(crate) member: usize,
    /// Whether the member asks before the line runs.
    pub(crate) holds: bool,
}

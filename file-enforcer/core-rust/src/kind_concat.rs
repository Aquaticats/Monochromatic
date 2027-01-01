//! What:
//!  The `concat` rule kind:
//! one output file whose content is its parts joined end to end.
//! Why:
//!  `CLAUDE.md` (a preamble file then `AGENTS.md`) and the root `LICENSE` (one copied file) are the same rule with
//!  different parts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function concatRule(output: string, parts: ValueExpr[], mode?: number): Rule
//! ```

/// Imports `parse_mode` from `crate::config_decode`.
use crate::config_decode::parse_mode;
/// Imports `ValueExpr` from `crate::config_parts`.
use crate::config_parts::ValueExpr;
/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `Change`,
/// `Rule`,
/// `RulePlan` from `crate::rule`.
use crate::rule::{
    Change,
    Rule,
    RulePlan,
};
/// Imports `Vars`,
/// `evaluate_text` from `crate::value_eval`.
use crate::value_eval::{
    Vars,
    evaluate_text,
};
/// Imports `View` from `crate::view`.
use crate::view::View;

/// What:
///  A planned `concat` rule.
/// Why:
///  Holds the decoded fields;
/// planning evaluates the parts through the view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcatRule implements Rule { id: string; output: string; parts: ValueExpr[]; mode?: number }
/// ```
pub struct ConcatRule {
    /// Rule id.
    pub id: String,
    /// Output path.
    pub output: String,
    /// Parts in order.
    pub parts: Vec<ValueExpr>,
    /// Permission bits,
    /// when the rule owns them.
    pub mode: Option<u32>,
}

/// What:
///   The constructor of the `concat` rule.
/// Why:
///   The registry builds the rule from a decoded config entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new ConcatRule(id, output, parts, mode)
/// ```
impl ConcatRule {
    /// What:
    ///  Build from decoded fields,
    /// converting the mode text.
    /// Why:
    ///  The registry calls this with the decoded config entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ConcatRule(id, output, parts, mode)
    /// ```
    pub fn new(
        id: &str,
        output: &str,
        parts: &[ValueExpr],
        mode: &Option<String>,
    ) -> ConcatRule {
        let parsed_mode = mode.as_deref().map(parse_mode);
        return ConcatRule {
            id: id.to_string(),
            output: output.to_string(),
            parts: parts.to_vec(),
            mode: parsed_mode,
        };
    }
}

/// What:
///   How the `concat` kind plugs into the engine:
/// its id,
/// its kind name and its plan.
/// Why:
///   The plan evaluates each part,
/// joins the text,
/// and plans one write of the output file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcatRule implements Rule { id(); kind(); plan(view) }
/// ```
impl Rule for ConcatRule {
    /// The rule id.
    fn id(&self) -> &str {
        return &self.id;
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "concat";
    }

    /// Writes the whole output file from its parts.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// What:
    ///  Evaluate each part to text and write the joined bytes.
    /// Why:
    ///  A missing input file fails the run with the file named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(view: View): RulePlan
    /// ```
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let vars = Vars::new();
        let mut joined = String::new();
        for part in &self.parts {
            joined.push_str(&evaluate_text(view, part, &vars)?);
        }
        let change = Change::Write {
            path: self.output.clone(),
            content: joined.into_bytes(),
            mode: self.mode,
        };
        // What: `self.output.clone()` copies the configured output path into a fresh owned `String`.
        // Why: the plan owns its list of output paths past this call, while the rule only lends its field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outputs = [self.output];
        // ```
        let outputs = vec![self.output.clone()];
        return Ok(RulePlan {
            changes: vec![change],
            outputs,
            warnings: Vec::new(),
            errors: Vec::new(),
        });
    }
}

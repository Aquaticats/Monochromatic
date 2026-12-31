//! What:
//!  The pure scenario verdict that turns invariant violations into pass or fail.
//! Why:
//!  Ordinary scenarios pass only with no violations,
//!  while positive controls pass only when the checker finds exactly the planted set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { judge } from './scenario-model-fixture-the-scenario-types.ts';
//! ```

/// Import the order in which JavaScript sorts strings.
use monochromatic_javascript_text::javascript_order;

/// Import the serde derive macros used to replay captured judge cases.
/// What:
///     `Deserialize` builds the captured definition and expected verdict records,
///     and `Serialize` keeps the result shape comparable with the fixture.
/// Why:
///     The pure verdict is part of the committed TypeScript oracle JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse produces plain objects for definitions and verdicts.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import the typed violation record used by verdict responses.
/// What:
///     `Violation` is the shared three-field record returned by the checker.
/// Why:
///     The positive-control failure prepends one `positive-control` violation to the checker output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Violation } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::Violation;

/// What:
///  The part of a scenario definition that decides control verdicts.
/// Why:
///  Ordinary scenarios leave `expected_violations` absent;
///  positive controls list the invariant names they must violate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VerdictDefinition = { expectedViolations?: readonly string[] };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerdictDefinition {
    /// What:
    ///  Invariant names a positive-control scenario must violate.
    /// Why:
    ///  `None` means ordinary pass/fail behavior,
    ///  while `Some([])` requires the empty planted set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expectedViolations?: readonly string[];
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_violations: Option<Vec<String>>,
}

/// What:
///  The scenario verdict,
///  reported violations and optional detail.
/// Why:
///  Callers read the pass flag,
///  the violations shown in the report,
///  and the planted-control detail sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Verdict = Readonly<{
///   passed: boolean;
///   violations: readonly Violation[];
///   detail?: string;
/// }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Verdict {
    /// What:
    ///  Whether the scenario passed its invariant contract.
    /// Why:
    ///  The runner maps true to pass and false to fail.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// passed: boolean;
    /// ```
    pub passed: bool,
    /// What:
    ///  Violations the report shows for the scenario.
    /// Why:
    ///  A passed positive control clears the planted violations while ordinary failures keep them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// violations: readonly Violation[];
    /// ```
    pub violations: Vec<Violation>,
    /// What:
    ///  Optional explanation sentence.
    /// Why:
    ///  A passed positive control reports which planted names were detected.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// detail?: string;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// What:
///  Sort invariant names in JavaScript code-unit order.
/// Why:
///  `Array.prototype.toSorted()` compares UTF-16 code units,
///  which differs from Rust UTF-8 byte order for supplementary characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortJavaScriptStrings(values: string[]): string[] {
///   return values.toSorted();
/// }
/// ```
fn sort_javascript_strings(values: &mut [String]) {
    // What: Sort with a comparator over UTF-16 code units.
    // Why: JavaScript default array sorting orders supplementary text by its surrogate units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // values.sort((left, right) => compareUtf16(left, right));
    // ```
    values.sort_by(|left, right| {
        // What: Compare the two UTF-16 unit streams lexicographically.
        // Why: Iterator ordering yields the same result as JavaScript string comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return left.encode_utf16().cmp(right.encode_utf16());
        // ```
        return javascript_order(left.as_str(), right.as_str());
    });
}

/// What:
///  Decide a scenario's verdict from its definition and checker violations.
/// Why:
///  Ordinary scenarios pass with no violations,
///  and positive controls pass only when distinct found names equal sorted expected names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judge({ definition, violations }: {
///   definition: VerdictDefinition;
///   violations: readonly Violation[];
/// }): Verdict
/// ```
pub fn judge(
    definition: &VerdictDefinition,
    violations: &[Violation],
) -> Verdict {
    let Some(expected_values) = definition.expected_violations.as_ref() else {
        // What: Return the ordinary verdict with the original violations unchanged.
        // Why: Ordinary scenarios have no planted expected invariant set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { passed: violations.length === 0, violations };
        // ```
        return Verdict {
            passed: violations.is_empty(),
            violations: violations.to_vec(),
            detail: None,
        };
    };
    // What: Collect distinct violated invariant names as owned strings.
    // Why: JavaScript used `new Set(...)` to deduplicate names before comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = [];
    // ```
    let mut found: Vec<String> = Vec::new();
    for violation in violations {
        if !found.contains(&violation.invariant) {
            // What: Clone the invariant name into the distinct list.
            // Why: The list outlives this borrow of the violation slice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push(violation.invariant);
            // ```
            found.push(violation.invariant.clone());
        }
    }
    sort_javascript_strings(&mut found);
    // What: Copy expected names before sorting so the definition stays unchanged.
    // Why: `toSorted()` in TypeScript also leaves the original array untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = definition.expectedViolations.toSorted();
    // ```
    let mut expected: Vec<String> = expected_values.clone();
    sort_javascript_strings(&mut expected);
    let passed: bool = found == expected;
    if passed {
        let detail: String = format!("detected planted violations: {}", found.join(", "));
        // What: Return a passing positive-control verdict with no displayed violations.
        // Why: The checker found exactly the planted set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { passed, violations: [], detail };
        // ```
        return Verdict {
            passed: true,
            violations: Vec::new(),
            detail: Some(detail),
        };
    }
    let detail: String = format!(
        "expected {}; found {}",
        expected.join(", "),
        found.join(", ")
    );
    // What: Build the positive-control violation prepended to the checker violations.
    // Why: Report readers see why the positive control missed its planted set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controlViolation = { invariant: 'positive-control', subject: 'checker', detail };
    // ```
    let control_violation: Violation = Violation {
        invariant: "positive-control".to_owned(),
        subject: "checker".to_owned(),
        detail,
    };
    // What: Start the reported violations with the positive-control failure.
    // Why: TypeScript prepends this record before the original violations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reported = [controlViolation, ...violations];
    // ```
    let mut reported: Vec<Violation> = vec![control_violation];
    reported.extend_from_slice(violations);
    // What: Return the failing positive-control verdict without a detail field.
    // Why: TypeScript only sets detail on passed positive controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { passed: false, violations: reported };
    // ```
    return Verdict {
        passed: false,
        violations: reported,
        detail: None,
    };
}

//! What:
//!  Ported unit tests of the pure scenario verdict.
//! Why:
//!  Mirrors the `judge` cases from the TypeScript `invariant.unit.test.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await describe({ name: judge.name, children: [...] });
//! ```

/// Import the string-list helper for expected planted names.
/// What:
///     `strings` converts test string slices into owned `String` vectors.
/// Why:
///     Verdict definitions own their expected name list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { strings } from './test-support.ts';
/// ```
use super::support::strings;
/// Import the typed violation record used by verdict fixtures.
/// What:
///     `Violation` is the shared three-field record from the observation model.
/// Why:
///     Positive-control tests build planted violation lists directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Violation } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::Violation;
/// Import the pure verdict under test.
/// What:
///     `judge` turns violations and optional expected planted names into a pass or fail verdict.
/// Why:
///     The TypeScript unit test covers judge beside the invariant checker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judge } from './scenario-model-fixture.ts';
/// ```
use crate::commit_invariants_verdict::{
    VerdictDefinition,
    judge,
};

/// What:
///  Check that ordinary scenarios pass only without violations.
/// Why:
///  Mirrors the TypeScript judge ordinary scenario case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('passes ordinary scenarios only without violations', ...);
/// ```
#[test]
fn judge_passes_ordinary_scenarios_only_without_violations() {
    let definition: VerdictDefinition = VerdictDefinition::default();
    assert!(judge(&definition, &[]).passed);
    let violations: Vec<Violation> = vec![Violation {
        invariant: "x".to_owned(),
        subject: "s".to_owned(),
        detail: "d".to_owned(),
    }];
    assert!(!judge(&definition, &violations).passed);
}

/// What:
///  Check that positive controls pass only on the exact distinct planted set.
/// Why:
///  Mirrors the TypeScript judge positive control case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('passes positive controls only on the exact planted set', ...);
/// ```
#[test]
fn judge_passes_positive_controls_only_on_the_exact_planted_set() {
    let planted: Vec<Violation> = vec![
        Violation {
            invariant: "b".to_owned(),
            subject: "s".to_owned(),
            detail: "d".to_owned(),
        },
        Violation {
            invariant: "a".to_owned(),
            subject: "s".to_owned(),
            detail: "d".to_owned(),
        },
        Violation {
            invariant: "a".to_owned(),
            subject: "t".to_owned(),
            detail: "d".to_owned(),
        },
    ];
    let exact: VerdictDefinition = VerdictDefinition {
        expected_violations: Some(strings(&["a", "b"])),
    };
    assert!(judge(&exact, &planted).passed);
    let missed: VerdictDefinition = VerdictDefinition {
        expected_violations: Some(strings(&["a", "b", "c"])),
    };
    let missed_verdict = judge(&missed, &planted);
    assert!(!missed_verdict.passed);
    assert_eq!(missed_verdict.violations[0].invariant, "positive-control");
    let empty_expected: VerdictDefinition = VerdictDefinition {
        expected_violations: Some(strings(&["a"])),
    };
    assert!(!judge(&empty_expected, &[]).passed);
}

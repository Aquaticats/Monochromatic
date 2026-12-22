//! What:
//!  Module root for the ported invariant checker and verdict unit tests.
//! Why:
//!  The test code is split into small companion files under the three-hundred-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await describe({ name: '', children: [checkInvariantsSuite, judgeSuite] });
//! ```

/// Import the checker unit tests.
/// What:
///     They mirror every TypeScript `it` case for `checkInvariants`.
/// Why:
///     Checker behavior is tested independently of the verdict wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './invariant-checker-tests.ts';
/// ```
#[path = "commit_invariants_checker_tests.rs"]
mod checker_tests;
/// Import shared test fixtures and assertion helpers.
/// What:
///     The support module builds clean observations and names invariants for assertions.
/// Why:
///     Both checker and verdict controls use the same good observation and expected-name lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanObservation, goodAttempt, ... } from './invariant-fixtures.ts';
/// ```
#[path = "commit_invariants_test_support.rs"]
mod support;
/// Import the verdict unit tests.
/// What:
///     They mirror every TypeScript `it` case for `judge`.
/// Why:
///     Positive controls and ordinary scenarios have different pass rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './invariant-verdict-tests.ts';
/// ```
#[path = "commit_invariants_verdict_tests.rs"]
mod verdict_tests;

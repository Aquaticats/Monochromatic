//! What:
//! Unit tests of the decision the output cap turns on.
//! Why:
//! The decision is one line of code,
//! and the case that matters is that a terminal is never capped and everything else is,
//! so the pair is pinned here where a change shows as a failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-cap-applies-to.unit.test.ts
//! describe('capApplies', () => { ... });
//! ```

/// Imports the decision under test,
/// which the case calls directly.
use super::cap_applies;

/// The cap turns on an output nothing is watching and never on a terminal's.
#[test]
fn the_cap_applies_only_to_an_output_that_is_not_a_terminal() {
    // What:     `assert!(!cap_applies(true))` states that a terminal's output is left alone, and the second line that
    // every other output is capped.
    // Why:      A terminal is the one case where the person who asked for the output is watching it, so the cap must
    // never fire there; a file, a pipe and `/dev/null` are the case it exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(capApplies(true)).toBe(false);
    // expect(capApplies(false)).toBe(true);
    // ```
    assert!(!cap_applies(true));
    assert!(cap_applies(false));
}

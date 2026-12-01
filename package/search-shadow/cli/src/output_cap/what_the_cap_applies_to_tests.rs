//! What:
//! Unit tests of the decision the output cap turns on,
//! and of the one name it never turns on at all.
//! Why:
//! The decision is one line of code,
//! and the case that matters is that a terminal is never capped and everything else is,
//! so the pair is pinned here where a change shows as a failure;
//! the exemption of `ncdu` is pinned beside it,
//! and so is that `ncdu` is the only name exempted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-cap-applies-to.unit.test.ts
//! describe('capApplies', () => { ... });
//! ```

/// Imports the decisions under test,
/// which the cases call directly.
use super::{
    cap_applies,
    cap_never_applies_to,
};

/// Imports the list of names a shadow link is made for,
/// so the case that counts the exempted names asks about the names the crate shadows.
use crate::constants::SHADOWED_NAMES;

/// A name no row of the exemption holds,
/// and the one every case about an ordinary run uses.
const AN_ORDINARY_TOOL: &str = "rg";

/// The cap turns on an output nothing is watching and never on a terminal's.
#[test]
fn the_cap_applies_only_to_an_output_that_is_not_a_terminal() {
    // What:     `assert!(!cap_applies(true, AN_ORDINARY_TOOL))` states that a terminal's output is left alone, and the
    // second line that every other output of a tool the cap can stop is capped.
    // Why:      A terminal is the one case where the person who asked for the output is watching it, so the cap must
    // never fire there; a file, a pipe and `/dev/null` are the case it exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(capApplies(true, AN_ORDINARY_TOOL)).toBe(false);
    // expect(capApplies(false, AN_ORDINARY_TOOL)).toBe(true);
    // ```
    assert!(!cap_applies(true, AN_ORDINARY_TOOL));
    assert!(cap_applies(false, AN_ORDINARY_TOOL));
}

/// A run of `ncdu` is never capped:
/// it takes the start a terminal's run takes,
/// whether its output is a terminal,
/// a pipe or a file.
#[test]
fn the_cap_never_applies_to_ncdu_whatever_its_output_is() {
    // What:     The first line asks the decision for `ncdu` with a terminal, the second for `ncdu` with any other
    // output, and both must answer the absent case.
    // Why:      Without a terminal `ncdu` has one working mode, an export, and an export cut at a byte count is not a
    // shorter export: it is a document no reader can parse. The owner decided on 2026-12-01 that a run of this name is
    // left uncapped (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    // "Three answers of 2026-12-01T08:32:17-05:00").
    // No argument takes part: both calls give the name alone, which is the whole of what the answer may read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(capApplies(true, 'ncdu')).toBe(false);
    // expect(capApplies(false, 'ncdu')).toBe(false);
    // ```
    assert!(!cap_applies(true, "ncdu"));
    assert!(!cap_applies(false, "ncdu"));
}

/// `ncdu` is the one shadowed name the cap never stops,
/// and no name the crate does not shadow is exempt.
#[test]
fn ncdu_is_the_one_shadowed_name_the_cap_never_stops() {
    // What:     `SHADOWED_NAMES.iter().filter(...)` keeps the shadowed names `cap_never_applies_to` answers yes for,
    // and `.collect()` gathers them into the list the case compares with `["ncdu"]`.
    // Why:      One exemption was decided, and a second one added without a decision is what this case refuses; a name
    // the crate does not shadow has no shadow link to be started through, so the question must answer no for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exempt = SHADOWED_NAMES.filter((name) => capNeverAppliesTo(name));
    // expect(exempt).toEqual(['ncdu']);
    // expect(capNeverAppliesTo('definitely-not-a-shadow')).toBe(false);
    // ```
    let exempted: Vec<&str> = SHADOWED_NAMES
        .iter()
        .filter(|name| return cap_never_applies_to(name))
        .copied()
        .collect();
    assert_eq!(exempted, vec!["ncdu"], "the cap never stops these shadowed names");
    assert!(
        !cap_never_applies_to("definitely-not-a-shadow"),
        "a name this crate does not shadow cannot be exempt from a cap it never runs under"
    );
}

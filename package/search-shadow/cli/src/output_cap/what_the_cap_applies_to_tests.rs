//! What:
//! Unit tests of the decision the output cap turns on:
//! the one-stream rule,
//! all four combinations of terminal and file over the two streams,
//! whether a run caps anything at all,
//! and the one name the cap never turns on at all.
//! Why:
//! The decision is a few lines of code,
//! and the cases that matter are that a terminal is never capped,
//! that one stream's terminal does not lift the other stream's cap,
//! and that `ncdu` is left whole,
//! so the pairs are pinned here where a change shows as a failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-cap-applies-to.unit.test.ts
//! describe('cappedStreams', () => { ... });
//! ```

/// Imports the decisions under test,
/// which the cases call directly.
use super::{
    CappedStreams,
    cap_applies,
    cap_never_applies_to,
};

/// Imports the list of names a shadow link is made for,
/// so the case that counts the exempted names asks about the names the crate shadows.
use crate::constants::SHADOWED_NAMES;

/// A name no row of the exemption holds,
/// and the one every case about an ordinary run uses.
const AN_ORDINARY_TOOL: &str = "rg";

/// The cap turns on a stream nothing is watching and never on a terminal's.
#[test]
fn the_cap_applies_only_to_a_stream_that_is_not_a_terminal() {
    // What:     `assert!(!cap_applies(true, AN_ORDINARY_TOOL))` states that a terminal's stream is left alone, and the
    // second line that every other stream of a tool the cap can stop is capped.
    // Why:      A terminal is the one case where the person who asked for the stream is watching it, so the cap must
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
        .filter(|name| {
            return cap_never_applies_to(name);
        })
        .copied()
        .collect();
    assert_eq!(
        exempted,
        vec!["ncdu"],
        "the cap never stops these shadowed names"
    );
    assert!(
        !cap_never_applies_to("definitely-not-a-shadow"),
        "a name this crate does not shadow cannot be exempt from a cap it never runs under"
    );
}

/// Each stream's own destination decides its cap,
/// and neither decides the other's.
#[test]
fn each_stream_decides_its_own_cap() {
    // What:     The four combinations of the two answers, in the order the pair `(standard output, standard error)` is
    // read, each with the pair of caps it must produce.
    // Why:      A run whose standard output is a file and whose standard error is a terminal must still cap the file,
    // and a run the other way round must cap the messages: one question over both streams would cap neither or both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ofStreams(true, true)).toEqual({ standardOutput: false, standardError: false });
    // expect(ofStreams(false, true)).toEqual({ standardOutput: true, standardError: false });
    // expect(ofStreams(true, false)).toEqual({ standardOutput: false, standardError: true });
    // expect(ofStreams(false, false)).toEqual({ standardOutput: true, standardError: true });
    // ```
    assert_eq!(
        CappedStreams::of_streams(true, true, AN_ORDINARY_TOOL),
        CappedStreams {
            standard_output: false,
            standard_error: false,
        },
        "two terminals leave both streams alone"
    );
    assert_eq!(
        CappedStreams::of_streams(false, true, AN_ORDINARY_TOOL),
        CappedStreams {
            standard_output: true,
            standard_error: false,
        },
        "a file on standard output is capped while a terminal on standard error is left alone"
    );
    assert_eq!(
        CappedStreams::of_streams(true, false, AN_ORDINARY_TOOL),
        CappedStreams {
            standard_output: false,
            standard_error: true,
        },
        "a terminal on standard output is left alone while a file on standard error is capped"
    );
    assert_eq!(
        CappedStreams::of_streams(false, false, AN_ORDINARY_TOOL),
        CappedStreams {
            standard_output: true,
            standard_error: true,
        },
        "two files are both capped"
    );
}

/// A run of the exempted name caps neither stream,
/// whatever its two descriptors are.
#[test]
fn a_run_of_the_exempted_name_caps_neither_stream() {
    // What:     `CappedStreams::of_streams(false, false, "ncdu")` is the run whose two streams are files, which is the
    // shape the exemption exists for.
    // Why:      The exemption is one name's and not one stream's: an `ncdu` export goes to standard output, and a run
    // with both streams on files must be left whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ofStreams(false, false, 'ncdu')).toEqual({ standardOutput: false, standardError: false });
    // ```
    assert_eq!(
        CappedStreams::of_streams(false, false, "ncdu"),
        CappedStreams {
            standard_output: false,
            standard_error: false,
        },
        "the exempted name's two files are left alone"
    );
}

/// A run caps something unless both of its streams are terminals or its name is the exempted one.
#[test]
fn a_run_caps_at_least_one_stream_unless_it_has_two_terminals() {
    // What:     `any()` of the four combinations, with the run that caps nothing as the only false.
    // Why:      The shim replaces itself with the real tool exactly when nothing is capped, so this answer decides
    // whether a run is one process or two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ofStreams(true, true).any()).toBe(false);
    // expect(ofStreams(true, false).any()).toBe(true);
    // expect(ofStreams(false, true).any()).toBe(true);
    // expect(ofStreams(false, false).any()).toBe(true);
    // ```
    assert!(
        !CappedStreams::of_streams(true, true, AN_ORDINARY_TOOL).any(),
        "two terminals cap nothing"
    );
    assert!(
        CappedStreams::of_streams(true, false, AN_ORDINARY_TOOL).any(),
        "a file on standard error is capped"
    );
    assert!(
        CappedStreams::of_streams(false, true, AN_ORDINARY_TOOL).any(),
        "a file on standard output is capped"
    );
    assert!(
        CappedStreams::of_streams(false, false, AN_ORDINARY_TOOL).any(),
        "two files are capped"
    );
    assert!(
        !CappedStreams::of_streams(false, false, "ncdu").any(),
        "the exempted name caps nothing"
    );
}

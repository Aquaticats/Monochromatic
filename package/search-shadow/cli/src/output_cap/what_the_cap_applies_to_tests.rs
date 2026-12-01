//! What:
//! Unit tests of the decision the output cap turns on:
//! the one-stream rule,
//! all four combinations of terminal and file over the two streams,
//! and whether a run caps anything at all.
//! Why:
//! The decision is a few lines of code,
//! and the cases that matter are that a terminal is never capped and that one stream's terminal does not lift the
//! other stream's cap,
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
};

/// The cap turns on a stream nothing is watching and never on a terminal's.
#[test]
fn the_cap_applies_only_to_a_stream_that_is_not_a_terminal() {
    // What:     `assert!(!cap_applies(true))` states that a terminal's stream is left alone, and the second line that
    // every other stream is capped.
    // Why:      A terminal is the one case where the person who asked for the stream is watching it, so the cap must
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
        CappedStreams::of_streams(true, true),
        CappedStreams {
            standard_output: false,
            standard_error: false,
        },
        "two terminals leave both streams alone"
    );
    assert_eq!(
        CappedStreams::of_streams(false, true),
        CappedStreams {
            standard_output: true,
            standard_error: false,
        },
        "a file on standard output is capped while a terminal on standard error is left alone"
    );
    assert_eq!(
        CappedStreams::of_streams(true, false),
        CappedStreams {
            standard_output: false,
            standard_error: true,
        },
        "a terminal on standard output is left alone while a file on standard error is capped"
    );
    assert_eq!(
        CappedStreams::of_streams(false, false),
        CappedStreams {
            standard_output: true,
            standard_error: true,
        },
        "two files are both capped"
    );
}

/// A run caps something unless both of its streams are terminals.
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
    assert!(!CappedStreams::of_streams(true, true).any(), "two terminals cap nothing");
    assert!(CappedStreams::of_streams(true, false).any(), "a file on standard error is capped");
    assert!(CappedStreams::of_streams(false, true).any(), "a file on standard output is capped");
    assert!(CappedStreams::of_streams(false, false).any(), "two files are capped");
}

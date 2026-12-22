//! What:
//! tests for `target.rs`,
//! covering port parsing and file or folder detection.
//! Why:
//! target parsing is the shared entry point for `allow`,
//! `block` and `why`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // testTargetParse();
//! ```

/// What:
/// imports everything from the parent module so tests can reach `Target` and protocol constants.
/// Why:
/// the test file tests the parent's parser without re-exporting it from the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as target from './target';
/// ```
use super::*;

/// What:
/// `fn ports_take_a_protocol_and_default_to_tcp` checks `6739` and `53/udp` parse to the expected port values.
/// Why:
/// the default protocol is part of the command's user-visible contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('ports take a protocol and default to tcp', () => {});
/// ```
#[test]
fn ports_take_a_protocol_and_default_to_tcp() {
    assert_eq!(
        // `.expect("port")` unwraps the success value and panics with `"port"` on failure.
        Target::parse("6739").expect("port"),
        Target::Port {
            port: 6739,
            protocol: PROTOCOL_TCP
        }
    );
    assert_eq!(
        Target::parse("53/udp").expect("port"),
        Target::Port {
            port: 53,
            protocol: PROTOCOL_UDP
        }
    );
}

/// What:
/// `fn folders_and_programs_are_told_apart` checks existing filesystem paths become the matching variant.
/// Why:
/// a folder needs rule-per-program behavior while a program needs one direct rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('folders and programs are told apart', () => {});
/// ```
#[test]
fn folders_and_programs_are_told_apart() {
    // What: `matches!(..., Target::Folder(_))` tests the parsed value against a pattern without binding fields; `_` ignores the path payload.
    // Why: the test only cares which variant the parser chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Target::parse(...)).toMatchObject({ kind: 'Folder' });
    // ```
    assert!(matches!(
        Target::parse(r"C:\Windows").expect("folder"),
        Target::Folder(_)
    ));
    assert!(matches!(
        Target::parse(r"C:\Windows\notepad.exe").expect("program"),
        Target::Program(_)
    ));
}

/// What:
/// `fn something_else_is_refused_with_the_accepted_forms` checks an unknown word becomes a helpful error.
/// Why:
/// the error hint is how a person discovers accepted target syntax.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('something else is refused with the accepted forms', () => {});
/// ```
#[test]
fn something_else_is_refused_with_the_accepted_forms() {
    // `.expect_err("refused")` unwraps the failure variant and panics if parsing unexpectedly succeeded.
    let error = Target::parse("nonsense").expect_err("refused");
    // `.to_string()` converts the error to display text; `.contains("53/udp")` checks the hint is present.
    assert!(error.to_string().contains("53/udp"));
}

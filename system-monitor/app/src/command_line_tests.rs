//! What:
//!     The controls of `command_line.rs`:
//!     each accepted option,
//!     the start without one,
//!     and the refusals.
//! Why:
//!     A refusal must name the argument and the accepted options,
//!     and a second option must not silently replace the first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('command_line', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './command_line.ts';
/// ```
use super::*;

/// Parses text arguments as `OsString`s.
fn parse(arguments: &[&str]) -> Result<Request, String> {
    // What: `owned` holds the arguments in the form the operating system would pass them.
    // Why: `parse_arguments` reads `OsString`s so non-UTF-8 arguments stay exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = [...arguments];
    // ```
    let mut owned: Vec<OsString> = Vec::new();
    for argument in arguments {
        owned.push(OsString::from(*argument));
    }
    return parse_arguments(&owned);
}

/// No argument opens the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no argument opens the window', () => ...);
/// ```
#[test]
fn no_argument_opens_the_window() {
    assert_eq!(parse(&[]), Ok(Request::OpenWindow));
}

/// `--version` asks for the version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--version asks for the version', () => ...);
/// ```
#[test]
fn version_is_asked_for_by_its_name() {
    assert_eq!(parse(&["--version"]), Ok(Request::PrintVersion));
}

/// `--licenses` asks for the license notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--licenses asks for the notices', () => ...);
/// ```
#[test]
fn licenses_are_asked_for_by_their_name() {
    assert_eq!(parse(&["--licenses"]), Ok(Request::PrintLicenses));
}

/// `--help` asks for the help text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--help asks for help', () => ...);
/// ```
#[test]
fn help_is_asked_for_by_its_name() {
    assert_eq!(parse(&["--help"]), Ok(Request::PrintHelp));
}

/// An unknown argument is refused by name and the accepted options are named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown argument is refused', () => ...);
/// ```
#[test]
fn an_unknown_argument_names_itself_and_the_accepted_options() {
    let refusal: String = parse(&["--bogus"]).expect_err("an unknown option is refused");
    assert!(refusal.contains("--bogus"), "{refusal}");
    assert!(refusal.contains("--version"), "{refusal}");
    assert!(refusal.contains("--licenses"), "{refusal}");
    assert!(refusal.contains("--help"), "{refusal}");
}

/// A second option is refused by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a second option is refused', () => ...);
/// ```
#[test]
fn a_second_option_names_itself_and_the_accepted_options() {
    let refusal: String =
        parse(&["--version", "--licenses"]).expect_err("a second option is refused");
    assert!(refusal.contains("--licenses"), "{refusal}");
    assert!(refusal.contains("--version"), "{refusal}");
}

/// An argument that is not UTF-8 is still refused with printable text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a non-UTF-8 argument is refused', () => ...);
/// ```
#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf_8_is_refused_by_its_display_text() {
    use std::os::unix::ffi::OsStrExt;

    let argument = OsString::from(std::ffi::OsStr::from_bytes(b"--\xff"));
    let refusal: String = parse_arguments(&[argument]).expect_err("a non-UTF-8 option is refused");
    assert!(refusal.contains("--\u{fffd}"), "{refusal}");
}

//! What:
//!  Integration tests for finding an executable program on this process's `PATH`.
//! Why:
//!  A test that needs a real program calls this lookup,
//!  and it must find a program that stands on `PATH` and name a missing one.

#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the lookup under test.
use monochromatic_empty_home::program_on_path;
/// Import the owned path type the lookup answers.
use std::path::PathBuf;

/// A program that stands on this process's `PATH` is found there.
#[test]
fn finds_a_program_that_stands_on_the_search_path() {
    // What: the shell found by the lookup.
    // Why:  `sh` stands on the test process's `PATH` on Unix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = programOnPath('sh');
    // ```
    let found: PathBuf = program_on_path("sh");
    // What: the found path names a regular file called `sh`.
    // Why:  the lookup returns the program's path rather than only its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(found.endsWith('/sh')).toBe(true);
    // ```
    assert!(found.is_file());
    // What: the found path's last part is the program name asked for.
    // Why:  the lookup joined the name to a folder of `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(basename(found)).toBe('sh');
    // ```
    assert_eq!(
        found.file_name().and_then(|name| return name.to_str()),
        Some("sh")
    );
}

/// A program that stands in no folder of `PATH` is named in the panic.
#[test]
#[should_panic(expected = "no executable no-such-program-for-empty-home on PATH")]
fn refuses_a_program_that_no_folder_holds() {
    // What: the lookup of a name that no folder of `PATH` holds.
    // Why:  a missing program must fail the test with a sentence naming it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // programOnPath('no-such-program-for-empty-home');
    // ```
    let _found: PathBuf = program_on_path("no-such-program-for-empty-home");
}

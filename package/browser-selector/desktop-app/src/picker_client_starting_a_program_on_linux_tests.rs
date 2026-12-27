//! Checks what the client reports for programs that succeed,
//! fail,
//! stay silent,
//! say too much or do not exist.

/// The longest reason.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     The cut is checked against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_REASON } from './picker_client_starting_a_program_on_linux.ts';
/// ```
use super::LONGEST_REASON;
/// The description of a program to start.
/// What:
///     `program_to_start` of the file under test.
/// Why:
///     Its environment is checked without setting a variable in this process,
/// which other tests read at the same time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programToStart } from './picker_client_starting_a_program_on_linux.ts';
/// ```
use super::program_to_start;
/// The function under test.
/// What:
///     `start` of the file under test.
/// Why:
///     Every test calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { start } from './picker_client_starting_a_program_on_linux.ts';
/// ```
use super::start;
/// Whether to wait for a program.
/// What:
///     `HowToStart` of the shared crate.
/// Why:
///     Both ways are checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::HowToStart;
/// Borrowed operating system text.
/// What:
///     `OsStr` views fixed text as the operating system's.
/// Why:
///     A program's path is given as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is the owned form.
/// Why:
///     Arguments are a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;

/// What:
///     Runs a shell's script the given way.
///     `&str` is borrowed text and `Result<(), String>` "started,
///     or why not".
/// Why:
///     A shell script says in one line what a test needs a program to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shell = (how: HowToStart, script: string) => start(how, '/bin/sh', ['-c', script]);
/// ```
fn shell(
    how: HowToStart,
    script: &str,
) -> Result<(), String> {
    // What:     `&[OsString::from("-c"), ...]` lends a list built here; `OsStr::new` views the path as operating system
    //           text.
    // Why:      `-c` makes the shell run the next argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return start(how, '/bin/sh', ['-c', script]);
    // ```
    return start(
        how,
        OsStr::new("/bin/sh"),
        &[OsString::from("-c"), OsString::from(script)],
    );
}

/// What:
///     A waited-for program that ends with 0 succeeded;
///     any other end fails with what it said on standard error,
///     and with its status when it said nothing.
/// Why:
///     The window shows these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a waited-for program answers with its words', () => { });
/// ```
#[test]
fn a_waited_for_program_succeeds_with_status_zero_and_fails_with_its_words() {
    // `assert_eq!` fails unless the two are equal; `Ok(())` is success with no value.
    assert_eq!(
        shell(HowToStart::WaitUntilItEnds, "echo quiet >&2; exit 0"),
        Ok(())
    );
    // `Err(...)` is the failure case; `.to_owned()` copies fixed text into owned text.
    assert_eq!(
        shell(
            HowToStart::WaitUntilItEnds,
            "printf 'no \"browser\" #1 雪\\n' >&2; exit 3"
        ),
        Err("no \"browser\" #1 雪".to_owned())
    );
    assert_eq!(
        shell(HowToStart::WaitUntilItEnds, "exit 4"),
        Err("/bin/sh ended with exit status: 4 and said nothing.".to_owned())
    );
}

/// What:
///     A program that started another one which keeps its streams is waited for by its own end only,
///     and only the first part of too long words is kept.
/// Why:
///     A browser started by such a program keeps the streams for hours,
///     and a window has no room for a flood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the end of the program counts, not the end of its streams', () => { });
/// ```
#[test]
fn a_program_that_leaves_another_holding_its_streams_is_still_answered_and_long_words_are_cut() {
    // What:     `std::time::Instant::now()` reads a clock that only moves forward.
    // Why:      The wait must end long before the program left behind does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began = std::time::Instant::now();
    assert_eq!(
        shell(
            HowToStart::WaitUntilItEnds,
            "sleep 20 >/dev/null & echo gone >&2; exit 1"
        ),
        Err("gone".to_owned())
    );
    // `.elapsed()` is the time since then; `Duration::from_secs` is a span of seconds.
    assert!(began.elapsed() < std::time::Duration::from_secs(15));
    // What:     `let Err(text) = ... else` takes the words out, or fails the test.
    // Why:      Their length is what is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = expectFailure(shell('wait', 'head -c 100000 /dev/zero | tr "\\0" x >&2; exit 1'));
    // ```
    let Err(text) = shell(
        HowToStart::WaitUntilItEnds,
        "head -c 100000 /dev/zero | tr '\\0' x >&2; exit 1",
    ) else {
        panic!("a program that ended with 1 succeeded");
    };
    // `u64::try_from` converts the length for the comparison; `.ok()` turns the conversion's answer into an `Option`.
    assert_eq!(u64::try_from(text.len()).ok(), Some(LONGEST_REASON));
}

/// What:
///     A program left running is not waited for,
///     also one that fails later.
/// Why:
///     A browser runs for hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a left program is not waited for', () => { });
/// ```
#[test]
fn a_program_left_running_is_not_waited_for() {
    let began = std::time::Instant::now();
    assert_eq!(
        shell(
            HowToStart::LeaveItRunning,
            "exec >/dev/null 2>&1; sleep 20; exit 1"
        ),
        Ok(())
    );
    assert!(began.elapsed() < std::time::Duration::from_secs(15));
}

/// What:
///     A program that does not exist fails naming it,
///     either way.
/// Why:
///     A browser can be removed while the window is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a missing program is named', () => { });
/// ```
#[test]
fn a_program_that_does_not_exist_is_named_either_way() {
    for how in [HowToStart::WaitUntilItEnds, HowToStart::LeaveItRunning] {
        // `.unwrap_err()` takes the failure out, or fails the test.
        let text = start(how, OsStr::new("/nonexistent/browser \"#雪\""), &[]).unwrap_err();
        // `.starts_with(...)` asks whether the text begins so.
        assert!(
            text.starts_with("/nonexistent/browser \"#雪\" could not be started: "),
            "{text}"
        );
    }
}

/// What:
///     A started program's environment leaves out both variables of the permission to take the focus and changes
///     nothing else.
/// Why:
///     The permission was used on the picker's window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the permission is not passed on', () => { });
/// ```
#[test]
fn a_started_program_does_not_get_the_permission_to_take_the_focus() {
    let command = program_to_start(OsStr::new("/bin/true"), &[OsString::from("an argument")]);
    // What:     `.get_envs()` walks the changes this description makes to the environment: a name with `None` is one
    //           that is left out. `.map(...)` turns each pair into the name and whether it has a value, and
    //           `.collect()` gathers them into a list; `Vec<(&OsStr, bool)>` is that list's type.
    // Why:      Nothing else may be changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes = [...command.environmentChanges()];
    // ```
    let changes: Vec<(&OsStr, bool)> = command
        .get_envs()
        .map(|(name, value)| return (name, value.is_some()))
        .collect();
    assert_eq!(
        changes,
        [
            (OsStr::new("DESKTOP_STARTUP_ID"), false),
            (OsStr::new("XDG_ACTIVATION_TOKEN"), false)
        ]
    );
}

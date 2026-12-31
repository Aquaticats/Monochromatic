//! A hidden KWin starts,
//! gives its programs a display and folders of their own,
//! and grants a permission to take the focus.
//! Run through `pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin`
//! on a machine with `kwin_wayland`.

use monochromatic_empty_home as _;

/// The hidden KWin.
/// What:
///     `HiddenKwin` of this crate.
/// Why:
///     It is what is tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HiddenKwin } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::HiddenKwin;
/// Wait for a program.
/// What:
///     `ended_in_time` of the same module.
/// Why:
///     No wait is without a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endedInTime } from '@monochromatic-dev/hidden-kwin-session-starting-a-program-in-a-test';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::ended_in_time;

/// What:
///     A program of the session finds the session's display socket and folders,
///     and KWin grants permissions,
///     a new one each time.
///     `#[test]` marks a test and `#[ignore = "..."]` leaves it out unless asked for.
/// Why:
///     Without this no test in a hidden KWin means anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('a hidden KWin serves its programs', () => { });
/// ```
#[test]
#[ignore = "needs kwin_wayland; run via the test.kwin Pants target"]
fn a_program_of_the_session_finds_its_display_and_kwin_grants_permissions() {
    // `env!("CARGO_TARGET_TMPDIR")` is the folder Cargo gives a test for its files; no settings are needed.
    let kwin = HiddenKwin::start(env!("CARGO_TARGET_TMPDIR"), "a-hidden-kwin", "");
    // What:     `.args(["-c", ...])` gives the shell a line: `test -S` asks whether a file is a socket, and
    //           `&&` runs the next part only when it succeeded.
    // Why:      The environment a program gets names a display that is there and a home of the session's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn('/bin/sh', ['-c', 'test -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" && test "$HOME" = "$PWD"']);
    // ```
    let program = kwin
        .command("/bin/sh")
        .args([
            "-c",
            "test -S \"$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY\" && test \"$HOME\" = \"$PWD\"",
        ])
        .spawn()
        .expect("start a shell in the session");
    let status = ended_in_time(program, "the shell");
    assert!(status.success(), "{status}; KWin wrote:\n{}", kwin.log());
    let first = kwin.activation_token();
    let second = kwin.activation_token();
    // `assert_ne!(a, b)` fails when the two are equal.
    assert_ne!(first, second);
}

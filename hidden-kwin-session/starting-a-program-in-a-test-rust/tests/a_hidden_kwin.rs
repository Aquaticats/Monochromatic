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

/// What:
///     A hidden KWin that names fcitx's Wayland launcher in `kwinrc`
///     starts it,
///     and the session bus has an `org.fcitx.Fcitx5` to hand the input method connection to.
/// Why:
///     On a Plasma desktop,
///     KWin reads `InputMethod` from `kwinrc` and starts the chosen launcher;
///     the test fails until the session's bus can start fcitx the way the desktop's bus does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('a hidden KWin starts fcitx through its Wayland launcher', async () => {
///   const kwin = HiddenKwin.start(parent, name, kwinRc);
///   assert((await runInSession(kwin, 'gdbus', ...ListNames)).includes('org.fcitx.Fcitx5'));
/// });
/// ```
#[test]
#[ignore = "needs kwin_wayland and fcitx5; run via the test.kwin Pants target"]
fn a_hidden_kwin_starts_fcitx_through_the_wayland_launcher() {
    // The desktop file in `kwinrc` names the launcher that asks the session bus to start fcitx.
    let kwin_rc =
        "[Wayland]\nInputMethod=/usr/share/applications/fcitx5-wayland-launcher.desktop\n";
    let kwin = HiddenKwin::start(env!("CARGO_TARGET_TMPDIR"), "fcitx-launcher", kwin_rc);
    // What:     `/bin/sh` asks the session's `gdbus` for every bus name and succeeds only when
    //           `org.fcitx.Fcitx5` is one of them.
    // Why:      The bus without a service directory cannot start fcitx on demand,
    //           so the launcher exits and no input method answers the compositor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = execFileSync('gdbus', ['call', '--session', ...]);
    // assert(names.includes('org.fcitx.Fcitx5'));
    // ```
    let check = kwin
        .command("/bin/sh")
        .args([
            "-c",
            "timeout 20 gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.ListNames | grep -q org.fcitx.Fcitx5",
        ])
        .spawn()
        .expect("start a shell in the session");
    let status = ended_in_time(check, "the bus-name check");
    assert!(
        status.success(),
        "the session bus has no org.fcitx.Fcitx5: {status}; KWin wrote:\n{}",
        kwin.log()
    );
}

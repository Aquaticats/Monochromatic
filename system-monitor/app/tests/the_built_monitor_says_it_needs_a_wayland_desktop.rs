//! What:
//!     Starts the built `monochromatic-system-monitor` with `DISPLAY` set
//!     and neither `WAYLAND_DISPLAY` nor `WAYLAND_SOCKET`.
//! Why:
//!     The program speaks Wayland alone.
//!     Where there is none it must say in plain words that it needs a Wayland desktop
//!     and end with a failing status,
//!     even when an X11 display is offered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the built monitor where there is no Wayland', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// What:
///     Starts the built program with no inherited variables,
///     then offers `DISPLAY` as an X11 display.
/// Why:
///     `env_clear` removes `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` of the computer that runs the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runWithX11Offered = (): ChildProcessOutput =>
///   execFileSync(binary, [], { env: { DISPLAY: ':99' } });
/// ```
fn run_with_x11_offered() -> std::process::Output {
    // What: `Command` is a program to start with the arguments and environment set on it.
    // Why: The test runs the built program as a person would, not a function inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(binary);
    // ```
    return std::process::Command::new(env!("CARGO_BIN_EXE_monochromatic-system-monitor"))
        // What: `env_clear` removes every inherited variable, including the Wayland ones.
        // Why: No Wayland display is offered even when the test runs on a Wayland desktop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = {};
        // ```
        .env_clear()
        // What: `env` sets one variable of the program's environment.
        // Why: An X11 server is offered and must not be taken.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env.DISPLAY = ':99';
        // ```
        .env("DISPLAY", ":99")
        // What: `output` runs the program to its end and collects what it wrote.
        // Why: The test reads the failing status and the message from that answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return execFileSync(binary, [], { env: { DISPLAY: ':99' } });
        // ```
        .output()
        .expect("the built program can be started");
}

/// What:
///     Where there is no Wayland the program names the desktop it needs and ends with a failure.
/// Why:
///     An X11 display set in the environment is no way around the decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('it says it needs a Wayland desktop', () => {
///   const output = runWithX11Offered();
///   expect(output.status).not.toBe(0);
///   expect(output.stderr).toContain('needs a Wayland desktop');
/// });
/// ```
#[test]
fn it_says_it_needs_a_wayland_desktop_when_no_wayland_is_set() {
    let output: std::process::Output = run_with_x11_offered();
    assert!(!output.status.success(), "{:?}", output.status);
    assert_eq!(output.stdout, b"");
    let stderr: String = String::from_utf8(output.stderr).expect("the message is UTF-8");
    assert!(
        stderr.contains("needs a Wayland desktop"),
        "the message does not say it needs a Wayland desktop: {stderr}"
    );
}

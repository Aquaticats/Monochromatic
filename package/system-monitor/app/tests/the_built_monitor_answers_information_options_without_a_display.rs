//! What:
//!     Starts the built `monochromatic-system-monitor` with an empty environment
//!     for `--version`,
//!     `--licenses`,
//!     `--help` and an unknown argument.
//! Why:
//!     These answers must print and end before anything asks for a display,
//!     a graphics card or a home folder,
//!     and the empty environment shows they need none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the built monitor without an environment', () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Runs the built program with no inherited environment variables.
fn run_without_environment(arguments: &[&str]) -> std::process::Output {
    return std::process::Command::new(env!("CARGO_BIN_EXE_monochromatic-system-monitor"))
        .args(arguments)
        // `env_clear` removes `DISPLAY`, `WAYLAND_DISPLAY`, `HOME` and every other inherited variable.
        .env_clear()
        .output()
        .expect("the built program can be started");
}

/// `--version` prints the program name and its Cargo version,
/// then ends successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--version prints one line and exits 0', () => ...);
/// ```
#[test]
fn version_is_printed_with_an_empty_environment() {
    let output: std::process::Output = run_without_environment(&["--version"]);
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(output.stderr, b"");
    let stdout: String = String::from_utf8(output.stdout).expect("the version line is UTF-8");
    assert_eq!(
        stdout,
        format!(
            "monochromatic-system-monitor {}\n",
            env!("CARGO_PKG_VERSION")
        )
    );
}

/// `--licenses` prints the embedded notices byte for byte,
/// then ends successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--licenses prints the embedded text', () => ...);
/// ```
#[test]
fn licenses_are_printed_byte_for_byte_with_an_empty_environment() {
    let output: std::process::Output = run_without_environment(&["--licenses"]);
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(output.stderr, b"");
    assert_eq!(output.stdout, system_monitor_app::NOTICES.as_bytes());
}

/// `--help` names what the program accepts,
/// then ends successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--help names every option', () => ...);
/// ```
#[test]
fn help_names_what_there_is_with_an_empty_environment() {
    let output: std::process::Output = run_without_environment(&["--help"]);
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(output.stderr, b"");
    let stdout: String = String::from_utf8(output.stdout).expect("the help text is UTF-8");
    for option in ["--version", "--licenses", "--help"] {
        assert!(
            stdout.contains(option),
            "help does not name {option}: {stdout}"
        );
    }
}

/// An unknown argument is refused on standard error,
/// naming itself and the accepted options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown argument is refused with a failing status', () => ...);
/// ```
#[test]
fn an_unknown_argument_is_refused_with_an_empty_environment() {
    let output: std::process::Output = run_without_environment(&["--not-an-option"]);
    assert!(!output.status.success(), "{:?}", output.status);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, b"");
    let stderr: String = String::from_utf8(output.stderr).expect("the refusal is UTF-8");
    assert!(stderr.contains("--not-an-option"), "{stderr}");
    assert!(stderr.contains("--version"), "{stderr}");
    assert!(stderr.contains("--licenses"), "{stderr}");
    assert!(stderr.contains("--help"), "{stderr}");
}

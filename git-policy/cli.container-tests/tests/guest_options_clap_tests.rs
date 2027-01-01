//! Check the eventual runner's clap command line,
//! its conversions and rejected inputs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! program.parse(['run', '--name', 'g', '--log-dir', '/logs', '--keep-guest', '--backend', 'ovh']);
//! ```

use monochromatic_empty_home as _;

// Import the clap parser, typed command and conversion under test.
use git_policy_cli_container_tests::guest_options_clap::{
    GuestBackendChoice,
    GuestDriverCommand,
    guest_driver_options_from_command,
    parse_guest_driver_command,
};
// Import the closed backend kind used by conversion assertions.
use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;

/// Convert string literals into the owned argument words clap receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...words];
/// ```
fn words(input: &[&str]) -> Vec<String> {
    // Copy each borrowed word into an owned String.
    return input.iter().map(|word| return (*word).to_owned()).collect();
}

/// A full command line parses every shared flag and converts to typed options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(command.step).toBe('run');
/// ```
#[test]
fn clap_parses_the_shared_flags_and_converts_to_driver_options() {
    // Parse a command line naming every shared option.
    let argv: Vec<String> = words(&[
        "run",
        "--name",
        "issue-guest",
        "--log-dir",
        "/repo/logs",
        "--keep-guest",
        "--backend",
        "ovh",
    ]);
    let command: GuestDriverCommand = match parse_guest_driver_command(&argv) {
        Ok(parsed) => parsed,
        Err(error) => panic!("valid command line refused: {error}"),
    };
    // Check the typed field values clap parsed.
    assert_eq!(command.step.as_deref(), Some("run"), "step");
    assert_eq!(command.name.as_deref(), Some("issue-guest"), "name");
    assert_eq!(command.log_dir.as_deref(), Some("/repo/logs"), "log dir");
    assert!(command.keep_guest, "keep guest");
    assert_eq!(
        command.backend_kind(),
        Some(GuestBackendKind::Ovh),
        "backend kind"
    );
    assert_eq!(
        command.backend_word().as_deref(),
        Some("ovh"),
        "backend word"
    );
    // Check the conversion into shared driver options.
    let options = guest_driver_options_from_command(&command, "default-name", "/default/logs");
    assert_eq!(options.step, "run", "option step");
    assert_eq!(options.name, "issue-guest", "option name");
    assert_eq!(options.log_dir, "/repo/logs", "option log dir");
    assert!(options.keep_guest, "option keep guest");
}

/// A command line without options keeps the caller's defaults for absent flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv: [], defaultName, defaultLogDir });
/// expect(chosen.step).toBe('');
/// ```
#[test]
fn clap_defaults_apply_when_flags_and_step_are_absent() {
    // Parse an empty argument list.
    let command: GuestDriverCommand = match parse_guest_driver_command(&[]) {
        Ok(parsed) => parsed,
        Err(error) => panic!("empty command line refused: {error}"),
    };
    // Absent optional fields stay None and the keep flag stays false.
    assert_eq!(command.step, None, "absent step");
    assert_eq!(command.name, None, "absent name");
    assert_eq!(command.log_dir, None, "absent log dir");
    assert!(!command.keep_guest, "keep guest false");
    assert_eq!(command.backend_kind(), None, "absent backend kind");
    assert_eq!(command.backend_word(), None, "absent backend word");
    // The conversion supplies the caller's defaults.
    let options = guest_driver_options_from_command(&command, "default-name", "/default/logs");
    assert_eq!(options.step, "", "empty option step");
    assert_eq!(options.name, "default-name", "default name");
    assert_eq!(options.log_dir, "/default/logs", "default log dir");
    assert!(!options.keep_guest, "option keep guest false");
}

/// Every backend choice parses and keeps its exact word spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const kind of KINDS) expect(resolveGuestBackend({ raw: kind }).kind).toBe(kind);
/// ```
#[test]
fn clap_accepts_every_backend_word() {
    // Expected word and kind pairs in the backend table order.
    let cases = [
        ("beam", GuestBackendKind::Beam, GuestBackendChoice::Beam),
        (
            "gcloud",
            GuestBackendKind::Gcloud,
            GuestBackendChoice::Gcloud,
        ),
        (
            "libvirt",
            GuestBackendKind::Libvirt,
            GuestBackendChoice::Libvirt,
        ),
        (
            "auto",
            GuestBackendKind::AsksEachPlaceInTurn,
            GuestBackendChoice::AsksEachPlaceInTurn,
        ),
        ("ovh", GuestBackendKind::Ovh, GuestBackendChoice::Ovh),
    ];
    // Parse each backend word and check both conversions.
    for (word, kind, choice) in cases {
        let argv: Vec<String> = words(&["create", "--backend", word]);
        let command: GuestDriverCommand = match parse_guest_driver_command(&argv) {
            Ok(parsed) => parsed,
            Err(error) => panic!("backend {word} refused: {error}"),
        };
        assert_eq!(
            command.backend_kind(),
            Some(kind),
            "backend kind for {word}"
        );
        assert_eq!(
            command.backend_word().as_deref(),
            Some(word),
            "backend word for {word}"
        );
        assert_eq!(choice.kind(), kind, "choice conversion for {word}");
    }
}

/// A mistyped backend,
/// unknown flag,
/// missing value or extra positional is rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parse(['create', '--backend', 'hetzner'])).toThrow();
/// ```
#[test]
fn clap_rejects_unknown_backend_and_malformed_lines() {
    // A backend word this package cannot drive is refused by clap.
    let unknown_backend: Vec<String> = words(&["create", "--backend", "hetzner"]);
    let backend_error = match parse_guest_driver_command(&unknown_backend) {
        Ok(_) => panic!("hetzner must be refused"),
        Err(error) => error,
    };
    assert_eq!(
        backend_error.kind(),
        clap::error::ErrorKind::InvalidValue,
        "unknown backend kind"
    );
    assert!(
        backend_error.to_string().contains("hetzner"),
        "refusal names hetzner"
    );
    // An unknown flag is refused.
    let unknown_flag: Vec<String> = words(&["run", "--no-such-flag"]);
    let flag_error = match parse_guest_driver_command(&unknown_flag) {
        Ok(_) => panic!("unknown flag must be refused"),
        Err(error) => error,
    };
    assert_eq!(
        flag_error.kind(),
        clap::error::ErrorKind::UnknownArgument,
        "unknown flag kind"
    );
    // A flag at the end with no value is refused.
    let missing_value: Vec<String> = words(&["run", "--name"]);
    let value_error = match parse_guest_driver_command(&missing_value) {
        Ok(_) => panic!("missing value must be refused"),
        Err(error) => error,
    };
    assert!(
        value_error.to_string().contains("--name"),
        "refusal names --name"
    );
    // A second positional word is refused.
    let extra_step: Vec<String> = words(&["run", "extra"]);
    let extra_error = match parse_guest_driver_command(&extra_step) {
        Ok(_) => panic!("extra positional must be refused"),
        Err(error) => error,
    };
    assert_eq!(
        extra_error.kind(),
        clap::error::ErrorKind::UnknownArgument,
        "extra positional kind"
    );
}

/// Flags before the step still parse the step,
/// unlike the legacy word scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv: ['--name', 'g', 'run'], defaultName, defaultLogDir });
/// ```
#[test]
fn clap_reads_flags_before_or_after_the_step() {
    // Options before the step parse into the same typed command.
    let argv: Vec<String> = words(&["--name", "named-guest", "--keep-guest", "run"]);
    let command: GuestDriverCommand = match parse_guest_driver_command(&argv) {
        Ok(parsed) => parsed,
        Err(error) => panic!("flag-first line refused: {error}"),
    };
    assert_eq!(command.step.as_deref(), Some("run"), "step after flags");
    assert_eq!(
        command.name.as_deref(),
        Some("named-guest"),
        "name before step"
    );
    assert!(command.keep_guest, "keep guest before step");
}
